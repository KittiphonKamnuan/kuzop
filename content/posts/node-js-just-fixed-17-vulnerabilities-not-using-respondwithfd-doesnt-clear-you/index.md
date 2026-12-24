+++
title = "Node.js อุด 17 ช่องโหว่ในรอบเดียว: ไม่ได้ใช้ respondWithFD() ก็ยังต้องอัปเดต"
description = "เช็กว่า service ไหนเสี่ยง ควรอัปเดตอะไรก่อน และ Node 20 กับ 25 ควรย้ายไปไหน"
date = 2026-12-22T16:41:23Z
updated = 2026-12-22T16:41:23Z
slug = "node-js-just-fixed-17-vulnerabilities-not-using-respondwithfd-doesnt-clear-you"

[taxonomies]
tags = ["nodejs", "cybersecurity", "vulnerability", "web-development", "software-development"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/node-js-%E0%B8%AD%E0%B8%B8%E0%B8%94-17-%E0%B8%8A%E0%B9%88%E0%B8%AD%E0%B8%87%E0%B9%82%E0%B8%AB%E0%B8%A7%E0%B9%88%E0%B9%83%E0%B8%99%E0%B8%A3%E0%B8%AD%E0%B8%9A%E0%B9%80%E0%B8%94%E0%B8%B5%E0%B8%A2%E0%B8%A7-%E0%B9%84%E0%B8%A1%E0%B9%88%E0%B9%84%E0%B8%94%E0%B9%89%E0%B9%83%E0%B8%8A%E0%B9%89-respondwithfd-%E0%B8%81%E0%B9%87%E0%B8%A2%E0%B8%B1%E0%B8%87%E0%B8%95%E0%B9%89%E0%B8%AD%E0%B8%87%E0%B8%AD%E0%B8%B1%E0%B8%9B%E0%B9%80%E0%B8%94%E0%B8%95-eafa5cfd63e9"
post_id = "eafa5cfd63e9"
story_id = "e6e7cd561240"
twin_slug = "node-js-just-fixed-17-vulnerabilities-not-using-respondwithfd-doesnt-clear-you"
twin_post_id = "e6e7cd561240"
reading_minutes = 13
word_count = 3737
cover = "img/1_DjKvTqppUHzeE_E6jz1VGQ.png"
cover_width = 1452
cover_height = 1042
cover_alt = "ภาพวาดแล็ปท็อปที่ขึ้นกากบาทแดงส่งคำขอไปยังเซิร์ฟเวอร์ จนเซิร์ฟเวอร์ทั้งสามชั้นแตกร้าว"

[[extra.headings]]
id = "สรุปสำหรับคนรีบ"
level = 3
text = "สรุปสำหรับคนรีบ"

[[extra.headings]]
id = "cve-2026-143941-เกิดอะไรขึ้นกันแน่"
level = 3
text = "CVE-2026–143941 เกิดอะไรขึ้นกันแน่"

[[extra.headings]]
id = "แล้ว-respondwithfile-ล่ะ"
level = 3
text = "แล้ว respondWithFile() ล่ะ"

[[extra.headings]]
id = "ระดับ-high-อีก-3-ตัวที่ข่าวสั้นไม่ได้พูดถึง"
level = 3
text = "ระดับ High อีก 3 ตัวที่ข่าวสั้นไม่ได้พูดถึง"

[[extra.headings]]
id = "cve-2026-143942-เปลี่ยนใบรับรองกลางทาง-แต่ยังผ่าน"
level = 3
text = "CVE-2026–143942: เปลี่ยนใบรับรองกลางทาง แต่ยังผ่าน"

[[extra.headings]]
id = "cve-2026-143943-วงเล็บคู่เดียวที่ทำให้ตรวจชื่อผิด"
level = 3
text = "CVE-2026–143943: วงเล็บคู่เดียวที่ทำให้ตรวจชื่อผิด"

[[extra.headings]]
id = "cve-2026-143948-ไฟล์-pem-เล็ก-ๆ-ที่ทำให้ทั้งแอปค้าง"
level = 3
text = "CVE-2026–143948: ไฟล์ PEM เล็ก ๆ ที่ทำให้ทั้งแอปค้าง"

[[extra.headings]]
id = "ไม่ได้ใช้-respondwithfd-ก็ยังไม่รอด"
level = 3
text = "ไม่ได้ใช้ respondWithFD() ก็ยังไม่รอด"

[[extra.headings]]
id = "กลุ่ม-tls-ที่คนทำ-multi-tenant-ควรอ่าน"
level = 3
text = "กลุ่ม TLS ที่คนทำ multi-tenant ควรอ่าน"

[[extra.headings]]
id = "ที่เหลืออีกสี่ตัว"
level = 3
text = "ที่เหลืออีกสี่ตัว"

[[extra.headings]]
id = "อัปเดตไปเมื่อเดือนที่แล้ว-ทำไมต้องอัปเดตอีก"
level = 3
text = "อัปเดตไปเมื่อเดือนที่แล้ว ทำไมต้องอัปเดตอีก"

[[extra.headings]]
id = "ใครควรรีบก่อน"
level = 3
text = "ใครควรรีบก่อน"

[[extra.headings]]
id = "อยู่หลัง-reverse-proxy-หรือ-cdn-แล้วปลอดภัยไหม"
level = 3
text = "อยู่หลัง reverse proxy หรือ CDN แล้วปลอดภัยไหม"

[[extra.headings]]
id = "วิธีเช็กระบบตัวเอง"
level = 3
text = "วิธีเช็กระบบตัวเอง"

[[extra.headings]]
id = "ถ้าวันนี้ยังอัปเดตไม่ได้"
level = 3
text = "ถ้าวันนี้ยังอัปเดตไม่ได้"

[[extra.headings]]
id = "สถานะของ-docker-และแพ็กเกจ"
level = 3
text = "สถานะของ Docker และแพ็กเกจ"

[[extra.headings]]
id = "node-20-และ-25-ไม่มีแพตช์ให้รอ"
level = 3
text = "Node 20 และ 25: ไม่มีแพตช์ให้รอ"

[[extra.headings]]
id = "ย้ายไปไหนดี"
level = 3
text = "ย้ายไปไหนดี"

[[extra.headings]]
id = "ของที่มักพังตอนย้าย"
level = 3
text = "ของที่มักพังตอนย้าย"

[[extra.headings]]
id = "อัปเดตใน-line-เดิมมีอะไรต้องระวังไหม"
level = 3
text = "อัปเดตใน line เดิมมีอะไรต้องระวังไหม"

[[extra.headings]]
id = "ข้อมูลในบทความนี้เชื่อได้แค่ไหน"
level = 3
text = "ข้อมูลในบทความนี้เชื่อได้แค่ไหน"

[[extra.headings]]
id = "ลงมือวันนี้เลย"
level = 3
text = "ลงมือวันนี้เลย"

[[extra.headings]]
id = "อ้างอิง"
level = 3
text = "อ้างอิง"

[[extra.headings]]
id = "แหล่งทางการ"
level = 3
text = "แหล่งทางการ"

[[extra.headings]]
id = "บทวิเคราะห์"
level = 3
text = "บทวิเคราะห์"

[[extra.headings]]
id = "ข่าว"
level = 3
text = "ข่าว"

[[extra.images]]
id = "1*DjKvTqppUHzeE_E6jz1VGQ"
file = "1_DjKvTqppUHzeE_E6jz1VGQ.png"
src = "img/1_DjKvTqppUHzeE_E6jz1VGQ.png"
width = 1452
height = 1042
alt = "ภาพวาดแล็ปท็อปที่ขึ้นกากบาทแดงส่งคำขอไปยังเซิร์ฟเวอร์ จนเซิร์ฟเวอร์ทั้งสามชั้นแตกร้าว"
original_url = "https://cdn-images-1.medium.com/max/1024/1*DjKvTqppUHzeE_E6jz1VGQ.png"

[[extra.images]]
id = "1*QUdJ5euvEgZdGcEOejR9GA"
file = "1_QUdJ5euvEgZdGcEOejR9GA.png"
src = "img/1_QUdJ5euvEgZdGcEOejR9GA.png"
width = 1024
height = 608
alt = "ขั้นตอน CVE-2026-143941: client ขอไฟล์ผ่าน HTTP/2, เซิร์ฟเวอร์อ่านด้วย respondWithFD(), client ยกเลิกกลางคัน, FileHandle ถูกคืนเร็วไป แล้ว segfault จน Node ทั้ง process ดับ"
original_url = "https://cdn-images-1.medium.com/max/1024/1*QUdJ5euvEgZdGcEOejR9GA.png"

[[extra.images]]
id = "1*A0RaoiFJB0vI2ZjxyjHIsA"
file = "1_A0RaoiFJB0vI2ZjxyjHIsA.png"
src = "img/1_A0RaoiFJB0vI2ZjxyjHIsA.png"
width = 1024
height = 583
alt = "ตารางช่องโหว่ระดับ High 4 ตัว: CVE-2026-143941 CVSS 7.5 (HTTP/2), 143942 8.1 (mTLS), 143943 7.4 (IPv6) และ 143948 7.5 (PEM) สามตัวหลังเป็นคะแนนของ Patchstack เอง"
original_url = "https://cdn-images-1.medium.com/max/1024/1*A0RaoiFJB0vI2ZjxyjHIsA.png"

[[extra.images]]
id = "1*h-ITnfNU5kYM7HidxhUiAQ"
file = "1_h-ITnfNU5kYM7HidxhUiAQ.png"
src = "img/1_h-ITnfNU5kYM7HidxhUiAQ.png"
width = 1024
height = 559
alt = "แผนภาพ proxy กับบั๊ก HTTP/2: ถ้า proxy คุยกับ Node ด้วย HTTP/1.1 บั๊กไปไม่ถึง แต่ถ้าใช้ gRPC หรือ HTTP/2 ถึง origin ยังเสี่ยงอยู่"
original_url = "https://cdn-images-1.medium.com/max/1024/1*h-ITnfNU5kYM7HidxhUiAQ.png"

[[extra.images]]
id = "1*dMgXb0Uc9qVZtxAPHKzrow"
file = "1_dMgXb0Uc9qVZtxAPHKzrow.png"
src = "img/1_dMgXb0Uc9qVZtxAPHKzrow.png"
width = 1024
height = 574
alt = "ตารางสถานะ Node.js ณ 10 ธ.ค. 2026: 26.x, 24.x และ 22.x มีแพตช์ใน 26.15.0, 24.24.0 และ 22.24.0 ส่วน 25.x และ 20.x หมดอายุแล้วและไม่มีแพตช์ ให้ย้ายไป 26 และ 24"
original_url = "https://cdn-images-1.medium.com/max/1024/1*dMgXb0Uc9qVZtxAPHKzrow.png"

[[extra.images]]
id = "1*XD3Cd3E2H_rRzwjosPWc8Q"
file = "1_XD3Cd3E2H_rRzwjosPWc8Q.png"
src = "img/1_XD3Cd3E2H_rRzwjosPWc8Q.png"
width = 1024
height = 588
alt = "เส้นทางย้ายจากเวอร์ชันที่หมดอายุ: Node 20 ไป 24 (ถึง 30 เม.ย. 2028) โดยข้าม 22 และ Node 25 ไป 26 (ถึง 30 เม.ย. 2029) พร้อมรายการที่ต้องทดสอบก่อน"
original_url = "https://cdn-images-1.medium.com/max/1024/1*XD3Cd3E2H_rRzwjosPWc8Q.png"
+++

<p>ลองนึกภาพ client ตัวหนึ่งต่อเข้ามาที่เซิร์ฟเวอร์ HTTP/2 ของเรา ขอไฟล์หนึ่งไฟล์ แล้วเปลี่ยนใจยกเลิกกลางคัน เรื่องแบบนี้เกิดขึ้นทั้งวันอยู่แล้ว ผู้ใช้ปิดแท็บ เน็ตหลุด หรือกดย้อนกลับก่อนโหลดเสร็จ</p><p>แต่ใน Node.js ก่อนแพตช์วันที่ 9 ธันวาคม 2026 ถ้าจังหวะยกเลิกไปตรงกับตอนที่เซิร์ฟเวอร์ยังอ่านไฟล์ค้างอยู่ สิ่งที่หายไปอาจไม่ใช่แค่ stream เดียว แต่เป็น Node ทั้ง process และ client ที่ทำแบบนี้ได้ไม่ต้องล็อกอินด้วยซ้ำ</p><p>นี่คือ CVE-2026–143941 ตัวหลักใน security release รอบล่าสุด ข่าวสั้นที่แชร์กันสรุปไว้ว่าโดนเฉพาะเซิร์ฟเวอร์ที่ส่งไฟล์ด้วย respondWithFD() ซึ่งตรงตามประกาศทางการ ปัญหาคือหลายคนอ่านถึงตรงนี้แล้วจะคิดว่า "เราไม่ได้ใช้ งั้นข้ามได้" ทั้งที่รอบนี้มีช่องโหว่ 17 ตัว เป็นระดับ High อยู่ 4 ตัว และบางตัวโดนเซิร์ฟเวอร์ HTTP/2 ที่ไม่เคยเรียกฟังก์ชันนี้เลย</p><figure><img src="img/1_DjKvTqppUHzeE_E6jz1VGQ.png" alt="ภาพวาดแล็ปท็อปที่ขึ้นกากบาทแดงส่งคำขอไปยังเซิร์ฟเวอร์ จนเซิร์ฟเวอร์ทั้งสามชั้นแตกร้าว" width="1452" height="1042"></figure><h3 id="สรุปสำหรับคนรีบ">สรุปสำหรับคนรีบ</h3><ul><li>Node.js ออก 26.15.0, 24.24.0 และ 22.24.0 เมื่อ 9 ธันวาคม 2026 อุด 17 ช่องโหว่ แบ่งเป็น High 4, Medium 12 และ Low 1 ตาม <a href="https://nodejs.org/en/blog/vulnerability/december-2026-security-releases">ประกาศทางการ</a></li><li>CVE-2026–143941 ทำให้เซิร์ฟเวอร์ HTTP/2 ที่ส่งไฟล์ด้วย respondWithFD() แครชได้จากระยะไกลโดยไม่ต้องยืนยันตัวตน</li><li>ระดับ High อีก 3 ตัวอยู่ฝั่ง TLS และ crypto ไม่เกี่ยวกับ HTTP/2</li><li>Node 20 และ 25 หมดอายุแล้ว ไม่มีแพตช์ให้ และอยู่ในช่วงเวอร์ชันที่ได้รับผลกระทบ</li><li><strong>สิ่งที่ควรทำคืออัปเดตทุก service ที่อยู่บน 22, 24 หรือ 26 แล้วรีสตาร์ต process ให้ครบ</strong> ส่วน Node 20 ให้ย้ายไป 24 และ Node 25 ให้ย้ายไป 26</li><li>ณ วันที่ 9 ธันวาคม ยังไม่มีรายงานว่าช่องโหว่ชุดนี้ถูกใช้โจมตีจริง</li></ul><h3 id="cve-2026-143941-เกิดอะไรขึ้นกันแน่">CVE-2026–143941 เกิดอะไรขึ้นกันแน่</h3><p>ใน HTTP/2 หนึ่ง connection มีหลาย stream วิ่งพร้อมกัน และ client ยกเลิก stream ไหนก็ได้ด้วยการส่งเฟรม RST_STREAM นี่เป็นพฤติกรรมปกติของโปรโตคอล ไม่ใช่การโจมตีในตัวมันเอง</p><p>ฝั่ง Node มีเมธอด stream.respondWithFD() ไว้ส่งไฟล์จาก file descriptor ออกไปทาง stream ตรง ๆ โดยข้างใต้ใช้ออบเจกต์ชื่อ FileHandle คุมการอ่าน ปัญหาคือเมื่อ client ยกเลิก stream ระหว่างที่การอ่านไฟล์ยังไม่จบ FileHandle อาจถูก garbage collector เก็บไปก่อนเวลา หน่วยความจำของคำขออ่านไฟล์ถูกคืนไปแล้ว แต่ libuv ยังถือไว้และกำลังจะใช้ต่อ พอการอ่านเสร็จ process ก็จบด้วย segmentation fault</p><p>ช่องโหว่ประเภทนี้เรียกว่า use-after-free หรือ CWE-416 และ <a href="https://app.opencve.io/cve/CVE-2026-143941">CVE record</a> ให้คะแนน CVSS 7.5 จุดที่น่าสังเกตคือคะแนนทั้งหมดมาจากด้าน availability ส่วนผลต่อความลับและความถูกต้องของข้อมูลถูกระบุว่าไม่มี พูดง่าย ๆ คือช่องโหว่นี้ทำให้ล่ม ไม่ได้ทำให้ข้อมูลรั่ว</p><p>ที่ทำให้ต้องรีบมีสามเรื่อง อย่างแรกคือใครก็ยิงมาได้โดยไม่ต้องมีบัญชี อย่างที่สองคือโดนทั้ง HTTP/2 ที่วิ่งบน TLS และแบบ cleartext และอย่างที่สามคือโดนตั้งแต่ค่า default ไม่ต้องตั้งค่าอะไรผิดก่อน</p><p>อีกเรื่องที่คนใช้ Node รู้ดีคือ segfault ไม่ใช่ exception เราเอา try/catch หรือ uncaughtException ไปดักไม่ได้ process หายไปพร้อม request ทุกตัวที่กำลังทำงานอยู่ ถึงจะมี process manager ช่วยสตาร์ตใหม่ ก็ยังโดนซ้ำได้จนกว่าจะแพตช์</p><figure><img src="img/1_QUdJ5euvEgZdGcEOejR9GA.png" alt="ขั้นตอน CVE-2026-143941: client ขอไฟล์ผ่าน HTTP/2, เซิร์ฟเวอร์อ่านด้วย respondWithFD(), client ยกเลิกกลางคัน, FileHandle ถูกคืนเร็วไป แล้ว segfault จน Node ทั้ง process ดับ" width="1024" height="608"></figure><h3 id="แล้ว-respondwithfile-ล่ะ">แล้ว respondWithFile() ล่ะ</h3><p>ประกาศทางการพูดถึงแค่ respondWithFD() ไม่มีคำว่า respondWithFile() อยู่เลย ทั้งที่ตัวหลังน่าจะเป็นตัวที่หลายคนเรียกใช้มากกว่า เพราะส่ง path เข้าไปได้ตรง ๆ</p><p>ถ้าดูจากโครงสร้างโค้ดของ Node จะเห็นว่า respondWithFile() เปิดไฟล์ให้เรา แล้วส่งต่อเข้าเส้นทางภายในเดียวกับ respondWithFD() และใช้ FileHandle แบบเดียวกัน <a href="https://github.com/nodejs/node/commit/1eb6b01fca">commit เก่าใน nodejs/node</a> ก็อธิบายการส่งไฟล์แบบ native นี้โดยพูดถึงทั้งสองเมธอดคู่กัน</p><p>ตรงนี้ต้องบอกให้ชัดว่าเป็น<strong>การอนุมานจากโค้ด ไม่ใช่คำยืนยันจากทีม Node.js</strong> เพราะรายละเอียดและ test ของตัวแก้มาจาก repo ส่วนตัวที่คนนอกเปิดดูไม่ได้ แต่ในแง่การตัดสินใจ ผมแนะนำให้ถือว่า respondWithFile() เสี่ยงด้วยไว้ก่อน ต้นทุนของการคิดเผื่อคืออัปเดตเร็วขึ้นหน่อย ส่วนต้นทุนของการคิดผิดคือเซิร์ฟเวอร์ล่ม</p><h3 id="ระดับ-high-อีก-3-ตัวที่ข่าวสั้นไม่ได้พูดถึง">ระดับ High อีก 3 ตัวที่ข่าวสั้นไม่ได้พูดถึง</h3><p>ถ้าวัดด้วยคะแนน ตัวที่สูงที่สุดในรอบนี้ไม่ใช่ตัวที่เป็นข่าว <a href="https://patchstack.com/articles/nodejs-december-2026-security-release/">Patchstack</a> ให้ CVE-2026–143942 ไว้ที่ 8.1 แต่คะแนนนี้ Patchstack ประเมินเอง ประกาศของ Node.js บอกแค่ระดับ High, Medium, Low โดยไม่มีตัวเลข และ Patchstack เองก็ระบุว่าโอกาสที่ระบบทั่วไปจะตั้งค่าเข้าเงื่อนไขนั้นมีน้อย</p><figure><img src="img/1_A0RaoiFJB0vI2ZjxyjHIsA.png" alt="ตารางช่องโหว่ระดับ High 4 ตัว: CVE-2026-143941 CVSS 7.5 (HTTP/2), 143942 8.1 (mTLS), 143943 7.4 (IPv6) และ 143948 7.5 (PEM) สามตัวหลังเป็นคะแนนของ Patchstack เอง" width="1024" height="583"></figure><h3 id="cve-2026-143942-เปลี่ยนใบรับรองกลางทาง-แต่ยังผ่าน">CVE-2026–143942: เปลี่ยนใบรับรองกลางทาง แต่ยังผ่าน</h3><p>ตัวนี้เกี่ยวกับ mTLS คือระบบที่ฝั่ง client ต้องแสดงใบรับรองด้วย เมื่อมีการ renegotiation ใน TLS 1.2 client เปลี่ยนไปใช้ใบรับรองที่ไม่น่าเชื่อถือได้ แต่ค่า socket.authorized ยังค้างเป็น true จากรอบแรก ผลคือปลอมตัวเป็นผู้ใช้คนอื่นได้</p><p>เซิร์ฟเวอร์ที่เข้าเงื่อนไขคือตัวที่เปิด requestCert ตั้ง rejectUnauthorized: false แล้วเขียนโค้ดเช็ก socket.authorized เอง รูปแบบนี้เจอได้ในระบบที่อยากตอบ error สวย ๆ แทนที่จะตัดการเชื่อมต่อทิ้ง ใครเคยเขียนท่านี้ไว้ให้กลับไปดูก่อนเรื่องอื่น</p><h3 id="cve-2026-143943-วงเล็บคู่เดียวที่ทำให้ตรวจชื่อผิด">CVE-2026–143943: วงเล็บคู่เดียวที่ทำให้ตรวจชื่อผิด</h3><p>ตอนเราใช้ new URL() กับที่อยู่ IPv6 ค่า hostname ที่ได้จะมีวงเล็บเหลี่ยมครอบมา เช่น [::1] แต่ tls.checkServerIdentity() ไม่รู้ว่านี่คือ IP จึงเอาไปเทียบกับชื่อ DNS ในใบรับรองแทนที่จะเทียบกับรายการ IP คนที่มีใบรับรองซึ่งใส่ชื่อแบบนั้นไว้จึงปลอมเป็นเซิร์ฟเวอร์ปลายทางได้ โดยประกาศระบุว่าใบรับรองแบบนี้มักมาจาก private&nbsp;CA</p><p>ตัวนี้กระทบฝั่งที่ Node เป็น client ไม่ใช่เซิร์ฟเวอร์ ถ้าระบบภายในคุยกันด้วย IPv6 โดยตรงและใช้ CA ขององค์กร ควรจัดอยู่ในกลุ่มที่ต้องดู</p><h3 id="cve-2026-143948-ไฟล์-pem-เล็ก-ๆ-ที่ทำให้ทั้งแอปค้าง">CVE-2026–143948: ไฟล์ PEM เล็ก ๆ ที่ทำให้ทั้งแอปค้าง</h3><p>ตัวนี้แปลกและน่าจำที่สุดในชุด ถ้าแอปรับ public key หรือใบรับรองจากผู้ใช้แล้วส่งต่อให้ฟังก์ชันอย่าง createPublicKey() หรือ verify() ผู้ใช้ส่งไฟล์ PEM ที่มี header Proc-Type หรือ DEK-Info ซึ่งปกติใช้บอกว่าไฟล์ถูกเข้ารหัสไว้เข้ามาได้ OpenSSL จะคิดว่าต้องมี passphrase แล้วนั่งรอให้คนพิมพ์ทาง stdin หรือ&nbsp;terminal</p><p>บนเซิร์ฟเวอร์ไม่มีใครนั่งพิมพ์ให้ event loop จึงค้างอยู่ตรงนั้น และทุก request ใน process เดียวกันค้างตามไปด้วย ประกาศระบุว่า request เล็ก ๆ ครั้งเดียวก็พอ ใครทำระบบที่ให้ลูกค้าอัปโหลด key เช่น ระบบตรวจลายเซ็นหรือระบบตั้งค่า SSO ควรยกตัวนี้ขึ้นมาเป็นเรื่องแรก</p><h3 id="ไม่ได้ใช้-respondwithfd-ก็ยังไม่รอด">ไม่ได้ใช้ respondWithFD() ก็ยังไม่รอด</h3><p>ในกลุ่ม Medium มีสองตัวที่ผมคิดว่าควรรู้จักไว้ เพราะโดนเซิร์ฟเวอร์ HTTP/2 โดยไม่สนว่าเราส่งไฟล์หรือเปล่า</p><ul><li><strong>CVE-2026–143884</strong> หลังส่ง GOAWAY เพื่อบอกปิดการเชื่อมต่อแล้ว อีกฝั่งยังทำให้ session และ socket ค้างไว้ได้ไม่มีกำหนด หน่วยความจำและ file descriptor จะค่อย ๆ หมด ตัวนี้กระทบฝั่ง client ที่ใช้ http2.connect() ด้วย</li><li><strong>CVE-2026–143936</strong> client ส่งเฟรม DATA ขนาดเล็กจำนวนมากเพื่อเลี่ยงเพดาน maxSessionMemory ได้ จนหน่วยความจำหมด</li></ul><p>ทั้งสองตัวไม่ได้ทำให้ล่มทันทีแบบตัวแรก อาการที่เห็นจะคล้าย memory leak ธรรมดา เลยมีโอกาสที่ทีมจะไปไล่หาบั๊กในโค้ดตัวเองอยู่นาน ถ้าช่วงนี้กราฟหน่วยความจำของ service HTTP/2 ไต่ขึ้นแปลก ๆ ให้เช็กเวอร์ชัน Node&nbsp;ก่อน</p><p>ตัวหลังมีข้อมูลขัดกันอยู่นิดหนึ่ง ประกาศทางการบอกว่ากระทบเฉพาะ 26.x กับ 24.x แต่ 22.24.0 ก็มีตัวแก้ของ CVE นี้ติดมาด้วย Patchstack จึงนับว่า 22.x โดนเหมือนกัน คนที่ใช้ 22 ควรคิดแบบเดียวกันไว้ก่อน</p><h3 id="กลุ่ม-tls-ที่คนทำ-multi-tenant-ควรอ่าน">กลุ่ม TLS ที่คนทำ multi-tenant ควรอ่าน</h3><p>Medium อีกเจ็ดตัวอยู่ในกลุ่ม TLS และการตรวจตัวตน ส่วนใหญ่ต้องตั้งค่าเฉพาะทางถึงจะโดน แต่ถ้าเข้าเงื่อนไขแล้วผลค่อนข้างหนัก เพราะเป็นการข้ามการตรวจสิทธิ์</p><ul><li>CVE-2026–143938: SNI context ที่ตั้ง ca: [] โดยตั้งใจว่าไม่เชื่อใครเลย กลับไปใช้ CA ตัว default&nbsp;แทน</li><li>CVE-2026–143940: SNI context ที่ตั้งเฉพาะ crl ถูกข้ามไป ใบรับรองที่เพิกถอนแล้วจึงยังผ่านได้</li><li>CVE-2026–143947: session ที่ยืนยันตัวตนกับ host หนึ่ง ถูกนำไป resume กับอีก host ที่ไม่ได้เชื่อใบรับรองนั้น เมื่อใช้ external session&nbsp;cache</li><li>CVE-2026–143937: ticket ของ TLS-PSK ถูกนำไปใช้ข้าม service ที่แชร์ SecureContext เดียวกัน</li><li>CVE-2026–144276 และ CVE-2026–144277: ฝั่ง client ข้ามการตรวจตัวตนของเซิร์ฟเวอร์เมื่อใช้ socket หรือ session ซ้ำ กระทบคนที่ทำ certificate pinning</li><li>CVE-2026–144283: เรียก socket.destroy() ใน event 'secureConnection' เพื่อปฏิเสธ client แล้ว แต่ request ที่มาพร้อมกันยังถูกประมวลผลอยู่</li></ul><h3 id="ที่เหลืออีกสี่ตัว">ที่เหลืออีกสี่ตัว</h3><ul><li>CVE-2026–144275: รหัสผ่านของ proxy หลุดไปอยู่ในข้อความ error เมื่อ URL ของ proxy ผิดรูปแบบ แล้วอาจไหลต่อเข้า log</li><li>CVE-2026–143949: blockList หายไปเมื่อโอน net.Server ไปให้ Worker กระทบ 26.x และ&nbsp;24.x</li><li>CVE-2026–143946: Permission Model มีช่องให้อ่านหรือเขียนไฟล์นอกเขตที่อนุญาต เฉพาะ&nbsp;26.x</li><li>CVE-2026–123873: ตัวเดียวที่เป็น Low เขียน heap snapshot ออกนอกพื้นที่ที่ --allow-fs-write กำหนดได้</li></ul><p>สองตัวท้ายเตือนเรื่องเดียวกันคือ --permission มีไว้ช่วยลดความเสียหาย ไม่ควรเอาไปใช้แทน sandbox ถ้าต้องรันโค้ดที่ไม่ไว้ใจ ให้ใช้ container หรือการแยกระดับระบบปฏิบัติการร่วมด้วย</p><h3 id="อัปเดตไปเมื่อเดือนที่แล้ว-ทำไมต้องอัปเดตอีก">อัปเดตไปเมื่อเดือนที่แล้ว ทำไมต้องอัปเดตอีก</h3><p>เพราะรอบนี้ส่วนหนึ่งเป็นการกลับมาแก้ของเดิมให้ครบ <a href="https://hol.org/blog/cve-2026-143941-nodejs-december-2026-security-releases">HOL</a> ไล่ดูแล้วพบว่า 9 จาก 17 รายการโยงกลับไปหา CVE เก่า ในจำนวนนี้ 7 รายการถูกระบุว่าเป็นการแก้ที่ยังไม่สมบูรณ์ อีก 2 รายการปิดช่องที่การป้องกันรอบก่อนเหลือไว้ และ 6 ใน 9 รายการย้อนไปถึงรอบเดือนพฤศจิกายนที่เพิ่งผ่านมา</p><p>อ่านแล้วอย่าเพิ่งสรุปว่าทีม Node ทำงานหละหลวม เมื่อช่องโหว่หนึ่งถูกเปิดเผย คนจะเข้าไปขุดโค้ดบริเวณเดียวกันต่อ แล้วเจอทางอ้อมที่แพตช์แรกไม่ครอบคลุม การแก้ซ้ำจึงเป็นเรื่องที่เจอได้ในซอฟต์แวร์ขนาดนี้ บทเรียนสำหรับคนดูแลระบบคืออย่ามอง security release เป็นงานครั้งเดียวจบ ควรทำให้การขยับ patch version เป็นงานที่ทำได้บ่อยโดยไม่ต้องลุ้น</p><h3 id="ใครควรรีบก่อน">ใครควรรีบก่อน</h3><p>ถ้ามีหลาย service แล้วอัปเดตพร้อมกันไม่ไหว ผมจะเรียงแบบนี้</p><ol><li>Node ที่รับ HTTP/2 จากอินเทอร์เน็ตโดยตรง และส่งไฟล์ด้วย respondWithFD() หรือ respondWithFile()</li><li>เซิร์ฟเวอร์ HTTP/2 ที่เหลือทั้งหมด ถึงจะไม่ได้ส่งไฟล์</li><li>ระบบที่รับ public key หรือใบรับรองจากผู้ใช้</li><li>mTLS, SNI แบบหลาย tenant และ client ที่ทำ certificate pinning</li><li>งานที่พึ่ง Permission Model</li></ol><p>ถ้า service ไหนเป็น API ธรรมดาที่รับ HTTP/1.1 อยู่หลัง nginx ก็อยู่ท้ายแถวได้ แต่ยังอยู่ในแถวนะครับ รอบนี้มีอัปเดต llhttp, OpenSSL, undici และ zstd มาด้วย การค้างอยู่เวอร์ชันเก่าไม่มีข้อดีอะไร</p><h3 id="อยู่หลัง-reverse-proxy-หรือ-cdn-แล้วปลอดภัยไหม">อยู่หลัง reverse proxy หรือ CDN แล้วปลอดภัยไหม</h3><p>ขึ้นกับว่า proxy คุยกับ Node ด้วยโปรโตคอลอะไร ไม่ใช่แค่ว่ามี proxy&nbsp;หรือไม่</p><p>ถ้า nginx, HAProxy หรือ load balancer รับ HTTP/2 ไว้เอง แล้วต่อเข้า Node ด้วย HTTP/1.1 ช่องโหว่ HTTP/2 ทั้งสามตัวจะมาไม่ถึง Node แต่ถ้า proxy ต่อเข้า origin ด้วย HTTP/2 ต่อ เช่น ทำ gRPC หรือเปิด HTTP/2 to origin ไว้ที่ CDN ก็ยังต้องถือว่าโดน</p><p>ส่วนช่องโหว่ TLS เป็นคนละเรื่อง มันเกี่ยวเมื่อ Node รับ TLS เอง หรือเป็นฝ่ายต่อออกไปหาบริการอื่น การมี proxy อยู่ข้างหน้าไม่ได้ช่วยฝั่งขาออก ข้อวิเคราะห์เรื่อง proxy นี้มาจาก <a href="https://computingforgeeks.com/nodejs-cve-2026-143941/">ComputingForGeeks</a> ไม่ได้อยู่ในประกาศทางการ</p><figure><img src="img/1_h-ITnfNU5kYM7HidxhUiAQ.png" alt="แผนภาพ proxy กับบั๊ก HTTP/2: ถ้า proxy คุยกับ Node ด้วย HTTP/1.1 บั๊กไปไม่ถึง แต่ถ้าใช้ gRPC หรือ HTTP/2 ถึง origin ยังเสี่ยงอยู่" width="1024" height="559"></figure><h3 id="วิธีเช็กระบบตัวเอง">วิธีเช็กระบบตัวเอง</h3><p>เริ่มจากเวอร์ชันก่อน</p><pre>node -v<br>node -p process.versions.openssl</pre><p>ต้องได้อย่างน้อย 22.24.0, 24.24.0 หรือ 26.15.0 ตาม line ที่ใช้ ถ้าติดตั้งจาก nodejs.org, nvm หรือ Docker official image ค่า OpenSSL ของตัวที่แพตช์แล้วควรเป็น 3.5.10 ส่วนแพ็กเกจของ distro ใช้ OpenSSL ของระบบ จึงเอาเลขนี้ไปเทียบไม่ได้ และ distro บางเจ้าอาจ backport ตัวแก้โดยไม่ขยับเลขเวอร์ชัน ให้ดู changelog ของแพ็กเกจประกอบ</p><p>ต่อมาคือจุดที่พลาดกันง่าย การอัปเดตไฟล์บนดิสก์ไม่เปลี่ยน process ที่รันอยู่ ต้องรีสตาร์ตแล้วเช็กตัวที่รันจริง</p><pre>pidof node<br>readlink /proc/&lt;pid&gt;/exe</pre><p>เอา path ที่ได้ไปรันต่อด้วย --version อีกที ถ้าใช้ process manager ที่สตาร์ตมาจาก Node ตัวเก่า มันอาจ spawn process ลูกจากตัวเก่าต่อไปเรื่อย ๆ จึงควรเช็กทุก process หลังรีสตาร์ต</p><p>จากนั้นค้นโค้ดว่ามีจุดไหนเข้าเงื่อนไขบ้าง</p><pre>grep -rnE "respondWithFD|respondWithFile|http2\.createServer|createSecureServer|requestCert|rejectUnauthorized|addContext|pskCallback|resumeSession" . --exclude-dir=node_modules</pre><p>เจอแล้วไม่ได้แปลว่าโดนเสมอไป ต้องเปิดดูบริบททีละจุด และการไม่เจอก็ไม่ได้แปลว่ารอด เพราะ library อาจเรียกแทนเรา ให้ตัด --exclude-dir ออกแล้วรันซ้ำกับ node_modules อีกรอบ</p><p>ถ้าใช้ Fastify, Koa หรือ framework อื่นที่เปิดโหมด HTTP/2 ได้ ให้ดู config ด้วย เมื่อเปิดโหมดนี้ โมดูล http2 ของ Node จะทำงานอยู่ข้างใต้ถึงเราจะไม่ได้เรียกเอง ส่วน framework ไหนเรียก respondWithFD() บ้าง ผมยังไม่พบแหล่งทางการที่รวบรวมไว้ ต้องตรวจเอาเอง</p><h3 id="ถ้าวันนี้ยังอัปเดตไม่ได้">ถ้าวันนี้ยังอัปเดตไม่ได้</h3><p>ประกาศของ Node.js ไม่ได้ให้ workaround ไว้ มีทางเดียวคืออัปเดต วิธีต่อไปนี้ส่วนใหญ่มาจาก ComputingForGeeks ใช้ซื้อเวลาได้ แต่ไม่ใช่ของทดแทนแพตช์</p><ul><li>ให้ proxy รับ HTTP/2 แล้วส่งต่อเข้า Node ด้วย HTTP/1.1 ข้อนี้ได้ผลคุ้มที่สุดเพราะตัดช่องโหว่ HTTP/2 ได้ทั้งสามตัว</li><li>หยุดใช้ respondWithFD() กับ client ที่เราไม่ได้ควบคุม</li><li>ระบบ mTLS ให้ตั้ง minVersion: 'TLSv1.3' ซึ่งไม่มี renegotiation หรือตั้ง rejectUnauthorized: true</li><li>ทุกจุดที่เรียก addContext() ให้กำหนด ca ของตัวเองที่ไม่ว่าง</li><li>ปฏิเสธ PEM จากผู้ใช้ที่มี header Proc-Type หรือ&nbsp;DEK-Info</li><li>ถอดวงเล็บออกจากที่อยู่ IPv6 ก่อนส่งให้ tls.connect()</li><li>ค้น log หา ERR_PROXY_INVALID_CONFIG ถ้าเจอรหัสผ่าน proxy ติดอยู่ให้เปลี่ยนรหัสทันที</li></ul><h3 id="สถานะของ-docker-และแพ็กเกจ">สถานะของ Docker และแพ็กเกจ</h3><p>วันที่ 9 ธันวาคม ComputingForGeeks ทดสอบแล้วพบว่า tag ใหม่ของ Docker official image ยังดึงไม่ได้ และ NodeSource ยังแจกเวอร์ชันเก่าอยู่ แต่ตอนที่ผมตรวจ <a href="https://hub.docker.com/_/node">หน้า Docker Hub</a> อีกครั้งในวันที่ 10 ธันวาคม หน้านั้นแสดง tag 26.15.0, 24.24.0 และ 22.24.0&nbsp;แล้ว</p><p>เรื่องที่ต้องระวังคือ image เก่าที่ cache ไว้ในเครื่อง build ให้ระบุเวอร์ชันตรง ๆ แล้วสั่ง build ด้วย&nbsp;--pull</p><pre>FROM node:24.24.0</pre><p>build เสร็จแล้วรัน node -v ใน container อีกครั้งก่อนขึ้น production ส่วน NodeSource และ distro ผมไม่ได้ตรวจซ้ำในวันที่ 10 ให้เช็กสถานะล่าสุดเอง ถ้าแพ็กเกจยังไม่มา ใช้ nvm หรือ tarball จาก nodejs.org ได้ อย่าลืมเทียบ checksum</p><h3 id="node-20-และ-25-ไม่มีแพตช์ให้รอ">Node 20 และ 25: ไม่มีแพตช์ให้รอ</h3><p>Node 20 หมดอายุเมื่อ 30 เมษายน 2026 และ Node 25 หมดอายุเมื่อ 1 มิถุนายน 2026 ตาม <a href="https://github.com/nodejs/Release">ตารางของโครงการ</a> ประกาศรอบนี้ย้ำหลักการเดิมว่าเวอร์ชันที่หมดอายุแล้วให้ถือว่าได้รับผลกระทบเสมอ และช่วงเวอร์ชันใน CVE record ของ CVE-2026–143941 ก็ครอบทั้ง 20.x และ&nbsp;25.x</p><p>แปลว่าใครยังอยู่สองเวอร์ชันนี้จะไม่ได้แพตช์ฟรีจากโครงการอีก ถ้าย้ายไม่ทันจริง ๆ ทางที่ nodejs.org ชี้ไว้คือซื้อ support เชิงพาณิชย์จากพาร์ตเนอร์ของ OpenJS</p><figure><img src="img/1_dMgXb0Uc9qVZtxAPHKzrow.png" alt="ตารางสถานะ Node.js ณ 10 ธ.ค. 2026: 26.x, 24.x และ 22.x มีแพตช์ใน 26.15.0, 24.24.0 และ 22.24.0 ส่วน 25.x และ 20.x หมดอายุแล้วและไม่มีแพตช์ ให้ย้ายไป 26 และ 24" width="1024" height="574"></figure><h3 id="ย้ายไปไหนดี">ย้ายไปไหนดี</h3><p>จาก Node 20 ผมแนะนำให้ไป 24 เลย อย่าแวะจบที่ 22 เพราะ 22 จะหมดอายุ 30 เมษายน 2027 เหลือไม่ถึง 5 เดือน ย้ายเสร็จแทบจะต้องเริ่มวางแผนย้ายใหม่ ส่วน 24 อยู่ได้ถึง 30 เมษายน&nbsp;2028</p><p>จาก Node 25 ไป 26 เป็นก้าวที่สั้นที่สุด และได้ support ถึง 30 เมษายน&nbsp;2029</p><p>ใครกำลังเริ่มโปรเจกต์ใหม่ 26 เป็น Active LTS อยู่ตอนนี้ ส่วน Node 27 ยังเป็น alpha ไม่ควรใช้ใน production แต่มีเรื่องน่ารู้คือ <a href="https://nodejs.org/en/about/previous-releases">ตั้งแต่ 27 เป็นต้นไป</a> โครงการจะออก major ปีละครั้ง และทุก major จะได้เป็น LTS ต่อไปเราจะไม่ต้องจำแล้วว่าเลขคู่หรือเลขคี่ถึงจะใช้ยาว ๆ&nbsp;ได้</p><h3 id="ของที่มักพังตอนย้าย">ของที่มักพังตอนย้าย</h3><p>รายการนี้รวมจาก migration guide ของบุคคลที่สามหลายแหล่ง ควรเทียบกับ release notes ของ major นั้นก่อนลงมือ</p><p><strong>จาก 20 ขึ้น&nbsp;22</strong></p><ul><li>import&nbsp;... assert { type } ต้องเปลี่ยนเป็น with</li><li>crypto.createCipher() และ createDecipher() ถูกถอดออก</li></ul><p><strong>จาก 22 ขึ้น&nbsp;24</strong></p><ul><li>OpenSSL ใช้ security level 2 ซึ่งไม่รับ key แบบ RSA, DSA และ DH ที่สั้นกว่า 2048 bit ระบบเก่าที่ต่อด้วย mTLS มักสะดุดตรงนี้</li><li>ต้อง build native addon&nbsp;ใหม่</li><li>url.parse() เริ่มขึ้นคำเตือนตอนรัน</li><li>ไม่มี binary สำเร็จรูปสำหรับ Windows 32-bit และ&nbsp;armv7</li></ul><p><strong>จาก 24 หรือ 25 ขึ้น&nbsp;26</strong></p><ul><li>SlowBuffer และ fs.rmdir แบบ recursive ถูกถอดออก</li><li>Temporal เปิดใช้เป็นค่า default และ Undici ขยับเป็นรุ่น 8</li></ul><p>จุดที่ผมจะทดสอบก่อนคือการต่อ TLS ไปหาระบบเก่า เพราะเป็นปัญหาที่ unit test ไม่ค่อยจับได้ มักไปโผล่ตอนต่อกับธนาคาร คู่ค้า หรือ database รุ่นเก่าบน production</p><figure><img src="img/1_XD3Cd3E2H_rRzwjosPWc8Q.png" alt="เส้นทางย้ายจากเวอร์ชันที่หมดอายุ: Node 20 ไป 24 (ถึง 30 เม.ย. 2028) โดยข้าม 22 และ Node 25 ไป 26 (ถึง 30 เม.ย. 2029) พร้อมรายการที่ต้องทดสอบก่อน" width="1024" height="588"></figure><h3 id="อัปเดตใน-line-เดิมมีอะไรต้องระวังไหม">อัปเดตใน line เดิมมีอะไรต้องระวังไหม</h3><p>มีตัวหนึ่งที่ควรทดสอบ ตัวแก้ของ CVE-2026–143947 ถูกติดป้าย SEMVER-MINOR ใน <a href="https://nodejs.org/en/blog/release/v24.24.0">release notes ของ 24.24.0</a> เพราะเปลี่ยนวิธีผูก session กับ SNI ถ้าใช้ external TLS session cache ให้ลองบน staging&nbsp;ก่อน</p><p>นอกนั้นยังไม่พบรายงาน regression ที่ผูกกับเวอร์ชันใหม่ แต่ข้อมูลนี้มีอายุแค่ราวหนึ่งวันหลังปล่อย คำว่า “ยังไม่พบ” จึงมีน้ำหนักไม่มากนัก</p><h3 id="ข้อมูลในบทความนี้เชื่อได้แค่ไหน">ข้อมูลในบทความนี้เชื่อได้แค่ไหน</h3><p>ผมอยากแยกให้เห็นชัด ๆ ว่าอะไรมาจากไหน</p><ul><li><strong>จากโครงการ Node.js โดยตรง</strong>: เลขเวอร์ชัน วันที่ จำนวนช่องโหว่ ระดับความรุนแรง เงื่อนไขของแต่ละ CVE และวันหมดอายุ ทีมที่ดูแลซอฟต์แวร์เป็นคนประกาศเอง</li><li><strong>จาก CVE record</strong>: คะแนน 7.5 ของ CVE-2026–143941 ซึ่ง OpenJS Foundation เป็นผู้ออก</li><li><strong>จากบริษัทความปลอดภัย</strong>: คะแนน CVSS ของตัวอื่นเป็นการประเมินของ Patchstack หน่วยงานอื่นอาจให้ไม่เท่ากัน</li><li><strong>จากการทดสอบของบุคคลที่สาม</strong>: สถานะ Docker และ NodeSource วันที่ 9 ธันวาคม เวอร์ชัน OpenSSL ที่ควรเห็น และวิธีลดความเสี่ยง มาจาก ComputingForGeeks ที่ลองรันใน lab ของตัวเอง</li><li><strong>จากการอนุมาน</strong>: เรื่อง respondWithFile() ยังไม่มีคำยืนยัน</li></ul><p>เรื่องการโจมตีก็ต้องอ่านอย่างระวัง HOL ระบุว่าไม่พบรายงานการโจมตีและไม่พบ exploit code สาธารณะ และ ณ เวลาที่ตรวจ ช่องโหว่ชุดนี้ยังไม่อยู่ในรายการ KEV ของ CISA แต่นั่นคือภาพของวันที่ 9 ธันวาคม หลังแพตช์ออก ใครก็เทียบโค้ดเก่ากับใหม่เพื่อหาจุดที่แก้ได้ ช่วงเวลาที่เงียบแบบนี้เหมาะกับการรีบอัปเดต มากกว่าจะใช้เป็นเหตุผลให้รอ</p><h3 id="ลงมือวันนี้เลย">ลงมือวันนี้เลย</h3><ol><li>ทำรายการทุกเครื่องและ container ที่รัน Node พร้อมเวอร์ชัน รวมเครื่อง CI, cron job และเครื่องมือภายในที่ไม่มีใครแตะมานาน</li><li>อัปเดต service ที่รับ HTTP/2 หรือ mTLS ตรงที่ Node ก่อน แล้วรีสตาร์ต</li><li>เช็กเวอร์ชันของ process ที่รันอยู่จริง อย่าดูแค่ผลของ node -v ใน&nbsp;shell</li><li>rebuild container ด้วย tag ที่ระบุเวอร์ชันตรง และสั่ง&nbsp;--pull</li><li>ถ้ายังมี Node 20 หรือ 25 ให้เปิด ticket ย้ายวันนี้ ใส่เจ้าของงานกับวันที่ให้ครบ แล้วไล่แก้&nbsp;.nvmrc, engines, CI และ base image ไปพร้อมกัน</li><li>สมัคร mailing list nodejs-sec จะได้รู้ล่วงหน้า รอบนี้โครงการประกาศเตือนตั้งแต่ 2 ธันวาคม หนึ่งสัปดาห์ก่อนปล่อยจริง</li></ol><p>ถ้าทำได้ข้อเดียว เอาข้อแรก ช่องโหว่ที่แก้ไม่ทันส่วนหนึ่งมาจากการไม่รู้ว่ายังมีเครื่องเก่ารันอยู่</p><p>ตอนนี้ production ของคุณอยู่ Node เวอร์ชันไหน และอะไรคือสิ่งที่ขวางการย้ายมากที่สุด native addon, library เก่า หรือไม่มีใครมีเวลา เล่าให้ฟังในคอมเมนต์ได้ครับ โดยเฉพาะใครที่ย้ายจาก 20 ไป 24 มาแล้ว เจออะไรพังบ้าง คนที่กำลังจะย้ายน่าจะได้ประโยชน์มาก</p><h3 id="อ้างอิง">อ้างอิง</h3><h3 id="แหล่งทางการ">แหล่งทางการ</h3><ul><li><a href="https://nodejs.org/en/blog/vulnerability/december-2026-security-releases">Node.js: December 2026 Security&nbsp;Releases</a></li><li><a href="https://nodejs.org/en/blog/release/v26.15.0">Node.js 26.15.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/blog/release/v24.24.0">Node.js 24.24.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/blog/release/v22.24.0">Node.js 22.24.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/about/previous-releases">Node.js: Previous&nbsp;Releases</a></li><li><a href="https://github.com/nodejs/Release">nodejs/Release: ตารางวันหมดอายุ</a></li><li><a href="https://www.cve.org/CVERecord?id=CVE-2026-143941">CVE record: CVE-2026–143941</a></li><li><a href="https://github.com/nodejs/node/commit/1eb6b01fca">nodejs/node commit&nbsp;1eb6b01</a></li><li><a href="https://hub.docker.com/_/node">Docker Hub: node official&nbsp;image</a></li></ul><h3 id="บทวิเคราะห์">บทวิเคราะห์</h3><ul><li><a href="https://computingforgeeks.com/nodejs-cve-2026-143941/">ComputingForGeeks: CVE-2026–143941</a></li><li><a href="https://patchstack.com/articles/nodejs-december-2026-security-release/">Patchstack: Node.js December 2026 Security&nbsp;Release</a></li><li><a href="https://hol.org/blog/cve-2026-143941-nodejs-december-2026-security-releases">HOL: CVE-2026–143941 and the December 2026&nbsp;releases</a></li><li><a href="https://app.opencve.io/cve/CVE-2026-143941">OpenCVE: CVE-2026–143941</a></li><li><a href="https://versions.dev/modernize/node/node-20-to-node-24">versions.dev: Node 20 to Node&nbsp;24</a></li><li><a href="https://www.osseva.io/blog/nodejs-18-20-to-22-24-upgrade">Osseva: Node.js 18/20 to 22/24&nbsp;upgrade</a></li><li><a href="https://micropyramid.com/blog/node-20-end-of-life-upgrade/">MicroPyramid: Node 20 end of life&nbsp;upgrade</a></li><li><a href="https://butlermindhub.com/blogs/nodejs-26-lts-whats-new-upgrade-guide">ButlerMindHub: Node.js 26 LTS upgrade&nbsp;guide</a></li></ul><h3 id="ข่าว">ข่าว</h3><ul><li><a href="https://www.linuxcompatible.org/story/nodejs-security-release-dec-2026-17-cves-patched-in-v26150-v24240-and-v22240">Linuxcompatible: 17 CVEs patched in v26.15.0, v24.24.0 and&nbsp;v22.24.0</a></li><li><a href="https://fosswire.org/news/nodejs-26150-lts-security-release-fixes-17-cves-across-tls-h">FOSSwire: Node.js 26.15.0 LTS security&nbsp;release</a></li></ul>
