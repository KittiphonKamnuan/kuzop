# kuzop-api

Backend (Rust: axum + sqlx + PostgreSQL) สำหรับฟีเจอร์ยอดวิว, ปรบมือ (claps) และจดหมายข่าวของ kuzop.com
สัญญา API ทั้งหมดอยู่ใน [API.md](API.md)

## รันบนเครื่องตัวเอง

ทุกอย่างรันผ่าน Docker ไม่ต้องติดตั้งอะไรบนเครื่อง (ใช้ volume `kuzop-cargo` เก็บ cache ของ cargo เหมือน importer)
คำสั่งด้านล่างรันจากโฟลเดอร์ `backend/`

1. เปิด PostgreSQL ชั่วคราว (ข้อมูลอยู่ใน tmpfs หายเมื่อลบ container):

   ```sh
   docker network create kuzop-dev
   docker run -d --name kuzop-dev-pg --network kuzop-dev \
     -e POSTGRES_PASSWORD=devpass --tmpfs /var/lib/postgresql/data postgres:17-alpine
   ```

2. เตรียมไฟล์รายชื่อบทความ (ปกติได้จาก build ของเว็บ เช่น `public/stories.json`):

   ```sh
   mkdir -p /tmp/kuzop-site && echo '["story-a"]' > /tmp/kuzop-site/stories.json
   ```

3. build image แล้วรัน (ไม่ตั้ง `RESEND_API_KEY` = ไม่ส่งอีเมลจริง ผู้สมัครจะค้างสถานะ pending):

   ```sh
   docker build -t kuzop-api:dev .
   docker run --rm --name kuzop-dev-api --network kuzop-dev -p 127.0.0.1:8080:8080 \
     -v /tmp/kuzop-site:/site:ro \
     -e DATABASE_URL=postgres://postgres:devpass@kuzop-dev-pg:5432/postgres \
     -e HASH_SALT_SECRET=dev-only-secret-dev-only-secret-0001 \
     -e STORIES_FILE=/site/stories.json \
     -e SITE_URL=http://127.0.0.1:1111 \
     kuzop-api:dev
   ```

   `SITE_URL` ที่เป็น `http://` ทำให้ api รับ origin ของ 127.0.0.1 ทุกพอร์ต (ถ้าเป็น `https://` จะรับเฉพาะเว็บนั้น)

4. ทดสอบ:

   ```sh
   curl -s 127.0.0.1:8080/api/health
   curl -s -X POST -H 'Origin: http://127.0.0.1' -A 'Mozilla/5.0 (X11; Linux x86_64)' \
     127.0.0.1:8080/api/views/story-a
   ```

   ถ้าเปิดเว็บด้วย `zola serve` (เช่น `http://127.0.0.1:1111`) origin นั้นได้รับอนุญาตจาก `SITE_URL` ข้างบน

5. เลิกใช้: `docker rm -f kuzop-dev-pg && docker network rm kuzop-dev`

ค่าตั้งทั้งหมดดูได้ใน [.env.example](.env.example) และตาราง Configuration ใน [API.md](API.md)
ตัวอย่างการต่อเข้ากับ stack จริง (api + postgres + docker secrets) อยู่ใน [compose.example.yml](compose.example.yml)

## ส่งจดหมายข่าว

```sh
docker run --rm --network kuzop-dev -v /tmp/kuzop-site:/site:ro -e DATABASE_URL=... \
  -e HASH_SALT_SECRET=... -e STORIES_FILE=/site/stories.json \
  kuzop-api:dev send-newsletter --story story-a          # dry run (ค่าเริ่มต้น) แสดงจำนวนผู้รับ
# เพิ่ม --send เพื่อส่งจริง (ต้องมี RESEND_API_KEY และตั้ง NEWSLETTER_AUTOSEND=true เฉพาะคำสั่งนั้น)
```

สรุปบทความใหม่ (digest) แบบร่างเท่านั้น ไม่ส่งอีเมล:

```sh
docker run --rm ... -v "$PWD/out":/out kuzop-api:dev newsletter-draft --out-dir /out
# ได้ไฟล์ตัวอย่าง out/draft-<id>-th.html และ out/draft-<id>-en.html
docker run --rm ... kuzop-api:dev newsletter-send-draft --id <id>   # dry run แสดงจำนวนผู้รับ
```

`send-newsletter` ไม่ส่งซ้ำให้คนที่ได้เรื่องนั้นในสรุป (digest) แล้ว และบอกจำนวนที่ข้ามไปใน dry run
บทความที่เปลี่ยน slug ให้ระบุ id เดิมใน `"former"` ของ stories.json จะไม่นับเป็นบทความใหม่

การส่งจริงทุกแบบถูกปิดไว้จนกว่าจะตั้ง `NEWSLETTER_AUTOSEND=true` (ค่าเริ่มต้น `false`) รายละเอียดใน [API.md](API.md)

## ทดสอบ / lint

integration test ต้องใช้ PostgreSQL ชั่วคราวเท่านั้น (ห้ามชี้ไปฐานข้อมูลจริง) แต่ละ test สร้าง database ใหม่ของตัวเอง

```sh
docker network create kuzop-test-net
docker run -d --name kuzop-test-pg --network kuzop-test-net \
  -e POSTGRES_PASSWORD=throwaway --tmpfs /var/lib/postgresql/data postgres:17-alpine

docker run --rm -u 1000:1000 -e CARGO_HOME=/cargo -v kuzop-cargo:/cargo \
  --network kuzop-test-net \
  -e KUZOP_TEST_DATABASE_URL=postgres://postgres:throwaway@kuzop-test-pg:5432/postgres \
  -v "$PWD":/w -w /w rust:1-slim cargo test

# fmt + clippy (image rust:1-slim ไม่มี component นี้ จึงเพิ่มใน container ชั่วคราว)
docker run --rm -e CARGO_HOME=/cargo -v kuzop-cargo:/cargo -v "$PWD":/w -w /w rust:1-slim sh -c \
  'rustup component add rustfmt clippy && cargo fmt --check && cargo clippy --all-targets -- -D warnings; chown -R 1000:1000 /w/target /cargo'

docker rm -f kuzop-test-pg && docker network rm kuzop-test-net
```
