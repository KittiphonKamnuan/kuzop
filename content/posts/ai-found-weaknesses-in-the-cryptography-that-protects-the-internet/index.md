+++
title = "AI เจอจุดอ่อนในการเข้ารหัสที่ใช้กันทั้งอินเทอร์เน็ต แต่ไม่ยอมบอกว่าคืออะไร: นักพัฒนาควรทำอะไรตอนนี้"
description = "สองเรื่องที่ถูกเล่าปนกัน ช่องโหว่ที่ hybrid key exchange ปิดให้ไม่ได้ และสิ่งที่ควรเช็กใน TLS, SSH, JWT และไลบรารีที่คุณใช้อยู่"
date = 2026-12-09T09:26:52Z
updated = 2026-12-09T09:26:52Z
slug = "ai-found-weaknesses-in-the-cryptography-that-protects-the-internet"

[taxonomies]
tags = ["cybersecurity", "software-development", "cryptography", "artificial-intelligence", "post-quantum-cryptography"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/ai-%E0%B9%80%E0%B8%88%E0%B8%AD%E0%B8%88%E0%B8%B8%E0%B8%94%E0%B8%AD%E0%B9%88%E0%B8%AD%E0%B8%99%E0%B9%83%E0%B8%99%E0%B8%81%E0%B8%B2%E0%B8%A3%E0%B9%80%E0%B8%82%E0%B9%89%E0%B8%B2%E0%B8%A3%E0%B8%AB%E0%B8%B1%E0%B8%AA%E0%B8%97%E0%B8%B5%E0%B9%88%E0%B9%83%E0%B8%8A%E0%B9%89%E0%B8%81%E0%B8%B1%E0%B8%99%E0%B8%97%E0%B8%B1%E0%B9%89%E0%B8%87%E0%B8%AD%E0%B8%B4%E0%B8%99%E0%B9%80%E0%B8%97%E0%B8%AD%E0%B8%A3%E0%B9%8C%E0%B9%80%E0%B8%99%E0%B9%87%E0%B8%95-%E0%B9%81%E0%B8%95%E0%B9%88%E0%B9%84%E0%B8%A1%E0%B9%88%E0%B8%A2%E0%B8%AD%E0%B8%A1%E0%B8%9A%E0%B8%AD%E0%B8%81%E0%B8%A7%E0%B9%88%E0%B8%B2%E0%B8%84%E0%B8%B7%E0%B8%AD%E0%B8%AD%E0%B8%B0%E0%B9%84%E0%B8%A3-%E0%B8%99%E0%B8%B1%E0%B8%81%E0%B8%9E%E0%B8%B1%E0%B8%92%E0%B8%99%E0%B8%B2%E0%B8%84%E0%B8%A7%E0%B8%A3%E0%B8%97%E0%B8%B3%E0%B8%AD%E0%B8%B0%E0%B9%84%E0%B8%A3%E0%B8%95%E0%B8%AD%E0%B8%99%E0%B8%99%E0%B8%B5%E0%B9%89-1acbc59a2046"
post_id = "1acbc59a2046"
story_id = "64402f763380"
twin_slug = "ai-found-weaknesses-in-the-cryptography-that-protects-the-internet"
twin_post_id = "64402f763380"
reading_minutes = 20
word_count = 5485
cover = "img/1_Rdwehg-QEi_VE7HxbvJzXw.png"
cover_width = 1600
cover_height = 906
cover_alt = "ภาพวาดนามธรรม เส้นโค้งสีส้มมีรอยร้าวเล็ก ๆ อยู่ข้างใต้ พาดเหนือตารางแลตทิซสีเขียวที่มีจุดกระจายอยู่"

[[extra.headings]]
id = "สรุปสำหรับคนรีบ"
level = 3
text = "สรุปสำหรับคนรีบ"

[[extra.headings]]
id = "ไทม์ไลน์-หลายเรื่องเกิดในเวลาไล่เลี่ยกัน"
level = 3
text = "ไทม์ไลน์: หลายเรื่องเกิดในเวลาไล่เลี่ยกัน"

[[extra.headings]]
id = "เรื่องแรก-เปเปอร์-lattice-ของ-anthropic"
level = 3
text = "เรื่องแรก: เปเปอร์ lattice ของ Anthropic"

[[extra.headings]]
id = "เปเปอร์อ้างอะไร"
level = 3
text = "เปเปอร์อ้างอะไร"

[[extra.headings]]
id = "ทำไม-ml-kem-ยังไม่พัง"
level = 3
text = "ทำไม ML-KEM ยังไม่พัง"

[[extra.headings]]
id = "คำถามที่ยังเปิดอยู่"
level = 3
text = "คำถามที่ยังเปิดอยู่"

[[extra.headings]]
id = "เรื่องที่สอง-จุดอ่อนที่ไม่มีใครบอกว่าคืออะไร"
level = 3
text = "เรื่องที่สอง: จุดอ่อนที่ไม่มีใครบอกว่าคืออะไร"

[[extra.headings]]
id = "แถลงการณ์ร่วมพูดอะไรจริง-ๆ"
level = 3
text = "แถลงการณ์ร่วมพูดอะไรจริง ๆ"

[[extra.headings]]
id = "เบาะแสจาก-advisory-ของ-nsa"
level = 3
text = "เบาะแสจาก advisory ของ NSA"

[[extra.headings]]
id = "มุมที่ไม่เห็นด้วย"
level = 3
text = "มุมที่ไม่เห็นด้วย"

[[extra.headings]]
id = "ข่าว-openai-ห้ามพนักงานใช้-ai-กับโจทย์-crypto"
level = 3
text = "ข่าว OpenAI ห้ามพนักงานใช้ AI กับโจทย์ crypto"

[[extra.headings]]
id = "คนในวงการว่าอย่างไร"
level = 3
text = "คนในวงการว่าอย่างไร"

[[extra.headings]]
id = "ไม่บอกวิธีการ-รับผิดชอบหรือขาดความโปร่งใส"
level = 3
text = "ไม่บอกวิธีการ: รับผิดชอบหรือขาดความโปร่งใส"

[[extra.headings]]
id = "ฝั่งที่มองว่าเป็น-responsible-disclosure"
level = 3
text = "ฝั่งที่มองว่าเป็น responsible disclosure"

[[extra.headings]]
id = "ฝั่งที่มองว่าเป็นปัญหาความโปร่งใส"
level = 3
text = "ฝั่งที่มองว่าเป็นปัญหาความโปร่งใส"

[[extra.headings]]
id = "ai-หาบั๊กจริงได้แล้ว-กรณี-edk-ii-และอื่น-ๆ"
level = 3
text = "AI หาบั๊กจริงได้แล้ว: กรณี EDK II และอื่น ๆ"

[[extra.headings]]
id = "cve-2026-97631-บั๊กที่รันก่อน-secure-boot"
level = 3
text = "CVE-2026–97631: บั๊กที่รันก่อน Secure Boot"

[[extra.headings]]
id = "กรณีอื่นที่น่าสนใจ"
level = 3
text = "กรณีอื่นที่น่าสนใจ"

[[extra.headings]]
id = "แล้วมันหมายความว่าอะไรกับงาน-security"
level = 3
text = "แล้วมันหมายความว่าอะไรกับงาน security"

[[extra.headings]]
id = "นักพัฒนาควรทำอะไรตอนนี้"
level = 3
text = "นักพัฒนาควรทำอะไรตอนนี้"

[[extra.headings]]
id = "เข้าใจก่อนว่า-hybrid-ปิดอะไร-และไม่ได้ปิดอะไร"
level = 3
text = "เข้าใจก่อนว่า hybrid ปิดอะไร และไม่ได้ปิดอะไร"

[[extra.headings]]
id = "tls"
level = 3
text = "TLS"

[[extra.headings]]
id = "ssh"
level = 3
text = "SSH"

[[extra.headings]]
id = "jwt"
level = 3
text = "JWT"

[[extra.headings]]
id = "ไลบรารีในแต่ละภาษา"
level = 3
text = "ไลบรารีในแต่ละภาษา"

[[extra.headings]]
id = "firmware-และเครื่อง-server"
level = 3
text = "Firmware และเครื่อง server"

[[extra.headings]]
id = "แผนตามช่วงเวลา"
level = 3
text = "แผนตามช่วงเวลา"

[[extra.headings]]
id = "ข้อจำกัดของข้อมูลในบทความนี้"
level = 3
text = "ข้อจำกัดของข้อมูลในบทความนี้"

[[extra.headings]]
id = "ส่งท้าย"
level = 3
text = "ส่งท้าย"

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
id = "1*Rdwehg-QEi_VE7HxbvJzXw"
file = "1_Rdwehg-QEi_VE7HxbvJzXw.png"
src = "img/1_Rdwehg-QEi_VE7HxbvJzXw.png"
width = 1600
height = 906
alt = "ภาพวาดนามธรรม เส้นโค้งสีส้มมีรอยร้าวเล็ก ๆ อยู่ข้างใต้ พาดเหนือตารางแลตทิซสีเขียวที่มีจุดกระจายอยู่"
original_url = "https://cdn-images-1.medium.com/max/1024/1*Rdwehg-QEi_VE7HxbvJzXw.png"

[[extra.images]]
id = "1*h6BEW58rzhMTi5d0CLGHVQ"
file = "1_h6BEW58rzhMTi5d0CLGHVQ.png"
src = "img/1_h6BEW58rzhMTi5d0CLGHVQ.png"
width = 1024
height = 577
alt = "ไทม์ไลน์ ต.ค.-ธ.ค. 2026: 22 ต.ค. advisory ของ CVE-2026-97631, 12 พ.ย. บันทึกภายใน OpenAI, 30 พ.ย. เปเปอร์ lattice 4 ฉบับของ Anthropic, 1-3 ธ.ค. ท่าทีของ Cloudflare, Trail of Bits, NSA และ NIST, 5 ธ.ค. แถลงการณ์ร่วม"
original_url = "https://cdn-images-1.medium.com/max/1024/1*h6BEW58rzhMTi5d0CLGHVQ.png"

[[extra.images]]
id = "1*YYqEmfLYOmoECDrvu6410A"
file = "1_YYqEmfLYOmoECDrvu6410A.png"
src = "img/1_YYqEmfLYOmoECDrvu6410A.png"
width = 1024
height = 575
alt = "เทียบสองเรื่องที่ไม่เกี่ยวกัน: เปเปอร์ lattice วันที่ 30 พ.ย. เปิดเผยและไม่ได้ทำให้ ML-KEM กับ ML-DSA พัง ส่วนจุดอ่อนที่แถลงวันที่ 5 ธ.ค. ไม่เปิดเผยวิธีและไม่ระบุอัลกอริทึม"
original_url = "https://cdn-images-1.medium.com/max/1024/1*YYqEmfLYOmoECDrvu6410A.png"

[[extra.images]]
id = "1*xvG_PMiPejBsRdfPYPMrVg"
file = "1_xvG_PMiPejBsRdfPYPMrVg.png"
src = "img/1_xvG_PMiPejBsRdfPYPMrVg.png"
width = 1024
height = 576
alt = "ภาพวาดลำแสงสีส้มพุ่งผ่านตารางแลตทิซสีเขียวห้าช่อง แล้วค่อย ๆ จางลงจนแทบมองไม่เห็นในช่องสุดท้าย"
original_url = "https://cdn-images-1.medium.com/max/1024/1*xvG_PMiPejBsRdfPYPMrVg.png"

[[extra.images]]
id = "1*jKjRhLShKH3hNVR5FX823Q"
file = "1_jKjRhLShKH3hNVR5FX823Q.png"
src = "img/1_jKjRhLShKH3hNVR5FX823Q.png"
width = 1024
height = 575
alt = "ตารางผลงาน AI หาช่องโหว่: CVE-2026-97631 คะแนน CVSS 9.5, AWS Project C2 อ้างว่าเจอบั๊ก 800+ ใน 22 โปรเจกต์, DARPA AIxCC เจอ 54 จาก 63, OpenAI Aardvark recall 92% และ 10 CVE, Anthropic กับ Mozilla เจอช่องโหว่ Firefox 22 รายการ"
original_url = "https://cdn-images-1.medium.com/max/1024/1*jKjRhLShKH3hNVR5FX823Q.png"

[[extra.images]]
id = "1*MOq1fEa4S6WAluVqglzjUA"
file = "1_MOq1fEa4S6WAluVqglzjUA.png"
src = "img/1_MOq1fEa4S6WAluVqglzjUA.png"
width = 1024
height = 573
alt = "เทียบสองฝั่ง: hybrid key exchange ปลอดภัยถ้า X25519 หรือ ML-KEM ตัวใดตัวหนึ่งยังแข็งแรง แต่ TLS certificate, JWT, SSH key และ code signing ยังใช้ ECDSA หรือ EdDSA แบบเดิม"
original_url = "https://cdn-images-1.medium.com/max/1024/1*MOq1fEa4S6WAluVqglzjUA.png"

[[extra.images]]
id = "1*DIHatHOzM59lnWigL5gLYA"
file = "1_DIHatHOzM59lnWigL5gLYA.png"
src = "img/1_DIHatHOzM59lnWigL5gLYA.png"
width = 1024
height = 575
alt = "ตารางการรองรับ post-quantum: เปิดเป็นค่าเริ่มต้นใน OpenSSL 3.5.0, Go 1.24, OpenSSH 10.0 และ nginx กับ OpenSSL 3.5+ ต้องเลือกใช้เองใน Node.js 24.7.0, Python cryptography 48.0.0 และ .NET 10 ส่วน JDK 27 เสนอเป็นตัวแรกใน TLS"
original_url = "https://cdn-images-1.medium.com/max/1024/1*DIHatHOzM59lnWigL5gLYA.png"
+++

<figure><img src="img/1_Rdwehg-QEi_VE7HxbvJzXw.png" alt="ภาพวาดนามธรรม เส้นโค้งสีส้มมีรอยร้าวเล็ก ๆ อยู่ข้างใต้ พาดเหนือตารางแลตทิซสีเขียวที่มีจุดกระจายอยู่" width="1600" height="906"></figure><p>วันที่ 5 ธันวาคม 2026 Anthropic กับ OpenAI ซึ่งเป็นคู่แข่งกันตรง ๆ ออกแถลงการณ์ร่วมกันหนึ่งฉบับ ใจความคือโมเดลที่ยังไม่เปิดตัวของทั้งสองบริษัทต่างคนต่างไปเจอจุดอ่อนในคณิตศาสตร์ของการเข้ารหัสบางส่วนที่ปกป้องอินเทอร์เน็ตอยู่ทุกวันนี้ ทั้งคู่รายงานเรื่องนี้กับรัฐบาลสหรัฐฯ ไปแล้ว และเขียนไว้ชัดว่า “not publishing our methods or exact discovery timelines”</p><p>สิ่งที่แถลงการณ์ไม่ได้บอกคือ <strong>อัลกอริทึมไหนโดนบ้าง</strong></p><p>ก่อนหน้านั้นไม่กี่วัน NSA เพิ่งแนะนำให้ย้ายไปใช้ post-quantum cryptography (PQC) “ทันที” ส่วน Anthropic ก็เพิ่งปล่อยเปเปอร์ที่อธิบายวิธีโจมตีด้วยควอนตัมคอมพิวเตอร์ต่อ lattice ซึ่งเป็นคณิตศาสตร์เบื้องหลัง ML-KEM และ ML-DSA มาตรฐาน PQC ของ NIST พอข่าวทั้งหมดนี้ออกมาในสัปดาห์เดียวกัน คนก็เอามาเล่าปนกันจนมั่ว บางคนสรุปว่า AI ทำลาย RSA ได้แล้ว บางคนบอกว่า PQC พัง ซึ่งจากหลักฐานที่มีตอนนี้ ไม่ถูกทั้งคู่</p><p>บทความนี้จะพยายามแยกให้ออกว่าอะไรยืนยันจากแหล่งต้นทางแล้ว อะไรเป็นข่าวที่สื่อรายงาน และอะไรยังเป็นการเดา แล้วปิดท้ายด้วยสิ่งที่นักพัฒนาอย่างเราทำได้เลยกับ TLS, SSH, JWT และไลบรารีในแต่ละภาษา</p><h3 id="สรุปสำหรับคนรีบ">สรุปสำหรับคนรีบ</h3><ul><li><strong>มีสองเรื่องที่ไม่เกี่ยวกัน</strong> เปเปอร์ lattice ของ Anthropic (30 พ.ย.) เป็นงานที่เปิดเผยทั้งหมด ส่วนจุดอ่อนที่ไม่เปิดเผย (แถลงการณ์ 5 ธ.ค.) เป็นอีกเรื่องหนึ่ง แถลงการณ์ร่วมเขียนไว้เองว่าสองเรื่องนี้ไม่เกี่ยวกัน</li><li><strong>ML-KEM และ ML-DSA ยังไม่พัง</strong> CIRG, NIST, Cloudflare และ Trail of Bits ประเมินตรงกันว่าการโจมตีในเปเปอร์ต้องใช้ทรัพยากรมากเกินกว่าจะทำได้จริง ข้อแนะนำคือย้ายไป PQC ต่อ ไม่ต้องหยุด</li><li><strong>ยังไม่มีแหล่งทางการบอกว่าอัลกอริทึมไหนโดน</strong> Financial Times รายงานว่า RSA-2048 ไม่โดน ส่วนผู้เชี่ยวชาญบางคนอ่าน advisory ของ NSA แล้วตีความว่าน่าจะเป็น elliptic curve ขนาด 256 บิต เช่น P-256, X25519, Ed25519 แต่ข้อนี้ยังเป็นการอนุมาน</li><li><strong>AI หาบั๊กจริงได้แล้ว</strong> ตัวอย่างล่าสุดคือ CVE-2026–97631 ช่องโหว่ RCE ใน EDK II PXE driver ที่รันได้ก่อน Secure Boot จะเริ่มตรวจอะไร โมเดลของ Anthropic กับทีมของ Google เจอแยกกัน</li><li><strong>สิ่งที่ทำได้ตอนนี้</strong> เช็กว่า TLS และ SSH ใช้ hybrid key exchange แล้วหรือยัง (หลายตัวเป็น default แล้ว) ทำ inventory การใช้ crypto โดยดูลายเซ็น ECDSA/EdDSA เป็นพิเศษ เพราะ hybrid key exchange ไม่ได้ช่วยส่วนนี้ และออกแบบให้เปลี่ยนอัลกอริทึมได้</li></ul><p>ในบทความนี้ผมแปะป้ายกำกับข้อมูลไว้สามแบบ:</p><ul><li><strong>ยืนยันแล้ว</strong> คือมีในแหล่งต้นทาง เช่น แถลงการณ์ของบริษัท เอกสารของ NIST หรือ CIRG และ security advisory</li><li><strong>สื่อรายงาน</strong> คือมาจากสื่อหรือแหล่งรอง ยังไม่มีการยืนยันจากต้นทาง</li><li><strong>คาดเดา</strong> คือการตีความของผู้เชี่ยวชาญ หรือความเห็นของผมเอง</li></ul><h3 id="ไทม์ไลน์-หลายเรื่องเกิดในเวลาไล่เลี่ยกัน">ไทม์ไลน์: หลายเรื่องเกิดในเวลาไล่เลี่ยกัน</h3><figure><img src="img/1_h6BEW58rzhMTi5d0CLGHVQ.png" alt="ไทม์ไลน์ ต.ค.-ธ.ค. 2026: 22 ต.ค. advisory ของ CVE-2026-97631, 12 พ.ย. บันทึกภายใน OpenAI, 30 พ.ย. เปเปอร์ lattice 4 ฉบับของ Anthropic, 1-3 ธ.ค. ท่าทีของ Cloudflare, Trail of Bits, NSA และ NIST, 5 ธ.ค. แถลงการณ์ร่วม" width="1024" height="577"></figure><ul><li><strong>ต้น ก.ย.</strong> โมเดลวิจัยภายในของ Anthropic เจอบั๊กในโค้ด networking ของ EDK II (สื่อรายงาน อ้างจากโพสต์ของ Anthropic)</li><li><strong>22 ต.ค.</strong> TianoCore ออก advisory GHSA-99cj-7hg9-mp4m สำหรับ CVE-2026–97631 (ยืนยันแล้ว)</li><li><strong>12 พ.ย.</strong> Mark Chen ส่งข้อความภายใน OpenAI ให้หยุดใช้ AI กับโจทย์คณิตศาสตร์ที่ใช้ทำลายการเข้ารหัส (สื่อรายงาน โดย The Information ซึ่งตีพิมพ์เมื่อ 30 พ.ย.)</li><li><strong>16 พ.ย.</strong> Anthropic แชร์ผลงานด้าน lattice ให้สมาชิกบางคนของ CIRG ดูก่อน (ยืนยันแล้ว ตาม statement ของ CIRG)</li><li><strong>28–29 พ.ย.</strong> ข่าวลือว่า “AI ทำลาย RSA-2048 ได้” แพร่ไปทั่ว (สื่อรายงาน)</li><li><strong>30 พ.ย.</strong> Anthropic ปล่อยเปเปอร์ lattice 4 ฉบับพร้อม proof ใน Lean 4, CIRG ออก Initial Assessment ในวันเดียวกัน และ AWS เปิดตัว Project C2 ที่งาน re:Invent (ยืนยันแล้วสำหรับเปเปอร์และ CIRG)</li><li><strong>1 ธ.ค.</strong> Cloudflare ออกบทความ “Post-quantum cryptography is still safe” และ Trail of Bits ออก FAQ (ยืนยันแล้ว)</li><li><strong>2 ธ.ค.</strong> NSA แนะนำให้ย้ายไป PQC ทันทีพร้อม advisory, CISA/ONCD/NSA ออกแถลงการณ์ร่วม, บริษัทเทคหลายแห่งออกแถลงการณ์ร่วม และ UK NCSC ออกแถลงการณ์คู่ขนาน (ยืนยันแล้ว)</li><li><strong>3 ธ.ค.</strong> NIST ออกแถลงการณ์ว่ายังมั่นใจในมาตรฐาน PQC (ยืนยันแล้ว) ส่วน FT รายงานว่า RSA-2048 ไม่โดน และ New York Times รายงานว่า NSA ขอให้ห้องแล็บหยุดวิจัยด้าน crypto (สื่อรายงาน)</li><li><strong>4 ธ.ค.</strong> Shafi Goldwasser เขียนบทความใน Fortune ว่าการชะลองานวิจัยไม่ได้ช่วยกันศัตรู</li><li><strong>5 ธ.ค.</strong> Anthropic และ OpenAI ออกแถลงการณ์ร่วม (ยืนยันแล้ว)</li></ul><p>รายชื่อบริษัทที่ร่วมลงนามแถลงการณ์วันที่ 2 ธ.ค. ยังไม่ตรงกันระหว่างแหล่งข้อมูล หน้าเว็บของ Anthropic ระบุ 9 บริษัท คือ Amazon, Anthropic, Apple, Cloudflare, Google, Meta, Microsoft, OpenAI และ Oracle แต่ข้อความที่ Bruce Schneier ยกมามีแค่ 8 บริษัท ไม่มี Meta อาจเป็นเพราะเพิ่มชื่อทีหลัง แต่ผมยังยืนยันไม่ได้</p><figure><img src="img/1_YYqEmfLYOmoECDrvu6410A.png" alt="เทียบสองเรื่องที่ไม่เกี่ยวกัน: เปเปอร์ lattice วันที่ 30 พ.ย. เปิดเผยและไม่ได้ทำให้ ML-KEM กับ ML-DSA พัง ส่วนจุดอ่อนที่แถลงวันที่ 5 ธ.ค. ไม่เปิดเผยวิธีและไม่ระบุอัลกอริทึม" width="1024" height="575"></figure><h3 id="เรื่องแรก-เปเปอร์-lattice-ของ-anthropic">เรื่องแรก: เปเปอร์ lattice ของ Anthropic</h3><h3 id="เปเปอร์อ้างอะไร">เปเปอร์อ้างอะไร</h3><p>เปเปอร์หลักชื่อ <em>“Galactic quasi-polynomial quantum algorithms for integral and module lattices”</em> ยาว 283 หน้า อยู่ใน GitHub repo <code>anthropics/formal-math</code> ส่วนอีก 3 ฉบับรวมกันยาว 258 หน้า (ยืนยันแล้ว)</p><p>สาระหลักคือเสนอ quantum algorithm ที่รันในเวลาแบบ quasi-polynomial สำหรับปัญหา module lattice บางรูปแบบ ได้แก่ search Module-LWE แบบสุ่มที่มี secret และ error ขนาดเล็ก กับ Module-SIS บน power-of-two cyclotomic rings และมีผลบางส่วนกับ NTRU lattice ด้วย (ยืนยันแล้ว)</p><p>ถ้าไม่ใช่สาย crypto ให้นึกภาพแบบนี้ครับ ความยากของปัญหาแบ่งคร่าว ๆ ได้เป็น polynomial ซึ่งถือว่า “แก้ได้” กับ exponential ซึ่งถือว่า “แก้ไม่ไหว” quasi-polynomial อยู่ตรงกลาง คือเร็วกว่า exponential มาก ในทางทฤษฎีจึงเป็นผลที่ใหญ่ แต่คำว่า galactic ในชื่อเปเปอร์ก็บอกอยู่แล้วว่าตัวเลขจริงมันมหาศาลแค่ไหน</p><p>Anthropic ยังทำ formal proof ด้วย Lean 4 มาด้วย สื่อรายงานว่ามี 132 main theorems และ 190 intermediate statements (สื่อรายงาน) มีข้อสังเกตด้วยว่าตอนปล่อยเปเปอร์ไม่มีโพสต์บนบล็อก anthropic.com ประกอบ (สื่อรายงาน)</p><figure><img src="img/1_xvG_PMiPejBsRdfPYPMrVg.png" alt="ภาพวาดลำแสงสีส้มพุ่งผ่านตารางแลตทิซสีเขียวห้าช่อง แล้วค่อย ๆ จางลงจนแทบมองไม่เห็นในช่องสุดท้าย" width="1024" height="576"></figure><h3 id="ทำไม-ml-kem-ยังไม่พัง">ทำไม ML-KEM ยังไม่พัง</h3><p>CIRG (Cryptography Incident Review Group) สรุปความซับซ้อนของการโจมตีไว้ว่าเป็น npoly(k)·log(n) โดย k คือ module rank และ n คือ ring degree</p><p>อธิบายแบบนักพัฒนา: ML-KEM ใช้ ring degree n = 256 คงที่ แล้วเพิ่มระดับความปลอดภัยด้วยการเพิ่มจำนวน “ชิ้นส่วน” หรือ k แต่ความได้เปรียบของการโจมตีนี้โตตาม n ไม่ได้โตตาม k และยิ่ง k มาก ความได้เปรียบยิ่งลดลงแบบ exponential เพราะฉะนั้นมาตรฐานที่ใช้อยู่ตอนนี้ยังไม่พัง แต่ถ้าวันหน้าจะขยายมาตรฐานด้วยการเพิ่ม n ความปลอดภัยต่อควอนตัมจะเพิ่มช้ากว่าที่เคยเชื่อกัน ผมเลยมองว่านี่เป็นข่าวดีในระยะสั้น แต่เป็นสัญญาณเตือนในระยะยาว</p><p>ส่วนตัวเลขทรัพยากรที่ต้องใช้:</p><ul><li><strong>CIRG</strong> ประเมินว่าแม้จะใช้ quantum operations ถึง 21000 ครั้ง ก็ยังน้อยกว่าต้นทุนจริงมากสำหรับพารามิเตอร์ที่เล็กที่สุด คือ ML-KEM-512 และ ML-DSA-44 ทั้งที่ตั้งสมมติฐานให้เข้าทางผู้โจมตีแล้ว และ CIRG ใช้ AI ช่วยประเมินตัวเลขนี้ด้วย (ยืนยันแล้ว)</li><li><strong>Cloudflare</strong> ระบุว่าต้องใช้ควอนตัมคอมพิวเตอร์ที่มี logical qubit อย่างน้อยหลักพันล้าน และการรันกับพารามิเตอร์จริงต้องใช้ทรัพยากร “more resources than are available in our galaxy” ขณะที่เครื่องปัจจุบันมีอยู่ระดับหลักพัน (ยืนยันแล้ว)</li><li>Gokul Sivasubramanian ชี้ใน NIST pqc-forum ว่า Section 9.6 ของเปเปอร์เองระบุว่า ขั้นตอน Gaussian sampling บางขั้นสำหรับ ML-KEM-512 ต้องทำบน lattice ที่มี rank เกิน 210400 (สื่อรายงาน)</li></ul><p>สิ่งที่เปเปอร์ <strong>ไม่ได้</strong> อ้าง ก็สำคัญพอกัน: ไม่มีการปรับปรุง classical attack ต่อระบบ lattice กระแสหลัก ไม่มี quantum speedup สำหรับ unstructured lattice อย่าง FrodoKEM และเปเปอร์อีก 3 ฉบับกลับช่วยเสริมความมั่นใจใน unstructured lattice ด้วยซ้ำ (ยืนยันแล้ว)</p><h3 id="คำถามที่ยังเปิดอยู่">คำถามที่ยังเปิดอยู่</h3><ul><li>ผลด้าน NTRU lattice จะมีความหมายกับ FN-DSA (Falcon) แค่ไหน Trail of Bits บอกว่าในระดับการวิเคราะห์ความปลอดภัย FN-DSA อาจได้รับผลกระทบ แต่ยังไม่มีการโจมตีจริง (คาดเดา)</li><li>sntrup761 ที่ OpenSSH ใช้อยู่ใช้ ring คนละแบบ ยังไม่มีใครวิเคราะห์ว่าวิธีนี้ใช้ได้หรือไม่ (คาดเดา)</li><li>CIRG เองเขียนไว้ว่า “reasonable to expect that the attack will be improved in the near future” แปลว่าตัวเลขพวกนี้อาจลดลงอีก</li><li>CIRG ยังมีเชิงอรรถพูดถึงงานอีกสายที่เป็น classical attack ซึ่งเร็วกว่า exponential เล็กน้อยต่อ structured lattice โดยอาศัยผลงานของ OpenAI ที่หักล้าง Exponential Time Hypothesis ผมยังไม่ได้ตรวจรายละเอียดของงานนี้</li></ul><h3 id="เรื่องที่สอง-จุดอ่อนที่ไม่มีใครบอกว่าคืออะไร">เรื่องที่สอง: จุดอ่อนที่ไม่มีใครบอกว่าคืออะไร</h3><h3 id="แถลงการณ์ร่วมพูดอะไรจริง-ๆ">แถลงการณ์ร่วมพูดอะไรจริง ๆ</h3><p>ส่วนที่ยืนยันได้จากตัวแถลงการณ์ (ยืนยันแล้ว):</p><ul><li>จุดอ่อนอยู่ในคณิตศาสตร์พื้นฐานของการเข้ารหัสบางส่วนที่ปกป้องอินเทอร์เน็ต และมีอยู่มาตลอด ไม่ใช่บั๊กในโค้ด</li><li>มาตรฐาน PQC ของ NIST ใช้หลักคณิตศาสตร์คนละแบบ จึงไม่มีจุดอ่อนเดียวกัน</li><li>รายงานรัฐบาลสหรัฐฯ แล้ว และจะไม่เผยแพร่วิธีการหรือไทม์ไลน์การค้นพบ</li><li>ไม่เกี่ยวกับเปเปอร์ lattice ของ Anthropic</li><li>ทั้งสองบริษัทจะย้ายระบบของตัวเองไป PQC ให้เสร็จภายในครึ่งแรกของปี 2027 โดยระบบสำคัญจะเสร็จก่อนนั้น</li></ul><p>แถลงการณ์ไม่ได้ระบุชื่ออัลกอริทึมเลยแม้แต่ตัวเดียว</p><h3 id="เบาะแสจาก-advisory-ของ-nsa">เบาะแสจาก advisory ของ&nbsp;NSA</h3><p>advisory ของ NSA ให้หน่วยงานจดรายการอัลกอริทึมที่ไม่อยู่ใน CNSA 2.0/1.0 ตัวอย่างที่ยกมาคือ DSA, elliptic curve ที่ไม่ใช่ P-384 หรือ P-521 สำหรับ ECDH และ ECDSA, EdDSA, Diffie-Hellman group ที่เลิกใช้แล้ว และ pairing-based cryptography ส่วนการใช้ hybrid อนุญาตตาม RFC 10024 (ยืนยันแล้ว)</p><p>แถลงการณ์ร่วมของ CISA/ONCD/NSA บอกว่าการค้นพบนี้ไม่ได้เป็นภัยแบบเฉียบพลันและวงกว้าง แต่ก็ยังเร่งให้ย้ายอยู่ดี (ยืนยันแล้ว)</p><p>จากนั้นก็เป็นเรื่องของการอ่านระหว่างบรรทัด:</p><ul><li><strong>FT</strong> อ้างแหล่งข่าวสองคนว่า RSA-2048 ไม่ได้รับผลกระทบ และอ้าง Ollie Whitehouse CTO ของ UK NCSC ว่ามีการค้นพบจริง เป็นของใหม่ และถูกต้อง (สื่อรายงาน)</li><li><strong>Bruce Schneier</strong> ตีความจากรายการของ NSA ว่าน่าจะเป็นการ break ระบบ elliptic curve แต่แทบแน่ใจว่าไม่ใช่การ break ที่ทำให้ระบบที่ใช้งานอยู่ถูกเจาะได้ ต่อมาเขาเขียนว่าได้ยินจากแหล่งที่น่าเชื่อถือว่า P-256 ถูก broken พร้อมย้ำว่านักเข้ารหัสใช้คำว่า broken หมายถึง “อ่อนกว่าที่คาด” ไม่ได้แปลว่าถอดรหัสได้วันนี้ (คาดเดา)</li><li><strong>Filippo Valsorda</strong> ตีความว่ารายการนี้พาดพิงถึง X25519, Curve25519, Ed25519 และ P-256 และไม่ได้พูดถึง RSA (คาดเดา)</li></ul><h3 id="มุมที่ไม่เห็นด้วย">มุมที่ไม่เห็นด้วย</h3><ul><li>Rob Joyce อดีตผู้อำนวยการ Cybersecurity Directorate ของ NSA บอกว่า ECC ยังแข็งแรงดี และเรื่องนี้เป็นการปลุกให้ลงมือในเชิงยุทธศาสตร์ ไม่ใช่เหตุฉุกเฉินเฉพาะหน้า (สื่อรายงาน)</li><li>Adam Back บอกว่า NSA ไม่ได้สื่อถึงอะไรใหม่เกี่ยวกับ EC 256 บิต และมีคนชี้ว่ารายการแบบนี้เป็นนโยบายเดิมที่ NSA ใช้มาตั้งแต่ปี 2016 (สื่อรายงาน)</li><li>ส่วน symmetric crypto อย่าง AES หรือ SHA ไม่มีแหล่งข้อมูลไหนที่ผมเจอระบุว่าได้รับผลกระทบ</li></ul><p><strong>ความเห็นผม (คาดเดา):</strong> หลักฐานแวดล้อมชี้ไปที่ ECC 256 บิต และน่าจะเป็นการลดระดับความปลอดภัยมากกว่าการถอดรหัสได้จริงวันนี้ แต่นี่ยังเป็นการอนุมาน ไม่ใช่ข้อเท็จจริง ที่ผมคิดว่าควรใช้สมมติฐานนี้วางแผน ก็เพราะ X25519, P-256, Ed25519 และ ECDSA เป็นสิ่งที่นักพัฒนาใช้กันมากที่สุด ถ้าเตรียมรับกรณีนี้ไว้ก็ครอบคลุมความเสี่ยงส่วนใหญ่แล้ว</p><h3 id="ข่าว-openai-ห้ามพนักงานใช้-ai-กับโจทย์-crypto">ข่าว OpenAI ห้ามพนักงานใช้ AI กับโจทย์&nbsp;crypto</h3><p>The Information (Stephanie Palazzolo และ Amir Efrati) รายงานเมื่อ 30 พ.ย. ว่า Mark Chen ส่งข้อความภายในเมื่อ 12 พ.ย. ให้หยุดใช้ AI กับโจทย์คณิตศาสตร์ที่ใช้ทำลายการเข้ารหัส ครอบคลุม integer factorization, discrete log, lattice และ SAT (สื่อรายงาน) ณ ตอนที่ข้อมูลชุดนี้ถูกรวบรวม OpenAI ยังไม่ได้ยืนยันเรื่องนี้ต่อสาธารณะ</p><p>New York Times ก็รายงานว่า NSA ขอให้ห้องแล็บหยุดวิจัยด้านนี้ (สื่อรายงาน) แต่แถลงการณ์ร่วมของ Anthropic และ OpenAI อ้างบทความของ Goldwasser ว่าการชะลองานวิจัยที่ชอบธรรมไม่ได้ช่วยกันศัตรู ซึ่งอ่านได้ว่าทั้งสองบริษัทเลือกทำวิจัยต่อ แต่จำกัดการเข้าถึงผลลัพธ์</p><h3 id="คนในวงการว่าอย่างไร">คนในวงการว่าอย่างไร</h3><ul><li><strong>CIRG</strong> แนะนำให้ย้ายไป PQC ต่อ เลือกระดับความปลอดภัยสูงสุดที่แต่ละแอปรับได้ ใช้ hybrid ที่รวมคณิตศาสตร์ต่างชนิดกัน ออกแบบระบบให้เปลี่ยนอัลกอริทึมได้ และเรียกร้องให้ NIST เร่งทำมาตรฐาน public-key ที่ใช้การออกแบบหลากหลายขึ้น นอกจากนี้ยังขอให้แล็บ AI แชร์ว่าลองอะไรไปบ้าง ระบบไหนทนได้ และใช้ความพยายามไปเท่าไร (ยืนยันแล้ว)</li><li><strong>NIST</strong> บอกว่าประเมินผลงานของ Anthropic แล้ว ยังมั่นใจในมาตรฐาน PQC และจะออก deprecation timeline ฉบับใหม่ที่เข้มขึ้นเร็ว ๆ นี้ (ยืนยันแล้ว)</li><li><strong>Cloudflare</strong> บอกว่า 73% ของ human traffic ที่เข้ามายัง Cloudflare เข้ารหัสแบบ post-quantum แล้ว และ RSA/ECC จะถูกควอนตัมทำลายก่อน lattice (ยืนยันแล้ว) มีรายงานด้วยว่า Cloudflare เลื่อนเป้าหมาย full PQ มาเป็นปี 2027 จากเดิมปี 2029 (สื่อรายงาน)</li><li><strong>Trail of Bits</strong> แนะนำว่าใครที่ deploy ML-KEM, ML-DSA หรือ FN-DSA อยู่ ยังไม่ต้องทำอะไรเพิ่มทันที (ยืนยันแล้ว)</li><li><strong>Bruce Schneier</strong> ตั้งข้อสังเกตว่าอัลกอริทึม PQ ยังค่อนข้างใหม่และถูกศึกษาน้อยกว่ามาก จึงอาจเสี่ยงต่อ cryptanalysis ที่ใช้ AI มากกว่า แต่ก็สรุปว่าเรื่องนี้ดูจริงและสำคัญ และเขียนว่า “The NSA does not make these sorts of statements lightly”</li></ul><p>เสียงวิจารณ์ก็มีไม่น้อย (สื่อรายงานทั้งหมด):</p><ul><li>Ciaran Martin อดีต CEO ของ NCSC วิจารณ์โพสต์แรกของ Matthew Prince CEO ของ Cloudflare ที่บอกให้สมมติว่าอะไรที่ใช้ RSA หรือ elliptic curve ไม่ปลอดภัย ว่าขาดความรับผิดชอบอย่างมาก</li><li>Vitalik Buterin วิจารณ์การโพสต์แบบคลุมเครือ และขอให้แล็บเผยแพร่ผลอย่างเปิดเผย</li><li>Nadim Kobeissi มองว่าเปเปอร์ lattice เป็นงานจริง แต่ถูกนำไปสร้างความตื่นตระหนกเกินเหตุ</li><li>มีอีกกลุ่มที่มองว่าทั้งหมดนี้เป็นการ hype เพื่อเพิ่มมูลค่าบริษัท AI ข้อนี้เป็นความเห็น ไม่มีหลักฐานรองรับ</li></ul><p>อีกเรื่องที่ควรรู้คือที่มาของ CIRG สมาชิก 21 คนทำงาน “in a personal capacity” และ Steve Weis จาก Anthropic ยืนยันว่า CIRG ไม่ใช่กลุ่มของ Anthropic แต่ Scott Aaronson เคยพูดถึงว่าเป็นกลุ่มที่ Anthropic รวบรวมขึ้น (สื่อรายงาน) ผู้อ่านควรรู้ข้อนี้ไว้ประกอบการชั่งน้ำหนัก</p><h3 id="ไม่บอกวิธีการ-รับผิดชอบหรือขาดความโปร่งใส">ไม่บอกวิธีการ: รับผิดชอบหรือขาดความโปร่งใส</h3><h3 id="ฝั่งที่มองว่าเป็น-responsible-disclosure">ฝั่งที่มองว่าเป็น responsible disclosure</h3><ul><li>ทำตามหลัก coordinated disclosure คือแจ้งคนที่แก้ไขได้ก่อน ในกรณีนี้คือรัฐบาลที่ดูแลมาตรฐาน แล้วให้เวลาย้ายระบบก่อนเปิดเผย</li><li>จุดอ่อนในคณิตศาสตร์ต่างจากบั๊กในซอฟต์แวร์ตรงที่ patch ไม่ได้ ทางแก้มีแค่ย้ายอัลกอริทึม ซึ่งใช้เวลาเป็นปี ถ้าเปิดเผยวิธีตอนนี้ก็เหมือนแจก exploit ให้คนที่เก็บข้อมูลเข้ารหัสไว้รอถอดทีหลัง (harvest now, decrypt later)</li><li>การทำวิจัยต่อแต่จำกัดการเข้าถึง ยังดีกว่าหยุดวิจัยไปเลย เพราะแล็บในสหรัฐฯ ไม่ใช่แล็บเดียวในโลก ซึ่งแถลงการณ์ร่วมก็ยอมรับเองว่า “American labs are not the only research labs”</li></ul><h3 id="ฝั่งที่มองว่าเป็นปัญหาความโปร่งใส">ฝั่งที่มองว่าเป็นปัญหาความโปร่งใส</h3><ul><li><strong>ตรวจสอบซ้ำไม่ได้</strong> ความน่าเชื่อถือในวงการ crypto มาจากการให้สาธารณะตรวจสอบ ตามหลัก Kerckhoffs ที่ว่าความปลอดภัยต้องไม่ขึ้นกับการปิดวิธีการเป็นความลับ มีคนเสนอในบล็อกของ Schneier ว่าอย่างน้อยควรแสดง key ที่ถูก break เป็นตัวอย่าง เพื่อพิสูจน์ได้โดยไม่ต้องเปิดวิธี</li><li><strong>ความกังวลแบบ NOBUS (Nobody But Us)</strong> การแจ้งเฉพาะรัฐบาลสหรัฐฯ ทำให้ NSA รู้จุดอ่อนก่อนคนอื่น และประวัติเรื่อง Dual_EC_DRBG ทำให้คนในวงการส่วนหนึ่งไม่ไว้ใจ ขณะที่ประเทศอื่นและผู้ดูแลโปรเจกต์โอเพนซอร์สนอกสหรัฐฯ ต้องตัดสินใจโดยไม่มีข้อมูล</li><li><strong>ข้อมูลไม่เท่ากันทำให้ตื่นตระหนก</strong> พอไม่บอกอะไรเลย คนก็ตีความกันเอง ตัวอย่างชัด ๆ คือข่าวลือเรื่อง RSA ที่สุดท้ายไม่จริง</li><li><strong>ปิดไว้ได้ไม่นาน</strong> Schneier เขียนว่าการสั่งหยุดวิจัยช่วยได้แค่ไม่กี่เดือน จนกว่าโมเดลโอเพนซอร์สจะตามทัน</li></ul><p><strong>ความเห็นผม:</strong> การไม่เปิดเผย “วิธีการ” ระหว่างที่ทุกคนกำลังย้ายระบบยังพอเข้าใจได้ แต่การไม่บอกแม้แต่ชื่ออัลกอริทึมที่โดน ทำให้นักพัฒนาจัดลำดับความสำคัญไม่ได้ และต้องมานั่งเดาจาก advisory ของ NSA แบบที่เห็นกันอยู่ ข้อเสนอของ CIRG ที่ให้แล็บแชร์ว่าลองอะไรไปบ้างและระบบไหนทนได้ภายใต้กรอบเวลาที่ชัด เป็นทางสายกลางที่น่าผลักดัน</p><h3 id="ai-หาบั๊กจริงได้แล้ว-กรณี-edk-ii-และอื่น-ๆ">AI หาบั๊กจริงได้แล้ว: กรณี EDK II และอื่น&nbsp;ๆ</h3><h3 id="cve-2026-97631-บั๊กที่รันก่อน-secure-boot">CVE-2026–97631: บั๊กที่รันก่อน Secure&nbsp;Boot</h3><p>บั๊กนี้อยู่ใน PXE driver ของ EDK II ซึ่งเป็นโค้ด UEFI firmware ที่ใช้กันแพร่หลาย ระหว่างที่เครื่องกำลัง boot ผ่านเครือข่าย (PXE boot) ถ้ามี ICMP error ที่ยาวเกินกำหนดเข้ามา ข้อมูลจะเขียนทับ buffer ขนาด 504 ไบต์ (<code>Mode.IcmpError</code>) ได้ทั้งใน IPv4 และ IPv6 ผลคือผู้โจมตีรันโค้ดได้ก่อนที่ Secure Boot หรือ measured boot จะตรวจสอบส่วนใดของ OS เลย (ยืนยันแล้ว)</p><p>ข้อจำกัดคือผู้โจมตีต้องอยู่ในเครือข่ายและโจมตีได้เฉพาะช่วงที่เครื่องกำลัง PXE boot เท่านั้น</p><ul><li>advisory <strong>GHSA-99cj-7hg9-mp4m</strong> ของ TianoCore ให้คะแนน CVSS 4.0 ที่ 9.5 (Critical) ส่วน Red Hat ให้ 8.8 ตาม CVSS 3.1</li><li>โมเดลของ Anthropic กับทีมของ Google เจอบั๊กเดียวกันแยกกันโดยอิสระ (ยืนยันแล้ว)</li><li>สื่อรายงานว่า Claude เขียน patch, unit test และ detection rule ให้ด้วย และ NetworkPkg ไม่มี maintainer ที่รับผิดชอบโดยตรงมาตั้งแต่กลางปี 2023 (สื่อรายงาน)</li><li>เรื่องอายุบั๊ก Anthropic และ Google บอกว่า 18 ปี คือโค้ดมีมาตั้งแต่ เม.ย. 2008 แต่ The Hacker News ไล่ประวัติโค้ดแล้วรายงานว่า copy loop ที่มีปัญหาถูกเพิ่มเข้ามาใน commit เมื่อ พ.ย. 2010 หรือราว 16 ปี (สื่อรายงาน) ตัวเลข “18 ปี” ที่เห็นในข่าวจึงยังไม่ใช่ข้อสรุปที่ทุกฝ่ายเห็นตรงกัน</li></ul><p>ลำดับการแก้ไขก็น่าสนใจ: AMI เปิด PR ต่อสาธารณะเมื่อ 28 ก.ย. โดยมี CVE ID อยู่ในชื่อ PR ทำให้ต้องเร่งเปิดเผย (สื่อรายงาน) fix ถูก merge เข้า master เมื่อ 15 ต.ค. advisory ออก 22 ต.ค. และ edk2-stable202611 ที่รวม fix ออกเมื่อ 23 พ.ย. (สื่อรายงาน ขณะที่ตัว advisory ยังเขียนว่ายังไม่ได้แพตช์)</p><p>ปัญหาจริงอยู่ที่ขั้นต่อไป CSA อ้างโพสต์ของ Anthropic ว่า จากกรณี UEFI ในอดีต critical fix อาจใช้เวลา 6–12 เดือนหรือนานกว่านั้นกว่าจะถึงเครื่องที่ใช้งานจริง (สื่อรายงาน) Rescana รายงานว่า HPE, Supermicro และ RHEL edk2 มี fix ออกมาแล้ว (สื่อรายงาน)</p><figure><img src="img/1_jKjRhLShKH3hNVR5FX823Q.png" alt="ตารางผลงาน AI หาช่องโหว่: CVE-2026-97631 คะแนน CVSS 9.5, AWS Project C2 อ้างว่าเจอบั๊ก 800+ ใน 22 โปรเจกต์, DARPA AIxCC เจอ 54 จาก 63, OpenAI Aardvark recall 92% และ 10 CVE, Anthropic กับ Mozilla เจอช่องโหว่ Firefox 22 รายการ" width="1024" height="575"></figure><h3 id="กรณีอื่นที่น่าสนใจ">กรณีอื่นที่น่าสนใจ</h3><ul><li><strong>AWS Project C2</strong> เปิดตัวที่ re:Invent เมื่อ 30 พ.ย. 2026 ใช้ LLM ร่วมกับ automated reasoning รวมถึง Lean เน้นบั๊กด้าน concurrency และ TOCTOU AWS อ้างว่าเจอบั๊กมากกว่า 800 ตัวใน 22 โปรเจกต์โอเพนซอร์ส ตอนนี้อยู่ในช่วง gated preview (สื่อรายงาน ตัวเลขมาจาก AWS เอง ยังไม่มีการตรวจสอบอิสระ)</li><li><strong>DARPA AIxCC</strong> (ส.ค. 2025) ระบบที่เข้าแข่งเจอช่องโหว่สังเคราะห์ 54 จาก 63 ตัว แพตช์ได้ 43 ตัว และเจอช่องโหว่จริงอีก 18 ตัว (ยืนยันแล้ว)</li><li><strong>OpenAI Aardvark</strong> ซึ่งภายหลังเปลี่ยนชื่อเป็น Codex Security (มี.ค. 2026) อ้าง recall 92% บน repo ที่ใช้ทดสอบ และได้ CVE 10 ตัว (สื่อรายงาน)</li><li><strong>Anthropic กับ Mozilla</strong> (มี.ค. 2026) Claude Opus 4.6 เจอช่องโหว่ 22 ตัวใน Firefox ภายใน 2 สัปดาห์ (ยืนยันแล้ว จากหน้า security ของ Anthropic)</li><li><strong>ฝั่งผู้โจมตี</strong> Google Threat Intelligence Group รายงานเมื่อ 12 พ.ค. 2026 ว่าพบ zero-day exploit ที่เชื่อว่าพัฒนาด้วย AI ถูกใช้จริงเป็นครั้งแรก (สื่อรายงาน)</li></ul><h3 id="แล้วมันหมายความว่าอะไรกับงาน-security">แล้วมันหมายความว่าอะไรกับงาน security</h3><ul><li><strong>คนอื่นก็เจอได้เหมือนกัน</strong> ทั้งบั๊ก EDK II ที่ Anthropic กับ Google เจอพร้อมกัน และจุดอ่อน crypto ที่สองแล็บเจอแยกกัน ทำให้ต้องสมมติไว้ก่อนว่าฝ่ายตรงข้ามก็หาเจอได้</li><li><strong>คอขวดย้ายที่</strong> จากการหาบั๊ก ไปเป็นการทำให้ patch ไปถึงเครื่องผู้ใช้ โดยเฉพาะ firmware ที่อัปเดตช้ามาก</li><li><strong>ตัวเลขส่วนใหญ่ยังมาจากผู้ขายเอง</strong> เรายังไม่มีข้อมูล false positive rate ที่ตรวจสอบได้อิสระ ก่อนจะเชื่อตัวเลขพวก “เจอบั๊ก 800 ตัว” ควรถามต่อว่าในนั้นเป็นบั๊กจริงกี่ตัว</li></ul><h3 id="นักพัฒนาควรทำอะไรตอนนี้">นักพัฒนาควรทำอะไรตอนนี้</h3><h3 id="เข้าใจก่อนว่า-hybrid-ปิดอะไร-และไม่ได้ปิดอะไร">เข้าใจก่อนว่า hybrid ปิดอะไร และไม่ได้ปิดอะไร</h3><figure><img src="img/1_MOq1fEa4S6WAluVqglzjUA.png" alt="เทียบสองฝั่ง: hybrid key exchange ปลอดภัยถ้า X25519 หรือ ML-KEM ตัวใดตัวหนึ่งยังแข็งแรง แต่ TLS certificate, JWT, SSH key และ code signing ยังใช้ ECDSA หรือ EdDSA แบบเดิม" width="1024" height="573"></figure><p>Hybrid key exchange อย่าง <code>X25519MLKEM768</code> รวม X25519 กับ ML-KEM-768 เข้าด้วยกัน คุณสมบัติสำคัญคือ session key ยังปลอดภัยตราบใดที่ตัวใดตัวหนึ่งยังแข็งแรง ถ้า X25519 อ่อนลงจริง ML-KEM ก็ยังช่วยกันไว้ได้ (ยืนยันแล้ว เป็นคุณสมบัติของการออกแบบ hybrid) และ NSA ก็อนุญาตให้ใช้ตาม RFC 10024 แล้ว</p><p>แต่ hybrid key exchange ไม่ได้ช่วยเรื่อง <strong>ลายเซ็น</strong> certificate, JWT, SSH host key และ code signing ที่ใช้ ECDSA หรือ EdDSA ยังเป็นแบบคลาสสิกทั้งหมด ตรงนี้คือช่องว่างที่หลายคนมองข้าม</p><p>หลักการที่ใช้ได้กับทุก stack:</p><ul><li><strong>เปิด hybrid key exchange ก่อน</strong> เพราะหลายตัวเป็น default แล้ว แค่ต้องเช็กว่า config เก่าไม่ได้ไปปิดมัน</li><li><strong>ทำ inventory</strong> ขั้นแรกในคำแนะนำของ NSA คือหาว่าใช้ cryptography ที่ไหนบ้าง ให้แยกบันทึก key exchange, signature และ certificate ของแต่ละระบบ (หรือทำเป็น CBOM)</li><li><strong>เลือกระดับความปลอดภัยสูงสุดที่รับได้</strong> เช่น ML-KEM-1024 หรือ ML-DSA-87 สำหรับข้อมูลที่ต้องเก็บนาน ตามคำแนะนำของ CIRG</li><li><strong>ออกแบบให้เปลี่ยนอัลกอริทึมได้ (crypto-agility)</strong> อย่า hardcode อัลกอริทึมกระจายไปทั่วโค้ด</li></ul><h3 id="tls">TLS</h3><p>เช็กว่า server ของคุณรองรับ hybrid หรือยัง (ต้องใช้ OpenSSL 3.5 ขึ้นไป):</p><pre>openssl s_client -connect example.com:443 -groups X25519MLKEM768</pre><p>ถ้า handshake สำเร็จ แปลว่า server รองรับ</p><ul><li><strong>nginx</strong> ที่ link กับ OpenSSL 3.5+ จะใช้ X25519MLKEM768 เป็น default ถ้าไม่ได้ตั้ง <code>ssl_ecdh_curve</code> ไว้ แต่ถ้าเคยกำหนดรายการ curve เองโดยไม่มี hybrid ก็เท่ากับปิด PQ ไปโดยไม่รู้ตัว บล็อกของ nginx แนะนำค่านี้:</li></ul><pre>ssl_ecdh_curve ?X25519MLKEM768/X25519:secp384r1:prime256v1;</pre><ul><li><strong>Go</strong> ตั้งแต่ 1.24 ถ้า <code>CurvePreferences</code> เป็น nil จะได้ X25519MLKEM768 เป็น default ข้อควรระวังคือถ้าบรรทัด <code>go</code> ใน go.mod ต่ำกว่า 1.24 จะได้ default แบบเก่า และถ้าจะกำหนด <code>CurvePreferences</code> เอง ต้องใส่ <code>tls.X25519MLKEM768</code> ไว้ด้วย (ปิดได้ด้วย <code>GODEBUG=tlsmlkem=0</code> ถ้าเจอปัญหาความเข้ากันได้)</li><li><strong>อยู่หลัง Cloudflare?</strong> ขาจาก browser ถึง edge มักเป็น PQ แล้ว แต่ขาจาก edge ถึง origin ต้องตรวจเอง</li></ul><h3 id="ssh">SSH</h3><p>OpenSSH 9.9 เพิ่ม <code>mlkem768x25519-sha256</code> และตั้งเป็น default ใน 10.0 (เม.ย. 2025) ส่วน <code>sntrup761x25519-sha512</code> เป็น default มาตั้งแต่ 9.0 และ 10.1 จะขึ้นคำเตือนถ้าการเชื่อมต่อไม่ได้ใช้ PQ key exchange</p><pre># ดูว่า client รองรับ kex อะไรบ้าง<br>ssh -Q kex</pre><pre># ดู kex ที่ใช้จริงตอนเชื่อมต่อ<br>ssh -v user@host</pre><pre># ตั้งลำดับใน ssh_config / sshd_config<br>KexAlgorithms mlkem768x25519-sha256,sntrup761x25519-sha512</pre><p>อย่าลืมว่า host key และ user key ที่เป็น Ed25519 หรือ ECDSA ยังเป็นลายเซ็นคลาสสิกอยู่ การอัปเกรด kex ไม่ได้เปลี่ยนส่วนนี้</p><h3 id="jwt">JWT</h3><ul><li>ทำ inventory ว่าระบบไหนใช้ <code>ES256</code> หรือ <code>EdDSA</code> บ้าง</li><li>ให้ server กำหนด <code>alg</code> ที่ยอมรับแบบ allowlist ไม่เชื่อค่าใน header ของ token และห้ามรับ <code>none</code></li><li>ทำ key rotation ผ่าน JWKS ให้เปลี่ยนอัลกอริทึมได้โดยไม่ต้อง deploy ใหม่</li><li>ใช้ token อายุสั้น</li><li>เตรียมรองรับ ML-DSA ตาม <strong>RFC 9964</strong> (ออกเมื่อ พ.ค. 2026) ซึ่งกำหนด ML-DSA-44/65/87 สำหรับ JWS และ COSE พร้อม key type ใหม่ชื่อ <code>AKP</code></li></ul><p><strong>ความเห็นผม (คาดเดา):</strong> การย้ายจาก ES256 ไป RS256 หรือ PS256 ชั่วคราวมีเหตุผลรองรับอยู่บ้าง เพราะ FT รายงานว่า RSA-2048 ไม่โดน แต่ RSA ก็ยังเสี่ยงต่อควอนตัมคอมพิวเตอร์อยู่ดี จึงควรมองเป็นทางผ่าน ไม่ใช่ปลายทาง</p><h3 id="ไลบรารีในแต่ละภาษา">ไลบรารีในแต่ละภาษา</h3><figure><img src="img/1_DIHatHOzM59lnWigL5gLYA.png" alt="ตารางการรองรับ post-quantum: เปิดเป็นค่าเริ่มต้นใน OpenSSL 3.5.0, Go 1.24, OpenSSH 10.0 และ nginx กับ OpenSSL 3.5+ ต้องเลือกใช้เองใน Node.js 24.7.0, Python cryptography 48.0.0 และ .NET 10 ส่วน JDK 27 เสนอเป็นตัวแรกใน TLS" width="1024" height="575"></figure><ul><li><strong>OpenSSL 3.5.0</strong> (เม.ย. 2025, LTS) รองรับ ML-KEM, ML-DSA, SLH-DSA และ hybrid TLS group โดย client ส่ง keyshare X25519MLKEM768 พร้อม X25519 เป็น default</li><li><strong>Go 1.24</strong> (ก.พ. 2025) มี <code>crypto/mlkem</code> และ X25519MLKEM768 เป็น default ใน crypto/tls</li><li><strong>Node.js</strong> v24.6.0 เพิ่ม ML-DSA และ v24.7.0 (ส.ค. 2025) เพิ่ม ML-KEM ผ่าน <code>crypto.encapsulate()</code> / <code>decapsulate()</code> และ Web Crypto ส่วน SLH-DSA มาใน v24.8.0 ทั้งหมดเป็น API ที่ต้องเรียกใช้เอง ส่วน TLS ขึ้นกับ OpenSSL ที่ bundle มา (ผมยังยืนยันไม่ได้ว่า 24.x รุ่นไหนเริ่มใช้ OpenSSL 3.5)</li><li><strong>Python (pyca/cryptography)</strong> 48.0.0 (พ.ค. 2026) มีโมดูล <code>mlkem</code> และ <code>mldsa</code> ใน wheel ที่ใช้ OpenSSL 3.5+ และ 50.0.0 เพิ่ม ML-DSA ใน X.509 ส่วน <code>ssl</code> ใน stdlib จะได้ hybrid TLS ถ้า link กับ OpenSSL 3.5+ (ข้อนี้ยังไม่ได้ยืนยันจากเอกสารของ python.org)</li><li><strong>.NET 10</strong> (พ.ย. 2025, LTS) มี <code>MLKem</code>, <code>MLDsa</code>, <code>SlhDsa</code> และ <code>CompositeMLDsa</code> แต่ <code>MLDsa</code>, <code>SlhDsa</code> และ <code>CompositeMLDsa</code> ยังติด <code>[Experimental]</code> (SYSLIB5006) ควรแยก abstraction layer ไว้ เผื่อ API เปลี่ยน</li><li><strong>Java</strong> JDK 24 มี API สำหรับ ML-KEM และ ML-DSA ส่วน JDK 27 (ก.ย. 2026) เพิ่ม hybrid TLS 1.3 และเสนอ X25519MLKEM768 เป็นตัวแรกโดย default</li><li><strong>BoringSSL</strong> รองรับ X25519MLKEM768, ML-KEM และ ML-DSA และ Chrome เปิดใช้เป็น default ตั้งแต่ Chrome 131 ส่วนวันที่ไลบรารีตั้งเป็น default ผมมีแค่ข้อมูลจากแหล่งรอง</li></ul><h3 id="firmware-และเครื่อง-server">Firmware และเครื่อง server</h3><ul><li>ปิด PXE ในเครื่องที่ไม่จำเป็นต้องใช้</li><li>แยก provisioning network ออกจากเครือข่ายอื่น</li><li>ติดตาม BIOS/firmware update สำหรับ CVE-2026–97631 จาก vendor ของเครื่องแต่ละราย</li></ul><h3 id="แผนตามช่วงเวลา">แผนตามช่วงเวลา</h3><ul><li><strong>สัปดาห์นี้:</strong> เช็กว่า TLS และ SSH ของคุณใช้ X25519MLKEM768 และ mlkem768x25519-sha256 ได้จริง แล้วแก้ config ที่ hardcode curve ไว้</li><li><strong>ไตรมาสนี้:</strong> ทำ inventory หรือ CBOM แล้วจัดลำดับระบบที่เก็บข้อมูลอายุยาว (เสี่ยง harvest now, decrypt later) กับระบบที่ใช้ลายเซ็น ECC เช่น JWT, mTLS และ firmware/code signing</li><li><strong>ครึ่งแรกของปี 2027:</strong> ใช้กรอบเวลาเดียวกับที่ Anthropic และ OpenAI ประกาศสำหรับระบบของตัวเอง วางแผนนำ ML-DSA มาใช้ในจุดที่ไลบรารีพร้อม และรอดู deprecation timeline ฉบับใหม่ของ NIST</li><li><strong>อย่าถอยกลับไปใช้แต่ระบบคลาสสิก</strong> เพราะกลัวเปเปอร์ lattice CIRG เตือนไว้ว่าการชะลอการย้าย จะทำให้เราพึ่งระบบเดิมที่ถูกทำลายได้ด้วยทรัพยากรควอนตัมน้อยกว่ามากนานขึ้น</li></ul><h3 id="ข้อจำกัดของข้อมูลในบทความนี้">ข้อจำกัดของข้อมูลในบทความนี้</h3><ul><li>ข้อความภายในของ OpenAI เมื่อ 12 พ.ย. มาจาก The Information เพียงแหล่งเดียว</li><li>เรื่องว่าอัลกอริทึมไหนโดน ทั้ง “P-256 ถูก broken” และ “RSA ไม่โดน” มาจากแหล่งข่าวนิรนามหรือการตีความ ไม่มีแหล่งทางการยืนยัน</li><li>เรื่อง NSA ขอให้หยุดวิจัยมาจาก New York Times</li><li>หน้า NVD ของ CVE-2026–97631 ดึงข้อมูลไม่ได้ระหว่างที่ผมรวบรวมข้อมูล รายละเอียดจึงมาจาก GitHub advisory ของ tianocore/edk2 และข้อความที่ส่งต่อไปยัง oss-security</li><li>ข้อมูลที่ยังขัดกัน: อายุบั๊ก EDK II (18 หรือ 16 ปี), คะแนน CVSS (9.5 ตาม CVSS 4.0 หรือ 8.8 ตาม CVSS 3.1) และจำนวนบริษัทที่ลงนามแถลงการณ์ (8 หรือ 9)</li><li>ตัวเลขของ AWS Project C2 และ OpenAI Codex Security เป็นตัวเลขที่บริษัทประกาศเอง ยังไม่มีการตรวจสอบอิสระ ส่วนตัวเลขของ DARPA AIxCC มาจาก DARPA ซึ่งเป็นผู้จัดการแข่งขัน</li><li>เวอร์ชันไลบรารีบางรายการ เช่นวันที่ BoringSSL ตั้ง default และรุ่น OpenSSL ที่ Node.js bundle มา ยังไม่ได้ยืนยันกับเอกสารทางการ ก่อนใช้งานจริงควรเช็ก release notes ของเวอร์ชันที่คุณใช้</li></ul><h3 id="ส่งท้าย">ส่งท้าย</h3><p>ถ้าสรุปให้เหลือประโยคเดียว: <strong>สิ่งที่น่ากังวลจากสัปดาห์นี้ไม่ใช่ PQC แต่เป็น RSA และ ECC ที่เราใช้กันอยู่ทุกวัน</strong> และไม่ว่าสุดท้ายจุดอ่อนที่ไม่เปิดเผยจะเป็นอัลกอริทึมไหน งานที่ต้องทำก็เหมือนเดิม คือเปิด hybrid key exchange, รู้ว่าระบบตัวเองใช้ crypto ตรงไหนบ้าง และทำให้เปลี่ยนอัลกอริทึมได้โดยไม่ต้องรื้อระบบ</p><p>สิ่งที่ทำได้ภายในวันนี้เลยคือรัน <code>ssh -Q kex</code> กับ <code>openssl s_client</code> ใส่ server ของตัวเอง ใช้เวลาไม่กี่นาที แต่จะรู้ทันทีว่าระบบเราอยู่ตรงไหน</p><p>อยากรู้ว่าของคุณเป็นยังไงบ้างครับ ลองรันแล้วเจอ hybrid kex หรือยัง ทีมคุณเริ่มทำ inventory crypto กันหรือยัง แล้วคิดยังไงกับการที่ Anthropic และ OpenAI เลือกไม่เปิดเผยวิธีการ เล่าไว้ในคอมเมนต์ได้เลยครับ</p><h3 id="อ้างอิง">อ้างอิง</h3><h3 id="แหล่งทางการ">แหล่งทางการ</h3><ul><li>Anthropic และ OpenAI, Joint statement on recent advances in cryptography (5 ธ.ค. 2026): <a href="https://www.anthropic.com/news/joint-statement-cryptography">anthropic.com/news/joint-statement-cryptography</a></li><li>Anthropic, Joint statement on post-quantum cryptography (2 ธ.ค. 2026): <a href="https://www.anthropic.com/news/joint-statement-post-quantum-cryptography">anthropic.com/news/joint-statement-post-quantum-cryptography</a></li><li>NIST, Statement on Implications of Recent Research on Cryptographic Security (3 ธ.ค. 2026): <a href="https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security">nist.gov</a></li><li>CIRG, Initial Assessment of Anthropic’s findings on lattice cryptography (30 พ.ย. 2026): <a href="https://cirg.org/statements/1/">cirg.org/statements/1</a></li><li>oss-security, ประกาศ CVE-2026–97631 (28 ต.ค. 2026): <a href="https://www.openwall.com/lists/oss-security/2026/10/28/4">openwall.com</a></li><li>RFC 9964, ML-DSA สำหรับ JOSE และ COSE (พ.ค. 2026): <a href="https://www.rfc-editor.org/rfc/rfc9964.html">rfc-editor.org/rfc/rfc9964</a></li><li>RFC 10024, Hybrid key exchange ใน TLS (ส.ค. 2026): <a href="https://www.rfc-editor.org/info/rfc10024/">rfc-editor.org/info/rfc10024</a></li><li>OpenSSL 3.5 release notes (เม.ย. 2025): <a href="https://openssl-library.org/news/openssl-3.5-notes/">openssl-library.org</a></li><li>nginx blog, Post-quantum cryptography in nginx: <a href="https://blog.nginx.org/blog/pqc-nginx">blog.nginx.org</a></li><li>Go, GODEBUG documentation: <a href="https://go.dev/doc/godebug">go.dev/doc/godebug</a></li><li>Node.js v24 crypto documentation: <a href="https://nodejs.org/docs/latest-v24.x/api/crypto.html">nodejs.org</a></li><li>Node.js v24.7.0 release (ส.ค. 2025): <a href="https://github.com/nodejs/node/releases/tag/v24.7.0">github.com/nodejs/node</a></li><li>pyca/cryptography changelog: <a href="https://cryptography.io/en/stable/changelog/">cryptography.io</a></li><li>Microsoft, What’s new in&nbsp;.NET 10 libraries (พ.ย. 2025): <a href="https://learn.microsoft.com/en-us/dotnet/core/whats-new/dotnet-10/libraries">learn.microsoft.com</a></li><li>DARPA, AIxCC results (ส.ค. 2025): <a href="https://www.darpa.mil/news/2025/aixcc-results">darpa.mil</a></li><li>Anthropic, Security: <a href="https://www.anthropic.com/news/security">anthropic.com/news/security</a></li></ul><h3 id="บทวิเคราะห์">บทวิเคราะห์</h3><ul><li>Trail of Bits, Answering your questions about Anthropic’s lattice cryptography results (1 ธ.ค. 2026): <a href="https://blog.trailofbits.com/2026/12/01/answering-your-questions-about-anthropics-lattice-cryptography-results/">blog.trailofbits.com</a></li><li>Bruce Schneier, NSA urging transition to post-quantum cryptography (ธ.ค. 2026): <a href="https://www.schneier.com/blog/archives/2026/12/nsa-urging-transition-to-post-quantum-cryptography.html">schneier.com</a></li><li>Cloud Security Alliance, Research note: EDK2 PXE CVE-2026–97631 firmware patch gap (4 ธ.ค. 2026): <a href="https://labs.cloudsecurityalliance.org/research/csa-research-note-edk2-pxe-cve-2026-97631-firmware-patch-gap/">labs.cloudsecurityalliance.org</a></li><li>Cloud Security Alliance, Research note: Structured lattice monoculture (ธ.ค. 2026): <a href="https://labs.cloudsecurityalliance.org/research/csa-research-note-structured-lattice-monoculture-pqc-2026120/">labs.cloudsecurityalliance.org</a></li><li>Data Gravity, AI learned to attack encryption (ธ.ค. 2026): <a href="https://www.datagravity.dev/p/ai-learned-to-attack-encryption">datagravity.dev</a></li></ul><h3 id="ข่าว">ข่าว</h3><ul><li>Forbes, Post-quantum cryptography gets an AI deadline from NSA and Big Tech (6 ธ.ค. 2026): <a href="https://forbes.com/sites/gabrielalinzainescu/2026/12/06/post-quantum-cryptography-gets-an-ai-deadline-from-nsa-and-big-tech">forbes.com</a></li><li>The Japan Times, Anthropic and OpenAI on cryptography weakness (6 ธ.ค. 2026): <a href="https://www.japantimes.co.jp/business/2026/12/06/tech/anthropic-openai-cryptography-weakness/">japantimes.co.jp</a></li><li>Security Boulevard, Anthropic, OpenAI say their AI models found weaknesses in encryption (ธ.ค. 2026): <a href="https://securityboulevard.com/2026/12/anthropic-openai-say-their-ai-models-found-weaknesses-in-encryption/">securityboulevard.com</a></li><li>Decrypt, Your coins are fine: OpenAI, Anthropic haven’t broken encryption (ธ.ค. 2026): <a href="https://decrypt.co/384540/your-coins-are-fine-openai-anthropic-havent-broken-encryption">decrypt.co</a></li><li>The Next Web, รายงานข้อความภายในของ Mark Chen ที่ OpenAI (อ้าง The Information): <a href="https://thenextweb.com/news/openai-mark-chen-cryptography-ai-melt-the-internet">thenextweb.com</a></li><li>Security Magazine, NSA urges immediate transition to post-quantum cryptography (ธ.ค. 2026): <a href="https://www.securitymagazine.com/articles/102759-nsa-urges-immediate-transition-to-post-quantum-cryptography">securitymagazine.com</a></li><li>AI TL;DR, สรุปบทความ Cloudflare “Post-quantum cryptography is still safe” (ธ.ค. 2026): <a href="https://ai-tldr.dev/releases/cloudflare-post-quantum-still-safe/">ai-tldr.dev</a></li><li>Aviatrix Threat Research, Critical 16-year-old UEFI flaw CVE-2026–97631: <a href="https://aviatrix.ai/threat-research-center/critical-16-year-old-uefi-flaw-cve-2026-97631-network-boot-servers/">aviatrix.ai</a></li><li>Rescana, EDK2 PXE pre-boot RCE CVE-2026–97631 fixes now shipping (HPE, Supermicro, Red Hat): <a href="https://www.rescana.com/post/edk2-pxe-preboot-rce-cve-2026-97631-fixes-now-shipping-hpe-supermicro-red-hat">rescana.com</a></li><li>eWeek, AWS Project C2 bug finder (ธ.ค. 2026): <a href="https://www.eweek.com/news/aws-project-c2-bug-finder/">eweek.com</a></li><li>Neowin, OpenAI launches Codex Security (มี.ค. 2026): <a href="https://www.neowin.net/news/openai-launches-codex-security-an-ai-agent-to-fix-code-vulnerabilities/">neowin.net</a></li><li>SecurityOnline, Google Threat Intel: AI-generated zero-day exploit (พ.ค. 2026): <a href="https://securityonline.info/google-threat-intel-ai-generated-zero-day-exploit-big-sleep/">securityonline.info</a></li><li>KuCoin Blog, Nadim Kobeissi says Anthropic’s cryptography research fueled unnecessary panic (ธ.ค. 2026): <a href="https://www.kucoin.com/blog/en-nadim-kobeissi-says-anthropic-s-cryptography-research-fueled-unnecessary-panic">kucoin.com</a></li></ul>
