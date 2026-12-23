# kuzop.com

เว็บบทความสองภาษา (ไทย/อังกฤษ) จากบทความ Medium ของ @Kittiphon_Kamnuan สร้างด้วย Zola

## นำเข้าบทความจาก Medium (importer)

`importer/` คือ Rust CLI (`kuzop-import`) อ่าน RSS ของ Medium แล้วเขียนเป็นหน้า Zola ใน `content/posts/`
build และรันผ่าน Docker (`rust:1-slim`) ได้เลย ไม่ต้องติดตั้งอะไรบนเครื่อง ใช้ volume `kuzop-cargo` เก็บ cache ของ cargo

เตรียม volume (ครั้งแรกครั้งเดียว):

```sh
docker volume create kuzop-cargo
docker run --rm -v kuzop-cargo:/cargo rust:1-slim chown 1000:1000 /cargo
```

build:

```sh
docker run --rm -u 1000:1000 -e CARGO_HOME=/cargo -v kuzop-cargo:/cargo \
  -v "$PWD":/site -w /site/importer rust:1-slim cargo build --release --locked
```

รันจากไฟล์ snapshot ที่เก็บไว้ใน repo:

```sh
docker run --rm -u 1000:1000 -v "$PWD":/site -w /site rust:1-slim \
  importer/target/release/kuzop-import --feed source/feed-2026-12-21.xml
```

นำเข้าทั้งคลัง (Medium export + RSS snapshot) แบบที่ใช้สร้างเนื้อหาปัจจุบัน:

```sh
docker run --rm -u 1000:1000 -v "$PWD":/site -w /site rust:1-slim \
  importer/target/release/kuzop-import --feed source/feed-2026-12-21.xml \
  --export source/medium-export-2026-12-21/posts
```

รันจาก feed จริงบน Medium (ไม่ใส่ `--feed`): ดึง `https://medium.com/feed/@Kittiphon_Kamnuan` ด้วย User-Agent แบบ browser

```sh
docker run --rm -u 1000:1000 -v "$PWD":/site -w /site rust:1-slim importer/target/release/kuzop-import
```

ตัวเลือก:

- `--feed <path>` อ่าน RSS จากไฟล์แทนการดึงจากเว็บ
- `--export <dir>` อ่านไฟล์ HTML จาก Medium export (โฟลเดอร์ `posts/`) เพิ่มจาก RSS
- `--no-rss` ไม่อ่าน RSS เลย (ใช้ export อย่างเดียว)
- `--force` เขียนทับไฟล์ที่เนื้อหาต่างจากผลของ importer และดาวน์โหลดรูปใหม่ (ถ้าไม่ใส่ จะข้ามและพิมพ์รายชื่อไฟล์ที่ข้าม)
- `--root <dir>` โฟลเดอร์รากของเว็บ (ค่าเริ่มต้น `.`)
- `--author-handle` / `--author-name` ผู้เขียนที่อนุญาต (ค่าเริ่มต้น `Kittiphon_Kamnuan` / `Kittiphon Kamnuan`)

พฤติกรรมสำคัญ:

- นำเข้าเฉพาะบทความของเจ้าของเท่านั้น: ต้องมี `dc:creator` ตรงกับ `--author-name` และลิงก์ขึ้นต้นด้วย
  `https://medium.com/@<author-handle>/` รายการอื่น (เช่น response หรือบทความคนอื่น) จะถูกข้ามและแสดงจำนวนในสรุป
- Medium export: **ไม่นำเข้าไฟล์ `draft_*` เด็ดขาด** (ข้ามและแสดงใน log, ไฟล์ draft ถูก `.gitignore` ไว้ ห้าม commit)
  นำเข้าเฉพาะบทความที่เผยแพร่แล้ว (มี `time.dt-published`) และผู้เขียนใน footer (`a.p-author`) ตรงกับเจ้าของ
  ลิงก์ canonical ต้องอยู่ใต้ `https://medium.com/@<author-handle>/`
- บทความเดียวกัน (postId เดียวกัน) มาจากทั้ง export และ RSS ได้ ไม่ซ้ำกัน: ใช้เนื้อหาจาก RSS เมื่อ `atom:updated`
  ใหม่กว่าเวลาเผยแพร่ใน export นอกนั้นใช้ export (markup ครบกว่า เช่น `<code>` ในบรรทัด) แต่ยังใช้ `updated` และ tags จาก RSS
- รันซ้ำด้วย feed เดิมต้องไม่มีไฟล์เปลี่ยน (`git status` สะอาด) importer ไม่ลบไฟล์ใด ๆ
- ภาษา: ไทยถ้าชื่อเรื่องเป็นอักษรไทย >= 30% ของตัวอักษร หรือเนื้อหา (ไม่นับ code block) เป็นไทย >= 30%
- คู่ไทย/อังกฤษอยู่ใน `source/pairs.json` ซึ่งเป็นตัวตัดสินเสมอ importer ไม่เพิ่มคู่เองเมื่อมีไฟล์นี้แล้ว
  แต่จะพิมพ์ "pair candidates" (ต่างภาษา ห่างกันไม่เกิน 7 วัน) ให้คนตรวจแล้วเพิ่มเองในไฟล์
  (ถ้ายังไม่มีไฟล์ จะจับคู่อัตโนมัติจาก pubDate ที่ใกล้ที่สุดไม่เกิน 24 ชม.) บทความที่ไม่มีคู่ได้ `twin_slug = ""`
- story id = postId ของฉบับอังกฤษ (ถ้ามีแค่ภาษาเดียว = postId ของบทความนั้น)
- slug อยู่ใน `source/slugs.json` (`{ "<storyId>": "<slug>" }`) ซึ่งเป็นตัวตัดสินเสมอ ค่าที่มีแล้วไม่เปลี่ยน URL จึงคงที่
  เรื่องใหม่ได้ slug ตามกฎ: มีฉบับอังกฤษ = slug จาก URL Medium ฉบับอังกฤษ (ตัด hash ท้าย);
  ไทยอย่างเดียว = คำภาษาอังกฤษ/ตัวเลขในชื่อเรื่อง ตัวพิมพ์เล็กคั่นด้วย `-` ยาวไม่เกิน 60 ตัวอักษร
  (เช่น "เจาะลึก Claude Opus 4.8:" -> `claude-opus-4-8`) ถ้าได้น้อยกว่า 3 คำหรือสั้นกว่า 8 ตัวอักษร ต่อท้ายด้วย `-<postId>`
  และถ้าชนกับ slug ที่มีอยู่ก็ต่อท้ายด้วย `-<postId>`
- ไม่ดึงหน้า profile/archive/sitemap หรือ API ภายในของ Medium (ตอบ 403 และไม่อนุญาต) RSS มีแค่บทความล่าสุดราว 10 ชิ้น

ผลลัพธ์:

```
source/feed-YYYY-MM-DD.xml                 snapshot ของ RSS ที่ใช้นำเข้า (หลักฐานต้นฉบับ อยู่นอก content/ Zola จึงไม่อ่าน)
source/medium-export-YYYY-MM-DD/posts/     Medium export (เฉพาะบทความที่เผยแพร่แล้ว, draft_* ไม่อยู่ใน git)
source/pairs.json                          { "<enPostId>": { "en": "<id>", "th": "<id>" } }
source/slugs.json                          { "<storyId>": "<slug>" }
content/posts/<slug>/index.md              ฉบับไทย (ภาษาหลักของเว็บ)
content/posts/<slug>/index.en.md           ฉบับอังกฤษ
content/posts/<slug>/img/<ไฟล์รูป>          รูปของทั้งสองภาษาในโฟลเดอร์เดียวกัน (ชื่อไฟล์ = image id ของ Medium โดยแทน * ด้วย _)
```

front matter (TOML `+++`): `title`, `description` (= deck), `date`, `updated`, `slug`, `[taxonomies] tags`,
`[extra]` `medium_url`, `post_id`, `story_id`, `twin_slug`, `twin_post_id`, `reading_minutes`, `word_count`,
`cover`, `cover_width`, `cover_height`, `cover_alt`, `headline` (มีเฉพาะเมื่อชื่อเรื่องใน Medium เป็นฉบับย่อของหัวเรื่องเต็ม),
`[[extra.headings]]` (`id`, `level`, `text`),
`[[extra.images]]` (`id`, `file`, `src`, `width`, `height`, `alt`, `original_url`)

- เนื้อหาหลังบรรทัด `+++` เป็น HTML ที่ผ่านการกรองแล้ว เขียนเป็นบรรทัดเดียว (ขึ้นบรรทัดใหม่ในข้อความเก็บเป็น `&#10;`
  และ `{{` `{%` `{#` ถูก escape) เพื่อให้ Zola ส่งผ่านเป็น HTML ตรง ๆ ไม่ตีความเป็น markdown หรือ shortcode
- เก็บเนื้อหาตามต้นฉบับทุกตัวอักษร ตัด tracking pixel (`medium.com/_/stat`) และกรองเหลือเฉพาะ tag/attribute ที่อนุญาต (ammonia)
  หัวข้อ h3/h4 ได้ `id` (รองรับภาษาไทย) และอยู่ใน `extra.headings` สำหรับทำสารบัญ
- headline: ถ้าบล็อกแรกเป็นหัวข้อ (h1-h4) ที่ขึ้นต้นด้วยชื่อเรื่องและยาวกว่า (Medium ตัดชื่อเรื่องให้สั้น) เก็บข้อความเต็มใน
  `extra.headline` และตัดออกจากเนื้อหา ถ้าหัวข้อแรกซ้ำกับชื่อเรื่องพอดี (export) ก็ตัดออกเหมือน RSS
- deck = บล็อกแรกก่อน `<figure>` แรก (หลังตัด headline) ถ้าเป็น p หรือ h3 สั้น ๆ (เก็บเป็นข้อความล้วนใน `description` และตัดออกจากเนื้อหา)
  ถ้าไม่มี deck ใช้ subtitle จาก export เฉพาะเมื่อไม่ซ้ำกับเนื้อหา (Medium มักเติม subtitle อัตโนมัติจากย่อหน้าแรก) ไม่งั้นไม่มี `description`
- export: เส้นคั่น section (ยกเว้น section แรก) เป็น `<hr>`, วิดีโอ YouTube เก็บเป็น `<iframe>` (อนุญาตเฉพาะ `https://www.youtube.com/embed/`),
  ภาษาของ code block เก็บเป็น `<pre data-lang="...">` เฉพาะที่ผู้เขียนเลือกเอง
- cover = รูปใน figure แรก (ลองดาวน์โหลดขนาด fit:1600 ก่อน), รูปอื่นใช้ fit:1024
- **path ของรูป**: `src` ในเนื้อหา, `extra.cover` และ `extra.images[].src` เป็น path แบบ relative ต่อหน้า `img/<ไฟล์รูป>`
  Zola คัดลอกโฟลเดอร์ `img/` ไปทั้ง `/posts/<slug>/` และ `/en/posts/<slug>/` ให้เอง
  ถ้าจะใช้ `resize_image` ให้ใช้ path `page.colocated_path ~ extra.cover` URL เดิมของ Medium อยู่ใน `original_url`
- เวลาอ่าน: นับคำด้วย ICU4X word segmenter (โหมด dictionary ตัดคำไทยได้) อังกฤษ 238 คำ/นาที, ไทย 280 คำ/นาที
  (ตัวตัดคำแบ่งคำไทยเป็นหน่วยสั้นกว่าคำอังกฤษ จึงตั้งค่าให้บทความคู่ไทย/อังกฤษได้เวลาอ่านใกล้กัน)

## ดึงบทความใหม่และ publish อัตโนมัติ (sync)

`scripts/sync.sh` ดึง RSS ล่าสุดจาก Medium ผ่าน importer (รวม Medium export ด้วย จึงไม่มีไฟล์ถูกข้าม) ถ้ามีบทความใหม่จะ
commit บน branch `sync/<เวลา UTC>` แล้ว merge (`--no-ff`) เข้า develop และ develop เข้า main, push ทั้งสอง branch
แล้วเรียก `/mnt/nvme_data/kuzop-deploy/scripts/publish.sh`

```sh
scripts/sync.sh --dry-run      # import ลง clone ชั่วคราว แสดงว่าจะเปลี่ยนอะไร ไม่แตะ checkout จริง
scripts/sync.sh                # รันจริง
scripts/sync.sh --no-push --no-publish   # ทดสอบบน clone ทิ้งได้
```

- กันรันซ้อนด้วย `flock` (`.git/kuzop-sync.lock`), ไม่รันถ้า checkout ไม่สะอาด (`git status --porcelain` ไม่ว่าง)
  หรือไม่ได้อยู่บน develop/main หรือ develop/main ในเครื่องไม่ตรงกับ origin
- ไม่ใช้ `--force` เด็ดขาด ถ้า importer รายงาน `SKIPPED`/`FAILED` หรือแก้ไฟล์นอก `content/posts/`, `source/pairs.json`,
  `source/slugs.json` จะหยุดและทิ้ง working tree ไว้ให้คนตรวจ (รอบถัดไปจะไม่รันจนกว่าจะเคลียร์)
- บทความที่แก้ไขบน Medium ภายหลังจะอัปเดตหน้าเว็บตามเอง ตราบใดที่ยังอยู่ใน RSS (10 เรื่องล่าสุด) และ atom:updated ใหม่กว่า
  หน้าเดิม ถ้าเรื่องนั้นมีฉบับอังกฤษที่แปลเอง log จะเตือนให้ตรวจคำแปล หน้าที่ต่างจากผล importer โดยไม่มีเวลาแก้ไขใหม่กว่า
  (เช่นแก้ไฟล์ด้วยมือ) ยังถูก `SKIPPED` และ sync หยุดให้คนตรวจ
- บทความใหม่ภาษาเดียวที่อายุน้อยกว่า 120 นาที (`KUZOP_HOLD_MINUTES`) จะรอก่อน เผื่อคู่อีกภาษายังไม่ออก
  คู่ใหม่จะถูกเพิ่มใน `source/pairs.json` อัตโนมัติเฉพาะเมื่อชัดเจน: ทั้งคู่เป็นบทความใหม่ ต่างภาษา ห่างกันไม่เกิน 2 ชม.
  และมีตัวเลือกเดียว ถ้ามีหลายตัวเลือกจะใช้เรื่องที่มีรูปเดียวกัน (log บอกทุกครั้ง) นอกนั้นต้องเพิ่มเอง
- log อยู่ที่ `/mnt/nvme_data/kuzop-deploy/logs/sync.log`
- exit code: 0 สำเร็จ/ไม่มีอะไรเปลี่ยน, 1 error ไม่คาดคิด, 2 argument ผิด, 3 มี sync อื่นรันอยู่, 4 เงื่อนไขก่อนรันไม่ผ่าน,
  5 importer ล้มเหลว/มีไฟล์ถูกข้าม, 6 git commit/merge/push ล้มเหลว, 7 publish ล้มเหลว

## ฟีดและภาพ OG

- `atom.xml` / `rss.xml` (ไทยและอังกฤษ) มีบทความล่าสุด `extra.feed_limit` เรื่อง (ค่าเริ่มต้น 10) แบบเนื้อหาเต็ม
  เปิดในเบราว์เซอร์จะเห็นหน้าอธิบายผ่าน `static/feed.xsl` (ถ้าเบราว์เซอร์รัน XSLT) หรือ `static/feed.css` (ถ้าไม่รัน)
- ภาพ OG ต่อบทความ (1200x630 PNG) สร้างตอน build ด้วย `tools/og/build.sh --root <site> --cache <dir>`
  ก่อน `zola build` ไฟล์อยู่ที่ `static/og/{th,en}/<slug>-<hash>.png` และ `static/og/manifest.json` (ไม่เก็บใน git)
  เทมเพลตคือ `design/og-template.svg` คำที่ห้ามตัดบรรทัดอยู่ใน `extra.og_nobreak`

## บัญชีผู้อ่าน (login และตั้งค่าโปรไฟล์)

- `/login/` เข้าสู่ระบบด้วยรหัส 6 หลักทางอีเมล ไม่มีรหัสผ่าน และ `/settings/` แก้ชื่อ สีรูปโปรไฟล์ การรับบทความทางอีเมล
  ออกจากระบบ และลบบัญชี (มีฉบับ `/en/` ทั้งคู่ ไม่อยู่ใน sitemap และเป็น noindex)
- หน้าเว็บ: `templates/login.html`, `templates/settings.html`, `static/js/account.js`, `assets/account.css`
  ปุ่มบนแถบหัวเว็บอยู่ใน `static/js/site.js` และปิดได้ด้วย `accounts_enabled = false` ใน `config.toml`
- API: `backend/src/account.rs` สัญญา API อยู่ใน [backend/API.md](backend/API.md)
- ลำดับการ deploy: อัปเดต image ของ api ก่อน (migration `0003_accounts.sql` รันเองตอนเริ่ม) แล้วค่อย publish เว็บ

## บทความแนะนำ (สำหรับคุณ)

- แท็บ "สำหรับคุณ" บนหน้าแรก และรายการท้ายบทความ เลือกจากความใกล้เคียงของเนื้อหา (TF-IDF ของฉบับภาษาอังกฤษ)
  กับสิ่งที่ผู้อ่านอ่าน ผสมความนิยม 30 วันและความใหม่ ถ้า API ใช้ไม่ได้ ท้ายบทความจะแสดงรายการเดิมที่สร้างตอน build
- ผู้ที่ไม่ได้เข้าสู่ระบบ: ประวัติอยู่ใน `localStorage["kz-hist"]` ส่งไปคำนวณแต่ไม่บันทึก ผู้ที่เข้าสู่ระบบ: เก็บในตาราง `user_reads`
  ปิดหรือล้างได้ทั้งในแท็บและใน `/settings/`
- โค้ด: `static/js/rec.js`, `backend/src/recommend.rs` ข้อมูลบทความมาจาก `templates/stories.json`
  และ api อ่านเนื้อหาจาก `<div class="prose wrap">` ในหน้าที่ publish แล้ว ถ้าเปลี่ยน class นี้ต้องแก้ `article_text` ด้วย

## สถิติผู้เข้าชม

- `/stats/` เปิดได้เฉพาะบัญชีที่เพิ่มด้วย `kuzop-api owner-add --email <อีเมลที่ใช้เข้าสู่ระบบ>` แสดงผู้เข้าชม หน้ายอดนิยม
  ที่มา (การค้นหา, AI, โซเชียล) ประเทศ และอุปกรณ์ นับเองโดยไม่ใช้คุกกี้ และเก็บเฉพาะยอดรวมรายวัน
- โค้ด: `backend/src/traffic.rs`, `templates/stats.html`, `static/js/stats.js`

## SEO และ AI search

- `data/summaries.toml` คำอธิบายสำหรับผลค้นหา และกล่อง "สรุปสั้นๆ" ของบทความที่ไม่มีคำโปรย (importer ไม่แตะไฟล์นี้)
  ทุกข้อความต้องมีอยู่ในบทความจริง บทความใหม่ที่ไม่มีคำโปรยควรเพิ่มที่นี่
- `source/tags.toml` แท็กของบทความที่ไม่มีแท็กบน Medium แล้วรัน importer อีกครั้ง
- `/llms.txt` และ `/en/llms.txt` สร้างจาก `templates/llms.txt` (Google ไม่ได้ใช้ไฟล์นี้ มีไว้สำหรับเครื่องมือ AI อื่น)
- หน้าแท็กที่มีบทความเดียวเป็น noindex และไม่อยู่ใน sitemap
