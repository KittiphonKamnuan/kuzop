+++
title = "ผ่าสถาปัตยกรรม Grafana Tempo 3.0:"
date = 2026-06-04T07:34:06Z
slug = "grafana-tempo-3-0"

[taxonomies]
tags = ["devops", "observability", "distributed-tracing", "grafana", "software-architecture"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B8%9C%E0%B9%88%E0%B8%B2%E0%B8%AA%E0%B8%96%E0%B8%B2%E0%B8%9B%E0%B8%B1%E0%B8%95%E0%B8%A2%E0%B8%81%E0%B8%A3%E0%B8%A3%E0%B8%A1-grafana-tempo-3-0-61e184b6b04a"
post_id = "61e184b6b04a"
story_id = "61e184b6b04a"
twin_slug = "grafana-tempo-3-0"
twin_post_id = "translation"
reading_minutes = 8
word_count = 2338
cover = "img/0_e6f22Nl5rb5dnbdD.png"
cover_width = 1200
cover_height = 630
cover_alt = "แบนเนอร์ Tempo 3.0 ตัวเลขสีเหลืองขนาดใหญ่ทับหน้าจอแดชบอร์ดสีเข้ม บนพื้นสีส้ม"
headline = "ผ่าสถาปัตยกรรม Grafana Tempo 3.0: ปฏิวัติ Distributed Tracing ด้วยการแยก Read/Write Path, บัฟเฟอร์ผ่าน Kafka และลดค่า Storage ลง 3 เท่า!"

[[extra.headings]]
id = "1-จุดจบของคอขวดบนเวอร์ชัน-2-x-ทำไม-tempo-ต้องยกเครื่องใหม่"
level = 3
text = "1. จุดจบของคอขวดบนเวอร์ชัน 2.x: ทำไม Tempo ต้องยกเครื่องใหม่?"

[[extra.headings]]
id = "2-เจาะลึกสถาปัตยกรรม-tempo-3-0-ปฏิวัติด้วยการแยก-read-write-ผ่าน-kafka"
level = 3
text = "2. เจาะลึกสถาปัตยกรรม Tempo 3.0: ปฏิวัติด้วยการแยก Read/Write ผ่าน Kafka"

[[extra.headings]]
id = "การใช้-kafka-เป็น-durable-wal-buffer-สำหรับการเขียนข้อมูล"
level = 3
text = "การใช้ Kafka เป็น Durable WAL Buffer สำหรับการเขียนข้อมูล"

[[extra.headings]]
id = "การเกิดใหม่ของ-4-คอมโพเนนต์ย่อยที่มีประสิทธิภาพสูง"
level = 3
text = "การเกิดใหม่ของ 4 คอมโพเนนต์ย่อยที่มีประสิทธิภาพสูง"

[[extra.headings]]
id = "3-ทำไมสถาปัตยกรรมใหม่ถึงช่วยลดต้นทุน-tco-ได้มหาศาล"
level = 3
text = "3. ทำไมสถาปัตยกรรมใหม่ถึงช่วยลดต้นทุน (TCO) ได้มหาศาล?"

[[extra.headings]]
id = "4-5-ฟีเจอร์เด่นระดับโปรดักชันที่คุณไม่ควรพลาดใน-tempo-3-0"
level = 3
text = "4. 5 ฟีเจอร์เด่นระดับโปรดักชันที่คุณไม่ควรพลาดใน Tempo 3.0"

[[extra.headings]]
id = "1-traceql-metrics-เปิดใช้งานเต็มตัว-generally-available-ga"
level = 3
text = "1) TraceQL Metrics เปิดใช้งานเต็มตัว (Generally Available — GA)"

[[extra.headings]]
id = "2-schema-จัดเก็บข้อมูล-vparquet5-ประสิทธิภาพสูง"
level = 3
text = "2) Schema จัดเก็บข้อมูล vParquet5 ประสิทธิภาพสูง"

[[extra.headings]]
id = "3-span-profiling-ผ่าน-otelpyroscope-trace-to-profile-correlation"
level = 3
text = "3) Span Profiling ผ่าน otelpyroscope (Trace-to-Profile Correlation)"

[[extra.headings]]
id = "4-trace-redaction-สั่งลบข้อมูลรั่วไหลแบบทำลาย-tempo-cli-redact"
level = 3
text = "4) Trace Redaction สั่งลบข้อมูลรั่วไหลแบบทำลาย (tempo-cli redact)"

[[extra.headings]]
id = "5-การควบคุม-cardinality-ล้นระบบและสุ่มตัวอย่างระดับสูง"
level = 3
text = "5) การควบคุม Cardinality ล้นระบบและสุ่มตัวอย่างระดับสูง"

[[extra.headings]]
id = "5-คู่มือการย้ายระบบจากเวอร์ชัน-2-x-สู่-3-0-zero-downtime"
level = 3
text = "5. คู่มือการย้ายระบบจากเวอร์ชัน 2.x สู่ 3.0 (Zero Downtime)"

[[extra.headings]]
id = "ขั้นตอนที่-1-ตรวจสอบคุณลักษณะความพร้อมของระบบเก่า"
level = 3
text = "ขั้นตอนที่ 1: ตรวจสอบคุณลักษณะความพร้อมของระบบเก่า"

[[extra.headings]]
id = "ขั้นตอนที่-2-ปรับปรุงไฟล์คอนฟิกโดยอัตโนมัติ"
level = 3
text = "ขั้นตอนที่ 2: ปรับปรุงไฟล์คอนฟิกโดยอัตโนมัติ"

[[extra.headings]]
id = "ขั้นตอนที่-3-ดำเนินการย้ายระบบและตรวจสอบความพร้อม"
level = 3
text = "ขั้นตอนที่ 3: ดำเนินการย้ายระบบและตรวจสอบความพร้อม"

[[extra.headings]]
id = "สรุป-ก้าวที่สำคัญของ-distributed-tracing"
level = 3
text = "สรุป: ก้าวที่สำคัญของ Distributed Tracing"

[[extra.headings]]
id = "แหล่งอ้างอิงและข้อมูลเพิ่มเติม"
level = 3
text = "แหล่งอ้างอิงและข้อมูลเพิ่มเติม"

[[extra.images]]
id = "0*e6f22Nl5rb5dnbdD"
file = "0_e6f22Nl5rb5dnbdD.png"
src = "img/0_e6f22Nl5rb5dnbdD.png"
width = 1200
height = 630
alt = "แบนเนอร์ Tempo 3.0 ตัวเลขสีเหลืองขนาดใหญ่ทับหน้าจอแดชบอร์ดสีเข้ม บนพื้นสีส้ม"
original_url = "https://cdn-images-1.medium.com/max/1024/0*e6f22Nl5rb5dnbdD"
+++

<figure><img src="img/0_e6f22Nl5rb5dnbdD.png" alt="แบนเนอร์ Tempo 3.0 ตัวเลขสีเหลืองขนาดใหญ่ทับหน้าจอแดชบอร์ดสีเข้ม บนพื้นสีส้ม" width="1200" height="630"></figure><p>เมื่อระบบซอฟต์แวร์ของคุณขยายตัวไปสู่สถาปัตยกรรม Microservices ขนาดใหญ่ สิ่งสำคัญที่จะขาดไม่ได้เลยในการตรวจสอบการทำงานของระบบ (Observability) ก็คือ <strong>Distributed Tracing</strong> ทว่า ความท้าทายที่หลายองค์กรมักต้องเผชิญเมื่อระบบมีขนาดใหญ่ขึ้นเรื่อย ๆ คือปริมาณข้อมูลสแปน (Spans) มหาศาลที่ต้องจัดเก็บ ซึ่งมักจะดึงทรัพยากรระบบและทำให้ค่าใช้จ่ายในการเก็บข้อมูล (Storage Cost) พุ่งสูงจนน่าตกใจ</p><p>ล่าสุดในวันที่ 1 มิถุนายน 2026 ทาง Grafana Labs โดย Tiffany Jernigan และ Javi Molina Reyes ได้ประกาศเปิดตัว <strong>Grafana Tempo 3.0</strong> อย่างเป็นทางการ. นี่ไม่ใช่แค่การอัปเดตเวอร์ชันย่อยทั่วไป แต่เป็นการปฏิรูปสถาปัตยกรรมครั้งใหญ่ที่สุดของระบบเก็บข้อมูล Distributed Tracing ภายใต้รหัสการพัฒนาที่คนในวงการรู้จักกันในชื่อ <strong>“Project Rhythm”</strong> ซึ่งออกแบบมาเพื่อทลายขีดจำกัดด้านประสิทธิภาพและช่วยลดต้นทุนการเป็นเจ้าของทั้งหมด (Total Cost of Ownership หรือ TCO) ลงอย่างน่าเหลือเชื่อ.</p><p>บทความนี้จะพาคุณไปเจาะลึกเบื้องหลังสถาปัตยกรรมใหม่ ฟีเจอร์ระดับเรือธงที่พร้อมใช้งานจริง และคู่มือการย้ายระบบแบบ Zero Downtime ที่คุณสามารถนำไปประยุกต์ใช้ได้ทันที</p><h3 id="1-จุดจบของคอขวดบนเวอร์ชัน-2-x-ทำไม-tempo-ต้องยกเครื่องใหม่">1. จุดจบของคอขวดบนเวอร์ชัน 2.x: ทำไม Tempo ต้องยกเครื่องใหม่?</h3><p>ในสถาปัตยกรรมของ Tempo 2.x (และเวอร์ชันก่อนหน้า) กระบวนการทำงานบนเส้นทางการเขียนข้อมูล (Write Path) และเส้นทางการอ่านข้อมูล (Read Path) จะผูกมัดเข้ากับคอมโพเนนต์ที่ชื่อว่า <strong>Ingester</strong> ซึ่งเป็นคอมโพเนนต์แบบมีสถานะ (Stateful).</p><p>การออกแบบลักษณะนี้ทำให้เกิดปัญหาคอขวดเชิงโครงสร้างหลัก ๆ ดังนี้:</p><ul><li><strong>การแย่งชิงทรัพยากร (Resource Starvation):</strong> เมื่อระบบต้องเผชิญกับการค้นหาข้อมูลทรานแซกชันขนาดใหญ่ หรือการประมวลผลคิวรี TraceQL Metrics ที่กินทรัพยากรสูง กระบวนการค้นหา (Read) จะเข้าไปแย่งชิงหน่วยความจำ (RAM) และ CPU ของตัว Ingester ส่งผลให้กระบวนการรับข้อมูลเขียน (Write/Ingestion) ขัดข้อง เกิดปัญหาระบบหยุดทำงานเนื่องจากหน่วยความจำเต็ม (Out of Memory หรือ OOM) และอาจทำให้ข้อมูลทรานแซกชันสูญหาย.</li><li><strong>ต้นทุนพื้นที่จัดเก็บข้อมูลที่สูงเกินจริง:</strong> เพื่อรับประกันว่าข้อมูลจะไม่สูญหายเมื่อตัว Ingester ขัดข้อง Tempo 2.x จำเป็นต้องตั้งค่าการทำสำเนาข้อมูลไว้ที่ระดับ 3 (Replication Factor 3 หรือ RF3). นอกจากนี้ ตัวสร้างเมตริก (Metrics-generator) ยังต้องสร้างและบันทึกบล็อกข้อมูลแยกต่างหากอีกชุดหนึ่ง ส่งผลให้เกิดการเก็บข้อมูลซ้ำซ้อนกันใน Object Storage สูงถึง 3 ถึง 3.5 เท่าของปริมาณข้อมูลทรานแซกชันจริงในระบบ.</li></ul><h3 id="2-เจาะลึกสถาปัตยกรรม-tempo-3-0-ปฏิวัติด้วยการแยก-read-write-ผ่าน-kafka">2. เจาะลึกสถาปัตยกรรม Tempo 3.0: ปฏิวัติด้วยการแยก Read/Write ผ่าน&nbsp;Kafka</h3><p>สถาปัตยกรรมใหม่ของ Tempo 3.0 ได้รับการออกแบบใหม่หมด โดยยึดหลักการทำหน้าทีเดียวที่ชัดเจน (Single Responsibility Principle) และแยกส่วนการอ่านและเขียนออกจากกันอย่างเด็ดขาดในโหมดไมโครเซอร์วิส (Microservices Mode).</p><pre>                              │(OTLP)<br>                              ▼<br>                      <br>                              │<br>                              ▼ (Shard by Trace ID)<br>                      [ Apache Kafka ] ◄── WAL Buffer (Durable Write)<br>               ┌──────────────┴──────────────┐<br>               ▼                             ▼<br>                    [ Live-store ]<br>    (Consumes -&gt; Writes Parquet)   (Consumes -&gt; Serves Recent Queries)<br>               │                             │<br>               ▼                             ▼<br>       ◄─────────────────[ Querier ]<br>         (MinIO/S3/GCS)               (Combines Recent &amp; Historical)</pre><h3 id="การใช้-kafka-เป็น-durable-wal-buffer-สำหรับการเขียนข้อมูล">การใช้ Kafka เป็น Durable WAL Buffer สำหรับการเขียนข้อมูล</h3><p>เมื่อมีทรานแซกชันส่งเข้ามา ตัวกระจายข้อมูล (<strong>Distributor</strong>) จะทำหน้าที่กระจายข้อมูล (Sharding) ตามรหัส Trace ID และบันทึกข้อมูลดิบลงในพาร์ติชันเฉพาะของระบบที่ทำงานเข้ากันได้กับ Apache Kafka (เช่น Apache Kafka, Redpanda หรือ WarpStream) ทันที.</p><p>ระบบจะยืนยันความสำเร็จของการบันทึกกลับไปยังไคลเอนต์ก็ต่อเมื่อ Kafka ส่งสัญญาณตอบกลับว่าเขียนข้อมูลเสร็จเรียบร้อยแล้วเท่านั้น. การเปลี่ยนมาใช้ Kafka เป็นตัวพักข้อมูลเชิงรุก (Durable Buffer) ทำให้ Tempo 3.0 สามารถถอดคอมโพเนนต์ Ingester และ Compactor แบบเดิมออกไปได้อย่างสมบูรณ์.</p><h3 id="การเกิดใหม่ของ-4-คอมโพเนนต์ย่อยที่มีประสิทธิภาพสูง">การเกิดใหม่ของ 4 คอมโพเนนต์ย่อยที่มีประสิทธิภาพสูง</h3><p>เมื่อไม่มี Ingester แล้ว Tempo 3.0 จึงกระจายหน้าที่หลักออกไปยังคอมโพเนนต์ที่ทำงานแบบเฉพาะทาง:</p><ul><li><strong>Block-builder (ฝั่งเขียน):</strong> เป็นคอมโพเนนต์แบบไร้สถานะ (Stateless) ทำหน้าที่ดึงข้อมูลจาก Kafka นำมาสะสม จัดกลุ่ม และแปลงให้อยู่ในฟอร์แมต Apache Parquet ก่อนจะอัปโหลดขึ้นสู่ Object Storage ปลายทาง. และยังมีฟีเจอร์ตรวจจับความซ้ำซ้อนของสแปนเพื่อรวมข้อมูลก่อนอัปโหลดอีกด้วย.</li><li><strong>Live-store (ฝั่งอ่านล่าสุด):</strong> ทำหน้าที่ดึงข้อมูลจาก Kafka เข้ามาเก็บไว้ในหน่วยความจำและ WAL ท้องถิ่น เพื่อรอให้บริการคิวรีข้อมูลด่วนที่เพิ่งเกิดขึ้นล่าสุดในช่วงเวลา 30 นาทีถึง 1 ชั่วโมง. คอมโพเนนต์นี้ช่วยให้ผู้ใช้งานสามารถดึงประวัติทรานแซกชันล่าสุดมาดูได้ทันทีโดยไม่ต้องรอให้ Block-builder จัดทำไฟล์ Parquet เสร็จ.</li><li><strong>Backend Scheduler (ระบบจัดการงานส่วนกลาง):</strong> ทำหน้าที่ตรวจสอบ วิเคราะห์โครงสร้างข้อมูลใน Object Storage วางแผนการอัดรวมบล็อกข้อมูล (Compaction) รวมถึงการกำหนดตารางเวลาสำหรับการลบข้อมูลตามนโยบายเก็บรักษา (Retention) และงานจัดการข้อมูลส่วนบุคคล (Trace Redaction).</li><li><strong>Backend Worker (ผู้ทำงานประมวลผล):</strong> คอมโพเนนต์แบบไร้สถานะที่สามารถสเกลแนวราบได้ตามปริมาณงาน โดยจะรับงานบีบอัดรวมไฟล์ Parquet จาก Scheduler มาประมวลผลและอัปโหลดไฟล์สกีมาเวอร์ชันใหม่กลับเข้าที่เก็บข้อมูล.</li></ul><blockquote><strong><em>แล้วถ้าใช้งานระบบขนาดเล็กล่ะ?</em></strong><em> สำหรับผู้ที่ทดสอบระบบในเครื่องส่วนตัวหรือระบบขนาดเล็ก Tempo 3.0 ยังคงมี </em><strong><em>Monolithic Mode</em></strong><em> (ตั้งค่า </em><code><em>target: all</em></code><em>) ซึ่งจะรันคอมโพเนนต์ย่อยเหล่านี้ภายในโปรเซสเดียวกัน (In-process) โดยตรง ทำให้คุณ</em><strong><em>ไม่จำเป็นต้องติดตั้งระบบ Kafka</em></strong><em> เพิ่มเติมแต่อย่างใด.</em></blockquote><h3 id="3-ทำไมสถาปัตยกรรมใหม่ถึงช่วยลดต้นทุน-tco-ได้มหาศาล">3. ทำไมสถาปัตยกรรมใหม่ถึงช่วยลดต้นทุน (TCO) ได้มหาศาล?</h3><p>การเปลี่ยนผ่านไปสู่สถาปัตยกรรมแบบแยกส่วนนี้ส่งผลดีต่อฝั่งปฏิบัติการและการควบคุมงบประมาณด้านไอทีอย่างชัดเจน:</p><ul><li><strong>การลดการทำสำเนาเป็น Replication Factor 1 (RF1):</strong> เนื่องจากข้อมูลทรานแซกชันถูกแบ่งพาร์ติชันและบันทึกอย่างทนทานบน Kafka ไปเรียบร้อยแล้ว ในฝั่งการบันทึกข้อมูลถาวรของ Block-builder ลงสู่ Object Storage จึงสามารถกำหนดค่าปัจจัยการทำสำเนาเป็น <strong>RF1</strong> (ไม่มีการทำสำเนาซ้ำ) ได้อย่างปลอดภัย. วิธีนี้ช่วย<strong>ลดปริมาณการบันทึกข้อมูลซ้ำซ้อนในดิสก์ลงได้ทันที 2 ถึง 2.5 เท่า</strong>.</li><li><strong>ระบบทำงานแบบไร้สถานะ (Stateless Autoscaling):</strong> คอมโพเนนต์หลักอย่าง Block-builder สามารถขยายและลดขนาดระบบในแนวราบได้อย่างง่ายดายผ่าน KEDA ตามดัชนีปริมาณงานค้างสะสมในระบบบัฟเฟอร์ (Kafka Lag) ทำให้คุณสามารถปิดอินสแตนซ์บางส่วนได้ในช่วงนอกเวลาทำการเพื่อประหยัดทรัพยากร คลาวด์ โดยไม่ต้องกังวลเรื่องการถ่ายโอนสถานะ (State Transfer) อีกต่อไป.</li></ul><h3 id="4-5-ฟีเจอร์เด่นระดับโปรดักชันที่คุณไม่ควรพลาดใน-tempo-3-0">4. 5 ฟีเจอร์เด่นระดับโปรดักชันที่คุณไม่ควรพลาดใน Tempo&nbsp;3.0</h3><p>นอกเหนือจากการเปลี่ยนโฉมด้านสถาปัตยกรรมแล้ว Tempo 3.0 ยังมาพร้อมฟีเจอร์ระดับงานอุตสาหกรรมที่ช่วยอำนวยความสะดวกให้ผู้พัฒนาและวิศวกรระบบอย่างครบถ้วน:</p><h3 id="1-traceql-metrics-เปิดใช้งานเต็มตัว-generally-available-ga">1) TraceQL Metrics เปิดใช้งานเต็มตัว (Generally Available — GA)</h3><p>ในเวอร์ชันนี้ ฟังก์ชันการแปลงข้อมูลทรานแซกชันให้กลายเป็นอนุกรมเวลา (Time-series) เพื่อนำมาวาดกราฟบนแดชบอร์ดได้รับการเปิดใช้งานเป็นสถานะ GA และพร้อมทำงานโดยไม่ต้องพึ่งพาตัวประมวลผลล่วงหน้า (Pre-computation) อีกต่อไป.</p><p>ยิ่งไปกว่านั้น คุณยังสามารถใช้ <strong>Comparison Operators</strong> บนตัวคิวรีวิเคราะห์ระดับรันไทม์เพื่อตั้งค่าระบบแจ้งเตือน (Alerting Rules) ได้ทันที&nbsp;:</p><p>ข้อมูลโค้ด</p><pre># แจ้งเตือนเมื่อพบบริการที่ทำงานเกิน 10 requests ต่อวินาที<br>{} | rate() by (resource.service.name) &gt; 10</pre><p>ข้อมูลโค้ด</p><pre># ตรวจสอบจุดคอขวดที่เฉลี่ยระยะเวลาทำงานของสแปนเกิน 1 วินาที<br>{ duration &gt; 1s } | rate() by (span:name)</pre><h3 id="2-schema-จัดเก็บข้อมูล-vparquet5-ประสิทธิภาพสูง">2) Schema จัดเก็บข้อมูล vParquet5 ประสิทธิภาพสูง</h3><p>โครงสร้างไฟล์ Parquet เวอร์ชันใหม่ <strong>vParquet5</strong> ได้เข้าสู่สถานะ Production-Ready อย่างสมบูรณ์. สกีมาเวอร์ชันนี้ขยายขีดความสามารถการจัดทำคอลัมน์พิเศษ (Dedicated Attribute Columns) โดยเพิ่มจำนวนสูงสุดของคอลัมน์สตริงเป็น 20 คอลัมน์ และคอลัมน์ตัวเลขจำนวนเต็มเฉพาะสูงสุด 5 คอลัมน์ต่อหนึ่งสโคป (Span, Resource, Event). ช่วยลดภาระการวิเคราะห์ดิเจสชันจาก Key-Value ทั่วไป และเร่งความเร็วในการคิวรีได้รวดเร็วกว่าเดิมถึงหลายเท่าตัว.</p><h3 id="3-span-profiling-ผ่าน-otelpyroscope-trace-to-profile-correlation">3) Span Profiling ผ่าน otelpyroscope (Trace-to-Profile Correlation)</h3><p>เมื่อเปิดการใช้งานคุณสมบัติวิเคราะห์ข้อมูลประสิทธิภาพแบบฝังตัว:</p><pre>#YAML<br>span_profiling: true</pre><p>Tempo 3.0 จะทำการเชื่อมโยงข้อมูลทรานแซกชันเข้ากับเฟรมเวิร์กจัดการประสิทธิภาพของ Pyroscope ผ่านสเปก OpenTelemetry. เมื่อคุณตรวจพบว่ามีสแปนใดในระบบทำงานล่าช้าผิดปกติ คุณสามารถกดสลับไปวิเคราะห์ดู Flame Graph ระดับการใช้งาน CPU และ Memory เฉพาะในกรอบเวลาของสแปนนั้น ๆ ได้ทันทีในคลิกเดียว.</p><h3 id="4-trace-redaction-สั่งลบข้อมูลรั่วไหลแบบทำลาย-tempo-cli-redact">4) Trace Redaction สั่งลบข้อมูลรั่วไหลแบบทำลาย (<code>tempo-cli redact</code>)</h3><p>เมื่อระบบเกิดสแปนที่มีข้อมูลที่มีความปลอดภัยสูงหรือข้อมูลส่วนบุคคล (PII) รั่วไหลไปเก็บบนคลาวด์ คุณไม่จำเป็นต้องทนรอให้พ้นระยะการเก็บรักษาข้อมูล (Retention) อีกต่อไป. คุณสามารถเรียกใช้งานคำสั่งทำลายและเขียนบล็อก Parquet ใหม่ย้อนหลังโดยใช้คำสั่งนี้&nbsp;:</p><pre>#Bash<br>tempo-cli redact --tenant=production-asia \<br>  --trace-id=931281e2a09876de16e15f45ff86283d \<br>  scheduler.tempo-internal.svc:9095</pre><h3 id="5-การควบคุม-cardinality-ล้นระบบและสุ่มตัวอย่างระดับสูง">5) การควบคุม Cardinality ล้นระบบและสุ่มตัวอย่างระดับสูง</h3><ul><li><strong>DRAIN-based Sanitizer (ทดลองใช้งาน):</strong> ใช้ขั้นตอนวิธีจัดกลุ่มข้อความ DRAIN เพื่อแปลงและรวมชื่อสแปนที่มีตัวแปรพลวัต (เช่น รหัส User ID ใน URL path) ให้กลายเป็น <code>&lt;_&gt;</code> เพื่อความคุมคาร์ดินาลิตี้ของอนุกรมเวลาไม่ให้พุ่งสูง.</li><li><strong>with(sample=true):</strong> คำสั่งคิวรีฮินต์ใหม่บน TraceQL ที่ช่วยเร่งสแกนคิวรีวิเคราะห์ปริมาณทราฟฟิกด้วยวิธีกรองสุ่มตัวอย่างแบบไดนามิก ช่วยลดภาระการประมวลผลไอโอลงได้เกือบ 3 เท่าในจุดที่มีข้อมูลหนาแน่น.</li></ul><h3 id="5-คู่มือการย้ายระบบจากเวอร์ชัน-2-x-สู่-3-0-zero-downtime">5. คู่มือการย้ายระบบจากเวอร์ชัน 2.x สู่ 3.0 (Zero Downtime)</h3><p>เพื่อความปลอดภัยสูงสุด แนะนำให้ใช้วิธี <strong>Parallel Deployment</strong> หรือการสร้างคลัสเตอร์เวอร์ชัน 3.0 ขึ้นมารันคู่ขนานไปกับคลัสเตอร์เดิม เพื่อส่งข้อมูลแบบกระจาย (Canary) และตรวจสอบระบบก่อนปิดคลัสเตอร์เก่า.</p><h3 id="ขั้นตอนที่-1-ตรวจสอบคุณลักษณะความพร้อมของระบบเก่า">ขั้นตอนที่ 1: ตรวจสอบคุณลักษณะความพร้อมของระบบเก่า</h3><ul><li>ตรวจสอบว่าไฟล์บล็อกข้อมูลถาวรเดิมทั้งหมดใช้สกีมา <strong>vParquet4 ขึ้นไปเท่านั้น</strong> (Tempo 3.0 ไม่รองรับสกีมาเก่าระดับ vParquet3).</li><li>สำรวจไฟล์คอนฟิกหลักเพื่อถอดฟังก์ชันควบคุมระบบแบบ SSB (Scalable Monolithic Target) และถอดตัวรับข้อมูลอินเทอร์เฟซแบบ OpenCensus ออกทั้งหมด (เปลี่ยนไปใช้ OTLP แทน).</li></ul><h3 id="ขั้นตอนที่-2-ปรับปรุงไฟล์คอนฟิกโดยอัตโนมัติ">ขั้นตอนที่ 2: ปรับปรุงไฟล์คอนฟิกโดยอัตโนมัติ</h3><p>เพื่อหลีกเลี่ยงข้อผิดพลาดในการเขียนสคริปต์แก้ไขคอนฟิกด้วยตนเอง คุณสามารถเรียกใช้เครื่องมือ CLI ของ Tempo เพื่อจัดเตรียมไฟล์คอนฟิกชุดใหม่ได้โดยตรง&nbsp;:</p><pre>#Bash<br>tempo-cli migrate config \<br>  --kafka-address="kafka-cluster-brokers.telemetry:9092" \<br>  --kafka-topic="tempo-spans-ingest" \<br>  --mode=microservices \<br>  classic-config-v2.yaml &gt; migrated-config-v3.yaml</pre><p>คำสั่งนี้จะลบขอบเขตการทำงานแบบเดิมอย่าง <code>ingester</code>, <code>ingester_client</code> และ <code>compactor</code> พร้อมสร้างบล็อกควบคุม Kafka ภายใต้ตัวแปร <code>ingest</code> รวมถึงการกำหนดค่าความปลอดภัยเบื้องต้นให้อย่างเหมาะสม.</p><h3 id="ขั้นตอนที่-3-ดำเนินการย้ายระบบและตรวจสอบความพร้อม">ขั้นตอนที่ 3: ดำเนินการย้ายระบบและตรวจสอบความพร้อม</h3><ul><li>ติดตั้งคลัสเตอร์ Tempo 3.0 ใหม่เชื่อมต่อเข้าสู่ Object Storage เดิม โดย<strong>ปิดฟังก์ชันการอัดรวมบล็อกข้อมูลไว้ชั่วคราว</strong> (<code>compaction_disabled: true</code> ในส่วนควบคุม overrides) เพื่อไม่ให้คอมแพกเตอร์จากสองเวอร์ชันประมวลผลชนกัน.</li><li>ปรับขนาดกลุ่มอินสแตนซ์ Block-builder ให้มีจำนวนตรงกันกับจำนวนพาร์ติชันที่มีอยู่ในระบบ Kafka ปลายทาง.</li><li>สลับการส่งทราฟฟิกข้อมูล (OTLP Ingestion) ทั้งหมดจากฝั่งเอเจนต์ให้หันมาบันทึกเข้าสู่คลัสเตอร์ Tempo 3.0.</li><li>รอจนกระทั่งตัว Ingester บนคลัสเตอร์เดิม (2.x) ทำการล้างข้อมูลที่ค้างอยู่ในหน่วยความจำลงสู่ออบเจกต์ระยะยาวจนหมดสิ้น ซึ่งจะกินเวลาเฉลี่ยไม่เกิน <strong>45 นาที</strong>. คุณสามารถตรวจสอบความปลอดภัยขั้นตอนนี้ผ่านเมตริก&nbsp;:</li><li><code>tempo_ingester_live_traces</code> ต้องลดค่าลงจนเหลือศูนย์ (ไม่มีข้อมูลตกค้างบนหน่วยความจำ).</li><li><code>tempo_ingester_flush_queue_length</code> ต้องมีค่าเป็นศูนย์ (ไม่มีไฟล์ที่รอการเขียนค้างหน้าดิสก์).</li><li>ปิดบริการระบบเดิมลงอย่างสมบูรณ์ และย้อนกลับมาเปิดใช้งานระบบรวมบล็อกข้อมูล (Compaction) บนคอนฟิกของ Tempo 3.0 เพื่อให้ระบบดำเนินงานต่อไปอย่างสมบูรณ์แบบ.</li></ul><h3 id="สรุป-ก้าวที่สำคัญของ-distributed-tracing">สรุป: ก้าวที่สำคัญของ Distributed Tracing</h3><p>การเปลี่ยนแปลงใน <strong>Grafana Tempo 3.0</strong> เป็นหนึ่งในการขับเคลื่อนครั้งสำคัญที่ยกระดับระบบตรวจสอบทรานแซกชันแบบเปิดเผยให้มีทั้งเสถียรภาพ ประหยัดต้นทุน และพร้อมรองรับการเติบโตขององค์กรได้อย่างยั่งยืน การแยกรันไทม์การอ่านและการเขียนออกจากกัน ตลอดจนความสามารถอันชาญฉลาดในการผสานรวมโปรไฟล์ประสิทธิภาพและการลบข้อมูลรั่วไหล ล้วนเป็นเครื่องยืนยันว่าถึงเวลาแล้วที่คุณจะวางแผนเปลี่ยนผ่านคลัสเตอร์ของคุณเข้าสู่ยุค 3.0 วันนี้!</p><h3 id="แหล่งอ้างอิงและข้อมูลเพิ่มเติม">แหล่งอ้างอิงและข้อมูลเพิ่มเติม</h3><ul><li><em>Tempo 3.0 Release: </em><a href="https://grafana.com/blog/tempo-3-0-release-all-the-latest-features/?pg=blog"><em>Architecture for Scale and Lower TCO, TraceQL Metrics GA, and More</em> — Grafana Labs.</a></li><li><a href="https://grafana.com/docs/tempo/latest/set-up-for-tracing/setup-tempo/migrate-to-3/"><em>Migrate from Tempo 2.x to 3.0 Guide</em> — Grafana Documentation.</a></li><li><a href="https://grafana.com/docs/tempo/latest/operations/dedicated_columns/"><em>Managing Dedicated Attribute Columns and vParquet5 Features</em> — Grafana Operations Reference.</a></li><li><a href="https://grafana.com/docs/pyroscope/latest/configure-client/opentelemetry/ebpf-profiler/"><em>Continuous Profiling Integration with OpenTelemetry and Pyroscope</em> — OpenTelemetry Project &amp; Pyroscope Docs.</a></li></ul>
