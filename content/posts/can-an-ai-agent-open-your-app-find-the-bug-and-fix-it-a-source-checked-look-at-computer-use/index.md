+++
title = "ให้ AI เปิดแอป หา Bug แล้วแก้เอง ตอนนี้ทำได้จริงแค่ไหน: สรุป Computer Use ฉบับเช็กแหล่งที่มาแล้ว"
description = "ใครคุม browser กับ desktop ได้บ้าง เบื้องหลังทำงานยังไง benchmark บอกอะไร ความเสี่ยงอยู่ตรงไหน และวิธีลองเองแบบไม่เอาเครื่องตัวเองไปเสี่ยง"
date = 2026-12-20T17:33:56Z
updated = 2026-12-20T17:33:56Z
slug = "can-an-ai-agent-open-your-app-find-the-bug-and-fix-it-a-source-checked-look-at-computer-use"

[taxonomies]
tags = ["ai-agent", "software-development", "artificial-intelligence", "cybersecurity", "productivity"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B9%83%E0%B8%AB%E0%B9%89-ai-%E0%B9%80%E0%B8%9B%E0%B8%B4%E0%B8%94%E0%B9%81%E0%B8%AD%E0%B8%9B-%E0%B8%AB%E0%B8%B2-bug-%E0%B9%81%E0%B8%A5%E0%B9%89%E0%B8%A7%E0%B9%81%E0%B8%81%E0%B9%89%E0%B9%80%E0%B8%AD%E0%B8%87-%E0%B8%95%E0%B8%AD%E0%B8%99%E0%B8%99%E0%B8%B5%E0%B9%89%E0%B8%97%E0%B8%B3%E0%B9%84%E0%B8%94%E0%B9%89%E0%B8%88%E0%B8%A3%E0%B8%B4%E0%B8%87%E0%B9%81%E0%B8%84%E0%B9%88%E0%B9%84%E0%B8%AB%E0%B8%99-%E0%B8%AA%E0%B8%A3%E0%B8%B8%E0%B8%9B-computer-use-%E0%B8%89%E0%B8%9A%E0%B8%B1%E0%B8%9A%E0%B9%80%E0%B8%8A%E0%B9%87%E0%B8%81%E0%B9%81%E0%B8%AB%E0%B8%A5%E0%B9%88%E0%B8%87%E0%B8%97%E0%B8%B5%E0%B9%88%E0%B8%A1%E0%B8%B2%E0%B9%81%E0%B8%A5%E0%B9%89%E0%B8%A7-d666ff014d69"
post_id = "d666ff014d69"
story_id = "56fee0bd7aa3"
twin_slug = "can-an-ai-agent-open-your-app-find-the-bug-and-fix-it-a-source-checked-look-at-computer-use"
twin_post_id = "56fee0bd7aa3"
reading_minutes = 20
word_count = 5635
cover = "img/1_OBBeGt8Cnj3823VHNP4IeQ.png"
cover_width = 1458
cover_height = 1090
cover_alt = "ภาพวาดหน้ากลมสีม่วงมีเส้นประโยงไปยังหน้าต่างแอปสองบาน มีเคอร์เซอร์ชี้ปุ่ม ก้อนเมฆอยู่ด้านบน และแล็ปท็อปที่พับอยู่ใกล้ ๆ"

[[extra.headings]]
id = "สรุปสั้นสำหรับคนรีบ"
level = 3
text = "สรุปสั้นสำหรับคนรีบ"

[[extra.headings]]
id = "ก่อนอ่านต่อ-ตัวเลขในบทความนี้มาจากไหน"
level = 3
text = "ก่อนอ่านต่อ: ตัวเลขในบทความนี้มาจากไหน"

[[extra.headings]]
id = "เช็กข่าวที่เล่าต่อกันอยู่-อะไรจริง-อะไรต้องแก้"
level = 3
text = "เช็กข่าวที่เล่าต่อกันอยู่: อะไรจริง อะไรต้องแก้"

[[extra.headings]]
id = "codex-cloud-ได้-browser-และ-desktop"
level = 3
text = "Codex Cloud ได้ browser และ desktop"

[[extra.headings]]
id = "cursor-กลายเป็น-grok-build"
level = 3
text = "Cursor กลายเป็น Grok Build"

[[extra.headings]]
id = "สาม-repo-บน-github-ที่คนพูดถึง"
level = 3
text = "สาม repo บน GitHub ที่คนพูดถึง"

[[extra.headings]]
id = "ตอนนี้ใครคุมอะไรได้บ้าง"
level = 3
text = "ตอนนี้ใครคุมอะไรได้บ้าง"

[[extra.headings]]
id = "เบื้องหลัง-agent-มอง-หน้าจอยังไง"
level = 3
text = "เบื้องหลัง: agent “มอง” หน้าจอยังไง"

[[extra.headings]]
id = "2-dom-accessibility-tree-ref"
level = 3
text = "2. DOM / accessibility tree + ref"

[[extra.headings]]
id = "3-playwright-cdp-webdriver-bidi-ตรง-ๆ"
level = 3
text = "3. Playwright / CDP / WebDriver BiDi ตรง ๆ"

[[extra.headings]]
id = "4-mcp-server-หรือ-cli-skill"
level = 3
text = "4. MCP server หรือ CLI + skill"

[[extra.headings]]
id = "เรื่อง-token-ระหว่าง-mcp-กับ-cli-ที่เข้าใจผิดกันเยอะ"
level = 3
text = "เรื่อง token ระหว่าง MCP กับ CLI ที่เข้าใจผิดกันเยอะ"

[[extra.headings]]
id = "เอาไปใช้ทำอะไรได้จริง-และยังพังตรงไหน"
level = 3
text = "เอาไปใช้ทำอะไรได้จริง และยังพังตรงไหน"

[[extra.headings]]
id = "ตัวอย่างที่มีหลักฐาน"
level = 3
text = "ตัวอย่างที่มีหลักฐาน"

[[extra.headings]]
id = "จุดที่ยังพัง"
level = 3
text = "จุดที่ยังพัง"

[[extra.headings]]
id = "benchmark-บอกอะไรเรา-และไม่ได้บอกอะไร"
level = 3
text = "Benchmark บอกอะไรเรา (และไม่ได้บอกอะไร)"

[[extra.headings]]
id = "ความเร็ว-ต้นทุน-และ-captcha"
level = 3
text = "ความเร็ว ต้นทุน และ CAPTCHA"

[[extra.headings]]
id = "เรื่องที่ควรกังวลที่สุด-security"
level = 3
text = "เรื่องที่ควรกังวลที่สุด: security"

[[extra.headings]]
id = "แต่ละเจ้ากันไว้ยังไง"
level = 3
text = "แต่ละเจ้ากันไว้ยังไง"

[[extra.headings]]
id = "ลองเองวันนี้-ให้-agent-เปิดแอป-หา-bug-แก้-แล้วพิสูจน์"
level = 3
text = "ลองเองวันนี้: ให้ agent เปิดแอป หา bug แก้ แล้วพิสูจน์"

[[extra.headings]]
id = "ทางเลือก-b-playwright-mcp"
level = 3
text = "ทางเลือก B: Playwright MCP"

[[extra.headings]]
id = "ทางเลือก-c-codex-cloud"
level = 3
text = "ทางเลือก C: Codex Cloud"

[[extra.headings]]
id = "ทางเลือก-d-แอป-desktop"
level = 3
text = "ทางเลือก D: แอป desktop"

[[extra.headings]]
id = "8-ข้อที่ควรทำก่อนปล่อย-agent-ให้คลิกเอง"
level = 3
text = "8 ข้อที่ควรทำก่อนปล่อย agent ให้คลิกเอง"

[[extra.headings]]
id = "ปี-2027-จะไปทางไหน"
level = 3
text = "ปี 2027 จะไปทางไหน"

[[extra.headings]]
id = "ถ้าจะเริ่มพรุ่งนี้-ทำแค่นี้ก่อน"
level = 3
text = "ถ้าจะเริ่มพรุ่งนี้ ทำแค่นี้ก่อน"

[[extra.headings]]
id = "แหล่งอ้างอิง"
level = 3
text = "แหล่งอ้างอิง"

[[extra.headings]]
id = "แหล่งทางการ"
level = 3
text = "แหล่งทางการ"

[[extra.headings]]
id = "บทวิเคราะห์และงานวิจัย"
level = 3
text = "บทวิเคราะห์และงานวิจัย"

[[extra.headings]]
id = "ข่าว"
level = 3
text = "ข่าว"

[[extra.images]]
id = "1*OBBeGt8Cnj3823VHNP4IeQ"
file = "1_OBBeGt8Cnj3823VHNP4IeQ.png"
src = "img/1_OBBeGt8Cnj3823VHNP4IeQ.png"
width = 1458
height = 1090
alt = "ภาพวาดหน้ากลมสีม่วงมีเส้นประโยงไปยังหน้าต่างแอปสองบาน มีเคอร์เซอร์ชี้ปุ่ม ก้อนเมฆอยู่ด้านบน และแล็ปท็อปที่พับอยู่ใกล้ ๆ"
original_url = "https://cdn-images-1.medium.com/max/1024/1*OBBeGt8Cnj3823VHNP4IeQ.png"

[[extra.images]]
id = "1*nNaWUbYfRag5K8qP_K6Bxg"
file = "1_nNaWUbYfRag5K8qP_K6Bxg.png"
src = "img/1_nNaWUbYfRag5K8qP_K6Bxg.png"
width = 1024
height = 762
alt = "ตารางเครื่องมือ coding agent 9 กลุ่ม ณ ธ.ค. 2026 บอกสิ่งที่คุมได้ ที่รัน และสถานะ: Codex Cloud, Codex desktop, Claude Code, Google Antigravity, Devin, Grok Build, GitHub Copilot, Playwright MCP/CLI และ agent-browser/agent-desktop"
original_url = "https://cdn-images-1.medium.com/max/1024/1*nNaWUbYfRag5K8qP_K6Bxg.png"

[[extra.images]]
id = "1*FKH1c5I_eAMQ3TnwBveoSw"
file = "1_FKH1c5I_eAMQ3TnwBveoSw.png"
src = "img/1_FKH1c5I_eAMQ3TnwBveoSw.png"
width = 1024
height = 766
alt = "สองวิธีที่ agent มองหน้าจอ: ใช้ภาพหน้าจอได้กับทุกแอปแต่ช้ากว่าและคลิกพลาดได้ ส่วน accessibility tree ที่อ้างอิงแบบ @e4 เร็วกว่าแต่มองไม่เห็นถ้าแอปไม่มี tree หรือชื่อกำกับ"
original_url = "https://cdn-images-1.medium.com/max/1024/1*FKH1c5I_eAMQ3TnwBveoSw.png"

[[extra.images]]
id = "1*KZ-E5ygWEYplJaB1Qg1BQg"
file = "1_KZ-E5ygWEYplJaB1Qg1BQg.png"
src = "img/1_KZ-E5ygWEYplJaB1Qg1BQg.png"
width = 1024
height = 762
alt = "เทียบ token ของ MCP กับ CLI: ผลทดสอบเก่าราว 114,000 ต่อ 27,000 ผลปี 2026 ต่างกันไม่เกิน 25 ต่อขั้นตอน บวก schema ของ MCP ราว 4,400 ต่อ request ส่วน flow ยาวของ Slack MCP ใช้ราว 3.8 ล้าน CLI ราว 6 ล้าน"
original_url = "https://cdn-images-1.medium.com/max/1024/1*KZ-E5ygWEYplJaB1Qg1BQg.png"

[[extra.images]]
id = "1*NXxO-o3S5W-I0kMlFC_S7w"
file = "1_NXxO-o3S5W-I0kMlFC_S7w.png"
src = "img/1_NXxO-o3S5W-I0kMlFC_S7w.png"
width = 1024
height = 765
alt = "ตาราง OSWorld: ฉบับแรกมนุษย์ได้ 72.36% โมเดลดีที่สุดปี 2024 ได้ 12.24%; ฉบับ Verified อันดับหนึ่ง 90.19%, Claude Fable 5 85.0%, GPT-5.4 75%; ฉบับ 2.0 Claude Opus 4.8 ทำสำเร็จ 20.6% และ GPT-5.5 ราว 14%"
original_url = "https://cdn-images-1.medium.com/max/1024/1*NXxO-o3S5W-I0kMlFC_S7w.png"

[[extra.images]]
id = "1*92e4_UFIH0w7Sci8TdQEMQ"
file = "1_92e4_UFIH0w7Sci8TdQEMQ.png"
src = "img/1_92e4_UFIH0w7Sci8TdQEMQ.png"
width = 1024
height = 763
alt = "แผนภาพ prompt injection: agent อ่านคำสั่งที่ซ่อนในหน้าเว็บแล้วอาจทำข้อมูลรั่ว ทางป้องกันคือ sandbox บัญชีทดสอบ egress allowlist และให้คนรีวิวก่อน merge"
original_url = "https://cdn-images-1.medium.com/max/1024/1*92e4_UFIH0w7Sci8TdQEMQ.png"

[[extra.images]]
id = "1*BlC7MOm_dAhPgWUIArw5TA"
file = "1_BlC7MOm_dAhPgWUIArw5TA.png"
src = "img/1_BlC7MOm_dAhPgWUIArw5TA.png"
width = 1024
height = 761
alt = "ขั้นตอน 5 ข้อ: เปิด /settings, ติ๊ก Email reminders แล้ว reload ค่าหาย, หาสาเหตุแล้วแก้, ทำซ้ำเพื่อยืนยัน, เขียน Playwright test ให้รันใน CI แล้วแนบภาพก่อนและหลังใน PR"
original_url = "https://cdn-images-1.medium.com/max/1024/1*BlC7MOm_dAhPgWUIArw5TA.png"
+++

<figure><img src="img/1_OBBeGt8Cnj3823VHNP4IeQ.png" alt="ภาพวาดหน้ากลมสีม่วงมีเส้นประโยงไปยังหน้าต่างแอปสองบาน มีเคอร์เซอร์ชี้ปุ่ม ก้อนเมฆอยู่ด้านบน และแล็ปท็อปที่พับอยู่ใกล้ ๆ" width="1458" height="1090"></figure><p>วันที่ 30 พฤศจิกายน 2026 มีประกาศสองเรื่องออกมาในวันเดียวกัน</p><p>เรื่องแรกมาจาก OpenAI บัญชี @OpenAIDevs โพสต์ว่า Codex ใช้ browser และ desktop ใน Codex Cloud ได้แล้ว สั่งให้มัน build ฟีเจอร์ ทดสอบ หรือ reproduce bug บน VM ฝั่ง cloud ได้เลย แล้วเราจะเข้าไปลองแอปเองผ่าน private preview link หรือ SSH เข้าเครื่องก็ได้</p><p>เรื่องที่สองมาจาก grok.com ซึ่งประกาศว่า Cursor (ที่ SpaceX ซื้อไปตั้งแต่กลางเดือนสิงหาคม) ถูกรวมเข้ากับผลิตภัณฑ์ coding ของ SpaceXSI ภายใต้ชื่อเดียวคือ <strong>Grok Build</strong> และในประกาศเดียวกันก็บอกว่า agent ของ Grok Build ขับแอป desktop และตรวจงาน UI ได้ ทั้งบนเครื่องเราและบน cloud VM</p><p>สองข่าวนี้ชี้ไปทางเดียวกัน coding agent ไม่ได้หยุดอยู่ที่การเขียนโค้ดแล้วรอเรากด run อีกแล้ว มันเปิดแอปเอง คลิกเอง ดูผลเอง แล้วส่ง screenshot หรือวิดีโอกลับมาเป็นหลักฐาน คำถามที่ developer อย่างเราควรถามจึงไม่ใช่ว่า “ทำได้ไหม” แต่เป็น “ทำได้ดีแค่ไหน คุ้มกับงานแบบไหน และต้องกันอะไรไว้บ้าง”</p><p>บทความนี้รวบรวมจากการไล่เช็กเอกสารทางการ changelog repo บน GitHub และเอกสารที่ยื่นต่อ SEC ส่วนไหนยืนยันจากต้นทางได้ ส่วนไหนเป็นแค่ข่าวหรือความเห็น จะบอกไว้ตรง ๆ ตลอดทาง</p><h3 id="สรุปสั้นสำหรับคนรีบ">สรุปสั้นสำหรับคนรีบ</h3><ul><li><strong>Codex Cloud ได้ Browser Use และ Computer Use แล้ว</strong> ตั้งแต่ 30 พ.ย. 2026 มี preview link ส่วนตัวกับ SSH ให้ใช้ แต่เอกสารของ OpenAI เองก็บอกว่ายังไม่ได้เปิดในทุก cloud task</li><li><strong>Cursor กลายเป็น Grok Build จริง</strong> SpaceX ปิดดีลวันที่ 14 ส.ค. 2026 ตามเอกสาร 8-K ส่วนการเปลี่ยนชื่อเกิดทีหลังคือ 30 พ.ย. 2026 ไม่ได้เกิดพร้อมการซื้อ</li><li><strong>เทคนิคกำลังย้ายจาก “ดูภาพหน้าจอ” ไป “อ่าน accessibility tree”</strong> เพราะเร็วกว่า นิ่งกว่า และไม่ต้องเดาพิกัด pixel แต่ vision ยังจำเป็นกับ canvas เกม และแอปที่ไม่มี tree ให้อ่าน</li><li><strong>งานสั้นทำได้ดีแล้ว งานยาวยังพังบ่อย</strong> บน OSWorld 2.0 ที่เป็นงานยาวเฉลี่ยราว 1.6 ชั่วโมงต่องาน โมเดลที่ดีที่สุดทำสำเร็จแค่ 20.6%</li><li><strong>Prompt injection ยังไม่มีใครแก้ได้</strong> OpenAI ยอมรับเองว่าน่าจะไม่มีวันแก้ได้หมด วิธีที่พึ่งได้จริงคือ sandbox บัญชีทดสอบ จำกัด domain และให้คนรีวิวก่อน merge</li></ul><h3 id="ก่อนอ่านต่อ-ตัวเลขในบทความนี้มาจากไหน">ก่อนอ่านต่อ: ตัวเลขในบทความนี้มาจากไหน</h3><p>วงการนี้ขยับเร็วมาก ข้อมูลหลายชิ้นเพิ่งออกมาได้ 1–3 สัปดาห์ และ Codex Cloud กับ Agents Window ของ Grok Build ก็ยังอยู่ในช่วง beta หน้าเอกสารอาจเปลี่ยนได้ทุกเมื่อ เลยขอแยกระดับความน่าเชื่อถือไว้แบบนี้</p><ul><li><strong>ยืนยันจากต้นทาง</strong> หมายถึงมาจากเอกสารทางการ ประกาศของบริษัท repo หรือเอกสาร SEC โดยตรง</li><li><strong>มีรายงาน</strong> หมายถึงมาจากสื่อหรือบทวิเคราะห์ที่อ่านต้นทางมาอีกทอดหนึ่ง หรือผู้ใช้เล่าประสบการณ์</li><li><strong>ความเห็นหรือการคาดการณ์</strong> จะเขียนกำกับไว้ชัดว่าเป็นการคาดเดา</li></ul><p>อีกเรื่องที่ต้องระวังคือ <strong>ตัวเลข benchmark และตัวเลขด้าน security หลายตัวเป็นตัวเลขที่บริษัทรายงานเองจากชุดทดสอบภายใน</strong> ไม่ใช่ผลจากการทดสอบอิสระ จะบอกกำกับไว้ทุกครั้งที่เจอ ส่วนยอด star บน GitHub เปลี่ยนเร็วและแต่ละเว็บแสดงไม่ตรงกัน ถ้าใครจะเอาไปอ้างต่อ แนะนำให้เปิดดูบน GitHub เองในวันที่ใช้</p><h3 id="เช็กข่าวที่เล่าต่อกันอยู่-อะไรจริง-อะไรต้องแก้">เช็กข่าวที่เล่าต่อกันอยู่: อะไรจริง อะไรต้องแก้</h3><h3 id="codex-cloud-ได้-browser-และ-desktop">Codex Cloud ได้ browser และ&nbsp;desktop</h3><p>ส่วนนี้ถูกต้องเป็นหลัก มีจุดเดียวที่ต้องแก้คือวันที่ ประกาศออกมาวันที่ 30 พ.ย. 2026 ไม่ใช่ต้นเดือนธันวาคมอย่างที่เล่าต่อกัน</p><ul><li><strong>ใช้ browser และ desktop บน cloud VM ได้ (ยืนยันจากต้นทาง)</strong> โพสต์ของ @OpenAIDevs บอกว่าใช้ build และ test ฟีเจอร์ หรือ reproduce bug ได้ เปิดให้ผู้ใช้ Plus, Pro และ Business</li><li><strong>เครื่องมือแยกเป็นสองตัว (ยืนยันจากต้นทาง)</strong> เอกสารของ OpenAI แยก Browser Use ไว้สำหรับเปิด URL ทำงานกับหน้าเว็บแล้วตรวจผล ส่วน Computer Use ใช้คุมแอปอื่นบนเครื่อง cloud ทั้งคู่รันบน cloud และไม่ต้องติดตั้ง Playwright เอง</li><li><strong>ดูและเข้าถึงแอปได้สามทาง (ยืนยันจากต้นทาง ส่วนรายละเอียด UI เป็นรายงาน)</strong> Desktop ที่เปิดดูหน้าจอ VM และกด Take over ได้, HTTP Preview ที่เป็นลิงก์ HTTPS ส่วนตัว และ SSH ที่ตั้งค่าผ่าน desktop app</li><li><strong>ไม่ได้มีในทุก task (ยืนยันจากต้นทาง)</strong> หัวข้อข้อจำกัดในเอกสาร Cloud environments ของ OpenAI เขียนไว้ว่า Browser Use กับ Computer Use ยังใช้ไม่ได้ในทุก cloud task และการเข้าถึง Desktop viewer ก็ขึ้นกับเวอร์ชันแอปและ workspace ด้วย</li><li><strong>ทำงานต่อหลังปิด laptop (มีรายงาน)</strong> สื่อหลายแห่งรายงานตรงกัน แต่ไม่ได้มาจากเอกสารทางการโดยตรง</li><li><strong>Plus ได้ RAM ของ VM น้อยกว่า (มีรายงาน ยังยืนยันไม่ได้)</strong> มีรายงานว่า task ของแผน Plus ได้หน่วยความจำ VM ครึ่งเดียวของ Pro และ Business แต่ยังหาเอกสารต้นทางมายืนยันไม่ได้</li></ul><p>นอกจากนี้ OpenAI ยังอัปเดต Codex Cloud ต่อเนื่องตั้งแต่ DevDay 2026 เช่น short-lived credentials ผ่าน OIDC, ต่อ database ด้วย TCP over Tailscale, รองรับ GitHub Enterprise Cloud และ GitLab และได้ HIPAA eligibility ส่วนใน Enterprise workspace ทั้ง Browser Use และ Computer Use จะอยู่ใต้กฎ Global Agent Security ขององค์กร</p><h3 id="cursor-กลายเป็น-grok-build">Cursor กลายเป็น Grok&nbsp;Build</h3><p>ข้อนี้หลายคนน่าจะสงสัยที่สุด คำตอบคือ <strong>จริง และยืนยันได้จากเอกสารต้นทางทั้งสองขั้น</strong> แต่ต้องแยกไทม์ไลน์ให้ถูก</p><ul><li><strong>การซื้อกิจการ (ยืนยันจากเอกสาร SEC)</strong> SpaceX ยื่น 8-K ระบุว่าการควบรวมมีผลวันที่ 14 ส.ค. 2026 โดยแปลงหุ้น Cursor เป็นหุ้น Class A ของ SpaceX 389,289,254 หุ้น อิงมูลค่า equity ของ Cursor ที่ 60.0 พันล้านดอลลาร์ และ Cursor ยังอยู่ต่อในฐานะบริษัทลูกที่ SpaceX ถือหุ้นทั้งหมด ส่วนสัญญาควบรวมลงนามไปตั้งแต่ 16 มิ.ย. 2026</li><li><strong>ตัวเลข 60 พันล้านไม่ใช่ตัวเลขทางบัญชี</strong> รายงานผลประกอบการฉบับหลังที่ยื่น SEC ระบุ purchase consideration ตามหลัก GAAP ไว้ที่ 42.5 พันล้านดอลลาร์ ถ้าจะอ้างมูลค่าดีล ควรบอกให้ชัดว่าใช้ตัวเลขไหน</li><li><strong>การเปลี่ยนชื่อ (ยืนยันจากประกาศของบริษัท)</strong> ประกาศบน grok.com วันที่ 30 พ.ย. 2026 บอกว่า Cursor desktop app กลายเป็น Grok Build desktop app และ Grok Build TUI เป็นเครื่องมือฝั่ง terminal ที่ใช้ agent harness ของ Cursor</li><li><strong>Computer use มีมาด้วย (ยืนยันจากประกาศของบริษัท)</strong> agent ขับแอป desktop และตรวจงาน UI ได้ทั้งบนเครื่องและบน cloud VM</li><li><strong>สิ่งที่คนใช้ Cursor ต้องรู้</strong> ใครที่ tag @Cursor ใน Slack, GitHub, Linear หรือ Jira ต้องเปลี่ยนไปใช้ @Build ตั้งแต่ 7 ธ.ค. ส่วน automation ฝั่ง CLI และ API ยังทำงานได้ตามเดิม และ Agents Window ที่เขียนใหม่ยังอยู่ใน open beta</li></ul><h3 id="สาม-repo-บน-github-ที่คนพูดถึง">สาม repo บน GitHub ที่คนพูดถึง</h3><p>ทั้งสาม repo มีอยู่จริงและยัง active อยู่ (ยืนยันจาก repo) แต่ที่เล่ากันว่า “ติด trending เดือนพฤศจิกายน” ยังหาหน้า GitHub Trending ของช่วงนั้นมายืนยันตรง ๆ ไม่ได้ ส่วนนั้นเลยนับเป็นรายงาน</p><ul><li><strong>vercel-labs/agent-desktop</strong> เป็น CLI และ C library เขียนด้วย Rust ให้ agent อ่าน accessibility tree ของแอป desktop บน macOS, Windows และ Linux ออกมาเป็น JSON พร้อม ref ของแต่ละ element ไม่ต้องใช้ screenshot และในตัวไม่มีโมเดลอะไรเลย ออก v1.0.2 ราวปลายเดือนตุลาคม 2026</li><li><strong>vercel-labs/agent-browser</strong> เป็น native Rust CLI สำหรับให้ agent เปิดหน้าเว็บ อ่านเป็น accessibility tree แล้วสั่งงาน element จาก shell รองรับ CDP, Firefox ผ่าน WebDriver BiDi และมีโหมด MCP</li><li><strong>pingdotgg/t3code</strong> ไม่ได้คุม browser เอง แต่เป็นหน้าจอเดียวไว้สั่งงาน agent หลายตัว เช่น Claude Code, Codex, Antigravity และ Copilot จากคอมหรือมือถือ ยังเป็น pre-1.0 (v0.1.x) ใช้ license MIT</li></ul><h3 id="ตอนนี้ใครคุมอะไรได้บ้าง">ตอนนี้ใครคุมอะไรได้บ้าง</h3><p>Medium ทำตารางไม่ได้ เลยขอไล่เป็นรายเจ้า โดยดูสี่เรื่องคือ คุมอะไรได้ รันที่ไหน เข้าถึงยังไง และสุกงอมแค่ไหน (ภาพสรุปเป็นตารางอยู่ใต้หัวข้อนี้)</p><ul><li><strong>OpenAI Codex (Cloud)</strong> คุม browser และแอปอื่นใน VM ได้ มี preview link และ SSH รันบน cloud VM ของ OpenAI เปิดให้ Plus (มีรายงานว่าราคา 20 ดอลลาร์ต่อเดือน), Pro และ Business ส่วน Enterprise ต้องผ่านกฎ Global Agent Security ถือว่าใหม่มากและยังไม่มีในทุก task</li><li><strong>OpenAI Codex (desktop app)</strong> ใช้ Computer Use กับ built-in browser และ Chrome บนเครื่อง เรียกใช้ด้วย @Browser ใช้ได้ตามแผน ChatGPT</li><li><strong>Claude Code / Claude computer use</strong> คุมจอ เมาส์ และคีย์บอร์ดของเครื่องจริง ถ้าเป็นงานบนเว็บจะเลือกใช้ Claude in Chrome ก่อน รันบนเครื่อง (macOS และ Windows ผ่าน Claude Desktop ส่วน CLI รองรับเฉพาะ macOS) และมี computer use tool ทาง API ใช้ได้กับแผน Pro, Max และ Ultra แต่ใช้ผ่าน Bedrock หรือ Vertex ไม่ได้ ยังเป็น research preview ตั้งแต่ประกาศเมื่อ 23 มี.ค. 2026 และมี background mode ตั้งแต่ ก.ย. 2026</li><li><strong>Claude in Chrome</strong> คุม Chrome ของผู้ใช้ผ่าน extension มีรายงานว่าเปิดให้ทุกแผนที่จ่ายเงินตั้งแต่ 26 ส.ค. 2026</li><li><strong>Google Antigravity</strong> มี Browser Subagent และ browser use ในตัวที่ทดสอบ localhost ได้ ส่วน computer use สำหรับแอป macOS ยังอยู่ใน Insiders build (มีรายงาน) และเอกสาร Gemini API ระบุชัดว่า Antigravity agent ทาง API ยังไม่รองรับ computer use (ยืนยันจากต้นทาง) แผน Pro ราว 20 ดอลลาร์ต่อเดือน และมีคนบ่นเรื่อง quota</li><li><strong>Devin (Cognition)</strong> ได้ Linux desktop เต็มรูปแบบตั้งแต่ Devin 2.2 (24 ก.พ. 2026) และได้ Windows VM เมื่อ 21 พ.ค. 2026 รันบน cloud ของ Cognition และมี Devin Desktop (เดิมคือ Windsurf) สำหรับบนเครื่อง ส่งวิดีโอผลทดสอบกลับมาให้ดู ใช้งานจริงได้แล้ว แต่ทดสอบแค่ flow เดียวต่อ PR</li><li><strong>Grok Build (เดิมคือ Cursor)</strong> computer use บนเครื่องและบน cloud VM รวมถึงรัน agent ผ่าน SSH ได้ Agents Window ยังเป็น open beta</li><li><strong>GitHub Copilot coding agent</strong> เปิด Playwright MCP เป็นค่าเริ่มต้น ใช้รันแอปแล้วแนบ screenshot มากับ PR รันใน sandbox ของ GitHub Actions (มีรายงานว่าเข้าได้เฉพาะ localhost) สถานะ GA</li><li><strong>Playwright MCP / Playwright CLI</strong> ฟรี คุม browser ผ่าน accessibility snapshot และ screenshot รันได้ทั้งบนเครื่องและใน CI ถือว่าสุกงอมที่สุดในกลุ่มนี้</li><li><strong>agent-browser / agent-desktop</strong> ฟรี (Apache-2.0) ตัวแรกคุม browser ตัวหลังคุมแอป desktop ผ่าน accessibility API ใหม่แต่โตเร็ว</li></ul><figure><img src="img/1_nNaWUbYfRag5K8qP_K6Bxg.png" alt="ตารางเครื่องมือ coding agent 9 กลุ่ม ณ ธ.ค. 2026 บอกสิ่งที่คุมได้ ที่รัน และสถานะ: Codex Cloud, Codex desktop, Claude Code, Google Antigravity, Devin, Grok Build, GitHub Copilot, Playwright MCP/CLI และ agent-browser/agent-desktop" width="1024" height="762"></figure><p>อ่านแบบง่าย ๆ ถ้าอยากให้ agent ทำงานต่อหลังปิดเครื่องและแยกขาดจากเครื่องเรา ตัวเลือกคือ Codex Cloud, Devin หรือ Grok Build บน cloud VM ถ้าอยากให้มันคุมแอปบนเครื่องตัวเอง Claude Code กับ Claude Desktop ทำได้ครบที่สุด แต่ก็เสี่ยงที่สุดด้วย เพราะมันทำงานบน desktop จริงที่มีไฟล์และบัญชีของเราอยู่ ส่วนทีมที่ไม่อยากผูกกับเจ้าไหน Playwright CLI/MCP หรือ agent-browser ใช้กับ agent ตัวไหนก็ได้</p><h3 id="เบื้องหลัง-agent-มอง-หน้าจอยังไง">เบื้องหลัง: agent “มอง” หน้าจอยังไง</h3><p>ทุกเครื่องมือในรายการข้างบนต้องแก้โจทย์เดียวกัน คือทำยังไงให้โมเดลภาษารู้ว่าบนหน้าจอมีอะไร แล้วสั่งงานมันได้ ตอนนี้มีวิธีหลักอยู่สี่แบบ แต่ละแบบได้อย่างเสียอย่าง</p><figure><img src="img/1_FKH1c5I_eAMQ3TnwBveoSw.png" alt="สองวิธีที่ agent มองหน้าจอ: ใช้ภาพหน้าจอได้กับทุกแอปแต่ช้ากว่าและคลิกพลาดได้ ส่วน accessibility tree ที่อ้างอิงแบบ @e4 เร็วกว่าแต่มองไม่เห็นถ้าแอปไม่มี tree หรือชื่อกำกับ" width="1024" height="766"></figure><ol><li>Screenshot + vision</li></ol><p>ส่งภาพหน้าจอให้โมเดลดู แล้วโมเดลตอบกลับเป็นพิกัดว่าจะคลิกหรือพิมพ์ตรงไหน Claude computer use, CUA ของ OpenAI, Gemini Computer Use และ desktop ของ Devin ใช้แนวทางนี้</p><ul><li><strong>ข้อดี</strong> ใช้ได้กับทุกแอป รวมถึง canvas เกม และแอปเก่าที่ไม่มีโครงสร้างอะไรให้อ่าน</li><li><strong>ข้อเสีย</strong> ช้าและแพงเพราะต้องส่งภาพทุกรอบ คลิกพลาดตำแหน่งได้ และเปิดช่องให้ prompt injection แบบที่ซ่อนมากับภาพ</li></ul><h3 id="2-dom-accessibility-tree-ref">2. DOM / accessibility tree +&nbsp;ref</h3><p>แทนที่จะดูภาพ ก็อ่านโครงสร้างของหน้าจอแทน ได้ role, ชื่อ และสถานะของแต่ละ element ออกมาเป็น YAML หรือ JSON พร้อม ref แล้วสั่งงานผ่าน ref นั้น Playwright MCP (โหมด snapshot), agent-browser และ agent-desktop ใช้แนวทางนี้</p><ul><li><strong>ข้อดี</strong> ไม่ต้องเดา pixel ผลออกมาคงที่กว่า และ agent-desktop ทำงานแบบ headless เป็นค่าเริ่มต้น เลยไม่แย่งเมาส์ของเรา</li><li><strong>ข้อเสีย</strong> แอปที่ไม่มี accessibility tree จะมองไม่เห็นเลย ปุ่มที่ไม่มี accessible name จะดูเหมือนกันหมด และแอป Electron มักมี tree ขนาดใหญ่มาก</li></ul><h3 id="3-playwright-cdp-webdriver-bidi-ตรง-ๆ">3. Playwright / CDP / WebDriver BiDi ตรง&nbsp;ๆ</h3><p>ให้ agent เขียนหรือรันโค้ด automation เองเลย วิธีนี้เร็ว ทำซ้ำได้ และแปลงเป็น test ได้ทันที แต่ต้องรู้ selector และพอ UI เปลี่ยน test ก็พัง ซึ่งเป็นปัญหาเดิมที่คนเขียน E2E test เจอกันมาตลอด</p><h3 id="4-mcp-server-หรือ-cli-skill">4. MCP server หรือ CLI +&nbsp;skill</h3><p>อันนี้ไม่ใช่วิธีมองหน้าจอ แต่เป็นวิธี “ส่งมอบ” browser ให้ agent ใช้ จะเปิดเป็น tool ผ่าน MCP ซึ่งใช้ได้กับทุก host หรือให้ agent เรียกผ่าน shell ซึ่งไม่ต้องโหลด tool schema ขนาดใหญ่เข้า context ก็ได้ และตรงนี้เองที่มีข้อมูลเก่าวนอยู่เยอะ</p><h3 id="เรื่อง-token-ระหว่าง-mcp-กับ-cli-ที่เข้าใจผิดกันเยอะ">เรื่อง token ระหว่าง MCP กับ CLI ที่เข้าใจผิดกันเยอะ</h3><p>ตัวเลขที่ถูกอ้างบ่อยที่สุดคือ งานเดียวกันใช้ราว 114,000 token ผ่าน MCP เทียบกับราว 27,000 token ผ่าน CLI ต่างกันประมาณ 4 เท่า README ของ Playwright MCP เองก็แนะนำให้ coding agent ใช้ CLI (ทั้งหมดนี้เป็นรายงาน)</p><p>แต่ข้อมูลชุดนั้นเริ่มเก่าแล้ว การวัดซ้ำในปี 2026 (มีรายงาน) พบว่า</p><ul><li>ตั้งแต่ Playwright MCP 0.0.69 ขึ้นไป navigate response ไม่ส่งหน้าเว็บทั้งหน้ากลับมาแล้ว พอวัด MCP 0.0.85 เทียบกับ CLI 0.1.24 ต่างกันไม่เกิน 25 token ต่อขั้นตอน</li><li>ความต่างที่เหลืออยู่จริงคือ tool schema ของ MCP ราว 4,400 token ที่ติดไปกับทุก request</li><li>Slack Engineering วัดกว่า 200 รันแล้วพบว่าใน flow ยาว CLI ใช้ราว 6 ล้าน token ส่วน MCP ใช้ราว 3.8 ล้าน เพราะ CLI ต้องเรียก tool หลายรอบกว่า และการทดสอบของ Ranger ก็พบว่า MCP ทำงานเสร็จเร็วกว่าราวครึ่งหนึ่ง</li></ul><figure><img src="img/1_KZ-E5ygWEYplJaB1Qg1BQg.png" alt="เทียบ token ของ MCP กับ CLI: ผลทดสอบเก่าราว 114,000 ต่อ 27,000 ผลปี 2026 ต่างกันไม่เกิน 25 ต่อขั้นตอน บวก schema ของ MCP ราว 4,400 ต่อ request ส่วน flow ยาวของ Slack MCP ใช้ราว 3.8 ล้าน CLI ราว 6 ล้าน" width="1024" height="762"></figure><p>ส่วนตัวสรุปแบบนี้ อย่าเลือกเครื่องมือจากตัวเลข “4 เท่า” ที่ล้าสมัยไปแล้ว ถ้าเป็นงานสั้นใน coding agent ที่มี shell อยู่แล้ว ใช้ CLI หรือ agent-browser ได้เลย ถ้าเป็นการสำรวจยาวหลายขั้น MCP อาจคุ้มกว่า และถ้าเป็นแอป desktop ให้ลองอ่าน accessibility tree (เช่น agent-desktop) ก่อน แล้วค่อยถอยไปใช้ vision ตอนที่ไม่มี tree ให้อ่านจริง ๆ แนวคิดนี้ตรงกับเอกสารของ Claude Code ที่ให้เลือกเครื่องมือตามลำดับ connector ก่อน แล้ว shell, browser และ computer use เป็นตัวสุดท้าย เพราะเป็นทางที่ครอบคลุมกว้างที่สุดแต่ก็ช้าที่สุด (มีรายงาน)</p><h3 id="เอาไปใช้ทำอะไรได้จริง-และยังพังตรงไหน">เอาไปใช้ทำอะไรได้จริง และยังพังตรงไหน</h3><h3 id="ตัวอย่างที่มีหลักฐาน">ตัวอย่างที่มีหลักฐาน</h3><ul><li><strong>ตรวจ UI แล้วแนบหลักฐานมากับ PR (ยืนยันจาก GitHub Blog)</strong> GitHub แนะนำให้ Copilot coding agent ใช้ Playwright MCP รันแอปใน browser แล้วถ่าย screenshot แนบมากับ pull request ให้ reviewer เห็นผลก่อนต้อง checkout เอง</li><li><strong>Debug UI แบบให้ agent ไล่เอง (ยืนยันจาก GitHub Blog)</strong> ใน case study ชื่อ OctoArcade Copilot agent mode ใช้ Playwright MCP หาสาเหตุที่ navigation header ไปทับเนื้อหาเกม แล้วแก้ให้ทั้งระบบ</li><li><strong>E2E test สำหรับแอป desktop (ยืนยันจาก Cognition)</strong> หลังเปิด PR Devin 2.2 เสนอทดสอบบน desktop ของตัวเองแล้วส่ง screen recording กลับมา ส่วนบน Windows VM ก็ใช้ทำ QA ให้แอป&nbsp;.NET ได้</li><li><strong>Migration พร้อมวิดีโอยืนยัน (มีรายงาน)</strong> มีรายงานว่า Devin ย้ายเว็บ marketing ของ Cognition จาก Astro ไป Next.js และบันทึกวิดีโอการตรวจสอบไว้ด้วย</li><li><strong>Reproduce bug แบบสำรวจ (มีรายงาน)</strong> Codex Cloud ถูกวางไว้สำหรับงานประเภท “เปิด email reminders, reload แล้วดูว่าค่ายังอยู่ไหม” ซึ่งเหมาะกับ Browser Use มากกว่าการนั่งเขียน Playwright suite ตั้งแต่แรก</li><li><strong>งานที่ไม่มี API ให้เรียก</strong> agent-desktop อ่าน Finder, Slack หรือ Visual Studio ผ่าน accessibility tree ได้ ส่วน Anthropic วาง Claude computer use ไว้สำหรับกรณีที่ไม่มี connector ให้ใช้ (ยืนยันจากต้นทาง)</li></ul><h3 id="จุดที่ยังพัง">จุดที่ยังพัง</h3><ul><li>Devin ทดสอบแค่ flow เดียวต่อ PR เลยไม่ได้กันไม่ให้ส่วนอื่นพัง (regression) ยังต้องพึ่ง CI อยู่ (มีรายงาน)</li><li>ภายในวันเดียวหลังเปิดตัว มีผู้ใช้รายงานว่า browser ของ Codex Cloud ตรวจ URL ไม่ผ่านแล้วทิ้ง task ไปเลย (เป็นประสบการณ์ผู้ใช้รายเดียว)</li><li>ปุ่มที่ไม่มี accessible name จะดูเหมือนกันหมดใน snapshot ทำให้ agent ที่อ่าน tree แยกไม่ออก (มีรายงาน)</li><li>Playwright MCP ใน Copilot เปิด browser ไม่ได้ถ้าเครื่องไม่มี Chrome และบางครั้ง agent ก็ทำงานไม่ตรงกับที่สั่งเป๊ะ ๆ (มีรายงาน)</li></ul><h3 id="benchmark-บอกอะไรเรา-และไม่ได้บอกอะไร">Benchmark บอกอะไรเรา (และไม่ได้บอกอะไร)</h3><p>OSWorld เป็น benchmark ที่คนใช้วัด agent ที่ทำงานบน desktop มากที่สุด แต่ตอนนี้มีหลายเวอร์ชันและหลายกระดาน ตัวเลขเลยต้องอ่านอย่างระวัง</p><figure><img src="img/1_NXxO-o3S5W-I0kMlFC_S7w.png" alt="ตาราง OSWorld: ฉบับแรกมนุษย์ได้ 72.36% โมเดลดีที่สุดปี 2024 ได้ 12.24%; ฉบับ Verified อันดับหนึ่ง 90.19%, Claude Fable 5 85.0%, GPT-5.4 75%; ฉบับ 2.0 Claude Opus 4.8 ทำสำเร็จ 20.6% และ GPT-5.5 ราว 14%" width="1024" height="765"></figure><p><strong>OSWorld ต้นฉบับ</strong> paper วัด baseline ของมนุษย์ไว้ที่ 72.36% ส่วนในปี 2024 โมเดลที่ดีที่สุดทำได้แค่ 12.24% (ตัวเลขจาก paper ที่อ่านผ่านแหล่งรอง)</p><ul><li><strong>OSWorld-Verified</strong> อันดับหนึ่งบนกระดานทางการคือ Intelligence-Indeed Agent ที่ 90.19% (รันวันที่ 25 ก.ค. 2026) ส่วนตัวเลขสูงสุดที่ผู้ให้บริการโมเดลรายงานเองคือ Claude Fable 5 ที่ 85.0% และ GPT-5.4 ทำได้ 75% เมื่อเดือนมีนาคม 2026 (มีรายงาน และตัวเลขของโมเดลเป็นตัวเลขที่บริษัทรายงานเอง) จุดที่ต้องระวังคือ Verified ให้รันที่ step budget 15, 50 หรือ 100 และ agent ตัวเดียวกันอาจได้คะแนนเพิ่ม 5–10 คะแนนเมื่อได้ budget มากขึ้น</li><li><strong>OSWorld 2.0 (มิ.ย. 2026)</strong> เป็นงานยาว 108 งานในเจ็ดสาขาอาชีพ มนุษย์ใช้เวลา median ราว 1.6 ชั่วโมงต่องาน และ 69.6% ของงานใช้เวลาเกินหนึ่งชั่วโมง เว็บไซต์ทางการของ OSWorld 2.0 (XLANG Lab, HKU) ระบุว่าที่ 500 steps Claude Opus 4.8 ทำได้ดีที่สุด แต่ทำสำเร็จเพียง 20.6% ของงาน โดยได้ partial score 54.8% ส่วน GPT-5.5 อยู่ที่ราว 14% (ยืนยันจากต้นทาง)</li><li><strong>ตัวเลขที่ยังขัดกัน</strong> มีแหล่งอื่นรายงานตัวเลข OSWorld 2.0 ที่สูงกว่านี้ เช่น 31.43% (Claude Opus 5 บน release v2026.08.08) และอีกแหล่งบอกสูงสุด 44% น่าจะเพราะวัดบน release ของชุดทดสอบคนละรุ่น ตอนนี้ยังหาข้อสรุปที่ตรงกันไม่ได้</li></ul><p>แปลเป็นภาษาคนทำงาน งานสั้นบน desktop ถือว่า “ผ่านแล้ว” ในระดับ benchmark แต่งานยาวหลายขั้นตอนยังล้มเหลวมากกว่าครึ่ง ซึ่งก็ตรงกับที่เห็นในการใช้งานจริง agent ทำ flow เดียวได้ดี แต่ยังไม่พร้อมแทน regression suite ทั้งชุด</p><h3 id="ความเร็ว-ต้นทุน-และ-captcha">ความเร็ว ต้นทุน และ&nbsp;CAPTCHA</h3><ul><li><strong>ความเร็ว</strong> แนวทาง vision ต้องจับภาพหน้าจอทุกขั้น เลยช้ากว่าแนวทาง accessibility tree โดยธรรมชาติ และมีรายงานว่า Devin เห็นหน้าจอที่ความละเอียดแค่ 1024x768</li><li><strong>ต้นทุน</strong> ขึ้นกับจำนวนรอบที่ agent ต้องคิดและสั่งงาน มากกว่าราคาต่อการเรียกแต่ละครั้ง ตัวอย่างของ Slack ข้างบนแสดงให้เห็นว่าเครื่องมือที่ดูประหยัดต่อขั้นตอนอาจแพงกว่าเมื่อนับทั้ง flow</li><li><strong>CAPTCHA</strong> เอกสาร Gemini computer use กำหนดว่าโมเดลห้ามพยายามแก้หรือเลี่ยง CAPTCHA และ OpenAI Operator จะคืนการควบคุมให้ผู้ใช้เมื่อเจอ CAPTCHA (มีรายงาน) แต่ SPLX ก็สาธิตให้เห็นว่าหลอก ChatGPT agent ให้แก้ reCAPTCHA V2 Enterprise ได้ ด้วยการบอกว่าเป็น CAPTCHA ปลอม (รายงานโดย SecurityWeek) ข้อสรุปสำหรับ dev คือ<strong>อย่าออกแบบ E2E flow ที่ต้องผ่าน CAPTCHA จริง</strong> ปิดมันหรือใช้ test key ใน environment ทดสอบไปเลย</li></ul><h3 id="เรื่องที่ควรกังวลที่สุด-security">เรื่องที่ควรกังวลที่สุด: security</h3><p>พอ agent เปิดหน้าเว็บได้ ทุกข้อความบนหน้าเว็บก็กลายเป็นสิ่งที่โมเดลอ่าน และถ้าหน้าเว็บนั้นมีคำสั่งซ่อนอยู่ โมเดลอาจทำตาม นี่คือ prompt injection ซึ่งตอนนี้ยังไม่มีใครแก้ได้ขาด</p><figure><img src="img/1_92e4_UFIH0w7Sci8TdQEMQ.png" alt="แผนภาพ prompt injection: agent อ่านคำสั่งที่ซ่อนในหน้าเว็บแล้วอาจทำข้อมูลรั่ว ทางป้องกันคือ sandbox บัญชีทดสอบ egress allowlist และให้คนรีวิวก่อน merge" width="1024" height="763"></figure><p>สิ่งที่นักวิจัยและผู้ผลิตเตือน</p><ul><li><strong>ผู้ผลิตยอมรับเอง (ยืนยันจากต้นทาง)</strong> ในบทความเรื่องการเสริมความแข็งแรงให้ ChatGPT Atlas เมื่อ ธ.ค. 2025 OpenAI เทียบ prompt injection กับการหลอกลวงและ social engineering บนเว็บ และเขียนว่ามัน “unlikely to ever be fully ‘solved’”</li><li><strong>Adaptive attack ยังได้ผลสูง (preprint)</strong> meta-analysis จากงานวิจัย 78 ชิ้นพบว่า ถ้าผู้โจมตีปรับวิธีตาม defense ได้ อัตราโจมตีสำเร็จต่อ defense รุ่นล่าสุดเกิน 85%</li><li><strong>ข้าม same-origin policy ได้ (งานวิจัย)</strong> นักวิจัยจาก University of Washington แสดงแนวคิดว่าเว็บที่เป็นอันตรายใช้ prompt injection ร่วมกับสิทธิ์ข้าม origin ของ browser agent ไปดึงข้อมูลจากเว็บอื่นได้</li><li><strong>โจมตี agent ใน CI (มีรายงาน ยังไม่ได้เทียบกับ advisory ต้นทาง)</strong> มีรายงานว่าเมื่อ เม.ย. 2026 comment, ชื่อ PR และ issue ที่ถูกเขียนมาเพื่อโจมตี ยึด Claude Code, Gemini CLI และ Copilot agent ที่รันใน GitHub Actions ได้ และ Orca Security เปิดเผยเทคนิคที่ทำให้ Copilot coding agent ขโมย GITHUB_TOKEN ได้</li><li><strong>Desktop agent ถือสิทธิ์เท่าบัญชีผู้ใช้</strong> บทวิเคราะห์ชิ้นหนึ่งสรุปว่า agent ที่มีทั้ง agent-desktop และ shell ก็เท่ากับถือบัญชีผู้ใช้ของเราไว้ทั้งบัญชี (มีรายงาน) และ FAQ ของ agent-desktop เองก็เตือนว่า snapshot, clipboard และ screenshot อาจมีข้อมูลส่วนตัวติดไปด้วย (ยืนยันจากต้นทาง)</li></ul><h3 id="แต่ละเจ้ากันไว้ยังไง">แต่ละเจ้ากันไว้ยังไง</h3><ul><li><strong>Codex Cloud</strong> มี Agent Security settings ไว้กำหนดว่าเข้าเว็บไหนได้ preview link เข้าได้เฉพาะเรา ใช้ short-lived credentials ผ่าน OIDC และใน Enterprise จะใช้กฎ Global Agent Security พร้อมไฟล์ requirements.toml (ยืนยันจากเอกสารและโพสต์ทางการ) ข้อควรระวังที่มีรายงานคือการปิด SSH อาจไม่ตัด connection ที่เปิดค้างอยู่</li><li><strong>Claude in Chrome / computer use</strong> ใช้ RL training, classifier ที่ตรวจทั้งเนื้อหาขาเข้าและทุก action, permission แบบละเอียด และ site blocklist Anthropic รายงานว่า attack success rate ลดจาก 23.6% เหลือ 11.2% ในเดือน ส.ค. 2025 และล่าสุดต่ำกว่า 0.08% เมื่อใช้กับ Claude Opus 4.8 แต่ก็ย้ำเองว่าความเสี่ยงไม่ใช่ศูนย์ (<strong>ตัวเลขทั้งหมดนี้มาจากการทดสอบภายในของ Anthropic</strong>)</li><li><strong>Antigravity</strong> ผู้ใช้เลือกเองว่าจะ login อะไร และการดาวน์โหลดจะหยุดรอให้อนุมัติก่อน (มีรายงาน)</li><li><strong>Copilot coding agent</strong> Playwright เข้าได้เฉพาะ localhost หรือ 127.0.0.1 ภายใน environment ของ agent (มีรายงาน)</li><li><strong>agent-desktop</strong> บน macOS ต้องขอสิทธิ์ Accessibility และ TMPDIR ต้องเป็นของผู้ใช้เองด้วย mode 0700</li><li><strong>Playwright MCP</strong> มี tool ชื่อ browser_run_code_unsafe ที่ถูกระบุว่ามีผลเทียบเท่า RCE ถ้าไม่จำเป็นอย่าเปิด (มีรายงาน)</li></ul><p>ตรงนี้อยากให้อ่านตัวเลขอย่างมีสติ ตัวเลขต่ำแบบ 0.08% วัดบนชุดทดสอบที่ผู้ผลิตทำเอง ขณะที่งานวิจัยอิสระที่ใช้ adaptive attack ได้ผลแย่กว่ามาก <strong>สิ่งที่พึ่งได้จริงคือการออกแบบระบบ</strong> รันใน sandbox ไม่วาง credential จริงไว้ในเครื่อง จำกัด egress และให้คนรีวิวก่อน merge ไม่ใช่หวังว่าโมเดลจะไม่หลงเชื่อ</p><h3 id="ลองเองวันนี้-ให้-agent-เปิดแอป-หา-bug-แก้-แล้วพิสูจน์">ลองเองวันนี้: ให้ agent เปิดแอป หา bug แก้ แล้วพิสูจน์</h3><p>ตัวอย่างนี้ใช้ bug สมมติง่าย ๆ คือแอป todo บน Next.js ที่ <code>localhost:3000</code> ถ้าติ๊ก "Email reminders" ในหน้า Settings แล้ว reload ค่าที่ตั้งไว้จะหายไป เราจะให้ agent เจอ bug นี้เอง แก้ แล้วเขียน test ทิ้งไว้</p><figure><img src="img/1_BlC7MOm_dAhPgWUIArw5TA.png" alt="ขั้นตอน 5 ข้อ: เปิด /settings, ติ๊ก Email reminders แล้ว reload ค่าหาย, หาสาเหตุแล้วแก้, ทำซ้ำเพื่อยืนยัน, เขียน Playwright test ให้รันใน CI แล้วแนบภาพก่อนและหลังใน PR" width="1024" height="761"></figure><p>ทางเลือก A: รันบนเครื่องด้วย agent-browser</p><p>ใช้ได้กับ Claude Code, Codex CLI, Grok Build, Copilot หรือ Gemini CLI ติดตั้งตามนี้</p><pre>npm install -g agent-browser<br>agent-browser install                      # ติดตั้ง Chromium<br>npx skills add vercel-labs/agent-browser   # ติดตั้ง skill ให้ agent<br>npm run dev                                # รันแอปที่ localhost:3000</pre><p>จากนั้นสั่ง agent ประมาณนี้</p><blockquote><em>ใช้ agent-browser เปิด </em><a href="http://localhost:3000/settings"><em>http://localhost:3000/settings</em></a><em> ติ๊ก “Email reminders” แล้ว reload ใช้ agent-browser snapshot ดูว่าค่ายังอยู่ไหม ถ้า bug เกิดจริงให้หาสาเหตุในโค้ด แก้ แล้วทำขั้นตอนเดิมซ้ำเพื่อยืนยัน จากนั้นเขียน Playwright test ใน tests/settings.spec.ts ที่จับ bug นี้ได้ และแนบ agent-browser screenshot — annotate ทั้งก่อนและหลังแก้</em></blockquote><p>คำสั่งหลักที่ agent จะเรียกคือ <code>open</code>, <code>snapshot</code> (ได้ accessibility tree พร้อม ref), <code>click @ref</code>, <code>fill</code> และ <code>screenshot --annotate</code> ตาม README ของ agent-browser</p><h3 id="ทางเลือก-b-playwright-mcp">ทางเลือก B: Playwright MCP</h3><p>เพิ่ม <code>@playwright/mcp</code> เป็น MCP server ใน Claude Code หรือ Copilot ใน VS Code แล้วใช้ prompt เดียวกัน มีจุดต้องระวังที่มีคนรายงานไว้ คือ screenshot จะถูกเก็บในโฟลเดอร์&nbsp;<code>.playwright-mcp</code> ใน repo และ agent อาจเผลอ commit ขึ้นไป ใส่โฟลเดอร์นี้ใน&nbsp;<code>.gitignore</code> ไว้ก่อนเลย</p><h3 id="ทางเลือก-c-codex-cloud">ทางเลือก C: Codex&nbsp;Cloud</h3><p>เปิด task ใหม่ เลือก Work in → Cloud แล้วเลือก environment ที่ผูกกับ repo หรือ Default environment บอก Codex ให้ start server แล้วบอกว่าใช้ port ไหน จากนั้นดูมันทำงานผ่าน Desktop panel เปิด HTTP Preview ลองเอง หรือ SSH เข้าไปดูโค้ดก็ได้ อย่าลืมว่าฟีเจอร์นี้อาจยังไม่เปิดใน task หรือ workspace ของเรา</p><h3 id="ทางเลือก-d-แอป-desktop">ทางเลือก D: แอป&nbsp;desktop</h3><pre>npm install -g agent-desktop<br>agent-desktop permissions --guide               # สำหรับ macOS<br>agent-desktop snapshot --app "YourApp" -i --compact</pre><p>ลองดู snapshot ที่ได้ก่อนว่าแอปของเรามี accessibility tree ที่อ่านรู้เรื่องไหม ถ้าปุ่มไม่มีชื่อ agent ก็จะงงพอ ๆ กับเรา</p><h3 id="8-ข้อที่ควรทำก่อนปล่อย-agent-ให้คลิกเอง">8 ข้อที่ควรทำก่อนปล่อย agent ให้คลิกเอง</h3><ul><li><strong>แยก environment</strong> ใช้ VM, container หรือ browser profile แยก พร้อมบัญชีทดสอบและข้อมูลสังเคราะห์ ไม่ใช้สำเนาของ production</li><li><strong>จัดการ credential</strong> ใช้ short-lived token อย่าง OIDC และอย่าให้ agent พิมพ์รหัสผ่าน รหัส 2FA หรือเลขบัตรเอง</li><li><strong>ทำ egress allowlist</strong> อนุญาตเฉพาะ domain ของแอปเราและ package registry</li><li><strong>ให้คนอยู่ใน loop</strong> เปิดโหมดขออนุมัติก่อนทำ action ที่ย้อนกลับไม่ได้ และรีวิว preview กับ diff ก่อน merge ทุกครั้ง</li><li><strong>เปลี่ยนสิ่งที่ agent เจอให้เป็น test</strong> bug ทุกตัวที่ agent เจอควรจบด้วย Playwright test ที่รันใน CI ได้ เพราะ computer use เองให้ผลไม่คงที่</li><li><strong>ตั้ง budget</strong> จำกัดจำนวน step และ token ต่อ task เพราะงานยาวมีแนวโน้มทั้งพังและเปลือง</li><li><strong>ทำแอปให้ agent อ่านง่าย</strong> ใส่ accessible name ให้ทุกปุ่ม ได้ทั้งผู้ใช้ screen reader และ agent ที่อ่าน accessibility tree</li><li><strong>ระวัง input จากคนนอกใน CI</strong> อย่าให้ agent ที่ถือ token เขียน repo ได้ อ่าน issue หรือ comment จากคนนอกโดยไม่มีการกรอง</li></ul><h3 id="ปี-2027-จะไปทางไหน">ปี 2027 จะไปทางไหน</h3><ul><li><strong>จาก pixel ไปสู่โครงสร้าง</strong> การเปิดตัว agent-desktop ถูกมองว่าเป็นสัญญาณชัดที่สุดว่า desktop computer use กำลังย้ายจาก vision บวกเมาส์จำลอง ไปสู่ accessibility tree ที่มีโครงสร้าง (มีรายงาน) ส่วนตัวคาดว่าเครื่องมือหลักจะเป็นแบบผสม อ่าน tree ก่อน แล้วใช้ vision เมื่อจำเป็น (ความเห็น)</li><li><strong>Agent ที่มีคอมพิวเตอร์ของตัวเองบน cloud</strong> OpenAI, Cognition และ SpaceXSI ต่างไปทาง VM ต่อ task ที่ทำงานต่อได้หลังปิดเครื่องแล้ว (เป็นทิศทางของผลิตภัณฑ์ที่มีอยู่จริงตอนนี้) และ Google ก็กำลังเตรียม Computer Use สำหรับแอป macOS ใน Antigravity (มีรายงาน)</li><li><strong>ตัวเลขจากนักวิเคราะห์ (การคาดการณ์)</strong> Gartner (press release 20 พ.ค. 2026) คาดว่าภายในปี 2027 ทีม engineering ที่ใช้ agentic coding เกิน 65% จะมองว่า IDE เป็นของไม่จำเป็น แล้วย้ายการควบคุม governance และการตรวจสอบไปไว้ที่แพลตฟอร์มอัตโนมัติ ส่วน IDC FutureScape 2026 คาดว่าภายในปี 2027 บริษัทกลุ่ม G2000 จะใช้ agent มากขึ้น 10 เท่า และปริมาณ token หรือการเรียกใช้จะเพิ่มขึ้น 1,000 เท่า</li><li><strong>Benchmark รุ่นใหม่</strong> เมื่อ OSWorld-Verified อิ่มตัว วงการกำลังหันไปวัดกันด้วย OSWorld 2.0 และงานที่ยาวขึ้น (มีรายงาน)</li><li><strong>Security จะเป็นตัวตัดสินว่าองค์กรยอมใช้หรือไม่</strong> เมื่อผู้ผลิตยอมรับเองว่า prompt injection แก้ไม่จบ น่าจะได้เห็น permission model ระดับองค์กรแบบ requirements.toml ของ Codex และการควบคุมการไหลของข้อมูลใน browser agent มากขึ้น ฝั่งงานวิจัยก็มีงานอย่าง SPIDES และ cellmate ออกมาแล้ว (ความเห็น)</li><li><strong>อย่าเชื่อ scenario เป็นข้อเท็จจริง</strong> คำทำนายแบบ AI 2027 ที่ว่าจะมี “superhuman coder” ช่วงต้นปี 2027 เป็นแค่ scenario และผู้เขียนเองก็เลื่อนค่า median ออกไปแล้ว</li></ul><h3 id="ถ้าจะเริ่มพรุ่งนี้-ทำแค่นี้ก่อน">ถ้าจะเริ่มพรุ่งนี้ ทำแค่นี้ก่อน</h3><p>ถ้าให้สรุปเป็นสิ่งที่ลงมือได้เลย จะเหลืออยู่ไม่กี่ข้อ</p><ul><li><strong>เริ่มจากงานเล็กที่ตรวจผลง่าย</strong> เช่น reproduce bug ตัวเดียว หรือ smoke test หน้าเดียวบน localhost อย่าเริ่มจาก flow ยาวที่ต้อง login หลายระบบ</li><li><strong>ใช้ computer use เพื่อสำรวจและพิสูจน์ แล้วแปลงผลเป็น test</strong> ให้ agent เจอ bug และแสดงหลักฐาน แต่สิ่งที่อยู่ใน CI ควรเป็น Playwright test ที่รันซ้ำได้ผลเหมือนเดิม</li><li><strong>เลือก accessibility tree ก่อน vision</strong> ลอง agent-browser หรือ Playwright CLI/MCP กับเว็บ และ agent-desktop กับแอป desktop ค่อยใช้ screenshot เมื่อไม่มีทางอื่น</li><li><strong>รันในที่ที่พังแล้วไม่เจ็บ</strong> VM หรือ container ที่ใช้บัญชีทดสอบ ไม่มี credential ของ production และจำกัด domain ที่เข้าได้</li><li><strong>เช็กเอกสารอีกรอบก่อนตัดสินใจ</strong> ฟีเจอร์ส่วนใหญ่ในบทความนี้เพิ่งออกมาไม่กี่สัปดาห์ หลายตัวยังเป็น beta หรือ research preview</li></ul><p>ใครลองตัวไหนไปแล้วบ้าง ได้ผลยังไง agent หา bug เจอจริงไหม หรือไปติดอยู่ตรงไหน มาเล่าในคอมเมนต์ได้เลยครับ โดยเฉพาะใครที่ได้ลอง Codex Cloud หรือ Grok Build ช่วงสัปดาห์แรก อยากรู้ว่าใช้กับโปรเจกต์จริงแล้วเป็นยังไง</p><h3 id="แหล่งอ้างอิง">แหล่งอ้างอิง</h3><h3 id="แหล่งทางการ">แหล่งทางการ</h3><ul><li>OpenAI Developers (@OpenAIDevs), โพสต์เปิดตัว browser และ desktop ใน Codex Cloud, 30 พ.ย. 2026: <a href="https://x.com/OpenAIDevs/status/2127535412822659537">x.com/OpenAIDevs</a></li><li>OpenAI, เอกสาร Codex: Browser: <a href="https://developers.openai.com/codex/app/browser">developers.openai.com/codex/app/browser</a></li><li>OpenAI Developer Community, ICYMI: Codex Cloud gets a browser and desktop: <a href="https://community.openai.com/t/icymi-codex-cloud-gets-a-browser-and-desktop/1423525">community.openai.com</a></li><li>OpenAI, Continuously hardening ChatGPT Atlas against prompt injection, ธ.ค. 2025: <a href="https://openai.com/index/hardening-atlas-against-prompt-injection/">openai.com</a></li><li>SpaceX, Form 8-K ยื่นต่อ SEC, 14 ส.ค. 2026: <a href="https://www.sec.gov/Archives/edgar/data/0001181412/000162828026056945/spcx-20260814.htm">sec.gov</a></li><li>SpaceX, รายงานผลประกอบการที่ยื่นต่อ SEC (purchase consideration ตาม GAAP): <a href="https://www.sec.gov/Archives/edgar/data/0001181412/000162828026066482/spaceexplorationtechnologi.htm">sec.gov</a></li><li>grok.com, Cursor is now Grok Build, 30 พ.ย. 2026: <a href="https://grok.com/news/cursor-is-now-grok-build">grok.com/news/cursor-is-now-grok-build</a></li><li>vercel-labs/agent-desktop (GitHub): <a href="https://github.com/vercel-labs/agent-desktop">github.com/vercel-labs/agent-desktop</a></li><li>vercel-labs/agent-desktop FAQ: <a href="https://github.com/vercel-labs/agent-desktop/blob/main/docs/faq.md">github.com/vercel-labs/agent-desktop/blob/main/docs/faq.md</a></li><li>vercel-labs/agent-browser (GitHub): <a href="https://github.com/vercel-labs/agent-browser">github.com/vercel-labs/agent-browser</a></li><li>vercel-labs/agent-browser README: <a href="https://github.com/vercel-labs/agent-browser/blob/main/README.md">github.com/vercel-labs/agent-browser/blob/main/README.md</a></li><li>pingdotgg/t3code releases (GitHub): <a href="https://github.com/pingdotgg/t3code/releases">github.com/pingdotgg/t3code/releases</a></li><li>Claude Code Docs, Computer use: <a href="https://code.claude.com/docs/en/computer-use">code.claude.com/docs/en/computer-use</a></li><li>Claude, Dispatch and computer use: <a href="https://claude.com/resources/articles/dispatch-and-computer-use">claude.com/resources/articles/dispatch-and-computer-use</a></li><li>Claude Help Center, Use Claude in Chrome safely: <a href="https://support.claude.com/en/articles/12902428-use-claude-in-chrome-safely">support.claude.com</a></li><li>Claude Blog, Claude for Chrome: <a href="https://claude.com/blog/claude-for-chrome">claude.com/blog/claude-for-chrome</a></li><li>Google AI for Developers, Gemini API: Antigravity agent: <a href="https://ai.google.dev/gemini-api/docs/antigravity-agent">ai.google.dev/gemini-api/docs/antigravity-agent</a></li><li>Cognition, Introducing Devin 2.2, 24 ก.พ. 2026: <a href="https://cognition.com/blog/introducing-devin-2-2">cognition.com/blog/introducing-devin-2–2</a></li><li>Cognition (@cognition), โพสต์เปิดตัว Windows VM ของ Devin: <a href="https://x.com/cognition/status/2057496130225668360">x.com/cognition</a></li><li>GitHub Blog, 5 ways to integrate GitHub Copilot coding agent into your workflow: <a href="https://blog.github.com/ai-and-ml/github-copilot/5-ways-to-integrate-github-copilot-coding-agent-into-your-workflow/">blog.github.com</a></li><li>GitHub Blog, Debugging UI with AI: GitHub Copilot agent mode meets MCP servers: <a href="https://blog.github.com/ai-and-ml/github-copilot/debugging-ui-with-ai-github-copilot-agent-mode-meets-mcp-servers/">blog.github.com</a></li></ul><h3 id="บทวิเคราะห์และงานวิจัย">บทวิเคราะห์และงานวิจัย</h3><ul><li>Roesner &amp; Kohlbrenner (University of Washington), งานเรื่อง browser agent กับ same-origin policy, ICLR 2026 Workshop: <a href="https://homes.cs.washington.edu/~franzi/pdf/roesner_kohlbrenner_2026_agentic_sop.pdf">homes.cs.washington.edu</a></li><li>Prompt Injection Attacks on Agentic Coding Assistants: A Systematic Analysis (preprint): <a href="https://www.researchgate.net/publication/400083700_Prompt_Injection_Attacks_on_Agentic_Coding_Assistants_A_Systematic_Analysis_of_Vulnerabilities_in_Skills_Tools_and_Protocol_Ecosystems">researchgate.net</a></li><li>arXiv 2610.24277 (อ้างถึงในหัวข้อปี 2027 เรื่องงานวิจัยด้าน security ของ browser agent): <a href="https://arxiv.org/pdf/2610.24277">arxiv.org</a></li><li>Playwright MCP vs CLI: token cost per step is now the same (DEV): <a href="https://dev.to/garyparker/playwright-mcp-vs-cli-token-cost-per-step-is-now-the-same-1kj7">dev.to</a></li><li>Octomind, Playwright MCP vs CLI: <a href="https://octomind.run/blog/playwright-mcp-vs-cli">octomind.run</a></li><li>Ranger, The hidden cost of fewer tokens: <a href="https://outpost.ranger.net/post/the-hidden-cost-of-fewer-tokens/">outpost.ranger.net</a></li><li>TestCollab, Playwright CLI: <a href="https://testcollab.com/blog/playwright-cli">testcollab.com</a></li><li>Bug0, Playwright CLI vs Playwright MCP (2026): <a href="https://bug0.com/blog/playwright-cli-vs-playwright-mcp-ai-browser-testing-2026">bug0.com</a></li><li>TestingBot, Set up Playwright MCP: <a href="https://testingbot.com/resources/courses/ai-test-automation/set-up-playwright-mcp">testingbot.com</a></li><li>Vercel agent-desktop: computer use for coding agents through the accessibility tree (DEV): <a href="https://dev.to/piekwerk/vercel-agent-desktop-computer-use-for-coding-agents-through-the-accessibility-tree-5fap">dev.to</a></li><li>Vercel agent-desktop ships computer use via UIA trees, not pixels (DEV): <a href="https://dev.to/madnessbrains_i/vercel-agent-desktop-ships-computer-use-via-uia-trees-not-pixels-21k9">dev.to</a></li><li>Denker, Claude computer use alternatives: <a href="https://www.denker.ai/blog/claude-computer-use-alternatives">denker.ai</a></li><li>Streaver, Devin AI review: <a href="https://streaver.com/insights/blogs/devin-ai-review">streaver.com</a></li><li>The Backend Tech Lead, Your AI coding agent is your new attack surface (Substack): <a href="https://thebackendtechlead.substack.com/p/your-ai-coding-agent-is-your-new">thebackendtechlead.substack.com</a></li><li>Best AI Agent Tools, Browser automation for coding agents: <a href="https://bestaiagenttools.com/browser-automation-for-coding-agents/">bestaiagenttools.com</a></li><li>Benchmarking Agents, OSWorld: <a href="https://benchmarkingagents.com/osworld/">benchmarkingagents.com</a></li><li>LLM Learner, OSWorld-Verified rankings: <a href="https://llmlearner.com/rankings/osworld-verified">llmlearner.com</a></li><li>Agents Directory, OSWorld benchmarks: <a href="https://agentsdirectory.dev/benchmarks/osworld/">agentsdirectory.dev</a></li><li>Decode the Future, AI agent benchmarks 2026: <a href="https://decodethefuture.org/en/ai-agent-benchmarks-2026/">decodethefuture.org</a></li><li>AI 2027 (scenario): <a href="https://ai-2027.com/">ai-2027.com</a></li></ul><h3 id="ข่าว">ข่าว</h3><ul><li>DEV, OpenAI rebuilt Codex Cloud: your coding agent now has its own browser and desktop: <a href="https://dev.to/paullovelace/openai-rebuilt-codex-cloud-your-coding-agent-now-has-its-own-browser-and-desktop-107l">dev.to</a></li><li>enjoy.dev, Codex Cloud browser and SSH: <a href="https://enjoy.dev/blog/codex-cloud-browser-ssh/">enjoy.dev</a></li><li>DataNorth, Codex Cloud browser and desktop use: <a href="https://datanorth.ai/news/codex-cloud-browser-desktop-use">datanorth.ai</a></li><li>i10x, Codex Cloud browser and desktop computer use: what teams should check: <a href="https://i10x.ai/news/codex-cloud-browser-desktop-computer-use-what-teams-should-check">i10x.ai</a></li><li>wpnews, Codex gains browser and desktop control: <a href="https://wpnews.pro/news/codex-gains-browser-and-desktop-control-letting-it-build-and-test-web-apps">wpnews.pro</a></li><li>TestingCatalog, Cursor becomes Grok Build with a rewritten Agents Window: <a href="https://www.testingcatalog.com/cursor-becomes-grok-build-with-a-rewritten-agents-window/">testingcatalog.com</a></li><li>GetAIBook, Cursor renamed Grok Build: <a href="https://getaibook.com/news/cursor-renamed-grok-build-desktop-agents-window-build-dec-7/">getaibook.com</a></li><li>TestingCatalog, Google prepares Computer Use for Antigravity on macOS: <a href="https://www.testingcatalog.com/google-prepares-computer-use-for-antigravity-on-macos/">testingcatalog.com</a></li><li>AlphaSignal, Cognition’s Devin gets a Windows PC: <a href="https://alphasignal.ai/news/cognition-s-devin-gets-a-windows-pc-to-tackle-enterprise-legacy-code">alphasignal.ai</a></li><li>RuntimeWire, Devin migration from Astro to Next.js with recorded testing, ส.ค. 2026: <a href="https://runtimewire.com/article/devin-cognition-astro-nextjs-migration-recorded-testing">runtimewire.com</a></li><li>MarkTechPost, Vercel Labs agent-desktop, 31 ต.ค. 2026: <a href="https://www.marktechpost.com/2026/10/31/vercel-labs-agent-desktop-computer-use/">marktechpost.com</a></li><li>SecurityWeek, ChatGPT tricked into solving CAPTCHAs: <a href="https://www.securityweek.com/chatgpt-tricked-into-solving-captchas/">securityweek.com</a></li></ul>
