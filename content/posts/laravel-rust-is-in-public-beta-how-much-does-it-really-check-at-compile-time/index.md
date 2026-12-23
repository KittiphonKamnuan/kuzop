+++
title = "แพ็กเกจที่ถูกแฮ็กมีแค่ 7% แต่กินยอดดาวน์โหลดเกิน 99%: อ่านข้อมูลมัลแวร์ npm 5,400 ตัวของ Databricks"
description = "สรุปรายงาน Databricks แบบไม่ตัดข้อจำกัดทิ้ง พร้อมวิธีตั้งค่า lockfile, cooldown และ install script ใน npm, pnpm, Yarn, Bun, uv และ pip"
date = 2026-12-23T10:18:48Z
updated = 2026-12-23T10:18:48Z
slug = "laravel-rust-is-in-public-beta-how-much-does-it-really-check-at-compile-time"

[taxonomies]
tags = ["devsecops", "npm", "cybersecurity", "software-supply-chain", "javascript"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B9%81%E0%B8%9E%E0%B9%87%E0%B8%81%E0%B9%80%E0%B8%81%E0%B8%88%E0%B8%97%E0%B8%B5%E0%B9%88%E0%B8%96%E0%B8%B9%E0%B8%81%E0%B9%81%E0%B8%AE%E0%B9%87%E0%B8%81%E0%B8%A1%E0%B8%B5%E0%B9%81%E0%B8%84%E0%B9%88-7-%E0%B9%81%E0%B8%95%E0%B9%88%E0%B8%81%E0%B8%B4%E0%B8%99%E0%B8%A2%E0%B8%AD%E0%B8%94%E0%B8%94%E0%B8%B2%E0%B8%A7%E0%B8%99%E0%B9%8C%E0%B9%82%E0%B8%AB%E0%B8%A5%E0%B8%94%E0%B9%80%E0%B8%81%E0%B8%B4%E0%B8%99-99-%E0%B8%AD%E0%B9%88%E0%B8%B2%E0%B8%99%E0%B8%82%E0%B9%89%E0%B8%AD%E0%B8%A1%E0%B8%B9%E0%B8%A5%E0%B8%A1%E0%B8%B1%E0%B8%A5%E0%B9%81%E0%B8%A7%E0%B8%A3%E0%B9%8C-npm-5-400-%E0%B8%95%E0%B8%B1%E0%B8%A7%E0%B8%82%E0%B8%AD%E0%B8%87-databricks-5220fda08446"
post_id = "5220fda08446"
story_id = "08b58a0c94c7"
twin_slug = "laravel-rust-is-in-public-beta-how-much-does-it-really-check-at-compile-time"
twin_post_id = "08b58a0c94c7"
reading_minutes = 16
word_count = 4542
cover = "img/1_N4M04pummWM2KxsS6hHvvQ.png"
cover_width = 1456
cover_height = 730
cover_alt = ""

[[extra.headings]]
id = "สรุปสั้นสำหรับคนรีบ"
level = 3
text = "สรุปสั้นสำหรับคนรีบ"

[[extra.headings]]
id = "รายงานของ-databricks-บอกอะไร"
level = 3
text = "รายงานของ Databricks บอกอะไร"

[[extra.headings]]
id = "ข้อมูลชุดนี้มาจากไหน"
level = 3
text = "ข้อมูลชุดนี้มาจากไหน"

[[extra.headings]]
id = "7-กับ-99"
level = 3
text = "7% กับ 99%"

[[extra.headings]]
id = "แพ็กเกจที่ถูกยึดมีหน้าตาแบบไหน"
level = 3
text = "แพ็กเกจที่ถูกยึดมีหน้าตาแบบไหน"

[[extra.headings]]
id = "trusted-publishing-ไม่ได้แปลว่าปลอดภัย"
level = 3
text = "trusted publishing ไม่ได้แปลว่าปลอดภัย"

[[extra.headings]]
id = "เหตุการณ์จริงในรอบปีที่ผ่านมา"
level = 3
text = "เหตุการณ์จริงในรอบปีที่ผ่านมา"

[[extra.headings]]
id = "ข้อจำกัดของข้อมูลที่ควรรู้ก่อนเอาไปอ้าง"
level = 3
text = "ข้อจำกัดของข้อมูลที่ควรรู้ก่อนเอาไปอ้าง"

[[extra.headings]]
id = "ตัวเลขไหนบริษัทประกาศเอง"
level = 3
text = "ตัวเลขไหนบริษัทประกาศเอง"

[[extra.headings]]
id = "ตัวเลข-99-วัดอะไร"
level = 3
text = "ตัวเลข 99% วัดอะไร"

[[extra.headings]]
id = "ตัวเลขไหนมาจากการทดสอบอิสระ"
level = 3
text = "ตัวเลขไหนมาจากการทดสอบอิสระ"

[[extra.headings]]
id = "ตัวเลขของแต่ละเหตุการณ์ต่างกันตามคนนับ"
level = 3
text = "ตัวเลขของแต่ละเหตุการณ์ต่างกันตามคนนับ"

[[extra.headings]]
id = "ทำไมการรอสักไม่กี่วันถึงได้ผล"
level = 3
text = "ทำไมการรอสักไม่กี่วันถึงได้ผล"

[[extra.headings]]
id = "ตั้งค่าจริงในแต่ละเครื่องมือ"
level = 3
text = "ตั้งค่าจริงในแต่ละเครื่องมือ"

[[extra.headings]]
id = "npm"
level = 3
text = "npm"

[[extra.headings]]
id = "pnpm"
level = 3
text = "pnpm"

[[extra.headings]]
id = "yarn-berry-และ-bun"
level = 3
text = "Yarn Berry และ Bun"

[[extra.headings]]
id = "python-uv-pip-และ-poetry"
level = 3
text = "Python: uv, pip และ Poetry"

[[extra.headings]]
id = "บอทอัปเดต-dependabot-และ-renovate"
level = 3
text = "บอทอัปเดต: Dependabot และ Renovate"

[[extra.headings]]
id = "กับดักที่ทำให้ตั้งแล้วก็ยังหลุด"
level = 3
text = "กับดักที่ทำให้ตั้งแล้วก็ยังหลุด"

[[extra.headings]]
id = "เรื่องหน่วยและการตั้งค่า"
level = 3
text = "เรื่องหน่วยและการตั้งค่า"

[[extra.headings]]
id = "เรื่องขอบเขตของการป้องกัน"
level = 3
text = "เรื่องขอบเขตของการป้องกัน"

[[extra.headings]]
id = "เรื่อง-trade-off"
level = 3
text = "เรื่อง trade-off"

[[extra.headings]]
id = "databricks-แนะนำอะไรบ้าง"
level = 3
text = "Databricks แนะนำอะไรบ้าง"

[[extra.headings]]
id = "เช็กลิสต์ที่เริ่มได้ภายในสัปดาห์นี้"
level = 3
text = "เช็กลิสต์ที่เริ่มได้ภายในสัปดาห์นี้"

[[extra.headings]]
id = "สำหรับทุกโปรเจกต์"
level = 3
text = "สำหรับทุกโปรเจกต์"

[[extra.headings]]
id = "สำหรับคนรีวิวโค้ด"
level = 3
text = "สำหรับคนรีวิวโค้ด"

[[extra.headings]]
id = "สำหรับทีม-platform-และองค์กร"
level = 3
text = "สำหรับทีม platform และองค์กร"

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
id = "1*N4M04pummWM2KxsS6hHvvQ"
file = "1_N4M04pummWM2KxsS6hHvvQ.png"
src = "img/1_N4M04pummWM2KxsS6hHvvQ.png"
width = 1456
height = 730
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*N4M04pummWM2KxsS6hHvvQ.png"

[[extra.images]]
id = "1*nSH3JkdH_FfnuCzY8bR4rQ"
file = "1_nSH3JkdH_FfnuCzY8bR4rQ.png"
src = "img/1_nSH3JkdH_FfnuCzY8bR4rQ.png"
width = 1024
height = 642
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*nSH3JkdH_FfnuCzY8bR4rQ.png"

[[extra.images]]
id = "1*bycTo6OAATTjQrpqpIA2Rg"
file = "1_bycTo6OAATTjQrpqpIA2Rg.png"
src = "img/1_bycTo6OAATTjQrpqpIA2Rg.png"
width = 1024
height = 728
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*bycTo6OAATTjQrpqpIA2Rg.png"

[[extra.images]]
id = "1*rv5cGrISWHmbEfYuclAbdw"
file = "1_rv5cGrISWHmbEfYuclAbdw.png"
src = "img/1_rv5cGrISWHmbEfYuclAbdw.png"
width = 1024
height = 523
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*rv5cGrISWHmbEfYuclAbdw.png"

[[extra.images]]
id = "1*uy2wGoqPInxNHt8C4cjPPg"
file = "1_uy2wGoqPInxNHt8C4cjPPg.png"
src = "img/1_uy2wGoqPInxNHt8C4cjPPg.png"
width = 1024
height = 689
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*uy2wGoqPInxNHt8C4cjPPg.png"

[[extra.images]]
id = "1*KbLblKs9D0rHz7qtXGFe8A"
file = "1_KbLblKs9D0rHz7qtXGFe8A.png"
src = "img/1_KbLblKs9D0rHz7qtXGFe8A.png"
width = 1024
height = 597
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*KbLblKs9D0rHz7qtXGFe8A.png"

[[extra.images]]
id = "1*QNrRWbEMOjQepnzL2dY8Sg"
file = "1_QNrRWbEMOjQepnzL2dY8Sg.png"
src = "img/1_QNrRWbEMOjQepnzL2dY8Sg.png"
width = 1024
height = 735
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*QNrRWbEMOjQepnzL2dY8Sg.png"
+++

<figure><img src="img/1_N4M04pummWM2KxsS6hHvvQ.png" alt="" width="1456" height="730"></figure><p>เวลา 07:21 น. ของวันที่ 31 มีนาคม 2026 ตามเวลาไทย มีคนใช้บัญชีของ maintainer ที่ถูกยึดไปปล่อย axios เวอร์ชัน 1.14.1 และ 0.30.4 ขึ้น npm ทั้งสองเวอร์ชันดึง dependency ตัวหนึ่งที่ฝัง RAT (remote access trojan) ติดมาด้วย กว่า npm จะถอดออกก็ราว 10:15 น. รวมแล้วเวอร์ชันอันตรายอยู่บน registry ประมาณ 2 ชั่วโมง 54&nbsp;นาที</p><p>เกือบสามชั่วโมงอาจฟังดูไม่นาน แต่ลองนึกถึงโปรเจกต์ที่เขียนไว้ใน package.json ว่า "axios": "^1.14.0" ซึ่งเป็นรูปแบบที่เห็นกันทั่วไป ใครก็ตามที่รัน install ใหม่ในช่วงนั้นโดยไม่มี lockfile คุมอยู่ จะได้ 1.14.1 มาเองโดยอัตโนมัติ ไม่ต้องพิมพ์ชื่อแพ็กเกจผิด ไม่ต้องหลงไปติดตั้งของแปลกหน้า แค่ใช้ library ที่คนทั้งโลกใช้อยู่แล้วก็โดนได้</p><p>เหตุการณ์ของ axios ไม่ได้เป็นกรณีพิเศษ ปลายเดือนพฤศจิกายน 2026 ทีม Threat Research ของ Databricks ปล่อยรายงานชื่อ “What 5,400 Malicious npm Packages Reveal about Software Supply Chain Risk in 2026” ที่ใส่ตัวเลขให้กับสิ่งที่หลายคนพอจะรู้สึกได้อยู่แล้ว คือ <strong>แพ็กเกจจริงที่ถูกยึดมีสัดส่วนแค่ 7% ของแพ็กเกจอันตรายทั้งหมด แต่คิดเป็นกว่า 99% ของยอดดาวน์โหลดที่บันทึกได้</strong></p><p>บทความนี้จะสรุปว่ารายงานพูดอะไร ตัวเลขแต่ละตัวมาจากไหนและมีข้อจำกัดอะไรบ้าง เหตุการณ์จริงในรอบปีที่ผ่านมาเป็นอย่างไร แล้วจบด้วยวิธีตั้งค่าที่เอาไปใช้ในโปรเจกต์ได้เลย</p><h3 id="สรุปสั้นสำหรับคนรีบ">สรุปสั้นสำหรับคนรีบ</h3><ul><li>Databricks วิเคราะห์แพ็กเกจอันตรายบน npm ที่ยืนยันแล้วราว 5,400 รายการ (นับเป็นเวอร์ชัน) ช่วงธันวาคม 2025 ถึงตุลาคม 2026 ข้อมูลชุดนี้เป็น <strong>npm อย่างเดียว</strong> ไม่ได้ครอบคลุม PyPI หรือ ecosystem อื่น</li><li>แพ็กเกจที่ผู้โจมตีสร้างขึ้นเอง (เช่น typosquat) มีถึง 89% แต่ได้ยอดดาวน์โหลดรวมกันแค่ 0.2% ส่วนแพ็กเกจจริงที่ถูกยึดมี 7% แต่กินยอดดาวน์โหลดกว่า 99%</li><li>ตัวเลข 99% มาจาก snapshot ยอดดาวน์โหลดรายเดือน และแพ็กเกจ 10 ตัวที่ถูกดาวน์โหลดมากที่สุดก็คิดเป็นสัดส่วนเกือบทั้งหมดแล้ว มันจึงบอกระดับการเปิดรับความเสี่ยง ไม่ได้บอกว่ามีเครื่องติดมัลแวร์จริงกี่เครื่อง</li><li>ข้อสรุปที่ว่า “เลือกใช้แต่แพ็กเกจดังไม่พอ” เป็นการตีความที่สมเหตุสมผลจากข้อมูล แต่ Databricks ไม่ได้เขียนประโยคนี้ไว้ตรง ๆ</li><li>มัลแวร์ในแพ็กเกจดังมักถูกจับได้เร็ว (หลายชั่วโมงถึงไม่กี่วัน) การใช้ lockfile คู่กับ cooldown หรือการรอให้เวอร์ชันใหม่มีอายุสักระยะก่อนติดตั้ง จึงตัดความเสี่ยงส่วนใหญ่ได้</li><li>แต่สองอย่างนี้ยังไม่ครบ ควรปิด install script จำกัด credential ใน CI คุม egress และมีช่องทางยกเว้นสำหรับแพตช์ความปลอดภัยด่วน</li><li>ข้อควรระวังเรื่องหน่วย: npm ตั้ง cooldown เป็นวัน pnpm กับ Yarn เป็นนาที ส่วน Bun เป็นวินาที ถ้าคัดลอกค่าข้ามเครื่องมือโดยไม่ดูหน่วยจะได้ผลผิดไปไกลมาก</li></ul><h3 id="รายงานของ-databricks-บอกอะไร">รายงานของ Databricks บอกอะไร</h3><h3 id="ข้อมูลชุดนี้มาจากไหน">ข้อมูลชุดนี้มาจากไหน</h3><p>Databricks มีสแกนเนอร์ภายในที่คอยตรวจ publish event บน npm ทุกวัน ในโพสต์เชิงวิศวกรรมที่ออกตามมาเมื่อ 8 ธันวาคม 2026 ทีมระบุว่าสแกนเนอร์ตัวเดิมตรวจราว 20,000 แพ็กเกจต่อวัน แล้วคัดเหลือรายการที่น่าสงสัยราว 20&nbsp;รายการ</p><p>สำหรับรายงานฉบับนี้ ทีมเลือกเฉพาะแพ็กเกจที่มีแหล่งยืนยันอิสระอย่างน้อยหนึ่งแหล่ง เช่น public advisory, รายงานของ vendor ความปลอดภัย, การถอดแพ็กเกจของ npm หรือการรีวิวโดย analyst ผลที่ได้คือแพ็กเกจอันตรายที่ยืนยันแล้วราว 5,400 รายการ ในช่วงธันวาคม 2025 ถึงตุลาคม 2026 และตรวจสถานะบน registry ครั้งสุดท้ายวันที่ 6 พฤศจิกายน 2026</p><p>มีสองจุดที่ควรรู้ตั้งแต่ต้น ข้อแรก หน่วยที่นับคือ <strong>เวอร์ชัน</strong> ไม่ใช่ชื่อแพ็กเกจ ถ้าแพ็กเกจหนึ่งถูกปล่อยเวอร์ชันอันตรายออกมาสามเวอร์ชันก็นับเป็นสาม ข้อสอง ข้อมูลเป็นของ npm ล้วน ถ้าจะเอาไปพูดถึงโอเพนซอร์สทั้งหมดต้องระวัง แม้เหตุการณ์จริงบางครั้งจะลามไปถึง PyPI ด้วยก็ตาม</p><h3 id="7-กับ-99">7% กับ&nbsp;99%</h3><p>รายงานแบ่งแพ็กเกจอันตรายออกเป็นกลุ่มใหญ่สองกลุ่ม</p><ul><li><strong>แพ็กเกจที่ผู้โจมตีสร้างขึ้นเอง</strong> 89% ของทั้งหมด กลุ่มนี้คือพวกชื่อคล้ายแพ็กเกจดัง ชื่อที่ตั้งมาหลอก dependency confusion หรือแพ็กเกจที่เปิดบัญชีใหม่มาปล่อยมัลแวร์โดยตรง ได้ยอดดาวน์โหลดรวมแค่ 0.2%</li><li><strong>แพ็กเกจจริงที่ถูกยึด</strong> 7% ของทั้งหมด คือแพ็กเกจที่มีคนใช้อยู่จริง แต่บัญชี maintainer หรือ pipeline ถูกยึดแล้วถูกใช้ปล่อยเวอร์ชันอันตราย กลุ่มนี้คิดเป็นกว่า 99% ของยอดดาวน์โหลดที่บันทึกได้</li><li>อีกราว 4% รายงานไม่ได้อธิบายไว้ในเนื้อความ น่าจะอยู่ในกราฟแยกประเภทรายเดือนของรายงาน</li></ul><p>รายงานยังระบุว่าแพ็กเกจ 10 ตัวที่ถูกดาวน์โหลดมากที่สุดในชุดข้อมูลนี้คิดเป็นกว่า 99% ของยอดดาวน์โหลด และทั้ง 10 ตัวเป็นแพ็กเกจจริงที่ถูกยึด</p><figure><img src="img/1_nSH3JkdH_FfnuCzY8bR4rQ.png" alt="" width="1024" height="642"></figure><p>ภาพที่ได้จึงตรงข้ามกับสิ่งที่หลายทีมใช้เป็นกฎประจำ ทีมจำนวนมากระวัง typosquat กันดี ดูชื่อแพ็กเกจให้ละเอียด ดูจำนวนดาวน์โหลด ดูดาวบน GitHub แล้วค่อยเลือก วิธีนี้ยังมีประโยชน์ เพราะกันกลุ่ม 89% ได้ แต่กลุ่มที่สร้างความเสียหายในวงกว้างจริง ๆ กลับเป็นแพ็กเกจที่ผ่านเกณฑ์พวกนี้ทุกข้อ</p><p>ตรงนี้ต้องแยกให้ชัดว่า ประโยค “การเลือกแต่แพ็กเกจดังจึงไม่พอ” เป็นการตีความต่อจากข้อมูล ซึ่งผมคิดว่าสมเหตุสมผล แต่ Databricks ไม่ได้เขียนประโยคนี้ไว้ในรายงาน</p><h3 id="แพ็กเกจที่ถูกยึดมีหน้าตาแบบไหน">แพ็กเกจที่ถูกยึดมีหน้าตาแบบไหน</h3><p>ส่วนที่มีประโยชน์ที่สุดของรายงานสำหรับคนทำงานจริง คือสัญญาณที่ใช้แยกแพ็กเกจที่ถูกยึดออกจากเวอร์ชันปกติ</p><ul><li>78% ของเวอร์ชันที่ถูกยึดมีการเพิ่มหรือแก้ lifecycle script (เช่น preinstall, postinstall) เทียบกับแค่ 4% ในแพ็กเกจที่ผู้โจมตีสร้างเอง พูดง่าย ๆ คือ ถ้าแพ็กเกจที่ไม่เคยมี install script จู่ ๆ ก็มีขึ้นมาในเวอร์ชันใหม่ นั่นเป็นสัญญาณที่ควรหยุดดู</li><li>มีแค่ 23% ที่มีการเปลี่ยน maintainer หรือ publisher ส่วนใหญ่จึงถูกปล่อยผ่านบัญชีเดิมโดยไม่มีการเปลี่ยนเจ้าของ ใครที่เฝ้าดูแค่การเปลี่ยนเจ้าของจะพลาดเกือบทั้งหมด</li><li>54% ของแพ็กเกจอันตรายประกาศ lifecycle script อีกส่วนรันโค้ดตอนถูก import หรือถูกเรียกใช้ การปิด install script อย่างเดียวจึงกันได้ราวครึ่งเดียว</li><li>38% ติดต่อกับบริการที่ถูกกฎหมาย เช่น Cloudflare, Vercel, GitHub หรือ Telegram การบล็อกโดยดูชื่อเสียงของโดเมนจึงไม่ค่อยได้ผล</li></ul><h3 id="trusted-publishing-ไม่ได้แปลว่าปลอดภัย">trusted publishing ไม่ได้แปลว่าปลอดภัย</h3><p>ตัวเลขที่น่าสนใจอีกตัวคือ 85% ของแพ็กเกจอันตรายที่ปล่อยผ่าน trusted publishing (การ publish จาก CI ด้วย OIDC แทนการใช้ token) เป็นแพ็กเกจจริงที่ถูกยึด เหตุผลคือหลังจาก npm เพิกถอน classic token เมื่อ 9 ธันวาคม 2025 ผู้โจมตีก็ย้ายเป้าไปที่ CI pipeline แทน ถ้ายึด pipeline ได้ เวอร์ชันที่ปล่อยออกมาจะมีหลักฐาน provenance ครบถ้วนเหมือนของจริงทุกอย่าง</p><p>Databricks สรุปเรื่องนี้ไว้สั้น ๆ ว่า “Treat trusted publishing as provenance, not assurance” ความหมายคือ provenance บอกได้ว่าแพ็กเกจถูก build มาจากไหน แต่ไม่ได้บอกว่าสิ่งที่ build ออกมาปลอดภัย</p><h3 id="เหตุการณ์จริงในรอบปีที่ผ่านมา">เหตุการณ์จริงในรอบปีที่ผ่านมา</h3><p>ตัวเลขในรายงานจะเห็นภาพชัดขึ้นเมื่อดูเหตุการณ์จริง ทุกกรณีด้านล่างเป็นแพ็กเกจที่มีคนใช้จำนวนมาก และส่วนใหญ่มีหน้าต่างการโจมตีสั้น</p><figure><img src="img/1_bycTo6OAATTjQrpqpIA2Rg.png" alt="" width="1024" height="728"></figure><ul><li><strong>Nx “s1ngularity” (26 สิงหาคม 2025)</strong> token ของโปรเจกต์ถูกขโมยผ่านช่องโหว่ใน GitHub Actions เวอร์ชันอันตรายใช้ postinstall ขโมย credential และยังสั่ง AI CLI ที่ติดตั้งอยู่ในเครื่อง (Claude, Gemini, q) ให้ช่วยค้นหา secret ด้วย GitGuardian นับได้ 2,349 credentials ที่หลุดจาก 1,079&nbsp;ระบบ</li><li><strong>chalk, debug และอีก 16 แพ็กเกจ (8 กันยายน 2025)</strong> maintainer โดน phishing Semgrep รายงานว่าแพ็กเกจกลุ่มนี้มียอดดาวน์โหลดรวมกันราว 2,600 ล้านครั้งต่อสัปดาห์ (debug ราว 357.6 ล้าน chalk ราว 300 ล้าน) แต่หน้าต่างการโจมตีเปิดอยู่แค่ช่วง 13:15–15:30 UTC ของวันนั้น</li><li><strong>Shai-Hulud (กันยายน 2025) และ Shai-Hulud 2.0 (21–24 พฤศจิกายน 2025)</strong> เป็น worm ที่แพร่ตัวเองผ่าน credential ของ maintainer รอบแรกกระทบกว่า 500 แพ็กเกจตามประกาศของ CISA รอบสองกระทบราว 640 แพ็กเกจตามตัวเลขของ SecurityWeek และ 796 แพ็กเกจตามตัวเลขที่อ้างจาก Datadog นอกจากนี้ Wiz ยังพบ repo อันตรายบน GitHub กว่า 25,000 repo จากผู้ใช้ราว 500&nbsp;บัญชี</li><li><strong>axios (31 มีนาคม 2026)</strong> กรณีที่เล่าไว้ตอนต้น เวอร์ชันอันตรายอยู่บน registry ราว 2 ชั่วโมง 54 นาที Microsoft ระบุว่าผู้โจมตีคือกลุ่ม Sapphire Sleet ที่เชื่อมโยงกับเกาหลีเหนือ ส่วน Google ระบุเป็น&nbsp;UNC1069</li><li><strong>TanStack หรือ Mini Shai-Hulud (11 พฤษภาคม 2026)</strong> 84 เวอร์ชันใน 42 แพ็กเกจของ @tanstack ถูกปล่อยจาก pipeline จริงพร้อม SLSA provenance ที่ถูกต้อง (CVE-2026-45321) ผู้โจมตีใช้ pull_request_target, cache poisoning และดึง OIDC token จากหน่วยความจำของ runner จากนั้นลามต่อไปที่ Mistral AI, UiPath และแพ็กเกจบน PyPI</li><li><strong>ChainDrop หรือ keyv (4 สิงหาคม 2026)</strong> worm เริ่มจาก keyv@6.0.0 ที่ปล่อยผ่าน trusted publishing StepSecurity นับได้ 444 แพ็กเกจ รวม 2,212 เวอร์ชัน ภายในเวลาไม่ถึง 4 ชั่วโมง กรณีนี้ตรงกับข้อค้นพบของ Databricks ว่าเหยื่อที่มี exposure สูงสุดในคลื่นเดือนสิงหาคมถูกปล่อยผ่าน trusted publishing</li></ul><p>ถ้าวางทุกกรณีเรียงกันจะเห็นสูตรเดียวกันซ้ำ ๆ คือ <strong>ชื่อที่ทุกคนไว้ใจ + เวอร์ชันใหม่ที่ถูกดึงมาอัตโนมัติจาก semver range + หน้าต่างการโจมตีที่สั้น</strong> ไม่กี่ชั่วโมงถึงไม่กี่วัน</p><p>ข้อสังเกตนี้ตรงกับการวิเคราะห์ของ William Woodruff เมื่อพฤศจิกายน 2025 ที่ดูการโจมตี supply chain ที่เป็นข่าวใหญ่ 10 กรณี แล้วพบว่า 8 กรณีมีหน้าต่างการโจมตีสั้นกว่า 1&nbsp;สัปดาห์</p><h3 id="ข้อจำกัดของข้อมูลที่ควรรู้ก่อนเอาไปอ้าง">ข้อจำกัดของข้อมูลที่ควรรู้ก่อนเอาไปอ้าง</h3><p>ก่อนจะเอาตัวเลขไปใส่สไลด์ในที่ประชุม มีหลายเรื่องที่ควรแยกให้ออกว่าข้อมูลไหนมาจากใคร และวัดอะไรกันแน่</p><h3 id="ตัวเลขไหนบริษัทประกาศเอง">ตัวเลขไหนบริษัทประกาศเอง</h3><ul><li>ตัวเลขหลักทั้งหมด (5,400 / 89% / 7% / 99% / 0.2% และสัญญาณต่าง ๆ ของแพ็กเกจที่ถูกยึด) มาจากสแกนเนอร์และการวิเคราะห์ของ Databricks เอง ยังไม่มีฝ่ายอิสระเอาข้อมูลชุดเดียวกันไปวิเคราะห์ซ้ำ</li><li>สื่อฝรั่งเศส IT SOCIAL (25 พฤศจิกายน 2026) ตั้งข้อสังเกตว่า Databricks ไม่ได้ระบุชื่อแหล่งยืนยันของแต่ละแพ็กเกจ และไม่ได้อธิบายวิธีตรวจจับของตัวเองโดยละเอียด</li><li>ข้อมูลมีอคติตามสิ่งที่สแกนเนอร์จับได้ มัลแวร์ที่สแกนเนอร์มองไม่เห็นและไม่มีใครรายงาน จะไม่อยู่ในชุดข้อมูลนี้</li><li>ในเดือนสิงหาคม 2026 มีแคมเปญ dependency confusion แคมเปญเดียวที่คิดเป็น 78% ของเวอร์ชันที่ยืนยันในเดือนนั้น แคมเปญขนาดใหญ่ไม่กี่แคมเปญจึงดึงสัดส่วนรายเดือนได้มาก</li><li>รายงานบอกว่าเป็นตอนแรกของซีรีส์ แต่จนถึงวันที่ 10 ธันวาคม 2026 ยังไม่มีตอนที่สองเรื่อง emerging threats&nbsp;ออกมา</li></ul><h3 id="ตัวเลข-99-วัดอะไร">ตัวเลข 99%&nbsp;วัดอะไร</h3><ul><li>เป็น “ยอดดาวน์โหลดที่บันทึกได้” จาก snapshot ยอดดาวน์โหลดรายเดือน ณ เวลาที่สแกน ไม่ใช่จำนวนครั้งที่เวอร์ชันอันตรายถูกติดตั้งจริง</li><li>แพ็กเกจแค่ 10 ตัวก็คิดเป็นกว่า 99% แล้ว ถ้าเปลี่ยนช่วงเวลาหรือวิธีนับ เช่น ตัดยอดจาก CI หรือ mirror ออก สัดส่วนอาจเปลี่ยนไป แต่ทิศทางของข้อสรุปน่าจะยังเหมือนเดิม</li><li>ตัวเลขนี้จึงสะท้อนระดับการเปิดรับความเสี่ยง (exposure) ไม่ใช่จำนวนเครื่องที่ติดมัลแวร์</li></ul><h3 id="ตัวเลขไหนมาจากการทดสอบอิสระ">ตัวเลขไหนมาจากการทดสอบอิสระ</h3><ul><li>SafeDep ทดสอบรีลีสอันตรายของแพ็กเกจที่มีประวัติยาว 26 รายการ ในช่วงกุมภาพันธ์ถึงพฤศจิกายน 2026 เพื่อดูว่าใช้เวลานานแค่ไหนกว่าจะถูกตัดสินว่าเป็นมัลแวร์ (รายละเอียดอยู่ในหัวข้อถัดไป)</li><li>การวิเคราะห์หน้าต่างการโจมตีของ William Woodruff เป็นงานแยกต่างหาก ที่ดูจากเหตุการณ์ที่เป็นข่าว ไม่ได้ใช้ข้อมูลของ Databricks</li></ul><h3 id="ตัวเลขของแต่ละเหตุการณ์ต่างกันตามคนนับ">ตัวเลขของแต่ละเหตุการณ์ต่างกันตามคนนับ</h3><p>อย่างกรณี Shai-Hulud 2.0 ตัวเลขแพ็กเกจที่ได้รับผลกระทบมีตั้งแต่ 640 ไปจนถึง 796 ขึ้นอยู่กับว่าอ้างจากใคร ตัวเลขของเหตุการณ์ในบทความนี้จึงควรอ่านเป็นช่วงประมาณ ไม่ใช่ค่าที่ตายตัว</p><h3 id="ทำไมการรอสักไม่กี่วันถึงได้ผล">ทำไมการรอสักไม่กี่วันถึงได้ผล</h3><p>ถ้าแพ็กเกจดังที่ถูกยึดเป็นความเสี่ยงหลัก และเราเลิกใช้แพ็กเกจดังไม่ได้ ทางที่เหลือก็คือการไม่รีบติดตั้งเวอร์ชันที่เพิ่งออก แนวคิดนี้เรียกว่า dependency cooldown หรือ minimum release age คือให้ package manager ไม่ยอมเลือกเวอร์ชันที่อายุน้อยกว่าที่กำหนด</p><figure><img src="img/1_rv5cGrISWHmbEfYuclAbdw.png" alt="" width="1024" height="523"></figure><p>ที่วิธีนี้ได้ผลก็เพราะมัลแวร์ในแพ็กเกจดังมักถูกจับได้เร็วมาก รายงานของ Databricks ระบุว่าเวอร์ชันที่ถูก worm ยึด มักได้ public advisory ภายในไม่กี่ชั่วโมงหลังถูกปล่อย และมีข้อมูลประกอบอีกหลายตัว</p><ul><li>SafeDep: จาก 26 รีลีสอันตรายของแพ็กเกจที่มีประวัติยาว มี 22 รายการถูกตัดสินว่าเป็นมัลแวร์ภายใน 24 ชั่วโมง และ 23 รายการภายใน 48 ชั่วโมง อีก 3 รายการที่เหลือใช้เวลาตั้งแต่ราว 52 ชั่วโมงไปจนถึง 25&nbsp;วัน</li><li>Databricks: advisory ของแพ็กเกจที่ไม่ได้ผูกกับแคมเปญที่มีชื่อออกมาที่ค่ามัธยฐาน 1.7&nbsp;วัน</li><li>Databricks: แพ็กเกจที่เชื่อมโยงกับกลุ่ม DPRK ได้ advisory ที่ค่ามัธยฐาน 4.5 วัน แต่ 10% ใช้เวลาเกิน 2&nbsp;เดือน</li><li>Databricks: npm ถอดแพ็กเกจออกที่ค่ามัธยฐาน 7 วัน โดย 10% ใช้เวลาเกิน 59 วัน และ 16% ของแพ็กเกจที่ผู้โจมตีสร้างยังติดตั้งได้อยู่ ณ เวลาที่วิเคราะห์</li></ul><figure><img src="img/1_uy2wGoqPInxNHt8C4cjPPg.png" alt="" width="1024" height="689"></figure><p>ถ้าเอาตัวเลขเหล่านี้มาวางคู่กับเหตุการณ์จริง axios อยู่บน registry ไม่ถึง 3 ชั่วโมง chalk กับ debug ราว 2 ชั่วโมงกว่า ส่วน ChainDrop ระบาดเสร็จภายใน 4 ชั่วโมง cooldown แค่ 3 วันก็พ้นหน้าต่างของทุกกรณีนี้แล้ว ถ้าตั้งไว้ 7 วันก็ครอบคลุมรีลีสที่ SafeDep ทดสอบได้เกือบทั้งหมด</p><p>แต่สังเกตว่าแพ็กเกจที่ผู้โจมตีสร้างเองบางส่วนอยู่ได้นานเป็นเดือน cooldown จึงเป็นเครื่องมือสำหรับปัญหาแพ็กเกจดังถูกยึดโดยเฉพาะ สำหรับแพ็กเกจปลอมที่ซ่อนตัวนาน ยังต้องใช้วิธีอื่นช่วย</p><h3 id="ตั้งค่าจริงในแต่ละเครื่องมือ">ตั้งค่าจริงในแต่ละเครื่องมือ</h3><p>หลักการมีแค่สองข้อ ข้อแรกคือ CI และ production ต้องติดตั้งจาก lockfile แบบห้ามแก้ (frozen install) ข้อสองคือตั้ง cooldown ไว้ทั้งที่ตัว resolver และที่บอทอัปเดต dependency ส่วนวิธีตั้งค่าในแต่ละเครื่องมือมีรายละเอียดต่างกันพอสมควร</p><h3 id="npm">npm</h3><ul><li>ใน CI ใช้ npm ci แทน npm install คำสั่งนี้จะล้มเหลวถ้า lockfile ไม่ตรงกับ package.json จึงไม่มีการ resolve เวอร์ชันใหม่แบบเงียบ ๆ</li><li>cooldown ตั้งใน&nbsp;.npmrc ด้วย min-release-age=7 หน่วยเป็น<strong>วัน</strong> ใช้ได้ตั้งแต่ npm 11.10.0 และปิดอยู่เป็นค่าเริ่มต้น ถ้าต้องการยกเว้นบางแพ็กเกจใช้ min-release-age-exclude[] (ตั้งแต่&nbsp;11.17)</li><li>npm 12 ซึ่งออกเวอร์ชัน GA เมื่อ 8 กรกฎาคม 2026 ไม่รัน script ของ dependency เป็นค่าเริ่มต้นแล้ว ถ้าแพ็กเกจไหนจำเป็นต้องรัน (เช่น native module) ให้อนุมัติด้วย npm approve-scripts และใน CI ให้ตั้ง strict-allow-scripts=true เพื่อให้ install ล้มเหลวแทนการแค่เตือน</li></ul><pre># .npmrc<br>min-release-age=7</pre><h3 id="pnpm">pnpm</h3><ul><li>ใน CI ใช้ pnpm install --frozen-lockfile ซึ่ง pnpm ใช้เป็นค่าเริ่มต้นเมื่อรันใน CI&nbsp;อยู่แล้ว</li><li>cooldown ตั้งใน pnpm-workspace.yaml ด้วย minimumReleaseAge หน่วยเป็น<strong>นาที</strong> 7 วันคือ 10080 ใน pnpm 11 ค่าเริ่มต้นคือ 1440 (1 วัน) แบบ non-strict</li><li>pnpm บล็อก build script ของ dependency มาตั้งแต่ v10 อนุญาตทีละแพ็กเกจผ่าน allowBuilds</li><li>trustPolicy: no-downgrade ช่วยจับเวอร์ชันที่หลักฐานการ publish อ่อนลงกว่าเวอร์ชันก่อน และตั้งแต่ 11.1.3 blockExoticSubdeps จะตรวจ lockfile ซ้ำกับนโยบายด้วย</li></ul><pre># pnpm-workspace.yaml<br>minimumReleaseAge: 10080<br>trustPolicy: no-downgrade</pre><h3 id="yarn-berry-และ-bun">Yarn Berry และ&nbsp;Bun</h3><ul><li>Yarn: frozen install ใช้ yarn install --immutable ส่วน cooldown ตั้งใน&nbsp;.yarnrc.yml ด้วย npmMinimalAgeGate: 10080 หน่วยเป็นนาที ใช้ได้ตั้งแต่ 4.10</li><li>Bun: frozen install ใช้ bun install --frozen-lockfile ส่วน cooldown ตั้งใน bunfig.toml ด้วย minimumReleaseAge = 604800 หน่วยเป็น<strong>วินาที</strong> ใช้ได้ตั้งแต่ 1.3</li></ul><figure><img src="img/1_KbLblKs9D0rHz7qtXGFe8A.png" alt="" width="1024" height="597"></figure><h3 id="python-uv-pip-และ-poetry">Python: uv, pip และ&nbsp;Poetry</h3><p>แม้ข้อมูลของ Databricks จะเป็น npm ล้วน แต่เหตุการณ์อย่าง Mini Shai-Hulud ก็ลามไปถึง PyPI แล้ว ฝั่ง Python จึงควรตั้งค่าแบบเดียวกัน ข้อนี้เป็นการอนุมานจากเหตุการณ์ที่คล้ายกัน ไม่ได้มาจากข้อมูลในรายงาน</p><ul><li>uv: ใช้ uv sync --locked หรือ --frozen ใน CI ส่วน cooldown ตั้งใน pyproject.toml ด้วย exclude-newer = "7 days" uv รุ่นใหม่รับค่าแบบสัมพัทธ์ได้และเก็บลง uv.lock เป็น P7D ยกเว้นรายแพ็กเกจได้ด้วย exclude-newer-package</li><li>pip: pin เวอร์ชันพร้อม hash แล้วติดตั้งด้วย --require-hashes ส่วน cooldown ใช้ --uploaded-prior-to P7D (pip 26.0 รับได้เฉพาะวันที่ ตั้งแต่ 26.1 รับค่า duration ได้) และ --only-binary&nbsp;:all: ช่วยลดการรันโค้ดตอน build ส่วน pip lock กับ pylock.toml ยังเป็น experimental</li><li>Poetry: ติดตั้งจาก poetry.lock และตั้ง cooldown ด้วย solver.min-release-age (ตั้งแต่&nbsp;2.4)</li></ul><pre># pyproject.toml (uv)<br>[tool.uv]<br>exclude-newer = "7 days"</pre><h3 id="บอทอัปเดต-dependabot-และ-renovate">บอทอัปเดต: Dependabot และ&nbsp;Renovate</h3><ul><li>Dependabot: ตั้งแต่ 14 กรกฎาคม 2026 มี cooldown เริ่มต้น 3 วันโดยไม่ต้องตั้งค่าอะไร ปรับได้ด้วย cooldown: default-days และ security update จะไม่ถูกหน่วง</li><li>Renovate: มี minimumReleaseAge มาตั้งแต่ปี 2019 และตั้งแต่ Renovate 42.0.0 preset config:best-practices จะใส่ security:minimumReleaseAgeNpm (3 วัน) ให้ ตามที่ผู้ดูแล Renovate&nbsp;ระบุ</li><li>กับดักของ Renovate: packageRule ใน preset นี้จะทับค่า minimumReleaseAge ที่ตั้งไว้ระดับ root สำหรับ npm ถ้าตั้งไว้ 7 วันที่ root แล้วใช้ preset นี้ด้วย อาจได้แค่ 3 วันโดยไม่รู้ตัว</li><li>Renovate ยังมี&nbsp;:maintainLockFilesWeekly สำหรับอัปเดต lockfile&nbsp;เป็นรอบ</li></ul><p>ควรตั้งทั้งสองที่ เพราะบอทคุมแค่ PR ที่มันเปิด ส่วน resolver คุมทุกครั้งที่มีคนในทีมรันคำสั่ง install หรือ add แพ็กเกจใหม่</p><h3 id="กับดักที่ทำให้ตั้งแล้วก็ยังหลุด">กับดักที่ทำให้ตั้งแล้วก็ยังหลุด</h3><p>lockfile กับ cooldown ช่วยได้มาก แต่ทั้งคู่มีช่องโหว่ที่ควรรู้ก่อนจะวางใจ</p><h3 id="เรื่องหน่วยและการตั้งค่า">เรื่องหน่วยและการตั้งค่า</h3><ul><li><strong>หน่วยไม่เหมือนกัน</strong> npm นับเป็นวัน pnpm และ Yarn นับเป็นนาที Bun นับเป็นวินาที ถ้าคัดลอกเลข 1440 จาก pnpm ไปใส่ npm จะได้ cooldown 1,440 วัน ถ้าคัดลอกเลขเดียวกันไปใส่ Bun จะได้แค่ 24&nbsp;นาที</li><li><strong>ค่าระดับโปรเจกต์ทับค่าระดับผู้ใช้ได้</strong> ถ้าโปรเจกต์มี&nbsp;.npmrc ที่ตั้ง min-release-age=0 ค่าที่ตั้งไว้ในเครื่องจะไม่มีผล</li><li><strong>npx และ global install ไม่มี lockfile</strong> ทุกครั้งที่รัน npx กับแพ็กเกจที่ไม่ได้ pin เวอร์ชัน ก็คือการดึงเวอร์ชันล่าสุดมารันทันที</li><li><strong>registry หรือ mirror ที่ไม่ส่ง timestamp</strong> จะผ่าน gate ของ pnpm และ Bun ไปได้เลยโดยค่าเริ่มต้น เพราะ minimumReleaseAgeIgnoreMissingTime เป็น&nbsp;true</li></ul><h3 id="เรื่องขอบเขตของการป้องกัน">เรื่องขอบเขตของการป้องกัน</h3><ul><li><strong>cooldown ไม่ช่วยเวอร์ชันที่ล็อกไว้แล้ว</strong> ถ้าเวอร์ชันอันตรายเข้า lockfile ไปก่อน npm ci ก็จะติดตั้งมันซ้ำทุกครั้ง SafeDep ยังพบว่าการติดตั้งจาก tarball URL ที่ resolve ไว้แล้ว ซึ่งรวมถึงการติดตั้งจาก lockfile บางแบบ ข้ามขั้นตอน cooldown ได้ จึงควรสแกน lockfile กับฐานข้อมูลมัลแวร์อยู่เสมอ เช่น ใช้ OSV-Scanner</li><li><strong>ไม่กันมัลแวร์ที่ซ่อนตัวนานกว่าหน้าต่าง</strong> อย่างกรณี xz-utils ที่หน้าต่างเปิดอยู่ราว 5 สัปดาห์ หรือแพ็กเกจสาย DPRK ที่ 10% ได้ advisory ช้ากว่า 2&nbsp;เดือน</li><li><strong>ปิด install script แล้วยังไม่จบ</strong> มัลแวร์ราว 46% รันตอน import ไม่ได้รันตอนติดตั้ง และถ้าใครเคยตั้ง ignore-scripts=true ไว้ ค่านี้จะทับ allowlist ของ npm 12 จนแพ็กเกจที่อนุมัติไว้ก็ไม่ได้รัน</li><li><strong>provenance ไม่ใช่การรับประกัน</strong> TanStack และ keyv มี SLSA attestation ที่ถูกต้องทุกอย่าง trustPolicy: no-downgrade ช่วยจับกรณีที่หลักฐานอ่อนลงอย่าง axios ซึ่งไม่มี OIDC binding แต่จะไม่จับกรณีที่ pipeline&nbsp;ถูกยึด</li></ul><h3 id="เรื่อง-trade-off">เรื่อง trade-off</h3><ul><li><strong>cooldown หน่วงแพตช์ความปลอดภัยไปด้วย</strong> ถ้ามี CVE ร้ายแรงแล้วแพตช์เพิ่งออก การรอ 7 วันอาจแย่กว่า จึงต้องมีช่องทางยกเว้นที่ชัดเจน เช่น npm i --min-release-age=0 pkg@x.y.z หรือใช้ exclude-newer-package ใน uv ส่วน pnpm audit --fix จะเพิ่มเวอร์ชันแพตช์ลง minimumReleaseAgeExclude ให้อัตโนมัติ และ Dependabot กับ Renovate ก็ยกเว้น security update ให้อยู่แล้ว</li><li><strong>ปัญหา free-rider</strong> cooldown ได้ผลเพราะมีคนอื่น (vendor สแกนมัลแวร์และคนที่ติดตั้งก่อน) เป็นด่านแรกที่เจอปัญหา ถ้าทุกคนรอกันหมด ประโยชน์ก็จะลดลงบางส่วน ในวงการจึงมีข้อเสนอให้ registry ทำคิวรอตรวจฝั่งตัวเองแทน</li></ul><h3 id="databricks-แนะนำอะไรบ้าง">Databricks แนะนำอะไรบ้าง</h3><p>คำแนะนำ “ใช้ lockfile และเว้นระยะก่อนอัปเดต” ตรงกับสิ่งที่ Databricks เขียนไว้บางส่วน แต่ในรายงานเป็นแค่ส่วนหนึ่งของชุดมาตรการ 8 ข้อ และน้ำหนักจำนวนมากอยู่ที่การป้องกัน CI กับ credential</p><ul><li><strong>การบล็อก install script กันได้เพียงบางส่วน</strong> ให้ใช้ร่วมกับการบังคับ lockfile integrity และ registry proxy ที่มี allowlist หรือนโยบาย minimum&nbsp;age</li><li><strong>เฝ้าดูการเปลี่ยน lifecycle script</strong> ระหว่างเวอร์ชันของ dependency ที่ใช้อยู่</li><li><strong>จำกัด credential ใน build environment</strong> ให้เป็นแบบอายุสั้นและผูกกับ job</li><li><strong>ถือว่า trusted publishing เป็นหลักฐานที่มา ไม่ใช่การรับประกัน</strong> pin CI actions ไม่ให้ secret เข้าไปใน build ของ PR และตรวจ provenance ตอน&nbsp;publish</li><li><strong>คุม egress แบบ allowlist</strong> แทนการพึ่งชื่อเสียงของโดเมน</li><li><strong>จดทะเบียน org scope บน registry สาธารณะ</strong> และตั้งให้ internal scope resolve จาก registry ภายในเท่านั้น</li><li><strong>ปกป้องไฟล์ config ของ AI assistant และ MCP</strong> เหมือนเป็นที่เก็บ credential</li><li><strong>เตรียมรับการบุกรุกที่ขับเคลื่อนโดย agent อัตโนมัติ</strong></li></ul><p>สองข้อหลังน่าสนใจเป็นพิเศษ กรณี Nx ที่มัลแวร์สั่ง AI CLI ในเครื่องให้ช่วยหา secret แสดงให้เห็นแล้วว่าเครื่องมือ AI ที่นักพัฒนาติดตั้งไว้กลายเป็นทั้งเป้าหมายและเครื่องมือของผู้โจมตีได้</p><figure><img src="img/1_QNrRWbEMOjQepnzL2dY8Sg.png" alt="" width="1024" height="735"></figure><h3 id="เช็กลิสต์ที่เริ่มได้ภายในสัปดาห์นี้">เช็กลิสต์ที่เริ่มได้ภายในสัปดาห์นี้</h3><p>เรียงตามลำดับความสำคัญ ข้อแรก ๆ ใช้เวลาไม่มากและได้ผลเยอะที่สุด</p><h3 id="สำหรับทุกโปรเจกต์">สำหรับทุกโปรเจกต์</h3><ul><li><strong>เปลี่ยนคำสั่งติดตั้งใน CI ให้เป็น frozen install ทั้งหมด</strong> (npm ci, pnpm install --frozen-lockfile, yarn install --immutable, uv sync --locked, pip install --require-hashes) แล้วค้นใน repo ว่ายังมี npm install แบบลอย ๆ หลงอยู่ใน pipeline&nbsp;ไหนบ้าง</li><li><strong>ตั้ง cooldown ทั้งที่ resolver และที่บอท</strong> อย่างน้อย 3 วัน ถ้ารับได้ให้ใช้ 7 วัน commit ไฟล์ config เข้า repo เพื่อให้ทุกคนในทีมใช้ค่าเดียวกัน และเช็กหน่วยของเครื่องมือที่ใช้ทุกครั้ง</li><li><strong>เขียนขั้นตอนยกเว้นสำหรับแพตช์ CVE ไว้เป็นลายลักษณ์อักษร</strong> ใครอนุมัติได้ ใช้คำสั่งอะไร และต้องรีวิวอะไรก่อน จะได้ไม่มีใครปิด cooldown ทั้งโปรเจกต์ตอนรีบ</li><li><strong>อัปเกรดเป็น npm 12 หรือ pnpm 11</strong> ให้ install script ปิดเป็นค่าเริ่มต้น อนุมัติเฉพาะ native module ที่จำเป็นจริง และเปิด strict mode ใน&nbsp;CI</li></ul><h3 id="สำหรับคนรีวิวโค้ด">สำหรับคนรีวิวโค้ด</h3><ul><li><strong>ดู diff ของ lockfile ทุกครั้ง</strong> โดยเฉพาะ lifecycle script ที่เพิ่งเพิ่มเข้ามา ค่า hasInstallScript ที่เปลี่ยนไป การเปลี่ยน publisher และ provenance ที่อ่อนลง สัญญาณเหล่านี้คือสิ่งที่ Databricks พบว่าแยกแพ็กเกจที่ถูกยึดได้ดีที่สุด</li><li><strong>สแกน lockfile กับฐานข้อมูลมัลแวร์เป็นรอบ</strong> เพราะ cooldown ไม่ช่วยเวอร์ชันที่ล็อกไว้แล้ว</li></ul><h3 id="สำหรับทีม-platform-และองค์กร">สำหรับทีม platform และองค์กร</h3><ul><li><strong>ลด blast radius ใน CI</strong> ด้วย credential อายุสั้นที่ผูกกับ job, egress allowlist, pin GitHub Actions ด้วย commit SHA และเลี่ยง pull_request_target กับ cache ที่ใช้ร่วมกับ PR</li><li><strong>จดทะเบียน internal scope</strong> และบังคับให้ resolve จาก registry ภายใน เพื่อปิดช่อง dependency confusion</li><li><strong>ใช้ registry proxy กลาง</strong> ที่บังคับ minimum age และใช้ malware feed แทนการพึ่งให้นักพัฒนาแต่ละคนตั้งค่าเอง</li></ul><p>ตัวเลข 7% กับ 99% ไม่ได้บอกให้เราเลิกใช้แพ็กเกจดัง แต่บอกว่าความไว้ใจที่เรามีให้กับชื่อแพ็กเกจควรเปลี่ยนเป็นความไว้ใจต่อ<strong>เวอร์ชัน</strong>ที่ผ่านการตรวจมาแล้วระยะหนึ่ง ซึ่งตั้งค่าได้ด้วยไฟล์ config ไม่กี่บรรทัด</p><p>ทีมของคุณตั้ง cooldown ไว้กี่วัน และเคยเจอกรณีที่ต้องปิดมันเพื่อรับแพตช์ด่วนไหม หรือใครเจอกับดักการตั้งค่าที่ไม่ได้อยู่ในบทความนี้ มาเล่าในคอมเมนต์กันได้ครับ อยากรู้ว่าแต่ละทีมเลือก trade-off ตรงนี้กันอย่างไร</p><h3 id="อ้างอิง">อ้างอิง</h3><h3 id="แหล่งทางการ">แหล่งทางการ</h3><ul><li><a href="https://www.databricks.com/blog/what-5400-malicious-npm-packages-reveal-about-software-supply-chain-risk-2026">Databricks: What 5,400 Malicious npm Packages Reveal about Software Supply Chain Risk in&nbsp;2026</a></li><li><a href="https://www.databricks.com/blog/sql-supply-chain-scanner-gets-sequel">Databricks: SQL: The Supply Chain Scanner Gets a&nbsp;Sequel</a></li><li><a href="https://blog.github.com/changelog/2026-07-14-dependabot-version-updates-introduce-default-package-cooldown/">GitHub Changelog: Dependabot version updates introduce default package&nbsp;cooldown</a></li><li><a href="https://github.com/pnpm/pnpm/releases/tag/v11.0.0">pnpm v11.0.0 release&nbsp;notes</a></li></ul><h3 id="บทวิเคราะห์">บทวิเคราะห์</h3><ul><li><a href="https://safedep.io/blog/npm-malware-window-databricks-5400-packages">SafeDep: วิเคราะห์หน้าต่างการตรวจจับมัลแวร์ npm จากข้อมูลของ Databricks</a></li><li><a href="https://socket.dev/glossary/dependency-cooldown">Socket: Dependency Cooldown</a></li><li><a href="https://mareksuppa.com/til/package-manager-cooldown-periods/">Marek Šuppa: Package manager cooldown&nbsp;periods</a></li><li><a href="https://cooldowns.dev/">cooldowns.dev</a></li><li><a href="https://gist.github.com/tom-ricci/bade55606ebb7a550598f11e29f1d6b0">รวมการตั้งค่า minimum release age ของ package manager (GitHub&nbsp;Gist)</a></li><li><a href="https://www.devanshuverma.in/blog/minimum-release-age-package-managers-complete-guide">Minimum release age in package managers: complete&nbsp;guide</a></li><li><a href="https://safeguard.sh/resources/blog/pnpm-minimum-release-age-strict-mode-and-excludes">Safeguard: pnpm minimum release age, strict mode and&nbsp;excludes</a></li><li><a href="https://www.stepsecurity.io/blog/supply-chain-security-alert-popular-nx-build-system-package-compromised-with-data-stealing-malware">StepSecurity: Nx build system package compromised</a></li><li><a href="https://blog.gitguardian.com/the-nx-s1ngularity-attack-inside-the-credential-leak/">GitGuardian: The Nx s1ngularity attack, inside the credential leak</a></li><li><a href="https://orca.security/resources/blog/tanstack-npm-supply-chain-worm/">Orca Security: TanStack npm supply chain&nbsp;worm</a></li><li><a href="https://snyk.io/blog/tanstack-npm-packages-compromised/">Snyk: TanStack npm packages compromised</a></li><li><a href="https://www.stepsecurity.io/blog/chaindrop-npm-worm">StepSecurity: ChainDrop npm&nbsp;worm</a></li><li><a href="https://www.endorlabs.com/learn/npm-axios-compromise">Endor Labs: npm axios compromise</a></li></ul><h3 id="ข่าว">ข่าว</h3><ul><li><a href="https://itsocial.fr/cybersecurite/cybersecurite-articles/paquets-npm-malveillants-les-agents-aggravent-le-risque-des-paquets-legitimes-detournes/">IT SOCIAL: Paquets npm malveillants (ภาษาฝรั่งเศส)</a></li><li><a href="https://thehackernews.com/2026/05/mini-shai-hulud-worm-compromises.html">The Hacker News: Mini Shai-Hulud worm</a></li><li><a href="https://www.infoq.com/news/2026/08/npm-12-released/">InfoQ: npm 12&nbsp;released</a></li><li><a href="https://www.itechguides.com/npm-supply-chain-attack-hit-packages-with-more-than-2-billion-weekly-downloads/">Itechguides: npm supply chain attack hit packages with more than 2 billion weekly downloads</a></li></ul>
