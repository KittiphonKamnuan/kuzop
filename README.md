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
- `--force` เขียนทับหน้าที่ต่างจากผลของ importer รวมถึงหน้าที่แก้ด้วยมือ และดาวน์โหลดรูปใหม่ (sync ไม่ใช้ตัวเลือกนี้)
- `--report <file>` เขียนผลเป็น JSON (`fatal`, `problems`, `written`, `removed`, `notes`, ...) sync อ่านไฟล์นี้ ไม่อ่านข้อความใน log
- `--image-cache <dir>` เก็บรูปที่ดาวน์โหลดแล้วไว้ รอบถัดไปไม่ต้องโหลดซ้ำถ้ารอบนี้ไม่สำเร็จ
- `--root <dir>` โฟลเดอร์รากของเว็บ (ค่าเริ่มต้น `.`)
- `--author-handle` / `--author-name` ผู้เขียนที่อนุญาต (ค่าเริ่มต้น `Kittiphon_Kamnuan` / `Kittiphon Kamnuan`)

exit code: 0 สำเร็จ, 1 ใช้ไม่ได้ทั้งรอบ (เช่น feed ไม่ใช่ RSS หรือว่าง) และไม่เขียนไฟล์ใดเลย,
3 บางเรื่องมีปัญหา เรื่องนั้นคงไว้อย่างเดิม เรื่องอื่นนำเข้าครบ

พฤติกรรมสำคัญ:

- วางแผนแต่ละเรื่องให้ครบ (รวมรูป) ก่อนเขียน จึงไม่มีเรื่องที่เขียนค้างครึ่งเดียว
- นำเข้าเฉพาะบทความของเจ้าของเท่านั้น: ต้องมี `dc:creator` ตรงกับ `--author-name` และลิงก์ขึ้นต้นด้วย
  `https://medium.com/@<author-handle>/` รายการอื่น (เช่น response หรือบทความคนอื่น) จะถูกข้ามและแสดงจำนวนในสรุป
- Medium export: **ไม่นำเข้าไฟล์ `draft_*` เด็ดขาด** (ข้ามและแสดงใน log, ไฟล์ draft ถูก `.gitignore` ไว้ ห้าม commit)
  นำเข้าเฉพาะบทความที่เผยแพร่แล้ว (มี `time.dt-published`) และผู้เขียนใน footer (`a.p-author`) ตรงกับเจ้าของ
  ลิงก์ canonical ต้องอยู่ใต้ `https://medium.com/@<author-handle>/`
- บทความเดียวกัน (postId เดียวกัน) มาจากทั้ง export และ RSS ได้ ไม่ซ้ำกัน: ใช้เนื้อหาจาก RSS เมื่อ `atom:updated`
  ใหม่กว่าเวลาเผยแพร่ใน export นอกนั้นใช้ export (markup ครบกว่า เช่น `<code>` ในบรรทัด) แต่ยังใช้ `updated` และ tags จาก RSS
- รันซ้ำด้วย feed เดิมต้องไม่มีไฟล์เปลี่ยน (`git status` สะอาด) บทความที่หลุดจาก RSS แล้วคงไว้อย่างเดิม
  importer ลบเฉพาะไฟล์ของหน้าที่ย้ายที่อยู่ และรูปที่ไม่มีหน้าใดใช้แล้วในเรื่องที่มันเพิ่งเขียน
- ไม่นำเข้าและแจ้งเป็นปัญหาของเรื่องนั้น: บทความที่ชื่อเรื่องว่าง และบทความที่ไม่ใช่ไทยหรืออังกฤษ
  (อักษรไทยรวมกับ a-z น้อยกว่า 80% ของตัวอักษรนอก code ภาษาที่ใช้อักษรละตินเกือบทั้งหมด เช่น ฝรั่งเศส ตรวจไม่พบ)
- รูปถูกเปิดอ่านจนจบก่อนรับ ไฟล์เสียหรือขาดเป็นปัญหาของเรื่องนั้น (ลองใหม่รอบหน้า) และไม่เก็บใน cache ไฟล์เสียที่อยู่ใน
  cache หรือในโฟลเดอร์ของเรื่องจะถูกโหลดใหม่ รูปที่ Zola ย่อไม่ได้ (ขาวดำ, ขาวดำมี alpha, PNG 16 บิต, JPEG ขาวดำ)
  ถูกแปลงเป็น RGB/RGBA 8 บิต ในรูปแบบไฟล์เดิม รูปอื่นเก็บไบต์เดิมทุกไบต์
- ภาษา: ไทยถ้าชื่อเรื่องเป็นอักษรไทย >= 30% ของตัวอักษร หรือเนื้อหา (ไม่นับ code block) เป็นไทย >= 30%
- คู่ไทย/อังกฤษอยู่ใน `source/pairs.json` ซึ่งเป็นตัวตัดสินเสมอ importer ไม่เพิ่มคู่เองเมื่อมีไฟล์นี้แล้ว
  แต่จะพิมพ์ "pair candidates" (ต่างภาษา ห่างกันไม่เกิน 7 วัน) ให้คนตรวจแล้วเพิ่มเองในไฟล์
  (ถ้ายังไม่มีไฟล์ จะจับคู่อัตโนมัติจาก pubDate ที่ใกล้ที่สุดไม่เกิน 24 ชม. เฉพาะคู่ที่มีหลักฐานในเนื้อหา)
  บทความที่ไม่มีคู่ได้ `twin_slug = ""`
- จับคู่หรือแก้คู่ด้วยมือ: แก้ `source/pairs.json` อย่างเดียว แล้ว push เข้า develop รอบ sync ถัดไปทำที่เหลือในรอบเดียว
  คือรวมสองหน้าไว้โฟลเดอร์เดียว ลบโฟลเดอร์และบรรทัดใน `slugs.json` ที่ไม่ใช้แล้ว และทิ้งหน้า redirect ไว้ที่อยู่เดิม
  (`static/posts/<slug เดิม>/index.html` และ `static/en/...`) ยอดอ่านและยอดปรบมือนับตาม slug จึงไม่ย้ายตาม
  importer จด slug เดิมไว้ใน `source/moved.json` (`{ "<slug เดิม>": "<slug ตอนนี้>" }`) และ `/stories.json` ใส่ `former`
  ให้เรื่องนั้น api ของจดหมายข่าวจึงรู้ว่าไม่ใช่เรื่องใหม่
  ถ้ามี slug เดิมใน `data/summaries.toml` หรือ `source/tags.toml` ให้เปลี่ยนชื่อเอง
- story id = postId ของฉบับอังกฤษ (ถ้ามีแค่ภาษาเดียว = postId ของบทความนั้น)
- slug อยู่ใน `source/slugs.json` (`{ "<storyId>": "<slug>" }`) ซึ่งเป็นตัวตัดสินเสมอ ค่าที่มีแล้วไม่เปลี่ยน URL จึงคงที่
  เรื่องใหม่ได้ slug ตามกฎ: มีฉบับอังกฤษ = slug จาก URL Medium ฉบับอังกฤษ (ตัด hash ท้าย);
  ไทยอย่างเดียว = คำภาษาอังกฤษ/ตัวเลขในชื่อเรื่อง ตัวพิมพ์เล็กคั่นด้วย `-` ยาวไม่เกิน 60 ตัวอักษร
  (เช่น "เจาะลึก Claude Opus 4.8:" -> `claude-opus-4-8`) ถ้าได้น้อยกว่า 3 คำหรือสั้นกว่า 8 ตัวอักษร ต่อท้ายด้วย `-<postId>`
  และถ้าชนกับ slug ที่มีอยู่ก็ต่อท้ายด้วย `-<postId>`
- ไม่ดึงหน้า profile/archive/sitemap หรือ API ภายในของ Medium (ตอบ 403 และไม่อนุญาต) RSS มีแค่บทความล่าสุดราว 10 ชิ้น

### แก้คำผิดและ alt ของรูป

อย่าแก้หน้าที่มาจาก Medium ตรง ๆ ให้เขียนไว้ในสองไฟล์นี้ importer จะใส่ให้ทุกครั้งที่นำเข้า (รูปแบบอยู่ในหัวไฟล์):

- `source/edits.toml` แก้ข้อความ (`id`, `lang`, `find`, `replace`, `note`)
- `source/alts.toml` alt ของรูปที่ Medium ไม่มี (ตาม image id, `th` / `en`) ไม่ทับ alt ที่มาจาก Medium
  ยกเว้นหน้าอังกฤษที่แปลเอง (`translated = true`): ค่า `en` ในไฟล์นี้ชนะเสมอ เพราะ alt เดิมแค่คัดลอกมาจากหน้าไทย
- `source/tags.toml` แท็กของบทความที่ไม่มีแท็ก และ `alias` รวมแท็กเรื่องเดียวกันให้เหลือแท็กเดียว

`edits.toml` ใช้กับหน้าที่มาจาก Medium เท่านั้น หน้าอังกฤษที่แปลเองให้แก้ในหน้านั้นโดยตรง แล้วรัน
`finalize-translation` และ `check-translation` ถ้าแก้คำโปรยจนว่าง หน้านั้นจะไม่มีคำโปรย

ถ้ามีคนแก้หน้าตรง ๆ importer รู้จาก `source/imported.json` และไม่เขียนทับ ถ้าเรื่องนั้นถูกแก้บน Medium ภายหลังด้วย
จะคงหน้าเดิมไว้และแจ้งปัญหา `medium-edit` วิธีแก้: ย้ายสิ่งที่แก้ไปไว้ใน `source/edits.toml` แล้วลบบรรทัดของหน้านั้นใน
`source/imported.json` รอบถัดไปจะใช้ฉบับใหม่จาก Medium พร้อมคำที่แก้

### ถอดบทความออกจากเว็บ และนำกลับมา

ลบโฟลเดอร์ `content/posts/<slug>/` (หรือเฉพาะ `index.md` / `index.en.md` ถ้าจะถอดภาษาเดียว) แล้ว merge ขึ้น main
ตามปกติ ไม่ต้องแก้ไฟล์ใน `source/` เลย importer เห็นว่าหน้าที่มันเคยเขียน (มีบรรทัดใน `source/imported.json`) หายไป
และโพสต์นั้นไม่อยู่ในหน้าอื่น จึงไม่นำกลับมาจาก feed หรือ Medium export อีก และขึ้น `note ... taken down` ทุกรอบ
ถ้าถอดภาษาเดียว อีกภาษายังอยู่โดยไม่มีลิงก์ไปหน้าที่ถอด คำแปลเองอยู่โฟลเดอร์เดียวกับหน้าไทย ให้ลบพร้อมกัน
ห้ามลบบรรทัดของเรื่องนั้นใน `source/slugs.json`, `source/pairs.json` และ `source/imported.json`
(ใช้จำว่าถอดอะไรไป) ถ้ามีหน้า redirect ใน `static/{,en/}posts/` ที่ชี้มาที่เรื่องนี้ ต้องลบใน commit เดียวกัน
ไม่อย่างนั้น publish ไม่ผ่านเพราะลิงก์เสีย (บทความอื่นที่ลิงก์มาหาเรื่องนี้ก็เช่นกัน)

นำกลับมา: ลบบรรทัดของหน้านั้น (`"<slug>/index.md"` / `"<slug>/index.en.md"`) ใน `source/imported.json`
แล้วรอบ sync ถัดไปเขียนหน้าใหม่ที่ slug เดิม หรือรัน importer เองด้วย `--force` (ระวัง: `--force` เขียนทับหน้าที่แก้ด้วยมือด้วย)
หน้าที่กลับมาได้จากต้นฉบับที่ยังมีอยู่ (feed หรือ export) เท่านั้น คำแปลเองต้องกู้จาก git

ผลลัพธ์:

```
source/feed-YYYY-MM-DD.xml                 snapshot ของ RSS ที่ใช้นำเข้า (หลักฐานต้นฉบับ อยู่นอก content/ Zola จึงไม่อ่าน)
source/medium-export-YYYY-MM-DD/posts/     Medium export (เฉพาะบทความที่เผยแพร่แล้ว, draft_* ไม่อยู่ใน git)
source/pairs.json                          { "<enPostId>": { "en": "<id>", "th": "<id>" } }
source/slugs.json                          { "<storyId>": "<slug>" }
source/moved.json                          { "<slug เดิม>": "<slug ตอนนี้>" }
source/imported.json                       สิ่งที่ importer เขียนล่าสุด (hash ของแต่ละหน้า) ห้ามแก้ ยกเว้นลบบรรทัดตามวิธีด้านบน
static/{,en/}posts/<slug เดิม>/index.html   redirect ของหน้าที่ย้ายที่อยู่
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
  `id` ไม่ซ้ำกับ id ของเทมเพลต (รายการอยู่ใน `importer/src/ids.rs` เพิ่ม id ใหม่ในเทมเพลตแล้วต้องเพิ่มที่นั่นด้วย มี test ตรวจ)
- สิ่งที่เว็บแสดงไม่ได้จะถูกแปลงและแจ้งใน `notes`: h5/h6 เป็น h4, ตารางเป็นรายการ (หนึ่งแถวต่อหนึ่งข้อ คั่นช่องด้วย ` | `),
  iframe ที่ไม่ใช่ YouTube (gist, Vimeo) เป็นลิงก์ ส่วน script และ style ถูกตัดออก
- headline: ถ้าบล็อกแรกเป็นหัวข้อ (h1-h4) ที่ขึ้นต้นด้วยชื่อเรื่องและยาวกว่า (Medium ตัดชื่อเรื่องให้สั้น) เก็บข้อความเต็มใน
  `extra.headline` และตัดออกจากเนื้อหา ถ้าหัวข้อแรกซ้ำกับชื่อเรื่องพอดี (export) ก็ตัดออกเหมือน RSS
- deck = บล็อกแรกก่อน `<figure>` แรก (หลังตัด headline) ถ้าเป็น p หรือ h3 สั้น ๆ ที่ไม่มีลิงก์หรือ code (เก็บเป็นข้อความล้วนใน `description` และตัดออกจากเนื้อหา)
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

`scripts/sync.sh` ดึง RSS ล่าสุดจาก Medium ผ่าน importer (รวม Medium export ด้วย) ใน clone ชั่วคราว ถ้ามีอะไรเปลี่ยนจะ
commit บน branch `sync/<เวลา UTC>` แล้ว merge (`--no-ff`) เข้า develop และ develop เข้า main, push ทั้งสอง branch พร้อมกัน
แล้วจึงเลื่อน develop/main ในเครื่องตาม จากนั้นเรียก `/mnt/nvme_data/kuzop-deploy/scripts/publish.sh`
เมื่อ release ที่กำลังเสิร์ฟไม่ตรงกับ main (แม้รอบนั้นไม่มีบทความใหม่)

```sh
scripts/sync.sh --dry-run      # import ลง clone ชั่วคราว แสดงว่าจะเปลี่ยนอะไร ไม่แตะ checkout จริง
scripts/sync.sh                # รันจริง
scripts/sync.sh --no-push --no-publish   # ทดสอบบน clone ทิ้งได้
```

- ถ้าดาวน์โหลดหรือ push ไม่สำเร็จ หรือถูกหยุดกลางคัน checkout ไม่ถูกแตะ และรอบถัดไปเริ่มใหม่เอง
  (clone ชั่วคราวอยู่ใน `.git/kuzop-sync-tmp/` รูปที่โหลดแล้วอยู่ใน `.git/kuzop-sync-images/`)
- กันรันซ้อนด้วย `flock` (`.git/kuzop-sync.lock`) checkout จะอยู่ branch ไหนหรือมีไฟล์ค้างก็ได้ แต่ถ้า develop/main
  ในเครื่องมี commit ที่ไม่มีบน origin จะไม่ทำอะไรจนกว่าจะมีคน push หรือเอาออก
- เรื่องที่มีปัญหาถูกข้ามเฉพาะเรื่องนั้น เรื่องอื่นเผยแพร่ตามปกติ และจบด้วย exit code 5
- ไม่ใช้ `--force` เด็ดขาด ถ้า importer แก้ไฟล์นอกรายการผลลัพธ์ด้านบน จะไม่เก็บอะไรจากรอบนั้นเลย
- commit เดียวกัน publish ไม่ผ่าน 3 ครั้งจะเลิกลอง จนกว่าจะมี commit ใหม่หรือมีคนรัน `publish.sh` เอง
  (ปัญหาของ docker หรือเครือข่ายไม่นับ) release ที่มีคน rollback ออก (`state/REJECTED`) จะไม่ถูก publish ซ้ำ
  บทความใหม่ก็รอด้วย จนกว่าจะมี commit ที่แก้ไฟล์อื่นนอกจากบทความ หรือมีคนรัน `publish.sh` เอง
- แจ้งเตือนเป็นไฟล์ใน `/mnt/nvme_data/kuzop-deploy/state/alerts/` ดูด้วย `scripts/status.sh` ของโฟลเดอร์นั้น
  เรื่องที่อาจหายเองจะเตือนเมื่อเกิดสองรอบติดกัน และเตือนหายไปเองเมื่อกลับมาทำงานได้
- แจ้งเตือน `story-<postId>` หายเมื่อเรื่องนั้นมีหน้าบนเว็บ อยู่ใน feed หรือ export โดยไม่มีปัญหา หรือถูกถอด
  ถ้าเรื่องหลุดจาก feed ทั้งที่ไม่เคยถูกนำเข้า แจ้งเตือนค้างไว้ว่า "left the feed without being imported" เพราะจะไม่ถูกลองอีก
  ให้เพิ่ม Medium export ที่มีเรื่องนั้นใน `source/` หรือถ้าไม่ต้องการเรื่องนั้น ปิดแจ้งเตือนเองด้วย
  `rm -f state/alerts/story-<postId> state/alerts/.waiting/story-<postId>` (ในโฟลเดอร์ deploy)
- บทความที่แก้ไขบน Medium ภายหลังจะอัปเดตหน้าเว็บตามเอง ตราบใดที่ยังอยู่ใน RSS (10 เรื่องล่าสุด) และ atom:updated ใหม่กว่า
  หน้าเดิม ถ้าเรื่องนั้นมีฉบับอังกฤษที่แปลเอง จะมีแจ้งเตือน `translation-<slug>` ค้างไว้จนกว่าจะแก้หน้าอังกฤษ
  หรือรัน `finalize-translation` (ดู [docs/TRANSLATION.md](docs/TRANSLATION.md))
- บทความใหม่ภาษาเดียวที่อายุน้อยกว่า 120 นาที (`KUZOP_HOLD_MINUTES`) จะรอก่อน เผื่อคู่อีกภาษายังไม่ออก
  คู่ใหม่จะถูกเพิ่มใน `source/pairs.json` อัตโนมัติเฉพาะเมื่อชัดเจน: ทั้งคู่เป็นบทความใหม่ ต่างภาษา ห่างกันไม่เกิน 2 ชม.
  และคำอังกฤษกับตัวเลขเฉพาะเรื่องตรงกันเกือบทั้งหมด (รูปหรือลิงก์ร่วมช่วยยืนยัน แต่ไม่พอด้วยตัวเอง)
  คู่ที่ระบบจับเองจะขึ้นใน `status.sh` 7 วัน ถ้าผิดให้แก้ `source/pairs.json` นอกนั้นแสดงใน log ให้คนเพิ่มเอง
- log อยู่ที่ `/mnt/nvme_data/kuzop-deploy/logs/sync.log`
- exit code: 0 สำเร็จ/ไม่มีอะไรเปลี่ยน, 1 error ไม่คาดคิด, 2 argument ผิด, 3 มี sync อื่นรันอยู่, 4 develop/main ในเครื่องต้องให้คนแก้,
  5 importer ล้มเหลวหรือมีเรื่องที่ถูกข้าม, 6 git fetch/commit/merge/push ล้มเหลว, 7 publish ล้มเหลว
- ทดสอบ: `scripts/tests/sync_test.sh` (ไม่ใช้เครือข่ายหรือ docker)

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
- หน้าตั้งค่าส่งเฉพาะช่องที่แก้บนหน้านั้น ถ้าระหว่างนั้นเบราว์เซอร์เปลี่ยนไปใช้บัญชีอื่น จะไม่มีอะไรถูกเปลี่ยน
  และหน้าจะแสดงบัญชีปัจจุบัน ถ้า session ถูกปิดจากเครื่องอื่น หน้าแรกและหน้าบทความจะออกจากระบบให้ในเบราว์เซอร์นี้ด้วย
- ลำดับการ deploy: อัปเดต image ของ api ก่อน (migration `0003_accounts.sql` รันเองตอนเริ่ม) แล้วค่อย publish เว็บ

## บทความแนะนำ (สำหรับคุณ)

- หน้าแรกเปิดที่แท็บ "สำหรับคุณ" (เรื่องเด่นใหญ่หนึ่งเรื่องและเรื่องข้างสามเรื่อง) หน้าที่ build มามีเรื่องล่าสุดอยู่ในนั้น
  ถ้าผู้อ่านมีประวัติ `rec.js` ใส่เรื่องที่เลือกให้แทนในตำแหน่งเดิม แล้วเติมเรื่องล่าสุดจนครบ 14 เรื่อง (ข้อมูลการ์ดจาก `/stories.json`)
  ถ้าคำตอบมาหลังจากเรื่องล่าสุดแสดงให้เห็นแล้ว จะไม่สลับเอง มีแถบปุ่มที่ขอบล่างจอให้กดดู (หรือกดแท็บ "สำหรับคุณ")
  แท็บ "ล่าสุด" เป็นรายการเรียงลงมา เปิดตรงได้ที่ `/#latest`
- แท็บ "สำหรับคุณ" บนหน้าแรก และรายการท้ายบทความ เลือกจากความใกล้เคียงของเนื้อหา (TF-IDF ของฉบับภาษาอังกฤษ)
  กับสิ่งที่ผู้อ่านอ่าน ผสมความนิยม 30 วันและความใหม่ ถ้า API ใช้ไม่ได้ ท้ายบทความจะแสดงรายการเดิมที่สร้างตอน build
- ผู้ที่ไม่ได้เข้าสู่ระบบ: ประวัติอยู่ใน `localStorage["kz-hist"]` ส่งไปคำนวณแต่ไม่บันทึก ผู้ที่เข้าสู่ระบบ: เก็บในตาราง `user_reads`
  ปิดหรือล้างได้ทั้งในแท็บและใน `/settings/` การล้าง ออกจากระบบ และลบบัญชี ลบ `kz-progress` (อ่านต่อ) ด้วย
  และแท็บบทความที่เปิดค้างจะไม่เขียนสิ่งที่อ่านก่อนหน้านั้นกลับมา
- `localStorage["kz-rec"] = "off"` ปิดการแนะนำในเบราว์เซอร์นี้ ถ้าปิดเพราะบัญชีสั่ง จะมี `kz-rec-by = "acct"` ด้วย
  และเปิดกลับเองเมื่อบัญชีเปิดอีกครั้ง ส่วนที่ปิดเองตอนไม่ได้เข้าสู่ระบบจะปิดต่อไป
- โค้ด: `static/js/rec.js`, `backend/src/recommend.rs` ข้อมูลบทความมาจาก `templates/stories.json`
  และ api อ่านเนื้อหาจาก `<div class="prose wrap">` ในหน้าที่ publish แล้ว ถ้าเปลี่ยน class นี้ต้องแก้ `article_text` ด้วย

## สถิติผู้เข้าชม

- `/stats/` เปิดได้เฉพาะบัญชีที่เพิ่มด้วย `kuzop-api owner-add --email <อีเมลที่ใช้เข้าสู่ระบบ>` แสดงผู้เข้าชม หน้ายอดนิยม
  ที่มา (การค้นหา, AI, โซเชียล) ประเทศ และอุปกรณ์ นับเองโดยไม่ใช้คุกกี้ และเก็บเฉพาะยอดรวมรายวัน
- โค้ด: `backend/src/traffic.rs`, `templates/stats.html`, `static/js/stats.js`

## SEO และ AI search

- `data/summaries.toml` คำอธิบายสำหรับผลค้นหา และกล่อง "สรุปสั้นๆ" ของบทความที่ไม่มีคำโปรย (importer ไม่แตะไฟล์นี้)
  ทุกข้อความต้องมีอยู่ในบทความจริง บทความใหม่ที่ไม่มีคำโปรยควรเพิ่มที่นี่
- `source/tags.toml` แท็กของบทความที่ไม่มีแท็กบน Medium และ `alias` ของแท็กซ้ำ แล้วรัน importer อีกครั้ง
- `/llms.txt` และ `/en/llms.txt` สร้างจาก `templates/llms.txt` (Google ไม่ได้ใช้ไฟล์นี้ มีไว้สำหรับเครื่องมือ AI อื่น)
- หน้าแท็กที่มีบทความเดียวเป็น noindex และไม่อยู่ใน sitemap
