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

รันจาก feed จริงบน Medium (ไม่ใส่ `--feed`): ดึง `https://medium.com/feed/@Kittiphon_Kamnuan` ด้วย User-Agent แบบ browser

```sh
docker run --rm -u 1000:1000 -v "$PWD":/site -w /site rust:1-slim importer/target/release/kuzop-import
```

ตัวเลือก:

- `--feed <path>` อ่าน RSS จากไฟล์แทนการดึงจากเว็บ
- `--force` เขียนทับไฟล์ที่เนื้อหาต่างจากผลของ importer และดาวน์โหลดรูปใหม่ (ถ้าไม่ใส่ จะข้ามและพิมพ์รายชื่อไฟล์ที่ข้าม)
- `--root <dir>` โฟลเดอร์รากของเว็บ (ค่าเริ่มต้น `.`)
- `--author-handle` / `--author-name` ผู้เขียนที่อนุญาต (ค่าเริ่มต้น `Kittiphon_Kamnuan` / `Kittiphon Kamnuan`)

พฤติกรรมสำคัญ:

- นำเข้าเฉพาะบทความของเจ้าของเท่านั้น: ต้องมี `dc:creator` ตรงกับ `--author-name` และลิงก์ขึ้นต้นด้วย
  `https://medium.com/@<author-handle>/` รายการอื่น (เช่น response หรือบทความคนอื่น) จะถูกข้ามและแสดงจำนวนในสรุป
- รันซ้ำด้วย feed เดิมต้องไม่มีไฟล์เปลี่ยน (`git status` สะอาด) importer ไม่ลบไฟล์ใด ๆ
- จับคู่บทความไทย/อังกฤษจาก pubDate ที่ใกล้กันที่สุด แล้วเขียน `source/pairs.json`
  ถ้ามีไฟล์นี้อยู่แล้ว ถือว่าไฟล์นี้ถูกต้องเสมอ (แก้คู่ผิดได้ด้วยการแก้ไฟล์นี้เอง) importer จะเพิ่มเฉพาะคู่ใหม่
- story id = postId ของฉบับอังกฤษ, slug = slug จาก URL Medium ฉบับอังกฤษ (ตัด hash ท้าย)
- ไม่ดึงหน้า profile/archive/sitemap หรือ API ภายในของ Medium (ตอบ 403 และไม่อนุญาต) RSS มีแค่บทความล่าสุดราว 10 ชิ้น

ผลลัพธ์:

```
source/feed-YYYY-MM-DD.xml                 snapshot ของ RSS ที่ใช้นำเข้า (หลักฐานต้นฉบับ อยู่นอก content/ Zola จึงไม่อ่าน)
source/pairs.json                          { "<enPostId>": { "en": "<id>", "th": "<id>" } }
content/posts/<slug>/index.md              ฉบับไทย (ภาษาหลักของเว็บ)
content/posts/<slug>/index.en.md           ฉบับอังกฤษ
content/posts/<slug>/img/<ไฟล์รูป>          รูปของทั้งสองภาษาในโฟลเดอร์เดียวกัน (ชื่อไฟล์ = image id ของ Medium โดยแทน * ด้วย _)
```

front matter (TOML `+++`): `title`, `description` (= deck), `date`, `updated`, `slug`, `[taxonomies] tags`,
`[extra]` `medium_url`, `post_id`, `story_id`, `twin_slug`, `twin_post_id`, `reading_minutes`, `word_count`,
`cover`, `cover_width`, `cover_height`, `cover_alt`, `[[extra.headings]]` (`id`, `level`, `text`),
`[[extra.images]]` (`id`, `file`, `src`, `width`, `height`, `alt`, `original_url`)

- เนื้อหาหลังบรรทัด `+++` เป็น HTML ที่ผ่านการกรองแล้ว เขียนเป็นบรรทัดเดียว (ขึ้นบรรทัดใหม่ในข้อความเก็บเป็น `&#10;`
  และ `{{` `{%` `{#` ถูก escape) เพื่อให้ Zola ส่งผ่านเป็น HTML ตรง ๆ ไม่ตีความเป็น markdown หรือ shortcode
- เก็บเนื้อหาตามต้นฉบับทุกตัวอักษร ตัด tracking pixel (`medium.com/_/stat`) และกรองเหลือเฉพาะ tag/attribute ที่อนุญาต (ammonia)
  หัวข้อ h3/h4 ได้ `id` (รองรับภาษาไทย) และอยู่ใน `extra.headings` สำหรับทำสารบัญ
- deck = บล็อกแรกก่อน `<figure>` แรก ถ้าเป็น p หรือ h3 สั้น ๆ (เก็บเป็นข้อความล้วนใน `description` และตัดออกจากเนื้อหา)
- cover = รูปใน figure แรก (ลองดาวน์โหลดขนาด fit:1600 ก่อน), รูปอื่นใช้ fit:1024
- **path ของรูป**: `src` ในเนื้อหา, `extra.cover` และ `extra.images[].src` เป็น path แบบ relative ต่อหน้า `img/<ไฟล์รูป>`
  Zola คัดลอกโฟลเดอร์ `img/` ไปทั้ง `/posts/<slug>/` และ `/en/posts/<slug>/` ให้เอง
  ถ้าจะใช้ `resize_image` ให้ใช้ path `page.colocated_path ~ extra.cover` URL เดิมของ Medium อยู่ใน `original_url`
- เวลาอ่าน: นับคำด้วย ICU4X word segmenter (โหมด dictionary ตัดคำไทยได้) อังกฤษ 238 คำ/นาที, ไทย 280 คำ/นาที
  (ตัวตัดคำแบ่งคำไทยเป็นหน่วยสั้นกว่าคำอังกฤษ จึงตั้งค่าให้บทความคู่ไทย/อังกฤษได้เวลาอ่านใกล้กัน)
