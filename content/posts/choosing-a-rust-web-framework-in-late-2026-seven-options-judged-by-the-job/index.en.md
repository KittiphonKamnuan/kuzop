+++
title = "Choosing a Rust Web Framework in Late 2026: Seven Options, Judged by the Job"
description = "Axum is a good place to start, but there are at least four cases for looking elsewhere"
date = 2026-12-26T06:22:50Z
updated = 2026-12-26T06:22:50Z
slug = "choosing-a-rust-web-framework-in-late-2026-seven-options-judged-by-the-job"

[taxonomies]
tags = ["web-development", "backend-development", "software-engineering", "programming", "rust"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/choosing-a-rust-web-framework-in-late-2026-seven-options-judged-by-the-job-eac63679f08f"
post_id = "eac63679f08f"
story_id = "eac63679f08f"
twin_slug = "choosing-a-rust-web-framework-in-late-2026-seven-options-judged-by-the-job"
twin_post_id = "ac1ffdf1d487"
reading_minutes = 15
word_count = 3473
cover = "img/1_JL28zi4Cu8VG1rj7HE-m5Q.png"
cover_width = 1600
cover_height = 900
cover_alt = ""

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "how-axum-became-the-default"
level = 3
text = "How Axum became the default"

[[extra.headings]]
id = "what-the-survey-says"
level = 3
text = "What the survey says"

[[extra.headings]]
id = "newer-frameworks-are-building-on-top-of-it"
level = 3
text = "Newer frameworks are building on top of it"

[[extra.headings]]
id = "be-careful-with-download-counts"
level = 3
text = "Be careful with download counts"

[[extra.headings]]
id = "how-to-read-a-benchmark-without-getting-lost"
level = 3
text = "How to read a benchmark without getting lost"

[[extra.headings]]
id = "four-lines-from-round-23"
level = 3
text = "Four lines from Round 23"

[[extra.headings]]
id = "where-did-actix-web-go"
level = 3
text = "Where did Actix Web go?"

[[extra.headings]]
id = "three-piles-of-numbers"
level = 3
text = "Three piles of numbers"

[[extra.headings]]
id = "the-seven-frameworks-one-by-one"
level = 3
text = "The seven frameworks, one by one"

[[extra.headings]]
id = "axum-the-default-choice"
level = 3
text = "Axum: the default choice"

[[extra.headings]]
id = "actix-web-fast-and-long-established"
level = 3
text = "Actix Web: fast and long established"

[[extra.headings]]
id = "rocket-pleasant-to-write-with-a-history-to-consider"
level = 3
text = "Rocket: pleasant to write, with a history to consider"

[[extra.headings]]
id = "poem-openapi-first"
level = 3
text = "Poem: OpenAPI first"

[[extra.headings]]
id = "salvo-a-lot-in-the-box-and-moving-fast"
level = 3
text = "Salvo: a lot in the box, and moving fast"

[[extra.headings]]
id = "warp-fine-if-you-already-have-it"
level = 3
text = "Warp: fine if you already have it"

[[extra.headings]]
id = "loco-rails-for-rust-now-at-1-x"
level = 3
text = "Loco: Rails for Rust, now at 1.x"

[[extra.headings]]
id = "newcomers-worth-knowing"
level = 3
text = "Newcomers worth knowing"

[[extra.headings]]
id = "the-same-endpoint-in-three-frameworks"
level = 3
text = "The same endpoint in three frameworks"

[[extra.headings]]
id = "axum-0-8"
level = 3
text = "Axum 0.8"

[[extra.headings]]
id = "actix-web-4"
level = 3
text = "Actix Web 4"

[[extra.headings]]
id = "rocket-0-5"
level = 3
text = "Rocket 0.5"

[[extra.headings]]
id = "what-about-full-stack-and-desktop"
level = 3
text = "What about full-stack and desktop?"

[[extra.headings]]
id = "choosing-by-the-job-in-front-of-you"
level = 3
text = "Choosing by the job in front of you"

[[extra.headings]]
id = "what-this-data-cant-tell-you"
level = 3
text = "What this data can’t tell you"

[[extra.headings]]
id = "before-you-commit-try-this"
level = 3
text = "Before you commit, try this"

[[extra.headings]]
id = "references"
level = 3
text = "References"

[[extra.headings]]
id = "official-sources"
level = 3
text = "Official sources"

[[extra.headings]]
id = "analysis"
level = 3
text = "Analysis"

[[extra.headings]]
id = "news"
level = 3
text = "News"

[[extra.images]]
id = "1*JL28zi4Cu8VG1rj7HE-m5Q"
file = "1_JL28zi4Cu8VG1rj7HE-m5Q.png"
src = "img/1_JL28zi4Cu8VG1rj7HE-m5Q.png"
width = 1600
height = 900
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*JL28zi4Cu8VG1rj7HE-m5Q.png"

[[extra.images]]
id = "1*hi3NMMKeXAKtWJewgK0q4g"
file = "1_hi3NMMKeXAKtWJewgK0q4g.png"
src = "img/1_hi3NMMKeXAKtWJewgK0q4g.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*hi3NMMKeXAKtWJewgK0q4g.png"

[[extra.images]]
id = "1*b9Q6-c4oB8BHSgpMjP7Q9w"
file = "1_b9Q6-c4oB8BHSgpMjP7Q9w.png"
src = "img/1_b9Q6-c4oB8BHSgpMjP7Q9w.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*b9Q6-c4oB8BHSgpMjP7Q9w.png"

[[extra.images]]
id = "1*INt_IUQ2kJXjXpwvB_rxdw"
file = "1_INt_IUQ2kJXjXpwvB_rxdw.png"
src = "img/1_INt_IUQ2kJXjXpwvB_rxdw.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*INt_IUQ2kJXjXpwvB_rxdw.png"

[[extra.images]]
id = "1*PLiR_VP8UQwrl6C_Nic8mQ"
file = "1_PLiR_VP8UQwrl6C_Nic8mQ.png"
src = "img/1_PLiR_VP8UQwrl6C_Nic8mQ.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*PLiR_VP8UQwrl6C_Nic8mQ.png"

[[extra.images]]
id = "1*Qyig3Q2RtQ5JOuaDBRNgvA"
file = "1_Qyig3Q2RtQ5JOuaDBRNgvA.png"
src = "img/1_Qyig3Q2RtQ5JOuaDBRNgvA.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*Qyig3Q2RtQ5JOuaDBRNgvA.png"
+++

<figure><img src="img/1_JL28zi4Cu8VG1rj7HE-m5Q.png" alt="" width="1600" height="900"></figure><p>Axum handled 1,114,265 requests per second. Axum also handled 38,712 requests per second. Same benchmark, same round, same test category, same framework, and a gap of almost 29&nbsp;times.</p><p>Both numbers come from the Fortunes test in TechEmpower Round 23. What changed was the way the code talked to the database. The first entry was written to squeeze out every last request. The second used SQLx, which is much closer to what an ordinary team would&nbsp;ship.</p><p>So when somebody sends you a chart showing that one framework beats another, the first question to ask is what kind of code was being measured.</p><p>There will be no Round 24 to settle the argument, either. TechEmpower ended the project and archived its repository on March 24, 2026. The shared reference that web framework authors had pointed to for more than a decade is gone, and choosing a Rust web framework now means looking at more than a position in a&nbsp;table.</p><p>This article compares seven main backend frameworks: Axum, Actix Web, Rocket, Poem, Salvo, Warp and Loco. It also covers a few newcomers, plus a short detour into full-stack and desktop tools. Everything here is a snapshot as of December 25,&nbsp;2026.</p><h3 id="the-short-version">The short&nbsp;version</h3><ul><li><strong>If you are unsure, start with Axum.</strong> It has the most users, the Tokio team maintains it, and the whole Tower middleware ecosystem works with&nbsp;it.</li><li>If throughput and tail latency matter most, look at Actix&nbsp;Web.</li><li>If you are new to web development in Rust and want quick results, look at&nbsp;Rocket.</li><li>If you need a REST API with OpenAPI built in, look at Poem or Salvo, but both are about to change major versions.</li><li>If you want a complete Rails-style toolkit, look at&nbsp;Loco.</li><li>For Rust on both the front end and the back end, look at Leptos or Dioxus. For desktop apps, look at Tauri&nbsp;2.</li><li>If you already run Warp, you can keep it. I would not pick it for a new&nbsp;project.</li><li>Don’t choose on benchmark rank alone. In most APIs the bottleneck is the database and external&nbsp;I/O.</li></ul><p>The recommendations are my reading of the evidence. I will say along the way which parts are facts and which are&nbsp;opinion.</p><h3 id="how-axum-became-the-default">How Axum became the&nbsp;default</h3><h3 id="what-the-survey-says">What the survey&nbsp;says</h3><p>The best available answer to “what do people actually use?” is JetBrains’ <a href="https://blog.jetbrains.com/rust/2026/12/17/state-of-rust-2026/">State of Rust Developer Ecosystem in 2026</a>, published on December 17, 2026. The full survey covered 28,945 developers, of whom 1,163 use Rust as a primary language.</p><ul><li>Tokio is used by&nbsp;59%.</li><li>Axum is used by 34%, which makes it the most popular web framework, at about twice the share of Actix&nbsp;Web.</li><li>SQLx is used by&nbsp;24%.</li><li>About one in five don’t regularly use any framework.</li></ul><p>These figures are weighted, and JetBrains ran the survey itself. The company also sells a Rust IDE, RustRover, which has supported Axum since version 2026.2. Even so, this is far better evidence than counting GitHub&nbsp;stars.</p><h3 id="newer-frameworks-are-building-on-top-of-it">Newer frameworks are building on top of&nbsp;it</h3><p>There is another signal. Several recent high-level frameworks use Axum as their foundation instead of writing their own HTTP stack: Loco, Laravel Rust, Cot, and the fullstack part of&nbsp;Dioxus.</p><figure><img src="img/1_hi3NMMKeXAKtWJewgK0q4g.png" alt="" width="1024" height="576"></figure><p>For anyone choosing a tool, that means Axum knowledge travels. Write plain Axum today, move to Loco later, and you will find the same ideas underneath. That conclusion is my interpretation, but the dependency on Axum is something you can&nbsp;check.</p><h3 id="be-careful-with-download-counts">Be careful with download&nbsp;counts</h3><p>Axum’s downloads on crates.io are several times higher than Actix Web’s, which looks like a landslide. Part of that comes from other crates pulling Axum in as a dependency, including tonic, Loco and Dioxus. People who have never typed “axum” into a Cargo.toml get counted too. The survey is a better measure of deliberate choice, and it points the same&nbsp;way.</p><p>GitHub stars are only good for a rough sense of scale. Axum has around 28.3k, while Actix Web and Rocket each have about 25k. Warp follows at roughly 10k, a figure from 2025, then Loco at 9.1–9.8k, Poem at 4.5k and Salvo at 4.4k. Some of these come from third-party trackers that don’t say when they collected the&nbsp;data.</p><h3 id="how-to-read-a-benchmark-without-getting-lost">How to read a benchmark without getting&nbsp;lost</h3><h3 id="four-lines-from-round-23">Four lines from Round&nbsp;23</h3><p>The Fortunes test queries a database and renders the result through a template, so it is closer to real work than returning plaintext or bare JSON. The <a href="https://kerkour.com/rust-techempower-benchmarks">Round 23 results</a>, published on February 24, 2025, include these&nbsp;lines:</p><ul><li>may-minihttp ranked #1 with 1,327,378 req/s.</li><li>axum [postgresql] ranked #7 with 1,114,265 req/s.</li><li>hyper ranked #10 with 1,066,644 req/s.</li><li>axum [postgresql — sqlx] reached 38,712&nbsp;req/s.</li></ul><figure><img src="img/1_b9Q6-c4oB8BHSgpMjP7Q9w.png" alt="" width="1024" height="576"></figure><p>Look at the second and third lines. Axum scored higher than hyper, even though Axum is built on hyper. A result like that tells you the test is measuring the skill of whoever wrote each entry as well as the speed of the framework.</p><p>Top entries tend to use a raw driver such as tokio-postgres with prepared statements and templates compiled ahead of time. That is competition code. The 29-fold gap probably says more about database access than about&nbsp;Axum.</p><h3 id="where-did-actix-web-go">Where did Actix Web&nbsp;go?</h3><p>Plenty of articles say Actix Web won Round 23. One <a href="https://dev.to/tuananhpham/popular-backend-frameworks-performance-benchmark-1bkh">developer who dug through the data</a> found no Actix results in the official Fortunes data under his filters, which covered fullstack or micro frameworks using an ORM. He had to use a separate continuous run from March 15, 2025 instead. If you see a table making the “Actix won” claim, open the original before you share&nbsp;it.</p><h3 id="three-piles-of-numbers">Three piles of&nbsp;numbers</h3><p>It helps to sort the performance figures you find online into three&nbsp;piles.</p><ul><li><strong>Shared tests</strong>, such as TechEmpower. The conditions are public and the runs used a 40 GbE network. The code, however, was heavily tuned by community contributors, and the data stops in early&nbsp;2025.</li><li><strong>Numbers published by the developer.</strong> The Laravel team says Laravel Rust delivers 18 times the throughput of Laravel on PHP (1,774 against 97 req/s). No independent test has confirmed it&nbsp;yet.</li><li><strong>Loose numbers in blog posts</strong>, such as “Actix 850k versus Axum 780k” with no hardware or conditions given. Don’t repeat&nbsp;these.</li></ul><p>TechEmpower’s <a href="https://github.com/TechEmpower/FrameworkBenchmarks/issues/10932">announcement</a> doesn’t give a reason for closing the project. It only says that the repository and past results will remain as a snapshot. If an article blames costs, treat that as a guess. Many posts that promise “2026 benchmarks” are still using this same round, or are private measurements with no common standard.</p><h3 id="the-seven-frameworks-one-by-one">The seven frameworks, one by&nbsp;one</h3><figure><img src="img/1_INt_IUQ2kJXjXpwvB_rxdw.png" alt="" width="1024" height="576"></figure><h3 id="axum-the-default-choice">Axum: the default&nbsp;choice</h3><p>An Axum handler is a plain async function. Whatever you need from the request, you declare as an argument through an extractor such as Path, Query, Json or State. Macros are optional. Timeouts, compression, tracing and CORS come straight from Tower and tower-http, and tonic lets you serve gRPC on the same stack, which makes Axum a good fit for microservices.</p><p>The ecosystem covers SQLx, SeaORM and Diesel for databases, and tower-sessions for sessions. WebSocket support is built in. The latest version is 0.8.9, released on April 14, 2026. It added an API for selecting a WebSocket subprotocol and raised the minimum Rust version to&nbsp;1.80.</p><p>Old tutorials are what usually trip up beginners. Version 0.8.0, from January 1, 2025, brought <a href="https://github.com/tokio-rs/axum/releases">several breaking&nbsp;changes</a>:</p><ul><li>Path parameters changed from /:id to /{id}, and the old form now&nbsp;panics.</li><li>Handlers must be&nbsp;Sync.</li><li>Option extractors no longer swallow every&nbsp;error.</li><li>The Host extractor moved to axum-extra.</li></ul><p>There are two more drawbacks. Trait bound errors can be very hard to read, although #[debug_handler] helps. And OpenAPI isn’t included, so you need an external crate such as utoipa or aide. Axum is also still on 0.x, so the next big upgrade may break things&nbsp;again.</p><h3 id="actix-web-fast-and-long-established">Actix Web: fast and long established</h3><p>Actix Web also runs on Tokio, but it splits workers by CPU core and does no work-stealing between them. <a href="https://medium.com/@abhinav.dobhal/actix-web-vs-e1e019714542">Some analysts</a> argue that this design helps tail latency under heavy load. Its other strength is maturity: there is plenty of middleware and no shortage of examples to search&nbsp;through.</p><p>The price is a separate middleware system, so Tower components can’t be plugged in directly. Handlers also don’t have to be Send, which can cause confusion when you mix them with ordinary Tokio code. Route macros such as #[get] are available but not required.</p><p>Releases came quickly in 2026, running from 4.13 to 4.24. The data for this article goes up to 4.24.2 (December 18, 2026), and the number may well have moved by the time you read this. Read the changelog before upgrading, even for a minor&nbsp;release.</p><ul><li>4.22.0 made extractors such as Json and Form return 415 when the content type is wrong. Tests or clients that expect the old status code will&nbsp;notice.</li><li>4.24.1 fixed a vulnerability in the Readlines extractor.</li><li>4.24.2 panics at registration if there are more than 65,536 sibling resources.</li></ul><h3 id="rocket-pleasant-to-write-with-a-history-to-consider">Rocket: pleasant to write, with a history to&nbsp;consider</h3><p>Rocket is built around macros: #[get], routes! and #[launch]. Request guards, forms and configuration are included, and rocket_db_pools handles database connections. You can usually guess what a piece of Rocket code does just by reading it, which is why it suits newcomers.</p><p>The thing to weigh is its maintenance record. Version 0.5.0 arrived in November 2023 and 0.5.1 in May 2024. Then came 29 months of silence before <a href="https://github.com/rwf2/Rocket/blob/v0.5.4/CHANGELOG.md">0.5.2</a> on October 23, 2026, which resolved four security advisories inherited from dependencies. Releases have continued since then, up to 0.5.4 on November 19,&nbsp;2026.</p><p>It is good to see the project moving again, but a 29-month gap belongs in your decision. Larger features that were discussed long ago, such as typed catchers, haven’t appeared in the 0.5 line. Errors that come out of macros can also be tough on a beginner.</p><h3 id="poem-openapi-first">Poem: OpenAPI&nbsp;first</h3><p>Poem’s main attraction is poem-openapi, which generates the spec and a Swagger UI directly from your Rust types. There is no separate document to keep in step with the code. The same team also maintains poem-grpc and poem-lambda.</p><p>The problem is timing. The latest published version is 3.1.12, from July 28, 2025. <a href="https://github.com/poem-web/poem/pull/1200">Poem 4.0</a> has been in preparation on the master branch since October 2026 but hasn’t been released. Start today and you can be almost certain a migration is coming. The README on master already asks for rustc 1.94 or newer, and the community is much smaller than Axum’s or Actix&nbsp;Web’s.</p><h3 id="salvo-a-lot-in-the-box-and-moving-fast">Salvo: a lot in the box, and moving&nbsp;fast</h3><p>Salvo includes a great deal: OpenAPI through #[endpoint], HTTP/3, a rate limiter, CSRF protection, TUS uploads and a proxy. Handlers and middleware share one form, and middleware is called a&nbsp;“hoop”.</p><p>The API moves quickly, though. Version 1.0.0 came out on September 24, 2026, and 1.3.0 followed on December 7. Two days later there was a 2.0.0-rc.0, and rc.3 arrived on December 18. One release along the way, 1.2.0, was yanked. The main documentation and community are in Chinese, which may slow you down when you get stuck. TechEmpower Round 23 has only a few Salvo variants, such as salvo [mongodb] at #132 in Fortunes. One figure like that isn’t enough to call it fast or&nbsp;slow.</p><h3 id="warp-fine-if-you-already-have-it">Warp: fine if you already have&nbsp;it</h3><p>Warp builds routes by combining small filters. It is an elegant functional idea, but once the types are nested several levels deep, the compiler errors become too long to&nbsp;follow.</p><p><a href="https://seanmonstar.com/blog/warp-v04/">Version 0.4.0</a>, from August 5, 2025, moved to hyper 1, put warp::serve() behind a “server” feature and dropped the “tls” feature. Only patches have followed, most recently 0.4.4 on November 13, 2026. If you have an existing system, move it to 0.4 and carry on. For new work, Axum will be&nbsp;easier.</p><h3 id="loco-rails-for-rust-now-at-1-x">Loco: Rails for Rust, now at&nbsp;1.x</h3><p>Loco is for people who don’t want to assemble every part themselves. The cargo loco command generates models, migrations and controllers. SeaORM 2.0, background workers, a scheduler, mailers, storage and auth come in the box. Because it sits on Axum, the Axum ecosystem remains available to&nbsp;you.</p><p>Version 1.0.0 was released on July 29, 2026, and the project had reached <a href="https://docs.rs/crate/loco-rs/latest">1.4.0</a> by November 30. The lead maintainers are Elad Kaplan and Dotan Nahum, with nearly 100 contributors. The user base is still small, with lib.rs showing around 19k downloads a&nbsp;month.</p><p>In return, you commit to SeaORM and to Loco’s conventions. The project’s own <a href="https://loco.rs/docs/resources/faq/">FAQ</a> says openly that most of Loco is glue code around Axum and SeaORM. If you like both of those already, that is a point in its&nbsp;favor.</p><h3 id="newcomers-worth-knowing">Newcomers worth&nbsp;knowing</h3><ul><li><strong>Laravel Rust</strong> opened its public beta on December 1, 2026. It is built on Axum and Tokio and offers queues, durable workflows, auth and Inertia. It is a beta, so keep it out of production for&nbsp;now.</li><li><strong>Pavex</strong> is by Luca Palmieri, the author of Zero to Production in Rust. It uses code generation and compile-time dependency injection. Version 0.2.10 is open source under Apache 2.0 and has about 2.1k&nbsp;stars.</li><li><strong>Cot</strong> takes its inspiration from Django, with an ORM that generates migrations, an admin panel and auth. It released v0.5 on January 21, 2026. Its creators said at launch that it wasn’t ready for production.</li><li><strong>Dropshot</strong>, from Oxide Computer, focuses on REST APIs with OpenAPI. Version 0.18.0 came out on October 30, 2026, and it has about 1.2k&nbsp;stars.</li><li><strong>Ntex, xitca-web and may-minihttp</strong> chase maximum speed, but few people use&nbsp;them.</li></ul><h3 id="the-same-endpoint-in-three-frameworks">The same endpoint in three frameworks</h3><p>Reading code side by side shows a framework’s character better than a feature list does. All three examples do the same job: take a name from the URL and return&nbsp;JSON.</p><h3 id="axum-0-8">Axum 0.8</h3><p>In Cargo.toml, use axum 0.8, tokio 1 (full feature) and serde 1 (derive feature).</p><pre>use axum::{extract::Path, routing::get, Json, Router};<br>use serde::Serialize;</pre><pre>#[derive(Serialize)]<br>struct Greeting {<br>    message: String,<br>}</pre><pre>async fn greet(Path(name): Path&lt;String&gt;) -&gt; Json&lt;Greeting&gt; {<br>    Json(Greeting { message: format!("Hello, {name}!") })<br>}</pre><pre>#[tokio::main]<br>async fn main() {<br>    let app = Router::new()<br>        .route("/", get(|| async { "Hello, Axum!" }))<br>        .route("/greet/{name}", get(greet));</pre><pre>    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();<br>    axum::serve(listener, app).await.unwrap();<br>}</pre><h3 id="actix-web-4">Actix Web&nbsp;4</h3><p>In Cargo.toml, use actix-web 4 and serde 1 (derive feature).</p><pre>use actix_web::{get, web, App, HttpServer, Responder};<br>use serde::Serialize;</pre><pre>#[derive(Serialize)]<br>struct Greeting {<br>    message: String,<br>}</pre><pre>#[get("/")]<br>async fn index() -&gt; &amp;'static str {<br>    "Hello, Actix!"<br>}</pre><pre>#[get("/greet/{name}")]<br>async fn greet(name: web::Path&lt;String&gt;) -&gt; impl Responder {<br>    web::Json(Greeting { message: format!("Hello, {}!", name.into_inner()) })<br>}</pre><pre>#[actix_web::main]<br>async fn main() -&gt; std::io::Result&lt;()&gt; {<br>    HttpServer::new(|| App::new().service(index).service(greet))<br>        .bind(("0.0.0.0", 8080))?<br>        .run()<br>        .await<br>}</pre><h3 id="rocket-0-5">Rocket 0.5</h3><p>In Cargo.toml, use rocket 0.5 (json feature).</p><pre>#[macro_use]<br>extern crate rocket;</pre><pre>use rocket::serde::{json::Json, Serialize};</pre><pre>#[derive(Serialize)]<br>#[serde(crate = "rocket::serde")]<br>struct Greeting {<br>    message: String,<br>}</pre><pre>#[get("/")]<br>fn index() -&gt; &amp;'static str {<br>    "Hello, Rocket!"<br>}</pre><pre>#[get("/greet/&lt;name&gt;")]<br>fn greet(name: &amp;str) -&gt; Json&lt;Greeting&gt; {<br>    Json(Greeting { message: format!("Hello, {name}!") })<br>}</pre><pre>#[launch]<br>fn rocket() -&gt; _ {<br>    rocket::build().mount("/", routes![index, greet])<br>}</pre><p>Axum assembles a router from ordinary functions, so every route is visible in one place. Actix Web puts the path on the handler and then registers it as a service. Rocket leaves nearly everything to macros and uses &lt;name&gt; where the others use braces. People who like things spelled out tend to prefer the first style, and people who like short code tend to prefer the&nbsp;last.</p><h3 id="what-about-full-stack-and-desktop">What about full-stack and&nbsp;desktop?</h3><p>The frameworks above take a request and return a response. The next group builds user interfaces, compiled to WebAssembly or to a native app, and several of them have a backend framework hidden underneath.</p><figure><img src="img/1_PLiR_VP8UQwrl6C_Nic8mQ.png" alt="" width="1024" height="576"></figure><ul><li><strong>Leptos</strong> 0.8.23 suits full-stack web apps that need SSR, hydration and server functions, and it works with Axum or Actix Web. In May 2026 its lead maintainer explained on <a href="https://github.com/leptos-rs/leptos/issues/4707">GitHub</a> that the project isn’t abandoned but will get only light maintenance, because he considers it feature-complete.</li><li><strong>Dioxus</strong> 0.7.10 feels similar to React and targets web, desktop and mobile. Its team <a href="https://dioxuslabs.com/blog/joining-cognition/">joined Cognition</a> on September 10, 2026, saying it would keep building Dioxus but with less time to give&nbsp;it.</li><li><strong>Yew</strong> 0.23.0 builds client-side SPAs. It is the oldest of the group but has less momentum than the first&nbsp;two.</li><li><strong>Tauri</strong> 2.13.1 builds desktop and mobile apps with a front end in React, Vue, Svelte or even Leptos. Version 2 has been stable since October 2024, under the Tauri Foundation.</li></ul><p>Both Leptos and Dioxus announced reduced developer time in the same year, and that deserves some thought. If you plan to invest in either for a long-lived product, check on the project regularly. If you are only building an API, you don’t need any of&nbsp;these.</p><h3 id="choosing-by-the-job-in-front-of-you">Choosing by the job in front of&nbsp;you</h3><figure><img src="img/1_Qyig3Q2RtQ5JOuaDBRNgvA.png" alt="" width="1024" height="576"></figure><ul><li><strong>A typical new project:</strong> Axum. It has the most users, so examples and future teammates are easier to&nbsp;find.</li><li><strong>Your first Rust web app:</strong> Rocket, or go straight to Axum if the release history worries&nbsp;you.</li><li><strong>Throughput and tail latency above all:</strong> Actix Web, measured with your own workload.</li><li><strong>Microservices with gRPC:</strong> Axum with&nbsp;tonic.</li><li><strong>A REST API that needs OpenAPI:</strong> Axum with utoipa or aide is the safest route. If you want it built in, consider Poem or Salvo and set aside time for a version migration.</li><li><strong>A complete Rails-style app:</strong> Loco 1.x, while keeping an eye on Laravel&nbsp;Rust.</li><li><strong>Rust on both ends:</strong> Leptos if the web is your focus, Dioxus if you need several platforms.</li><li><strong>Desktop:</strong> Tauri&nbsp;2.</li></ul><h3 id="what-this-data-cant-tell-you">What this data can’t tell&nbsp;you</h3><p>A few limits to know before you quote any of&nbsp;this:</p><ul><li>The 34% share comes from one company’s survey, JetBrains’, and rests on 1,163 people who use Rust as a primary language.</li><li>TechEmpower was a shared test, but the results are almost two years old and there won’t be a new&nbsp;round.</li><li>The 18x figure for Laravel Rust was measured by its own developers.</li><li>Stars and downloads are approximate. They were collected on different days, and some come from outside trackers.</li><li>There is very little first-hand evidence of which companies run which framework in production, so I left company names out. If you see such a list elsewhere, ask for its&nbsp;source.</li><li>Version numbers don’t always agree between sources. Dioxus, for example, has a 0.7.12 tag on GitHub while crates.io shows&nbsp;0.7.10.</li></ul><p>The picture for the language as a whole is firmer. The <a href="https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results">2025 State of Rust Survey</a> collected 7,156 responses, and 48.8% said their organization makes serious use of Rust, up from 45.5% in 2024 and 38.7% in 2023. In the <a href="https://survey.stackoverflow.co/2026/technology/data/languages">2026 Stack Overflow survey</a>, 18.0% of 14,099 respondents use Rust, slightly ahead of PHP (17.7%) and Go (16.5%). Neither survey tells you which web framework those people chose, so keep the two questions apart.</p><h3 id="before-you-commit-try-this">Before you commit, try&nbsp;this</h3><ul><li><strong>Cut the list to two.</strong> One is Axum. The other is whichever framework best matches your job from the list&nbsp;above.</li><li><strong>Build one real endpoint.</strong> Give it auth, a database query and validation. Don’t stop at Hello World, because the differences in error messages and middleware only show up&nbsp;here.</li><li><strong>Measure on your own hardware.</strong> Use the driver and ORM you plan to ship with, then see where the time goes. If it goes to the database, switching frameworks won’t help&nbsp;much.</li><li><strong>Read a year of changelogs.</strong> Check how often releases come out, how often they break things and how quickly security problems get&nbsp;fixed.</li><li><strong>Check the date on every tutorial.</strong> If an Axum example contains /:id, it was written before&nbsp;0.8.</li><li><strong>Pin your version</strong> if you choose Poem or Salvo, and write down when you will come back to look at the next major&nbsp;release.</li></ul><p>My shortest advice is to start with Axum and move only when you have a reason you can point to. “We need OpenAPI built in” is a good reason. So is “we measured it and tail latency was too high”. If the reason is a higher place on a chart, go back and look at the two numbers at the top of this&nbsp;article.</p><p>Which Rust web framework are you using now, and what do you wish you had known before you picked it? Tell me in the comments, especially if you run Salvo, Poem or Loco on real work. First-hand accounts of those three are still hard to&nbsp;find.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://blog.jetbrains.com/rust/2026/12/17/state-of-rust-2026/">The State of Rust Developer Ecosystem in 2026 (JetBrains)</a></li><li><a href="https://github.com/TechEmpower/FrameworkBenchmarks/issues/10932">TechEmpower Framework Benchmarks: closing announcement, issue&nbsp;#10932</a></li><li><a href="https://www.techempower.com/benchmarks/">TechEmpower Framework Benchmarks results</a></li><li><a href="https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results">2025 State of Rust Survey Results (Rust&nbsp;Blog)</a></li><li><a href="https://survey.stackoverflow.co/2026/technology/data/languages">Stack Overflow Developer Survey 2026: languages data</a></li><li><a href="https://github.com/tokio-rs/axum/releases">Axum releases&nbsp;(GitHub)</a></li><li><a href="https://docs.rs/crate/actix-web/latest">Actix Web (docs.rs)</a></li><li><a href="https://github.com/rwf2/Rocket/blob/v0.5.4/CHANGELOG.md">Rocket changelog, v0.5.4&nbsp;(GitHub)</a></li><li><a href="https://github.com/poem-web/poem/pull/1200">Poem 4.0 preparation, pull request #1200&nbsp;(GitHub)</a></li><li><a href="https://docs.rs/crate/salvo/latest">Salvo (docs.rs)</a></li><li><a href="https://seanmonstar.com/blog/warp-v04/">warp v0.4 (Sean McArthur)</a></li><li><a href="https://docs.rs/crate/loco-rs/latest">Loco (docs.rs)</a></li><li><a href="https://lib.rs/crates/loco-rs">Loco (lib.rs)</a></li><li><a href="https://loco.rs/docs/resources/faq/">Loco FAQ</a></li><li><a href="https://mackow.ski/blog/cot-v05-new-features-for-lazy-web-developers/">Cot v0.5 (Mateusz Maćkowski)</a></li><li><a href="https://docs.rs/crate/dropshot/latest">Dropshot (docs.rs)</a></li><li><a href="https://docs.rs/crate/pavex/latest/source/Cargo.toml">Pavex (docs.rs)</a></li><li><a href="https://github.com/leptos-rs/leptos/issues/4707">Leptos: Status Update — May 2026, issue&nbsp;#4707</a></li><li><a href="https://dioxuslabs.com/blog/joining-cognition/">Dioxus Labs is joining Cognition</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://kerkour.com/rust-techempower-benchmarks">Lies, damned lies, and Rust in the TechEmpower Web Framework Benchmarks (Sylvain&nbsp;Kerkour)</a></li><li><a href="https://dev.to/tuananhpham/popular-backend-frameworks-performance-benchmark-1bkh">Popular backend frameworks performance benchmark (dev.to)</a></li><li><a href="https://medium.com/@abhinav.dobhal/actix-web-vs-e1e019714542">Actix Web vs Axum (Abhinav Dobhal,&nbsp;Medium)</a></li><li><a href="https://thehigglers.com/posts/laravel-rust-vs-loco">Laravel Rust vs Loco (The Higglers)</a></li><li><a href="https://www.pistack.xyz/posts/2026-09-07-rust-web-frameworks-loco-salvo-poem-comparison/">Rust web frameworks: Loco, Salvo and Poem comparison (Pi&nbsp;Stack)</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://daily.dev/posts/laravel-rust-beta-a-full-stack-rust-framework-with-compile-time-guardrails-ymeyuxqxz">Laravel Rust beta (daily.dev)</a></li><li><a href="https://www.infoworld.com/article/3832992/cot-framework-aims-to-ease-rust-web-development.html">Cot framework aims to ease Rust web development (InfoWorld)</a></li><li><a href="https://thenewstack.io/rust-enterprise-developers/">Nearly half of all companies now use Rust in production (The New&nbsp;Stack)</a></li></ul>
