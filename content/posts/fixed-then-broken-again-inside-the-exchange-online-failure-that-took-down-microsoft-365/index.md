+++
title = "กู้แล้วล่มซ้ำ: เกิดอะไรขึ้นหลังบ้าน Exchange Online ตอน Microsoft 365 ล่มทั่วโลก 12–13 พ.ย."
description = "สรุปไทม์ไลน์ สาเหตุเท่าที่ Microsoft ยอมรับ ตัวเลขจากผู้วัดเครือข่ายอิสระ ผลกระทบในไทย และสิ่งที่ควรเตรียมก่อนรอบหน้า"
date = 2026-11-17T01:51:30Z
updated = 2026-11-17T01:51:30Z
slug = "fixed-then-broken-again-inside-the-exchange-online-failure-that-took-down-microsoft-365"

[taxonomies]
tags = ["cloud-computing", "business-continuity", "microsoft-365", "it-infrastructure", "outage"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B8%81%E0%B8%B9%E0%B9%89%E0%B9%81%E0%B8%A5%E0%B9%89%E0%B8%A7%E0%B8%A5%E0%B9%88%E0%B8%A1%E0%B8%8B%E0%B9%89%E0%B8%B3-%E0%B9%80%E0%B8%81%E0%B8%B4%E0%B8%94%E0%B8%AD%E0%B8%B0%E0%B9%84%E0%B8%A3%E0%B8%82%E0%B8%B6%E0%B9%89%E0%B8%99%E0%B8%AB%E0%B8%A5%E0%B8%B1%E0%B8%87%E0%B8%9A%E0%B9%89%E0%B8%B2%E0%B8%99-exchange-online-%E0%B8%95%E0%B8%AD%E0%B8%99-microsoft-365-%E0%B8%A5%E0%B9%88%E0%B8%A1%E0%B8%97%E0%B8%B1%E0%B9%88%E0%B8%A7%E0%B9%82%E0%B8%A5%E0%B8%81-12-13-%E0%B8%9E-%E0%B8%A2-80adb726e2a4"
post_id = "80adb726e2a4"
story_id = "cc98b9f6810b"
twin_slug = "fixed-then-broken-again-inside-the-exchange-online-failure-that-took-down-microsoft-365"
twin_post_id = "cc98b9f6810b"
reading_minutes = 16
word_count = 4498
cover = "img/1_PuqANGjl6DWfHQJkTaiEng.png"
cover_width = 1600
cover_height = 900
cover_alt = "ภาพประกอบแผนที่โลกที่มีเซิร์ฟเวอร์เชื่อมกัน บางเครื่องดับเป็นสีเทาหรือร้อนเป็นสีส้ม และอีเมลหลายฉบับถูกกากบาทแดงขวางทาง"

[[extra.headings]]
id = "สรุปสั้นสำหรับคนรีบ"
level = 3
text = "สรุปสั้นสำหรับคนรีบ"

[[extra.headings]]
id = "ไล่ไทม์ไลน์ตามเวลาไทย"
level = 3
text = "ไล่ไทม์ไลน์ตามเวลาไทย"

[[extra.headings]]
id = "อะไรล่มบ้าง-และอะไรไม่ได้ล่ม"
level = 3
text = "อะไรล่มบ้าง และอะไรไม่ได้ล่ม"

[[extra.headings]]
id = "หนักที่สุด"
level = 3
text = "หนักที่สุด"

[[extra.headings]]
id = "ล่มตาม"
level = 3
text = "ล่มตาม"

[[extra.headings]]
id = "ไม่ได้รับผลกระทบ"
level = 3
text = "ไม่ได้รับผลกระทบ"

[[extra.headings]]
id = "ทำไม-copilot-และ-ai-connector-ถึงล่มตาม"
level = 3
text = "ทำไม Copilot และ AI connector ถึงล่มตาม"

[[extra.headings]]
id = "สาเหตุ-microsoft-ว่าอย่างไร-และคนนอกเห็นอะไร"
level = 3
text = "สาเหตุ: Microsoft ว่าอย่างไร และคนนอกเห็นอะไร"

[[extra.headings]]
id = "คำแถลงล่าสุดของ-microsoft"
level = 3
text = "คำแถลงล่าสุดของ Microsoft"

[[extra.headings]]
id = "คำอธิบายที่เปลี่ยนไปหลายรอบ"
level = 3
text = "คำอธิบายที่เปลี่ยนไปหลายรอบ"

[[extra.headings]]
id = "กลไกการล่ม-health-check-ที่ทำให้ล้มกันเป็นทอด-ๆ"
level = 3
text = "กลไกการล่ม: health check ที่ทำให้ล้มกันเป็นทอด ๆ"

[[extra.headings]]
id = "retry-storm-ทำไมกู้แล้วยังล่มซ้ำ"
level = 3
text = "Retry storm: ทำไมกู้แล้วยังล่มซ้ำ"

[[extra.headings]]
id = "ตัวเลขจากผู้วัดเครือข่ายอิสระ"
level = 3
text = "ตัวเลขจากผู้วัดเครือข่ายอิสระ"

[[extra.headings]]
id = "ใหญ่แค่ไหนในระดับโลก"
level = 3
text = "ใหญ่แค่ไหนในระดับโลก"

[[extra.headings]]
id = "ตัวเลข-downdetector-และสิ่งที่มันบอกไม่ได้"
level = 3
text = "ตัวเลข Downdetector และสิ่งที่มันบอกไม่ได้"

[[extra.headings]]
id = "ภาคการเงิน"
level = 3
text = "ภาคการเงิน"

[[extra.headings]]
id = "สายการบินและโลจิสติกส์"
level = 3
text = "สายการบินและโลจิสติกส์"

[[extra.headings]]
id = "ภาครัฐในเอเชียแปซิฟิกและสหรัฐฯ"
level = 3
text = "ภาครัฐในเอเชียแปซิฟิกและสหรัฐฯ"

[[extra.headings]]
id = "ความเสียหายทางเศรษฐกิจ-ตัวเลขประมาณการ"
level = 3
text = "ความเสียหายทางเศรษฐกิจ: ตัวเลขประมาณการ"

[[extra.headings]]
id = "ในไทยกระทบแค่ไหน"
level = 3
text = "ในไทยกระทบแค่ไหน"

[[extra.headings]]
id = "ช่วงเวลาที่คนไทยเจอ"
level = 3
text = "ช่วงเวลาที่คนไทยเจอ"

[[extra.headings]]
id = "ธนาคารและประกัน"
level = 3
text = "ธนาคารและประกัน"

[[extra.headings]]
id = "ตลาดทุน"
level = 3
text = "ตลาดทุน"

[[extra.headings]]
id = "ภาครัฐและภาคธุรกิจ"
level = 3
text = "ภาครัฐและภาคธุรกิจ"

[[extra.headings]]
id = "เทียบกับเหตุใหญ่ครั้งก่อน-ๆ"
level = 3
text = "เทียบกับเหตุใหญ่ครั้งก่อน ๆ"

[[extra.headings]]
id = "ข้อจำกัดของข้อมูลในบทความนี้"
level = 3
text = "ข้อจำกัดของข้อมูลในบทความนี้"

[[extra.headings]]
id = "ข้อมูลที่-microsoft-ประกาศเอง"
level = 3
text = "ข้อมูลที่ Microsoft ประกาศเอง"

[[extra.headings]]
id = "ข้อมูลจากการวัดอิสระ"
level = 3
text = "ข้อมูลจากการวัดอิสระ"

[[extra.headings]]
id = "ข้อมูลประมาณการและข้อมูลทอดที่สอง"
level = 3
text = "ข้อมูลประมาณการและข้อมูลทอดที่สอง"

[[extra.headings]]
id = "ช่วงเวลาของข้อมูล"
level = 3
text = "ช่วงเวลาของข้อมูล"

[[extra.headings]]
id = "ควรทำอะไรต่อ"
level = 3
text = "ควรทำอะไรต่อ"

[[extra.headings]]
id = "สำหรับคนทำงานทั่วไป"
level = 3
text = "สำหรับคนทำงานทั่วไป"

[[extra.headings]]
id = "สำหรับฝ่ายไอทีและผู้บริหาร"
level = 3
text = "สำหรับฝ่ายไอทีและผู้บริหาร"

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
id = "1*PuqANGjl6DWfHQJkTaiEng"
file = "1_PuqANGjl6DWfHQJkTaiEng.png"
src = "img/1_PuqANGjl6DWfHQJkTaiEng.png"
width = 1600
height = 900
alt = "ภาพประกอบแผนที่โลกที่มีเซิร์ฟเวอร์เชื่อมกัน บางเครื่องดับเป็นสีเทาหรือร้อนเป็นสีส้ม และอีเมลหลายฉบับถูกกากบาทแดงขวางทาง"
original_url = "https://cdn-images-1.medium.com/max/1024/1*PuqANGjl6DWfHQJkTaiEng.png"

[[extra.images]]
id = "1*XzChTcOlqMYOtrzT86tBCA"
file = "1_XzChTcOlqMYOtrzT86tBCA.png"
src = "img/1_XzChTcOlqMYOtrzT86tBCA.png"
width = 1024
height = 576
alt = "ไทม์ไลน์ 14 ช่วงของเหตุ Exchange Online ล่ม ตามเวลาไทย: เริ่ม 12 พ.ย. 23:17, 05:09 วิธีแก้ไม่ได้ผล, ~07:00-08:06 เซิร์ฟเวอร์ที่กู้แล้วล้มซ้ำ, ~21:00 คิวเมลใกล้ปกติ, ~23:57 Microsoft ขอโทษและแจ้งสาเหตุเบื้องต้น"
original_url = "https://cdn-images-1.medium.com/max/1024/1*XzChTcOlqMYOtrzT86tBCA.png"

[[extra.images]]
id = "1*vbrEdCBJFPzlPdA6lUVJeg"
file = "1_vbrEdCBJFPzlPdA6lUVJeg.png"
src = "img/1_vbrEdCBJFPzlPdA6lUVJeg.png"
width = 1024
height = 576
alt = "ภาพประกอบแขนกลยกเซิร์ฟเวอร์ออกจากแถว ขณะที่ทราฟฟิกไหลไปทับเครื่องที่เหลือจนร้อนเป็นสีส้มและล้มทับกันเป็นโดมิโน"
original_url = "https://cdn-images-1.medium.com/max/1024/1*vbrEdCBJFPzlPdA6lUVJeg.png"

[[extra.images]]
id = "1*8bvdLkibpFxBA09356xANQ"
file = "1_8bvdLkibpFxBA09356xANQ.png"
src = "img/1_8bvdLkibpFxBA09356xANQ.png"
width = 1024
height = 576
alt = "ตารางจากผู้ตรวจวัดอิสระ: Kentik พบทราฟฟิก Exchange Online ต่ำกว่าคาด ~85% นาน 17 ชม. 45 นาที; Cloudflare พบ request ไป Exchange เพิ่มสามเท่า เวลาตอบจาก ~10 เป็น 90 ms และ request ไป Entra ID ล้มเหลวราว 1 ใน 3"
original_url = "https://cdn-images-1.medium.com/max/1024/1*8bvdLkibpFxBA09356xANQ.png"

[[extra.images]]
id = "1*RXn_RCa0nPO5KF0iTD-XJQ"
file = "1_RXn_RCa0nPO5KF0iTD-XJQ.png"
src = "img/1_RXn_RCa0nPO5KF0iTD-XJQ.png"
width = 1024
height = 576
alt = "ภาพประกอบออฟฟิศที่จอคอมพิวเตอร์ค้างหมุนโหลด พนักงานต้องคุยโทรศัพท์ จดมือ และส่งแฟกซ์ท่ามกลางกองเอกสาร"
original_url = "https://cdn-images-1.medium.com/max/1024/1*RXn_RCa0nPO5KF0iTD-XJQ.png"

[[extra.images]]
id = "1*-7S-LihR-sGjfUb71xZgAg"
file = "1_-7S-LihR-sGjfUb71xZgAg.png"
src = "img/1_-7S-LihR-sGjfUb71xZgAg.png"
width = 1024
height = 576
alt = "ตารางเทียบเหตุล่ม 5 ครั้ง: CrowdStrike ก.ค. 2024 กระทบ Windows ~8.5 ล้านเครื่อง, Azure Front Door ~8.5 ชม., Microsoft 365 ม.ค. 2026 ~10 ชม., ส.ค.-ก.ย. หลายวัน และ พ.ย. 2026 หนัก ~18 ชม. ใน 74 ประเทศ"
original_url = "https://cdn-images-1.medium.com/max/1024/1*-7S-LihR-sGjfUb71xZgAg.png"

[[extra.images]]
id = "1*BNoCyvz3vjTz3dJ5dNqRWQ"
file = "1_BNoCyvz3vjTz3dJ5dNqRWQ.png"
src = "img/1_BNoCyvz3vjTz3dJ5dNqRWQ.png"
width = 1024
height = 576
alt = "ภาพประกอบทีมงานห้าคนประชุมรอบโต๊ะ กลางโต๊ะมีคลาวด์ที่ลิงก์ขาด ต่อกับช่องทางสำรองคือมือถือ เอกสาร โทรศัพท์ และคลาวด์อีกก้อน"
original_url = "https://cdn-images-1.medium.com/max/1024/1*BNoCyvz3vjTz3dJ5dNqRWQ.png"
+++

<figure><img src="img/1_PuqANGjl6DWfHQJkTaiEng.png" alt="ภาพประกอบแผนที่โลกที่มีเซิร์ฟเวอร์เชื่อมกัน บางเครื่องดับเป็นสีเทาหรือร้อนเป็นสีส้ม และอีเมลหลายฉบับถูกกากบาทแดงขวางทาง" width="1600" height="900"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><p>05:09 น. เช้าวันศุกร์ที่ 13 พฤศจิกายน 2569 ตามเวลาไทย Microsoft โพสต์อัปเดตที่คนทำงานไอทีอ่านแล้วคงใจหายพอสมควร ใจความคือสิ่งที่ทีมวิศวกรทำมาทั้งคืน “ยังไม่ได้ผลตามคาด” และพบว่ากระบวนการหลักบนเซิร์ฟเวอร์ของ Exchange Online รับภาระเกินจนทำงานต่อไม่ไหว</p><p>อีกราวสองชั่วโมงต่อมาเรื่องแย่ลงไปอีก เซิร์ฟเวอร์ที่เพิ่งกู้กลับมาได้ล่มซ้ำทันทีที่เริ่มรับทราฟฟิก เหตุผลไม่ซับซ้อนเลย อุปกรณ์ทั่วโลกที่ต่อไม่ติดมาทั้งคืนพากันยิง request เข้ามาพร้อมกันจนเครื่องที่เพิ่งฟื้นรับไม่ไหว</p><p>ช่วงเวลานั้นคือตอนที่คนทำงานในไทยกำลังเปิดคอมฯ เริ่มวันศุกร์ เปิด Outlook แล้วไม่มีอะไรเข้ามา ธนาคารใหญ่หลายแห่งต้องประกาศงดบริการอีเมลชั่วคราว ส่วนตลาดหลักทรัพย์ฯ ต้องออกมายืนยันว่าระบบซื้อขายยังปกติดี</p><p>เหตุครั้งนี้เริ่มอย่างเป็นทางการตอน 23:17 น. คืนวันที่ 12 พ.ย. ตามเวลาไทย ช่วงที่ล่มหนักกินเวลาราว 18 ชั่วโมง และกว่า Microsoft จะออกมาขอโทษพร้อมบอกสาเหตุเบื้องต้นก็เกือบเที่ยงคืนของวันที่ 13 พ.ย. บทความนี้เรียบเรียงจากคำแถลงของ Microsoft ข้อมูลของบริษัทวัดเครือข่ายอิสระอย่าง ThousandEyes, Kentik และ Cloudflare รวมถึงข่าวไทยและต่างประเทศ <strong>ข้อมูลทั้งหมดครอบคลุมถึงราวบ่ายวันที่ 13 พ.ย. ตามเวลา UTC</strong> ถ้ามีประกาศใหม่หลังจากนั้นจะไม่ได้อยู่ในนี้</p><h3 id="สรุปสั้นสำหรับคนรีบ">สรุปสั้นสำหรับคนรีบ</h3><ul><li><strong>อะไรล่ม:</strong> Exchange Online ซึ่งเป็นหลังบ้านของ Outlook ล่มทั่วโลก แล้วลามไปถึง Teams (ฝั่งปฏิทินและการนัดประชุม), SharePoint, Copilot, Defender, Intune และบริการอื่นที่ต้องพึ่งอีเมลหรือปฏิทิน ส่วน Azure ไม่ได้ล่ม</li><li><strong>นานแค่ไหน:</strong> ล่มหนักราว 18 ชั่วโมง (Kentik วัดได้ 17 ชั่วโมง 45 นาที) นับจากเริ่ม incident ถึงตอนที่ Microsoft ขอโทษคือเกือบ 25 ชั่วโมง</li><li><strong>ใหญ่แค่ไหน:</strong> Downdetector มีรายงานปัญหา Outlook พีคราว 140,000 รายการทั่วโลก และรายงานกระจายไป 74 ประเทศและดินแดนภายในราวหนึ่งชั่วโมง</li><li><strong>สาเหตุ:</strong> Microsoft บอกเบื้องต้นว่ามาจากปัญหาที่เกิดระหว่างการอัปเกรดความจุเครือข่ายก่อนหน้านี้ แล้วมาโผล่หลังการเปลี่ยนค่าเครือข่ายครั้งล่าสุด ไม่ใช่การโจมตีไซเบอร์และไม่เกี่ยวกับ AI แต่รายงาน Post-Incident Report (PIR) ฉบับเต็มยังไม่ออก</li><li><strong>ในไทย:</strong> กรุงไทย กรุงเทพ กสิกรไทย ไทยพาณิชย์ ttb กรุงศรี ออมสิน ธ.ก.ส. และทิสโก้ แจ้งว่าอีเมลขัดข้องหรืองดบริการอีเมลชั่วคราว แต่แอปธนาคารและสาขาใช้ได้ปกติ ตลท. ยืนยันว่าระบบซื้อขายหุ้นไม่ได้รับผลกระทบ</li><li><strong>ควรทำอะไร:</strong> เช็กว่าอีเมลสำคัญช่วงคืน 12 ถึงคืน 13 พ.ย. ไปถึงจริงหรือเปล่า ระวังฟิชชิงที่ฉวยโอกาส และถ้าดูแลระบบองค์กร ให้เตรียมช่องทางสื่อสารสำรองที่ไม่ต้องพึ่งบัญชี Microsoft</li></ul><h3 id="ไล่ไทม์ไลน์ตามเวลาไทย">ไล่ไทม์ไลน์ตามเวลาไทย</h3><p>ส่วนนี้แปลงเวลาเป็นเวลาไทย (UTC+7) ทั้งหมด ถ้าอ่านข่าวต่างประเทศแล้วเวลาไม่ตรง ให้ลบออก 7 ชั่วโมง</p><ul><li><strong>12 พ.ย. 21:45–22:53 น.</strong> มีเหตุ Teams ล่มแยกต่างหาก (TM1550488) ในทวีปอเมริกา Microsoft บอกว่าเกิดจากการแย่งใช้ทรัพยากรภายในและแก้ไขแล้ว แต่ไม่ได้บอกว่าเกี่ยวกับเหตุใหญ่ที่ตามมาหรือไม่</li><li><strong>12 พ.ย. 23:17 น.</strong> เวลาเริ่มอย่างเป็นทางการของ incident Exchange Online รหัส <strong>EX1550543</strong></li><li><strong>13 พ.ย. ราว 00:30–00:45 น.</strong> ThousandEyes, Kentik และ Cloudflare เห็นการล่มทั่วโลก มีทั้ง connection reset, timeout และ HTTP 5xx</li><li><strong>00:54 น.</strong> Microsoft โพสต์บน X ครั้งแรก ตอนแรกบอกว่าปัญหาอยู่ในทวีปอเมริกา ก่อนขยายเป็นทุกภูมิภาค</li><li><strong>01:26 น.</strong> เปิด incident ที่กว้างขึ้นรหัส <strong>MO1550821</strong> ครอบคลุม Teams, SharePoint, Copilot, Defender XDR และบริการอื่น</li><li><strong>ราวตีสองถึงตีสี่</strong> หยุด deployment ทั้งหมด รีสตาร์ตเซิร์ฟเวอร์ และทดสอบวิธี health check แบบอื่น</li><li><strong>05:09 น.</strong> Microsoft ยอมรับว่ามาตรการยังไม่ได้ผลตามคาด และพบว่ากระบวนการหลักบนเซิร์ฟเวอร์รับภาระเกิน</li><li><strong>ราว 07:00–08:06 น.</strong> เซิร์ฟเวอร์ที่กู้แล้วล่มซ้ำเมื่อรับทราฟฟิก Microsoft เริ่ม revert การเปลี่ยนค่าเครือข่ายครั้งล่าสุด</li><li><strong>16:00 น.</strong> ข้อมูลจาก Cloudflare ยังเห็นคำขอที่สำเร็จไปยัง Exchange ใกล้ศูนย์</li><li><strong>18:00–18:20 น.</strong> เอเชียแปซิฟิกเริ่มฟื้นก่อน Kentik เห็นทราฟฟิกเริ่มกลับมาตั้งแต่ 18:20 น.</li><li><strong>19:00 น.</strong> Microsoft ขยาย email timeout เป็น 48 ชั่วโมง เพื่อไม่ให้อีเมลที่ค้างคิวหลุดหาย</li><li><strong>ราว 21:00 น.</strong> คิวอีเมลกลับมาใกล้ระดับปกติ</li><li><strong>21:56 น.</strong> หน้า status ยังขึ้น “Service degradation” มีบริการได้รับผลกระทบ 20 รายการ</li><li><strong>ราว 23:57 น.</strong> Microsoft ขอโทษ แจ้งสาเหตุเบื้องต้น และสัญญาว่าจะออก PIR ฉบับเต็ม</li></ul><figure><img src="img/1_XzChTcOlqMYOtrzT86tBCA.png" alt="ไทม์ไลน์ 14 ช่วงของเหตุ Exchange Online ล่ม ตามเวลาไทย: เริ่ม 12 พ.ย. 23:17, 05:09 วิธีแก้ไม่ได้ผล, ~07:00-08:06 เซิร์ฟเวอร์ที่กู้แล้วล้มซ้ำ, ~21:00 คิวเมลใกล้ปกติ, ~23:57 Microsoft ขอโทษและแจ้งสาเหตุเบื้องต้น" width="1024" height="576"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><p>จุดที่น่าสังเกตคือ เวลาเริ่มต้นแต่ละแหล่งไม่ตรงกัน Al Jazeera บอกว่าราว 16:00 GMT (23:00 น. เวลาไทย) incident ของ Microsoft ระบุ 16:17 UTC ส่วนเครื่องมือวัดภายนอกเห็นอาการรุนแรงตอน 17:30–17:45 UTC หรือราวครึ่งชั่วโมงหลังเที่ยงคืนเวลาไทย เข้าใจได้ว่าปัญหาค่อย ๆ ก่อตัวก่อนจะหนักจนวัดได้ชัด</p><p>ถ้าใช้ชีวิตตามเวลาไทย นี่คือจังหวะที่แย่มาก เพราะปัญหาเริ่มตอนเที่ยงคืน ทั้งคืนยังแก้ไม่ได้ แล้วล่มยาวไปตลอดวันทำงานวันศุกร์ เอเชียแปซิฟิกได้กลับมาใช้ก่อนภูมิภาคอื่นก็จริง แต่กว่าจะฟื้นก็หกโมงเย็นแล้ว</p><h3 id="อะไรล่มบ้าง-และอะไรไม่ได้ล่ม">อะไรล่มบ้าง และอะไรไม่ได้ล่ม</h3><p>หลายคนเรียกเหตุครั้งนี้ว่า “Microsoft ล่ม” แบบรวม ๆ แต่ถ้าดูให้ละเอียด ตัวที่พังจริงคือ Exchange Online หรือระบบอีเมลของ Microsoft 365 บริการอื่นที่ล่มตามเป็นเพราะต้องพึ่งอีเมล ปฏิทิน หรือระบบยืนยันตัวตนร่วมกัน</p><h3 id="หนักที่สุด">หนักที่สุด</h3><ul><li>Exchange Online และ Outlook ทุกช่องทาง ทั้งเว็บ เดสก์ท็อป มือถือ (EAS) และ REST</li><li>Outlook.com และ Hotmail ฝั่งผู้ใช้ทั่วไปก็โดนด้วย ไม่ได้มีแค่ลูกค้าองค์กร</li></ul><h3 id="ล่มตาม">ล่มตาม</h3><ul><li><strong>Teams</strong> การโทร แชต และประชุมส่วนใหญ่ยังใช้ได้ แต่ปฏิทินและการนัดประชุมใช้ไม่ได้</li><li><strong>SharePoint Online</strong> รวมถึงการแชร์ไฟล์ให้คนนอกองค์กร</li><li><strong>Microsoft 365 Copilot และ Copilot Chat</strong></li><li><strong>ฝั่งความปลอดภัยและการจัดการ</strong> Defender XDR, Defender for Office 365, Purview, Intune และ Microsoft 365 admin center</li><li><strong>เครื่องมือทำงานอื่น</strong> Planner, To Do, Power Apps, Power BI และ Microsoft Graph</li><li><strong>ระบบยืนยันตัวตน</strong> Cloudflare พบว่าคำขอไปยัง Entra ID ล้มเหลวราว 1 ใน 3</li></ul><h3 id="ไม่ได้รับผลกระทบ">ไม่ได้รับผลกระทบ</h3><ul><li>หน้า status ของ Microsoft แสดงว่า Azure ปกติ</li><li>ไม่มีรายงานที่น่าเชื่อถือว่า Xbox ล่ม</li></ul><h3 id="ทำไม-copilot-และ-ai-connector-ถึงล่มตาม">ทำไม Copilot และ AI connector ถึงล่มตาม</h3><p>ประเด็นนี้คนทำงานสาย AI ควรสนใจ Copilot ทำงานโดยดึงข้อมูลจากอีเมล ปฏิทิน และไฟล์ผ่าน Microsoft Graph พอ Exchange ล่ม Graph ก็ตอบไม่ได้ Copilot ก็เหลือแค่ตัวเปล่า ที่น่าคิดกว่านั้นคือ connector ของ OpenAI และ Anthropic ที่ต่อเข้า Microsoft 365 ก็ล่มตามไปด้วย ใครที่ทำ workflow อัตโนมัติหรือ AI agent ให้อ่านอีเมลแล้วทำงานต่อ งานพวกนั้นหยุดทั้งหมด</p><p>ตรงนี้ไม่ได้แปลว่า AI เป็นต้นเหตุ Microsoft ยืนยันชัดว่าไม่เกี่ยว แต่มันสะท้อนว่ายิ่งเราเอาระบบใหม่ไปต่อบนอีเมลและปฏิทินมากเท่าไร พอฐานตรงนั้นพัง ผลกระทบก็ยิ่งกว้าง</p><h3 id="สาเหตุ-microsoft-ว่าอย่างไร-และคนนอกเห็นอะไร">สาเหตุ: Microsoft ว่าอย่างไร และคนนอกเห็นอะไร</h3><h3 id="คำแถลงล่าสุดของ-microsoft">คำแถลงล่าสุดของ Microsoft</h3><p>Microsoft ระบุว่านี่เป็นปัญหาทางเทคนิคที่ไม่เกี่ยวกับการโจมตีไซเบอร์ และไม่เกี่ยวกับ AI หรือ agent ต้นเหตุมาจากปัญหาที่เกิดขึ้นระหว่างการอัปเกรดความจุเครือข่ายก่อนหน้านี้ ซึ่งมาปรากฏหลังการเปลี่ยนค่าเครือข่ายครั้งล่าสุด บริษัทบอกว่าแก้ต้นเหตุแล้ว กำลังทยอยคืนบริการให้ลูกค้าและภูมิภาคที่เหลือ และจะออกรายงาน post-incident ฉบับเต็ม</p><p>Charles Lamanna รองประธานบริหารของ Microsoft ยืนยันอีกเสียงว่าไม่มีข้อบ่งชี้ว่าเป็นการกระทำที่มุ่งร้ายหรือการโจมตีไซเบอร์ ฝั่งออสเตรเลีย Tony Burke รัฐมนตรีมหาดไทย ซึ่งได้รับการชี้แจงจาก Jane Livesey ประธาน Microsoft ออสเตรเลียและนิวซีแลนด์ เล่าให้สื่อที่ซิดนีย์ฟังว่า Microsoft เชื่อว่าเหตุครั้งนี้คล้ายกรณี CrowdStrike ในบางแง่ คือมีอัปเดตที่ผิดพลาด (ข้อมูลจาก NBC News และ Al Jazeera)</p><h3 id="คำอธิบายที่เปลี่ยนไปหลายรอบ">คำอธิบายที่เปลี่ยนไปหลายรอบ</h3><p>ถ้าตามอัปเดตของ Microsoft ตั้งแต่ต้น จะเห็นว่าคำอธิบายขยับไปเรื่อย ๆ</p><ul><li>ช่วงแรกบอกว่าเป็นปัญหาจาก “elevated load” หรือโหลดสูงผิดปกติ</li><li>จากนั้นบอกว่าปัญหาไม่ได้มาจากทราฟฟิกที่เพิ่มขึ้น</li><li>ต่อมาบอกว่ายังไม่พบการเปลี่ยนแปลงใดที่สัมพันธ์กับจุดเริ่มต้นของปัญหา</li><li>แล้วก็ revert การเปลี่ยนค่าเครือข่ายครั้งล่าสุด</li><li>สุดท้ายจึงชี้ไปที่การอัปเกรดความจุเครือข่าย</li></ul><p>การที่คำอธิบายเปลี่ยนระหว่างเกิดเหตุเป็นเรื่องปกติของการแก้ปัญหาสด ทีมงานรู้มากขึ้นเรื่อย ๆ แต่ก็แปลว่า <strong>คำอธิบายตอนนี้ยังเป็นข้อสรุปเบื้องต้น</strong> และอาจเปลี่ยนได้อีกเมื่อ PIR ออก</p><h3 id="กลไกการล่ม-health-check-ที่ทำให้ล้มกันเป็นทอด-ๆ">กลไกการล่ม: health check ที่ทำให้ล้มกันเป็นทอด ๆ</h3><p>ระหว่างเกิดเหตุ Microsoft อธิบายกลไกไว้ค่อนข้างละเอียด เรียบเรียงเป็นภาษาง่าย ๆ ได้ประมาณนี้</p><ul><li>ระบบมี automated health check คอยตรวจว่าเซิร์ฟเวอร์แต่ละเครื่องพร้อมทำงานไหม ถ้าไม่ผ่านก็ถูกดึงออกจากวง</li><li>เซิร์ฟเวอร์จำนวนมากไม่ผ่าน health check พร้อมกัน จึงถูกดึงออกไปทีเดียวเยอะ</li><li>ทราฟฟิกทั้งหมดจึงไปกองที่เครื่องที่เหลือ</li><li>บนเครื่องที่เหลือ กระบวนการที่ทำหน้าที่สร้าง secure connection รับภาระเกินจนหยุดประมวลผล</li><li>เครื่องเหล่านั้นก็ไม่ผ่าน health check ตามไปอีก ถูกดึงออกอีก ภาระก็ไปกองที่เครื่องที่เหลือน้อยลงอีก</li></ul><p>วงจรนี้เรียกว่า cascading failure กลไกที่ออกแบบมาเพื่อป้องกันเครื่องเสียไม่ให้รับงาน กลับกลายเป็นตัวเร่งให้ระบบล้มทั้งแผง</p><figure><img src="img/1_vbrEdCBJFPzlPdA6lUVJeg.png" alt="ภาพประกอบแขนกลยกเซิร์ฟเวอร์ออกจากแถว ขณะที่ทราฟฟิกไหลไปทับเครื่องที่เหลือจนร้อนเป็นสีส้มและล้มทับกันเป็นโดมิโน" width="1024" height="576"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><h3 id="retry-storm-ทำไมกู้แล้วยังล่มซ้ำ">Retry storm: ทำไมกู้แล้วยังล่มซ้ำ</h3><p>ส่วนนี้คือคำตอบของฉากเปิดเรื่อง ตอนที่เซิร์ฟเวอร์ถูกกู้กลับมาแล้วล่มซ้ำทันที</p><p>เวลาแอปอย่าง Outlook ต่อเซิร์ฟเวอร์ไม่ติด มันไม่ได้ยอมแพ้ มันจะลองใหม่เรื่อย ๆ ทีนี้ลองนึกภาพอุปกรณ์หลายล้านเครื่องทั่วโลกที่ลองใหม่มาหลายชั่วโมง พอมีเซิร์ฟเวอร์กลับมาสักชุด ทุกเครื่องก็แห่เข้าไปพร้อมกัน เครื่องที่เพิ่งฟื้นยังไม่ทันตั้งตัวก็รับไม่ไหวอีก</p><p>ข้อมูลจากภายนอกเห็นภาพนี้ชัด Kentik พบว่าอุปกรณ์เปิดการเชื่อมต่อมากกว่าปกติถึง 70% แต่ได้รับการตอบกลับแค่ราว 27% ของปกติ ส่วน Cloudflare เห็นว่าคำขอไปยัง Exchange เพิ่มขึ้นสามเท่าในช่วง 19:15–20:30 UTC (02:15–03:30 น. เวลาไทย) ซึ่ง Cloudflare ประเมินว่าน่าจะเป็นไคลเอนต์และแอปที่พากัน retry</p><p>ถ้าเอาข้อมูลสองฝั่งมาประกอบกัน ภาพที่ได้คือ ปัญหาไม่ได้เริ่มจากทราฟฟิกที่เพิ่มขึ้นตามธรรมชาติ ตรงกับที่ Microsoft บอก แต่พอระบบเริ่มพัง การ retry ของไคลเอนต์ก็ซ้ำเติมจนเซิร์ฟเวอร์ที่เพิ่งกู้กลับมาล่มอีก ส่วนคำถามว่าการเปลี่ยนค่าเครือข่ายเป็นต้นเหตุจริง หรือเป็นแค่ตัวจุดชนวนให้ปัญหาที่ซ่อนอยู่โผล่ขึ้นมา ต้องรอ PIR</p><h3 id="ตัวเลขจากผู้วัดเครือข่ายอิสระ">ตัวเลขจากผู้วัดเครือข่ายอิสระ</h3><p>ตัวเลขชุดนี้มาจากบริษัทที่วัดเครือข่ายจากภายนอก ไม่ใช่ตัวเลขที่ Microsoft ประกาศเอง จึงใช้ตรวจสอบคำอธิบายของ Microsoft ได้ในระดับหนึ่ง</p><ul><li><strong>ThousandEyes (Cisco):</strong> เริ่มเห็นปัญหาราว 17:30 UTC มีทั้ง connection reset, connection refused, timeout, HTTP 5xx และการสูญเสียทราฟฟิกจำนวนมากในเครือข่ายของ Microsoft</li><li><strong>Kentik:</strong> Doug Madory ผู้อำนวยการฝ่ายวิเคราะห์อินเทอร์เน็ต ระบุว่าทราฟฟิก Exchange Online ต่ำกว่าที่คาดราว 85% นานราว 18 ชั่วโมง กราฟของ Kentik ให้ 17 ชั่วโมง 45 นาที ตั้งแต่ราว 17:35 UTC ก่อนเริ่มฟื้นตอน 11:20 UTC</li><li><strong>Kentik (ต่อ):</strong> อุปกรณ์เปิดการเชื่อมต่อมากกว่าปกติ 70% แต่ได้รับการตอบกลับราว 27% ของปกติ และหลังฟื้นตัว ทราฟฟิกพุ่งสูงกว่าที่คาด 19% เพราะอีเมลที่ค้างไหลเข้ามาพร้อมกัน</li><li><strong>Cloudflare Radar:</strong> คำขอไปยัง Exchange เพิ่มสามเท่าช่วง 19:15–20:30 UTC ค่ามัธยฐาน time-to-first-byte ของ Exchange เพิ่มจากราว 10 มิลลิวินาทีเป็น 90 มิลลิวินาที ส่วนของ Entra ID เพิ่มจาก 155 เป็นกว่า 200 มิลลิวินาที และคำขอไปยัง Entra ID ล้มเหลวราว 1 ใน 3</li></ul><figure><img src="img/1_8bvdLkibpFxBA09356xANQ.png" alt="ตารางจากผู้ตรวจวัดอิสระ: Kentik พบทราฟฟิก Exchange Online ต่ำกว่าคาด ~85% นาน 17 ชม. 45 นาที; Cloudflare พบ request ไป Exchange เพิ่มสามเท่า เวลาตอบจาก ~10 เป็น 90 ms และ request ไป Entra ID ล้มเหลวราว 1 ใน 3" width="1024" height="576"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><h3 id="ใหญ่แค่ไหนในระดับโลก">ใหญ่แค่ไหนในระดับโลก</h3><p>CNBC เรียกเหตุครั้งนี้ว่าเป็นหนึ่งในปัญหาเซิร์ฟเวอร์ที่ใหญ่ที่สุดเท่าที่ Microsoft เคยเจอ และนับเป็นเหตุใหญ่ที่สุดของ Microsoft ในปี 2569</p><h3 id="ตัวเลข-downdetector-และสิ่งที่มันบอกไม่ได้">ตัวเลข Downdetector และสิ่งที่มันบอกไม่ได้</h3><ul><li>ในสหรัฐฯ ช่วงพีค มีรายงานปัญหา Outlook มากกว่า 130,000 รายการ (Reuters)</li><li>ทั่วโลก รายงานพีคที่ราว 140,000 รายการในคืนวันพฤหัสฯ สูงกว่าระดับปกติกว่า 2,000 เท่า (Proactive)</li><li>Downdetector โพสต์บน X ว่ารายงานกระจายไปถึง 74 ประเทศและดินแดนภายในราวหนึ่งชั่วโมง</li><li>ช่วง 17:00–18:55 UTC เกือบ 3 ใน 10 ของรายงานมาจากนอกสหรัฐฯ (CNN)</li></ul><p>ตัวเลขพวกนี้ต้องอ่านอย่างระวัง Downdetector นับเฉพาะคนที่เข้าไปกดรายงาน ไม่ใช่จำนวนคนที่ใช้งานไม่ได้จริง คนที่โดนผลกระทบส่วนใหญ่ไม่ได้เข้าไปกดอะไรเลย ตัวเลขจริงจึงน่าจะสูงกว่านี้มาก และแต่ละสำนักข่าวก็ให้ตัวเลขต่างกัน ตั้งแต่ 130,000 ไปจนถึงเกือบ 140,000 หรือ 138,000 (ผู้จัดการออนไลน์) เพราะนับต่างพื้นที่และต่างช่วงเวลา</p><h3 id="ภาคการเงิน">ภาคการเงิน</h3><ul><li>ห้องค้าต้องหันไปใช้โทรศัพท์ WhatsApp และแฟกซ์</li><li>อีเมลของ Deutsche Bank ใช้ได้บ้างไม่ได้บ้าง Euronext และ Nasdaq รายงานปัญหาอีเมล</li><li>นายธนาคารของ Goldman Sachs และ Morgan Stanley ในฮ่องกงเข้าอีเมลและ Teams ไม่ได้</li><li>Richemont ต้องเลื่อนประกาศงบ</li></ul><h3 id="สายการบินและโลจิสติกส์">สายการบินและโลจิสติกส์</h3><ul><li>Alaska Airlines, IndiGo และ Akasa Air แจ้งว่าช่องทางบริการลูกค้าทางอีเมลได้รับผลกระทบ</li><li>Air India ต้องเปลี่ยนเส้นทางอีเมล</li><li>Maersk เตือนลูกค้าว่าอีเมลอัปเดตอาจล่าช้า</li></ul><h3 id="ภาครัฐในเอเชียแปซิฟิกและสหรัฐฯ">ภาครัฐในเอเชียแปซิฟิกและสหรัฐฯ</h3><ul><li>อีเมลของรัฐบาลสิงคโปร์ล่ม</li><li>รัฐบาลญี่ปุ่นยืนยันว่าโครงสร้างระบบสารสนเทศของรัฐได้รับผลกระทบ บางหน่วยงานต้องกลับไปใช้เอกสารกระดาษ</li><li>ศาลฎีกาฟิลิปปินส์ได้รับผลกระทบ</li><li>ในออสเตรเลีย ASIO และตำรวจสหพันธ์ (AFP) ได้รับผลกระทบ บางโรงเรียนต้องงดเรียนออนไลน์ และศาลออนไลน์ของรัฐ NSW สะดุด</li><li>ในสหรัฐฯ สภาผู้แทนราษฎรก็ได้รับผลกระทบ</li></ul><figure><img src="img/1_RXn_RCa0nPO5KF0iTD-XJQ.png" alt="ภาพประกอบออฟฟิศที่จอคอมพิวเตอร์ค้างหมุนโหลด พนักงานต้องคุยโทรศัพท์ จดมือ และส่งแฟกซ์ท่ามกลางกองเอกสาร" width="1024" height="576"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><h3 id="ความเสียหายทางเศรษฐกิจ-ตัวเลขประมาณการ">ความเสียหายทางเศรษฐกิจ: ตัวเลขประมาณการ</h3><p>Patrick Anderson ประธาน Anderson Economic Group ให้สัมภาษณ์ CNN ว่าผู้ใช้ที่ได้รับผลกระทบจนเกิดความสูญเสียทางเศรษฐกิจอาจมากถึง 26 ล้านคนในวันพฤหัสฯ และ 51 ล้านคนในวันศุกร์ และถ้ารวมการเรียกร้องเงินคืน ความเสียหายรวมอาจเกิน 7 พันล้านดอลลาร์</p><p><strong>ตัวเลขนี้เป็นการประมาณการของ think tank ไม่ใช่ตัวเลขที่ยืนยันแล้ว</strong> เห็นพาดหัวข่าวไหนเอาตัวเลขนี้ไปใช้เหมือนข้อเท็จจริง ก็ควรเผื่อใจไว้</p><h3 id="ในไทยกระทบแค่ไหน">ในไทยกระทบแค่ไหน</h3><h3 id="ช่วงเวลาที่คนไทยเจอ">ช่วงเวลาที่คนไทยเจอ</h3><p>PPTV รายงานว่า Downdetector ประเทศไทยเริ่มมีรายงาน Microsoft 365 ล่มตั้งแต่ 00:44 น. วันที่ 13 พ.ย. และขึ้นไปถึง 213 รายการตอน 08:59 น. ในจำนวนนี้</p><ul><li>กว่า 50% เข้าแอปไม่ได้</li><li>27% ล็อกอินไม่ได้</li><li>15% มีปัญหาบนเว็บ</li></ul><p>ตัวเลข 213 ฟังดูไม่เยอะ แต่มันคือภาพ ณ จุดเวลาเดียว และเป็นแค่คนที่เข้าไปกดรายงาน ภาพผลกระทบที่ชัดกว่าในไทยคือประกาศของธนาคารและหน่วยงานต่าง ๆ</p><h3 id="ธนาคารและประกัน">ธนาคารและประกัน</h3><p>กรุงไทย กรุงเทพ กสิกรไทย ไทยพาณิชย์ ttb กรุงศรี ธ.ก.ส. ทิสโก้ และออมสิน ประกาศว่าระบบรับส่งอีเมลขัดข้องหรืองดบริการอีเมลชั่วคราว และให้ลูกค้าติดต่อผ่าน Call Center, LINE หรือสาขาแทน (ออมสินให้โทร 1115) <strong>บริการทางการเงินผ่านแอปและสาขายังใช้ได้ตามปกติ</strong> ส่วนบริษัทประกันอย่างเจนเนอราลี่แจ้งว่าเอกสารเคลมที่ส่งทางอีเมลอาจล่าช้า</p><h3 id="ตลาดทุน">ตลาดทุน</h3><p>นายถิรพันธุ์ สรรพกิจ รองผู้จัดการตลาดหลักทรัพย์แห่งประเทศไทย ยืนยันว่าระบบซื้อขาย ชำระราคา ศูนย์รับฝาก และระบบเปิดเผยข้อมูลบริษัทจดทะเบียนให้บริการได้ตามปกติ ผลกระทบมีแค่การรับอีเมล ส่วน ก.ล.ต. ประสานงานติดตามสถานการณ์</p><p>เคสของ ตลท. เป็นตัวอย่างที่ดี ระบบหลักแยกขาดจากอีเมล พออีเมลล่ม งานหลักก็ยังเดินต่อได้</p><h3 id="ภาครัฐและภาคธุรกิจ">ภาครัฐและภาคธุรกิจ</h3><p>นายกรัฐมนตรีให้สัมภาษณ์ว่าเหตุครั้งนี้ไม่น่าเกี่ยวกับการโจมตีไซเบอร์ แต่ขอตรวจสอบรายละเอียดก่อน ส่วนสภาอุตสาหกรรมแห่งประเทศไทย (ส.อ.ท.) เตือนให้ภาคธุรกิจเร่งรับมือ</p><h3 id="เทียบกับเหตุใหญ่ครั้งก่อน-ๆ">เทียบกับเหตุใหญ่ครั้งก่อน ๆ</h3><p>เพื่อให้เห็นภาพว่าครั้งนี้หนักแค่ไหน ลองเทียบกับเหตุใหญ่ที่เกี่ยวกับ Microsoft ในช่วงสองปีที่ผ่านมา</p><ul><li><strong>CrowdStrike (19 ก.ค. 2567):</strong> อัปเดตซอฟต์แวร์ความปลอดภัยของ CrowdStrike ซึ่งเป็นบริษัทภายนอกผิดพลาด ทำให้ Windows ล่มราว 8.5 ล้านเครื่อง สนามบิน โรงพยาบาล และธนาคารทั่วโลกหยุดชะงัก กว่าจะกู้เครื่องครบใช้เวลาหลายวัน</li><li><strong>Azure Front Door (29–30 ต.ค. 2568):</strong> การเปลี่ยนค่า configuration ใน AFD โดยไม่ตั้งใจ ล่มราว 8.5 ชั่วโมง (15:41–00:05 UTC) กระทบ Azure, Microsoft 365, Xbox, Minecraft และเว็บของลูกค้าจำนวนมาก รวมถึงสายการบิน</li><li><strong>Microsoft 365 (22–23 ม.ค. 2569):</strong> โครงสร้างพื้นฐานบางส่วนในอเมริกาเหนือประมวลผลทราฟฟิกไม่ได้เพราะโหลดสูงระหว่าง maintenance ล่มราว 10 ชั่วโมง ส่วนใหญ่อยู่ในอเมริกาเหนือ</li><li><strong>Microsoft 365 (31 ส.ค.–3 ก.ย. 2569):</strong> ปัญหา core authentication configuration กระทบทั่วโลกหลายวัน ปิด incident วันที่ 3 ก.ย.</li><li><strong>Microsoft 365 (12–13 พ.ย. 2569):</strong> ปัญหาจากการอัปเกรดความจุเครือข่ายที่ทำให้ health check ล้มต่อเนื่อง (สาเหตุเบื้องต้น) ล่มหนักราว 18 ชั่วโมง และราว 25 ชั่วโมงกว่าจะฟื้นวงกว้าง กระทบ 74 ประเทศ เน้นอีเมลและบริการที่ต้องพึ่งอีเมล</li></ul><figure><img src="img/1_-7S-LihR-sGjfUb71xZgAg.png" alt="ตารางเทียบเหตุล่ม 5 ครั้ง: CrowdStrike ก.ค. 2024 กระทบ Windows ~8.5 ล้านเครื่อง, Azure Front Door ~8.5 ชม., Microsoft 365 ม.ค. 2026 ~10 ชม., ส.ค.-ก.ย. หลายวัน และ พ.ย. 2026 หนัก ~18 ชม. ใน 74 ประเทศ" width="1024" height="576"><figcaption>ภาพประกอบสร้างด้วย ChatGPT</figcaption></figure><p>ครั้งนี้ไม่ได้ทำให้คอมพิวเตอร์เปิดไม่ติดแบบ CrowdStrike แต่ล่มนานกว่าเหตุ Azure Front Door ราวสองเท่า และโดนตรงช่องทางสื่อสารหลักของภาครัฐและภาคการเงิน</p><p>อีกเรื่องที่ไม่ควรมองข้ามคือ <strong>นี่เป็นเหตุใหญ่ครั้งที่สองของ Microsoft 365 ในเวลาไม่ถึงสามเดือน</strong> ต่อจากรอบปลายสิงหาคมถึงต้นกันยายน ถ้ามองทั้งช่วงปี 2568–2569 จะเห็นรูปแบบซ้ำกันคือ ความผิดพลาดของ configuration หรือการเปลี่ยนแปลงภายในที่ลามข้ามบริการผ่านชั้นโครงสร้างที่ใช้ร่วมกัน เช่น edge, identity และระบบอีเมลหลังบ้าน องค์กรจึงควรวางแผนแบบที่ถือว่าเหตุแบบนี้เกิดซ้ำได้ ไม่ใช่เหตุสุดวิสัยที่นาน ๆ เจอที</p><h3 id="ข้อจำกัดของข้อมูลในบทความนี้">ข้อจำกัดของข้อมูลในบทความนี้</h3><p>ขอแยกให้ชัดว่าข้อมูลไหนมาจากใคร เพราะน้ำหนักไม่เท่ากัน</p><h3 id="ข้อมูลที่-microsoft-ประกาศเอง">ข้อมูลที่ Microsoft ประกาศเอง</h3><ul><li>สาเหตุ ไทม์ไลน์ของ incident รหัส EX1550543 และ MO1550821 จำนวนบริการที่ได้รับผลกระทบ 20 รายการ และการยืนยันว่าไม่ใช่การโจมตีไซเบอร์ มาจากหน้า status และโพสต์ของ Microsoft</li><li>คำอธิบายสาเหตุเปลี่ยนหลายรอบ และ PIR ฉบับเต็มยังไม่ออก รายละเอียดทางเทคนิคจึงอาจเปลี่ยนได้</li></ul><h3 id="ข้อมูลจากการวัดอิสระ">ข้อมูลจากการวัดอิสระ</h3><ul><li>ตัวเลขทราฟฟิก latency และอัตราการล้มเหลวมาจาก ThousandEyes, Kentik และ Cloudflare ซึ่งวัดจากภายนอก เห็นแค่ฝั่งเครือข่าย ไม่เห็นข้างในระบบของ Microsoft</li><li>ตัวเลข Downdetector คือจำนวนการกดรายงาน ไม่ใช่จำนวนผู้ได้รับผลกระทบ และแต่ละแหล่งนับไม่ตรงกัน</li></ul><h3 id="ข้อมูลประมาณการและข้อมูลทอดที่สอง">ข้อมูลประมาณการและข้อมูลทอดที่สอง</h3><ul><li>ตัวเลข 26 ล้านคน 51 ล้านคน และความเสียหายเกิน 7 พันล้านดอลลาร์ เป็นการประมาณการของ Anderson Economic Group</li><li>รายละเอียดผลกระทบต่อตลาดการเงิน เช่น Richemont และห้องค้า มาจากรายงานที่อ้าง Bloomberg และ Reuters ผ่านสื่ออื่นอีกทอดหนึ่ง</li></ul><h3 id="ช่วงเวลาของข้อมูล">ช่วงเวลาของข้อมูล</h3><ul><li>ข้อมูลครอบคลุมถึงราวบ่ายวันที่ 13 พ.ย. ตามเวลา UTC ณ ตอนนั้นยังไม่พบประกาศปิด incident อย่างเป็นทางการ และยังไม่มี PIR เบื้องต้น ถ้าอ่านบทความนี้หลังจากนั้น ให้เช็กสถานะล่าสุดจาก Microsoft โดยตรง</li></ul><h3 id="ควรทำอะไรต่อ">ควรทำอะไรต่อ</h3><h3 id="สำหรับคนทำงานทั่วไป">สำหรับคนทำงานทั่วไป</h3><ul><li><strong>เช็กอีเมลสำคัญช่วงคืน 12 ถึงคืน 13 พ.ย.</strong> ทั้งที่ส่งออกและที่รอรับ ถ้าไม่แน่ใจว่าถึงไหม ให้ส่งซ้ำหรือโทรยืนยัน อีเมลที่ค้างคิวอาจทยอยเข้ามาภายในกรอบ 48 ชั่วโมงที่ Microsoft ขยายไว้</li><li><strong>ระวังฟิชชิงและโทรศัพท์หลอก</strong> ที่อ้างว่าเป็นฝ่ายไอทีหรือ Microsoft แล้วขอให้รีเซ็ตรหัสผ่าน มิจฉาชีพชอบฉวยจังหวะหลังระบบล่ม</li><li><strong>ถ้ายังมีอาการ</strong> ให้ปิดแล้วเปิดแอปใหม่ หรือลองใช้ Outlook เดสก์ท็อปซึ่งยังเปิดอ่านอีเมลที่ดาวน์โหลดไว้แล้วได้ ไม่ต้องลบ profile หรือลงแอปใหม่ เพราะปัญหาอยู่ฝั่งเซิร์ฟเวอร์</li><li><strong>ลูกค้าธนาคาร</strong> ติดต่อผ่าน Call Center แอป หรือสาขา ธุรกรรมทางการเงินใช้งานได้ปกติ</li></ul><h3 id="สำหรับฝ่ายไอทีและผู้บริหาร">สำหรับฝ่ายไอทีและผู้บริหาร</h3><ul><li><strong>ติดตาม incident EX1550543 และ MO1550821</strong> ใน Microsoft 365 admin center ถ้าเข้าไม่ได้ให้ดูที่ status.cloud.microsoft แล้วอ่าน PIR ตอนที่ออก เอากลไกความล้มเหลวมาเทียบกับระบบของตัวเอง โดยเฉพาะเรื่อง health check และพฤติกรรม retry</li><li><strong>คำนวณ SLA และยื่นขอ service credit</strong> Exchange Online รับประกัน uptime 99.9% ต่อเดือน ถ้าผู้ใช้โดนเต็ม ๆ ราว 18 ชั่วโมง uptime ของเดือน พ.ย. จะเหลือราว 97.5% ซึ่งอยู่ในช่วงที่มีสิทธิ์ได้เครดิต แต่การคำนวณจริงทำเป็น user-minutes ของแต่ละ tenant ตัวเลขขององค์กรคุณจึงอาจไม่เท่านี้</li><li><strong>เตรียมช่องทางสื่อสารสำรองที่ไม่ใช้ identity ของ Microsoft</strong> เช่น กลุ่ม LINE หรือ Signal สำหรับผู้บริหาร รายชื่อเบอร์โทรแบบออฟไลน์ หรือโดเมนอีเมลสำรอง และซ้อมใช้ทุกไตรมาส ถ้าช่องทางสำรองต้องล็อกอินผ่าน Entra ID มันก็ล่มตามได้</li><li><strong>กำหนด minimum viable service</strong> แยกระบบที่ห้ามหยุด เช่น การชำระเงิน การซื้อขาย และการแจ้งลูกค้า ออกจากอีเมล แบบที่ ตลท. ทำได้ในรอบนี้</li><li><strong>ทบทวน automation และ AI agent</strong> ที่พึ่ง Microsoft Graph หรือ Copilot ให้มี fallback รอบนี้ connector ของ OpenAI และ Anthropic ก็ล่มตาม ถ้า workflow สำคัญของคุณวิ่งผ่านเส้นนี้ ต้องรู้ว่าพอมันหยุดแล้วใครทำแทน</li><li><strong>มองระดับนโยบาย</strong> หน่วยงานกำกับอย่าง ธปท. และ ก.ล.ต. ควรพิจารณาเรื่อง concentration risk ของการพึ่งผู้ให้บริการคลาวด์รายเดียวในแผน BCP ของสถาบันการเงิน</li></ul><figure><img src="img/1_BNoCyvz3vjTz3dJ5dNqRWQ.png" alt="ภาพประกอบทีมงานห้าคนประชุมรอบโต๊ะ กลางโต๊ะมีคลาวด์ที่ลิงก์ขาด ต่อกับช่องทางสำรองคือมือถือ เอกสาร โทรศัพท์ และคลาวด์อีกก้อน" width="1024" height="576"></figure><h3 id="ส่งท้าย">ส่งท้าย</h3><p>ถ้าให้สรุปบทเรียนรอบนี้ในประโยคเดียว คงเป็นว่า ระบบที่เราคิดว่าเป็นแค่อีเมล จริง ๆ แล้วเป็นฐานของงานอีกหลายอย่างที่เราไม่ได้นึกถึง ทั้งปฏิทิน การนัดประชุม การแชร์ไฟล์ ระบบความปลอดภัย และ AI ที่เพิ่งเอามาต่อ พอฐานล่มครั้งเดียว ทุกอย่างที่ต่ออยู่ก็หยุดตาม</p><p>เรื่องที่องค์กรควบคุมได้ไม่ใช่ว่า Microsoft จะล่มอีกไหม แต่คือวันที่มันล่ม ทีมเราจะคุยกันทางไหน และงานไหนต้องเดินต่อให้ได้</p><p>ที่ทำงานคุณเจออะไรบ้างช่วงคืนวันพฤหัสฯ ถึงวันศุกร์ที่ผ่านมา ใช้ช่องทางไหนคุยกันแทน หรือมีแผนสำรองที่ได้ผลจริงไหม เล่าไว้ในคอมเมนต์ได้เลยครับ อยากรู้ว่าแต่ละองค์กรรับมือกันยังไง</p><h3 id="อ้างอิง">อ้างอิง</h3><h3 id="แหล่งทางการ">แหล่งทางการ</h3><ul><li><a href="https://x.com/MSFT365Status/status/2120962673911181437">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://x.com/MSFT365Status/status/2121002505911857577">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://x.com/MSFT365Status/status/2121031935010951521">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://x.com/MSFT365Status/status/2121147053484937596">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://twitter.com/MSFT365Status/status/2121172248241348867">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://x.com/MSFT365Status/status/2121199246959378803">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li><li><a href="https://x.com/MSFT365Status/status/2121234739562450970">Microsoft 365 Status บน X: อัปเดตเหตุการณ์</a></li></ul><h3 id="บทวิเคราะห์">บทวิเคราะห์</h3><ul><li><a href="https://x.com/thousandeyes/status/2121006955791618238">ThousandEyes บน X: ข้อมูลการวัดเครือข่ายระหว่างเกิดเหตุ</a></li><li><a href="https://ppc.land/microsofts-outlook-is-back-and-it-brought-18-hours-of-mail-with-it/">PPC Land: Outlook กลับมาพร้อมอีเมลค้าง 18 ชั่วโมง</a></li><li><a href="https://windowsforum.com/news/exchange-online-outage-failed-health-checks-and-how-to-track-ex1550543.452127/">WindowsForum: Exchange Online outage และการติดตาม EX1550543</a></li><li><a href="https://windowsforum.com/news/microsoft-365-outage-server-health-checks-network-rollback-and-an-unconfirmed-root-cause.452150/">WindowsForum: health check, network rollback และสาเหตุที่ยังไม่ยืนยัน</a></li><li><a href="https://windowsforum.com/news/microsoft-365-outage-investigation-secure-connection-overload-and-network-rollback.452133/">WindowsForum: secure connection overload และ network rollback</a></li><li><a href="https://windowsforum.com/news/exchange-online-ex1550543-delayed-mail-hybrid-impact-and-recovery-guidance.452155/">WindowsForum: อีเมลล่าช้าและแนวทางกู้คืน</a></li><li><a href="https://windowsforum.com/news/microsoft-365-and-azure-outages-what-five-incidents-reveal-about-causes-and-recovery.452116/">WindowsForum: เหตุล่ม 5 ครั้งของ Microsoft 365 และ Azure</a></li><li><a href="https://windowsforum.com/threads/azure-front-door-outage-2025-how-a-config-change-disrupted-azure-and-microsoft-services.387105/">WindowsForum: Azure Front Door outage 2025</a></li><li><a href="https://statusstack.com/blog/microsoft-365-exchange-online-outage-november-12-2026">StatusStack: Microsoft 365 Exchange Online outage 12 พ.ย. 2026</a></li><li><a href="https://statusstack.com/blog/microsoft-365-august-2026-outage">StatusStack: Microsoft 365 outage สิงหาคม 2026</a></li><li><a href="https://lazyadmin.nl/office-365/microsoft-365-outage-november-2026/">LazyAdmin: Microsoft 365 outage November 2026</a></li><li><a href="https://convergedigest.com/microsoft-365-outage-second-day-authentication-routing-2026/">Converge Digest: วันที่สองของเหตุล่ม authentication และ routing</a></li><li><a href="https://petri.com/microsoft-deploys-patch-stabilize-microsoft-365-outage/">Petri: Microsoft ออก patch เพื่อทำให้ระบบเสถียร</a></li><li><a href="https://cxtoday.com/microsoft-outage-cut-agents-off-from-the-contact-center">CX Today: ผลกระทบต่อ contact center</a></li><li><a href="https://en.wikipedia.org/wiki/2024_CrowdStrike-related_IT_outages">Wikipedia: 2024 CrowdStrike-related IT outages</a></li></ul><h3 id="ข่าว">ข่าว</h3><ul><li><a href="https://www.cnn.com/2026/11/12/business/live-news/microsoft-global-outage-intl-hnk">CNN: Microsoft global outage live news</a></li><li><a href="https://www.cnbc.com/2026/11/12/microsoft-outage-outlook-aws-google.html">CNBC: Microsoft outage</a></li><li><a href="https://www.nbcnews.com/tech/tech-news/live-blog/microsoft-outage-outlook-teams-updates-fix-rcna609118">NBC News: Microsoft outage live blog</a></li><li><a href="https://www.aljazeera.com/news/2026/11/13/microsoft-hit-by-global-outages-what-happened-and-why">Al Jazeera: Microsoft hit by global outages</a></li><li><a href="https://www.theregister.com/saas/2026/11/13/microsofts-massive-m365-outage-stretches-past-20-hours-as-its-fixes-keep-failing/5309609">The Register: M365 outage ลากยาวเกิน 20 ชั่วโมง</a></li><li><a href="https://www.theregister.com/2026/01/23/microsoft_365_outage/">The Register: Microsoft 365 outage มกราคม 2026</a></li><li><a href="https://www.windowscentral.com/microsoft/we-are-deeply-sorry-microsoft-apologizes-for-major-outage-that-knocked-outlook-teams-and-microsoft-365-offline-for-24-hours-insists-it-wasnt-ai-that-caused-it">Windows Central: Microsoft ขอโทษหลังเหตุล่ม 24 ชั่วโมง</a></li><li><a href="https://www.bleepingcomputer.com/news/microsoft/massive-microsoft-365-outage-disrupts-outlook-teams-copilot-worldwide/">BleepingComputer: Microsoft 365 outage กระทบ Outlook, Teams, Copilot</a></li><li><a href="https://techcrunch.com/2026/11/12/microsofts-outlook-email-hit-by-new-outage/">TechCrunch: Outlook ล่มอีกรอบ</a></li><li><a href="https://www.geekwire.com/2026/a-huge-pain-in-the-ass-microsoft-365-starts-to-recover-after-a-daylong-global-email-blackout/">GeekWire: Microsoft 365 เริ่มฟื้นหลังอีเมลดับทั้งวัน</a></li><li><a href="https://asia.nikkei.com/business/technology/microsoft-outage-spills-into-asia-pacific-despite-partial-recovery">Nikkei Asia: ผลกระทบลามถึงเอเชียแปซิฟิก</a></li><li><a href="https://www.techradar.com/news/live/outlook-outage-nov-2026">TechRadar: Outlook outage live</a></li><li><a href="https://www.pptvhd36.com/news/%E0%B9%84%E0%B8%AD%E0%B8%97%E0%B8%B5/287047">PPTV: Microsoft 365 ล่มในไทย</a></li><li><a href="https://www.thaipbs.or.th/news/content/572662">Thai PBS</a></li><li><a href="https://thestandard.co/microsoft-365-global-outage-impacts/">THE STANDARD: ผลกระทบ Microsoft 365 ล่มทั่วโลก</a></li><li><a href="https://mgronline.com/onlinesection/detail/9690000108609">ผู้จัดการออนไลน์</a></li><li><a href="https://www.prachachat.net/finance/news-2096175">ประชาชาติธุรกิจ</a></li><li><a href="https://www.thansettakij.com/finance/673713">ฐานเศรษฐกิจ (การเงิน)</a></li><li><a href="https://www.thansettakij.com/technology/673719">ฐานเศรษฐกิจ (เทคโนโลยี)</a></li><li><a href="https://www.posttoday.com/business/stockholder/751937">โพสต์ทูเดย์</a></li><li><a href="https://www.kaohoon.com/news/local/880859">ข่าวหุ้น</a></li><li><a href="https://www.infoquest.co.th/2026/679248">InfoQuest</a></li><li><a href="https://www.dailynews.co.th/news/6357119/">เดลินิวส์</a></li><li><a href="https://www.naewna.com/n/top-stories/164509/">แนวหน้า</a></li><li><a href="https://www.matichon.co.th/foreign/news_5973473">มติชน</a></li><li><a href="https://siamrath.co.th/economy/335324">สยามรัฐ</a></li></ul>
