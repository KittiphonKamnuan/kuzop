+++
title = "Dissecting the Grafana Tempo 3.0 Architecture:"
date = 2026-06-04T07:34:06Z
slug = "grafana-tempo-3-0"

[taxonomies]
tags = ["devops", "observability", "distributed-tracing", "grafana", "software-architecture"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B8%9C%E0%B9%88%E0%B8%B2%E0%B8%AA%E0%B8%96%E0%B8%B2%E0%B8%9B%E0%B8%B1%E0%B8%95%E0%B8%A2%E0%B8%81%E0%B8%A3%E0%B8%A3%E0%B8%A1-grafana-tempo-3-0-61e184b6b04a"
post_id = "61e184b6b04a"
story_id = "61e184b6b04a"
twin_slug = "grafana-tempo-3-0"
twin_post_id = "61e184b6b04a"
reading_minutes = 7
word_count = 1741
cover = "img/0_e6f22Nl5rb5dnbdD.png"
cover_width = 1200
cover_height = 630
cover_alt = "Tempo 3.0 banner with large yellow lettering over a dark dashboard screen on an orange background"
headline = "Dissecting the Grafana Tempo 3.0 Architecture: Revolutionizing Distributed Tracing by Splitting the Read/Write Path, Buffering Through Kafka and Cutting Storage Costs 3x!"
translated = true
translated_from = "th"
translation_source_post_id = "61e184b6b04a"
translated_at = 2026-12-21

[[extra.headings]]
id = "1-the-end-of-the-bottlenecks-in-2-x-why-did-tempo-need-a-complete-overhaul"
level = 3
text = "1. The end of the bottlenecks in 2.x: why did Tempo need a complete overhaul?"

[[extra.headings]]
id = "2-deep-dive-into-the-tempo-3-0-architecture-a-revolution-by-splitting-read-write-through-kafka"
level = 3
text = "2. Deep dive into the Tempo 3.0 architecture: a revolution by splitting Read/Write through Kafka"

[[extra.headings]]
id = "using-kafka-as-a-durable-wal-buffer-for-writes"
level = 3
text = "Using Kafka as a Durable WAL Buffer for writes"

[[extra.headings]]
id = "the-birth-of-4-high-performance-sub-components"
level = 3
text = "The birth of 4 high-performance sub-components"

[[extra.headings]]
id = "3-why-does-the-new-architecture-cut-costs-tco-so-dramatically"
level = 3
text = "3. Why does the new architecture cut costs (TCO) so dramatically?"

[[extra.headings]]
id = "4-5-standout-production-features-you-should-not-miss-in-tempo-3-0"
level = 3
text = "4. 5 standout production features you should not miss in Tempo 3.0"

[[extra.headings]]
id = "1-traceql-metrics-fully-enabled-generally-available-ga"
level = 3
text = "1) TraceQL Metrics fully enabled (Generally Available — GA)"

[[extra.headings]]
id = "2-the-high-performance-vparquet5-storage-schema"
level = 3
text = "2) The high-performance vParquet5 storage Schema"

[[extra.headings]]
id = "3-span-profiling-through-otelpyroscope-trace-to-profile-correlation"
level = 3
text = "3) Span Profiling through otelpyroscope (Trace-to-Profile Correlation)"

[[extra.headings]]
id = "4-trace-redaction-to-destructively-delete-leaked-data-tempo-cli-redact"
level = 3
text = "4) Trace Redaction to destructively delete leaked data (tempo-cli redact)"

[[extra.headings]]
id = "5-controlling-runaway-cardinality-and-high-level-sampling"
level = 3
text = "5) Controlling runaway Cardinality and high-level sampling"

[[extra.headings]]
id = "5-migration-guide-from-version-2-x-to-3-0-zero-downtime"
level = 3
text = "5. Migration guide from version 2.x to 3.0 (Zero Downtime)"

[[extra.headings]]
id = "step-1-check-the-readiness-of-the-old-system"
level = 3
text = "Step 1: Check the readiness of the old system"

[[extra.headings]]
id = "step-2-update-the-config-file-automatically"
level = 3
text = "Step 2: Update the config file automatically"

[[extra.headings]]
id = "step-3-carry-out-the-migration-and-verify-readiness"
level = 3
text = "Step 3: Carry out the migration and verify readiness"

[[extra.headings]]
id = "summary-an-important-step-for-distributed-tracing"
level = 3
text = "Summary: an important step for Distributed Tracing"

[[extra.headings]]
id = "references-and-further-reading"
level = 3
text = "References and further reading"

[[extra.images]]
id = "0*e6f22Nl5rb5dnbdD"
file = "0_e6f22Nl5rb5dnbdD.png"
src = "img/0_e6f22Nl5rb5dnbdD.png"
width = 1200
height = 630
alt = "Tempo 3.0 banner with large yellow lettering over a dark dashboard screen on an orange background"
original_url = "https://cdn-images-1.medium.com/max/1024/0*e6f22Nl5rb5dnbdD"
+++

<figure><img src="img/0_e6f22Nl5rb5dnbdD.png" alt="Tempo 3.0 banner with large yellow lettering over a dark dashboard screen on an orange background" width="1200" height="630"></figure><p>When your software system grows into a large Microservices architecture, the one thing you cannot do without for monitoring how the system works (Observability) is <strong>Distributed Tracing</strong>. However, the challenge many organizations face as their systems keep growing is the enormous volume of span data (Spans) that has to be stored, which tends to drain system resources and drives the cost of storing data (Storage Cost) up to shocking levels.</p><p>Most recently, on 1 June 2026, Grafana Labs, through Tiffany Jernigan and Javi Molina Reyes, officially announced <strong>Grafana Tempo 3.0</strong>. This is not just an ordinary minor version update, but the biggest architectural overhaul of the Distributed Tracing storage system, under the development code name known in the industry as <strong>“Project Rhythm”</strong>, designed to break through performance limits and cut Total Cost of Ownership (TCO) to an incredible degree.</p><p>This article takes you deep behind the new architecture, the production-ready flagship features, and a Zero Downtime migration guide you can put to use right away.</p><h3 id="1-the-end-of-the-bottlenecks-in-2-x-why-did-tempo-need-a-complete-overhaul">1. The end of the bottlenecks in 2.x: why did Tempo need a complete overhaul?</h3><p>In the Tempo 2.x architecture (and earlier versions), the work on the data write path (Write Path) and the data read path (Read Path) is tied to a component called the <strong>Ingester</strong>, which is a Stateful component.</p><p>This design creates the following main structural bottlenecks:</p><ul><li><strong>Resource Starvation:</strong> When the system has to handle searches over large transaction data or process resource-hungry TraceQL Metrics queries, the search (Read) process competes for the Ingester’s memory (RAM) and CPU. As a result the write (Write/Ingestion) process breaks down, the system crashes because memory is full (Out of Memory, or OOM), and transaction data may be lost.</li><li><strong>Inflated storage costs:</strong> To guarantee that data is not lost when an Ingester fails, Tempo 2.x has to set data replication at level 3 (Replication Factor 3, or RF3). On top of that, the Metrics-generator also has to build and write another separate set of data blocks, which results in duplicated data in Object Storage of as much as 3 to 3.5 times the actual volume of transaction data in the system.</li></ul><h3 id="2-deep-dive-into-the-tempo-3-0-architecture-a-revolution-by-splitting-read-write-through-kafka">2. Deep dive into the Tempo 3.0 architecture: a revolution by splitting Read/Write through&nbsp;Kafka</h3><p>The new Tempo 3.0 architecture has been completely redesigned around a clear Single Responsibility Principle, with reading and writing strictly separated from each other in Microservices Mode.</p><pre>                              │(OTLP)<br>                              ▼<br>                      <br>                              │<br>                              ▼ (Shard by Trace ID)<br>                      [ Apache Kafka ] ◄── WAL Buffer (Durable Write)<br>               ┌──────────────┴──────────────┐<br>               ▼                             ▼<br>                    [ Live-store ]<br>    (Consumes -&gt; Writes Parquet)   (Consumes -&gt; Serves Recent Queries)<br>               │                             │<br>               ▼                             ▼<br>       ◄─────────────────[ Querier ]<br>         (MinIO/S3/GCS)               (Combines Recent &amp; Historical)</pre><h3 id="using-kafka-as-a-durable-wal-buffer-for-writes">Using Kafka as a Durable WAL Buffer for writes</h3><p>When a transaction comes in, the <strong>Distributor</strong> shards the data by Trace ID and immediately writes the raw data into a specific partition of an Apache Kafka-compatible system (such as Apache Kafka, Redpanda or WarpStream).</p><p>The system confirms a successful write back to the client only once Kafka signals that the write has been completed. Switching to Kafka as a Durable Buffer lets Tempo 3.0 remove the old Ingester and Compactor components completely.</p><h3 id="the-birth-of-4-high-performance-sub-components">The birth of 4 high-performance sub-components</h3><p>With no Ingester anymore, Tempo 3.0 spreads the core responsibilities across specialized components:</p><ul><li><strong>Block-builder (write side):</strong> A Stateless component that pulls data from Kafka, accumulates it, groups it and converts it into Apache Parquet format before uploading it to the destination Object Storage. It also has a feature that detects duplicate spans so it can merge the data before uploading.</li><li><strong>Live-store (recent read side):</strong> Pulls data from Kafka into memory and a local WAL, ready to serve fast queries over the most recent data from the last 30 minutes to 1 hour. This component lets users pull up the latest transaction history immediately, without waiting for the Block-builder to finish producing Parquet files.</li><li><strong>Backend Scheduler (central job management):</strong> Inspects and analyzes the data layout in Object Storage, plans the merging of data blocks (Compaction), and schedules deletion of data according to the Retention policy as well as personal-data handling jobs (Trace Redaction).</li><li><strong>Backend Worker (processing worker):</strong> A Stateless component that scales horizontally with the workload. It takes Parquet compaction jobs from the Scheduler, processes them and uploads files in the new schema version back to storage.</li></ul><blockquote><strong><em>What about small systems?</em></strong><em> For those testing on a personal machine or running a small system, Tempo 3.0 still has </em><strong><em>Monolithic Mode</em></strong><em> (set </em><code><em>target: all</em></code><em>), which runs these sub-components directly inside a single process (In-process), so you </em><strong><em>do not need to install Kafka</em></strong><em> at all.</em></blockquote><h3 id="3-why-does-the-new-architecture-cut-costs-tco-so-dramatically">3. Why does the new architecture cut costs (TCO) so dramatically?</h3><p>The move to this decoupled architecture clearly benefits operations and control of the IT budget:</p><ul><li><strong>Reducing replication to Replication Factor 1 (RF1):</strong> Because transaction data has already been partitioned and durably written to Kafka, the Block-builder’s permanent writes to Object Storage can safely use a replication factor of <strong>RF1</strong> (no duplicate copies). This immediately <strong>cuts duplicated data on disk by 2 to 2.5 times</strong>.</li><li><strong>Stateless Autoscaling:</strong> Core components such as the Block-builder can easily scale out and in horizontally through KEDA based on the backlog in the buffer (Kafka Lag), so you can shut down some instances outside working hours to save cloud resources, without worrying about State Transfer anymore.</li></ul><h3 id="4-5-standout-production-features-you-should-not-miss-in-tempo-3-0">4. 5 standout production features you should not miss in Tempo&nbsp;3.0</h3><p>Besides the architectural makeover, Tempo 3.0 also comes with industrial-grade features that fully support developers and systems engineers:</p><h3 id="1-traceql-metrics-fully-enabled-generally-available-ga">1) TraceQL Metrics fully enabled (Generally Available — GA)</h3><p>In this version, the ability to turn transaction data into Time-series for plotting graphs on dashboards has reached GA status and works without relying on Pre-computation anymore.</p><p>What is more, you can also use <strong>Comparison Operators</strong> in runtime analysis queries to set up Alerting Rules right away&nbsp;:</p><p>Code snippet</p><pre># แจ้งเตือนเมื่อพบบริการที่ทำงานเกิน 10 requests ต่อวินาที<br>{} | rate() by (resource.service.name) &gt; 10</pre><p>Code snippet</p><pre># ตรวจสอบจุดคอขวดที่เฉลี่ยระยะเวลาทำงานของสแปนเกิน 1 วินาที<br>{ duration &gt; 1s } | rate() by (span:name)</pre><h3 id="2-the-high-performance-vparquet5-storage-schema">2) The high-performance vParquet5 storage Schema</h3><p>The new Parquet file layout, <strong>vParquet5</strong>, is now fully Production-Ready. This schema version extends support for Dedicated Attribute Columns, raising the maximum to 20 string columns and up to 5 dedicated integer columns per scope (Span, Resource, Event). This reduces the work of digesting generic Key-Value data and speeds up queries many times over.</p><h3 id="3-span-profiling-through-otelpyroscope-trace-to-profile-correlation">3) Span Profiling through otelpyroscope (Trace-to-Profile Correlation)</h3><p>When you enable the embedded performance analysis feature:</p><pre>#YAML<br>span_profiling: true</pre><p>Tempo 3.0 links transaction data to the Pyroscope performance framework through the OpenTelemetry spec. When you find a span in the system running abnormally slowly, you can switch to analyze the CPU and Memory Flame Graph for just that span’s time window, instantly, in one click.</p><h3 id="4-trace-redaction-to-destructively-delete-leaked-data-tempo-cli-redact">4) Trace Redaction to destructively delete leaked data (<code>tempo-cli redact</code>)</h3><p>When the system produces spans containing highly sensitive data or personal data (PII) that leaked into cloud storage, you no longer have to wait for the Retention period to pass. You can run a command that destroys and retroactively rewrites the Parquet blocks using this command&nbsp;:</p><pre>#Bash<br>tempo-cli redact --tenant=production-asia \<br>  --trace-id=931281e2a09876de16e15f45ff86283d \<br>  scheduler.tempo-internal.svc:9095</pre><h3 id="5-controlling-runaway-cardinality-and-high-level-sampling">5) Controlling runaway Cardinality and high-level sampling</h3><ul><li><strong>DRAIN-based Sanitizer (experimental):</strong> Uses the DRAIN log-clustering algorithm to transform and merge span names containing dynamic variables (such as a User ID in a URL path) into <code>&lt;_&gt;</code>, to keep the cardinality of time series from shooting up.</li><li><strong>with(sample=true):</strong> A new query hint in TraceQL that speeds up scans for traffic-volume analysis queries by using dynamic sampling, cutting the I/O processing load by almost 3 times in data-dense areas.</li></ul><h3 id="5-migration-guide-from-version-2-x-to-3-0-zero-downtime">5. Migration guide from version 2.x to 3.0 (Zero Downtime)</h3><p>For maximum safety, the recommended approach is <strong>Parallel Deployment</strong>: bring up a version 3.0 cluster running in parallel with the existing cluster, so you can send data gradually (Canary) and verify the system before shutting down the old cluster.</p><h3 id="step-1-check-the-readiness-of-the-old-system">Step 1: Check the readiness of the old system</h3><ul><li>Check that all existing permanent block files use the <strong>vParquet4 schema or newer only</strong> (Tempo 3.0 does not support older schemas such as vParquet3).</li><li>Go through the main config file to remove the SSB (Scalable Monolithic Target) system control functions, and remove all OpenCensus interface receivers (switch to OTLP instead).</li></ul><h3 id="step-2-update-the-config-file-automatically">Step 2: Update the config file automatically</h3><p>To avoid mistakes from hand-writing scripts to edit the config, you can run Tempo’s CLI tool to prepare the new config file directly&nbsp;:</p><pre>#Bash<br>tempo-cli migrate config \<br>  --kafka-address="kafka-cluster-brokers.telemetry:9092" \<br>  --kafka-topic="tempo-spans-ingest" \<br>  --mode=microservices \<br>  classic-config-v2.yaml &gt; migrated-config-v3.yaml</pre><p>This command removes the old sections such as <code>ingester</code>, <code>ingester_client</code> and <code>compactor</code>, creates the Kafka control block under the <code>ingest</code> variable, and sets appropriate baseline security settings.</p><h3 id="step-3-carry-out-the-migration-and-verify-readiness">Step 3: Carry out the migration and verify readiness</h3><ul><li>Install the new Tempo 3.0 cluster connected to the existing Object Storage, with <strong>block compaction temporarily disabled</strong> (<code>compaction_disabled: true</code> in the overrides section), so the compactors of the two versions do not collide.</li><li>Scale the Block-builder instance group so its count matches the number of partitions in the destination Kafka system.</li><li>Switch all data traffic (OTLP Ingestion) from the agents so it is written into the Tempo 3.0 cluster.</li><li>Wait until the Ingesters on the old (2.x) cluster have completely flushed the data held in memory to long-term objects, which takes no more than <strong>45 minutes</strong> on average. You can verify this step is safe through the metrics&nbsp;:</li><li><code>tempo_ingester_live_traces</code> must drop to zero (no data left in memory).</li><li><code>tempo_ingester_flush_queue_length</code> must be zero (no files waiting to be written to disk).</li><li>Shut down the old system completely, then turn block compaction (Compaction) back on in the Tempo 3.0 config so the system carries on running perfectly.</li></ul><h3 id="summary-an-important-step-for-distributed-tracing">Summary: an important step for Distributed Tracing</h3><p>The changes in <strong>Grafana Tempo 3.0</strong> are one of the major moves that raise open transaction-tracing systems to be stable, cost-efficient and ready to support an organization’s growth sustainably. Separating the read and write runtimes, together with the clever integration of performance profiles and leaked-data deletion, all confirm that it is time for you to plan your cluster’s transition into the 3.0 era today!</p><h3 id="references-and-further-reading">References and further reading</h3><ul><li><em>Tempo 3.0 Release: </em><a href="https://grafana.com/blog/tempo-3-0-release-all-the-latest-features/?pg=blog"><em>Architecture for Scale and Lower TCO, TraceQL Metrics GA, and More</em> — Grafana Labs.</a></li><li><a href="https://grafana.com/docs/tempo/latest/set-up-for-tracing/setup-tempo/migrate-to-3/"><em>Migrate from Tempo 2.x to 3.0 Guide</em> — Grafana Documentation.</a></li><li><a href="https://grafana.com/docs/tempo/latest/operations/dedicated_columns/"><em>Managing Dedicated Attribute Columns and vParquet5 Features</em> — Grafana Operations Reference.</a></li><li><a href="https://grafana.com/docs/pyroscope/latest/configure-client/opentelemetry/ebpf-profiler/"><em>Continuous Profiling Integration with OpenTelemetry and Pyroscope</em> — OpenTelemetry Project &amp; Pyroscope Docs.</a></li></ul>
