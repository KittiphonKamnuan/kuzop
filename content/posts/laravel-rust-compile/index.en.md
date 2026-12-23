+++
title = "Laravel Rust Is in Beta: How Real Is “Compile-Time Checked,” and Should You Try It Yet?"
description = "How far routes, models and validation are really checked at compile time, which numbers Laravel measured itself, and who should try it now"
date = 2026-12-22T16:46:56Z
updated = 2026-12-22T16:46:56Z
slug = "laravel-rust-compile"

[taxonomies]
tags = ["rust", "php", "web-development", "framework", "software-development"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/laravel-rust-%E0%B9%80%E0%B8%9B%E0%B8%B4%E0%B8%94%E0%B9%80%E0%B8%9A%E0%B8%95%E0%B9%89%E0%B8%B2%E0%B9%81%E0%B8%A5%E0%B9%89%E0%B8%A7-%E0%B9%80%E0%B8%8A%E0%B9%87%E0%B8%81%E0%B8%95%E0%B8%AD%E0%B8%99-compile-%E0%B8%88%E0%B8%A3%E0%B8%B4%E0%B8%87%E0%B9%81%E0%B8%84%E0%B9%88%E0%B9%84%E0%B8%AB%E0%B8%99-%E0%B9%81%E0%B8%A5%E0%B8%B0%E0%B8%84%E0%B8%A7%E0%B8%A3%E0%B8%A3%E0%B8%B5%E0%B8%9A%E0%B8%A5%E0%B8%AD%E0%B8%87%E0%B8%AB%E0%B8%A3%E0%B8%B7%E0%B8%AD%E0%B8%A2%E0%B8%B1%E0%B8%87-b27c9d74f333"
post_id = "b27c9d74f333"
story_id = "b27c9d74f333"
twin_slug = "laravel-rust-compile"
twin_post_id = "b27c9d74f333"
reading_minutes = 16
word_count = 3925
cover = "img/1_JzsmxVgBbgyYrQJFfMPRJA.png"
cover_width = 1464
cover_height = 828
cover_alt = ""
translated = true
translated_from = "th"
translation_source_post_id = "b27c9d74f333"
translated_at = 2026-12-23

[[extra.headings]]
id = "the-short-version-for-people-in-a-hurry"
level = 3
text = "The short version for people in a hurry"

[[extra.headings]]
id = "what-laravel-rust-is-and-who-makes-it"
level = 3
text = "What Laravel Rust is, and who makes it"

[[extra.headings]]
id = "the-basic-facts-that-can-be-confirmed"
level = 3
text = "The basic facts that can be confirmed"

[[extra.headings]]
id = "watch-out-for-projects-with-similar-names"
level = 3
text = "Watch out for projects with similar names"

[[extra.headings]]
id = "how-real-is-compile-time-checked"
level = 3
text = "How real is “compile-time checked”?"

[[extra.headings]]
id = "route-checked-when-you-build-a-url-not-when-you-register-the-path"
level = 3
text = "Route: checked when you build a URL, not when you register the path"

[[extra.headings]]
id = "model-checked-against-the-struct-in-rust-not-the-real-database"
level = 3
text = "Model: checked against the struct in Rust, not the real database"

[[extra.headings]]
id = "validation-the-compiler-enforces-permissions-but-the-rules-still-run-per-request"
level = 3
text = "Validation: the compiler enforces permissions, but the rules still run per request"

[[extra.headings]]
id = "in-simple-terms"
level = 3
text = "In simple terms"

[[extra.headings]]
id = "whats-inside"
level = 3
text = "What's inside"

[[extra.headings]]
id = "async-across-the-stack-built-into-a-single-binary"
level = 3
text = "Async across the stack, built into a single binary"

[[extra.headings]]
id = "routing"
level = 3
text = "Routing"

[[extra.headings]]
id = "an-orm-written-from-scratch"
level = 3
text = "An ORM written from scratch"

[[extra.headings]]
id = "validation-and-input-safety"
level = 3
text = "Validation and input safety"

[[extra.headings]]
id = "the-laravel-style-parts-that-came-along"
level = 3
text = "The Laravel-style parts that came along"

[[extra.headings]]
id = "ready-for-ai-agents-from-day-one"
level = 3
text = "Ready for AI agents from day one"

[[extra.headings]]
id = "how-to-read-the-18-times-faster-figure"
level = 3
text = "How to read the “18 times faster” figure"

[[extra.headings]]
id = "what-laravel-measured-itself"
level = 3
text = "What Laravel measured itself"

[[extra.headings]]
id = "other-peoples-numbers-which-still-contradict-each-other"
level = 3
text = "Other people's numbers, which still contradict each other"

[[extra.headings]]
id = "the-price-you-pay-build-time"
level = 3
text = "The price you pay: build time"

[[extra.headings]]
id = "beta-status-how-fast-it-moves-and-what-is-still-missing"
level = 3
text = "Beta status: how fast it moves, and what is still missing"

[[extra.headings]]
id = "versions-are-moving-very-fast"
level = 3
text = "Versions are moving very fast"

[[extra.headings]]
id = "what-is-missing-or-incomplete"
level = 3
text = "What is missing or incomplete"

[[extra.headings]]
id = "the-roadmap-to-1-0"
level = 3
text = "The roadmap to 1.0"

[[extra.headings]]
id = "compared-with-other-rust-frameworks"
level = 3
text = "Compared with other Rust frameworks"

[[extra.headings]]
id = "loco-rails-for-rust"
level = 3
text = "Loco (“Rails for Rust”)"

[[extra.headings]]
id = "axum-on-its-own"
level = 3
text = "Axum on its own"

[[extra.headings]]
id = "actix-web"
level = 3
text = "Actix Web"

[[extra.headings]]
id = "rocket"
level = 3
text = "Rocket"

[[extra.headings]]
id = "leptos-and-dioxus-fullstack"
level = 3
text = "Leptos and Dioxus fullstack"

[[extra.headings]]
id = "what-people-in-the-field-are-saying"
level = 3
text = "What people in the field are saying"

[[extra.headings]]
id = "the-limits-of-the-information-in-this-article"
level = 3
text = "The limits of the information in this article"

[[extra.headings]]
id = "so-should-you-try-it-practical-advice"
level = 3
text = "So should you try it? Practical advice"

[[extra.headings]]
id = "if-you-are-a-laravel-php-developer-curious-about-rust-go-for-it"
level = 3
text = "If you are a Laravel PHP developer curious about Rust: go for it"

[[extra.headings]]
id = "dont-migrate-a-running-php-app"
level = 3
text = "Don't migrate a running PHP app"

[[extra.headings]]
id = "dont-use-it-in-production-before-1-0"
level = 3
text = "Don't use it in production before 1.0"

[[extra.headings]]
id = "dont-leave-everything-to-the-compiler"
level = 3
text = "Don't leave everything to the compiler"

[[extra.headings]]
id = "if-you-need-something-stable-today"
level = 3
text = "If you need something stable today"

[[extra.headings]]
id = "budget-time-for-ci"
level = 3
text = "Budget time for CI"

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
id = "1*JzsmxVgBbgyYrQJFfMPRJA"
file = "1_JzsmxVgBbgyYrQJFfMPRJA.png"
src = "img/1_JzsmxVgBbgyYrQJFfMPRJA.png"
width = 1464
height = 828
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*JzsmxVgBbgyYrQJFfMPRJA.png"

[[extra.images]]
id = "1*0O6JYtMAYb9v0zIaB4jHXw"
file = "1_0O6JYtMAYb9v0zIaB4jHXw.png"
src = "img/1_0O6JYtMAYb9v0zIaB4jHXw.png"
width = 1024
height = 576
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*0O6JYtMAYb9v0zIaB4jHXw.png"

[[extra.images]]
id = "1*VILA2r7dfEENeMH-Z5MHrQ"
file = "1_VILA2r7dfEENeMH-Z5MHrQ.png"
src = "img/1_VILA2r7dfEENeMH-Z5MHrQ.png"
width = 1024
height = 572
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*VILA2r7dfEENeMH-Z5MHrQ.png"

[[extra.images]]
id = "1*g0fsc5O59Pzg1NVza1yHwg"
file = "1_g0fsc5O59Pzg1NVza1yHwg.png"
src = "img/1_g0fsc5O59Pzg1NVza1yHwg.png"
width = 1024
height = 584
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*g0fsc5O59Pzg1NVza1yHwg.png"

[[extra.images]]
id = "1*EbdUgYMOJQ8d7F2X5gqK7w"
file = "1_EbdUgYMOJQ8d7F2X5gqK7w.png"
src = "img/1_EbdUgYMOJQ8d7F2X5gqK7w.png"
width = 1024
height = 575
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*EbdUgYMOJQ8d7F2X5gqK7w.png"

[[extra.images]]
id = "1*DGwSyfyONDxYVRVTPmxDBw"
file = "1_DGwSyfyONDxYVRVTPmxDBw.png"
src = "img/1_DGwSyfyONDxYVRVTPmxDBw.png"
width = 1024
height = 572
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*DGwSyfyONDxYVRVTPmxDBw.png"

[[extra.images]]
id = "1*LupBlhnkfPiVFWrKpahx_w"
file = "1_LupBlhnkfPiVFWrKpahx_w.png"
src = "img/1_LupBlhnkfPiVFWrKpahx_w.png"
width = 1024
height = 572
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*LupBlhnkfPiVFWrKpahx_w.png"
+++

<figure><img src="img/1_JzsmxVgBbgyYrQJFfMPRJA.png" alt="" width="1464" height="828"></figure><p>On the day Laravel Rust launched, someone opened an Ask HN thread on Hacker News asking outright whether this was real or a supply-chain attack trading on the Laravel name. The question was reasonable, because people had come across a GitHub account called taylororwell, one letter off the name of Laravel's creator.</p><p>It was later confirmed that <strong>Laravel Rust is an official project of the Laravel team</strong>, led by Taylor Otwell himself. The first beta was announced on December 1, 2026. It is built on Axum and Tokio, as the news said, and it really does check routes, models and validation at compile time.</p><p>But the phrase “checked at compile time” in many outlets' headlines is quite a bit broader than what the framework actually does, and the widely shared “18 times faster than PHP” figure comes with context you should know before quoting it. This article goes point by point through what is true, what is only partly true, and how to start if you are a Laravel developer who wants to try Rust.</p><h3 id="the-short-version-for-people-in-a-hurry">The short version for people in a hurry</h3><ul><li><strong>The news is right in substance.</strong> Laravel Rust is an official Laravel framework, not a community project. It is MIT-licensed and free, built on Axum, Tokio and SQLx, and needs Rust 1.99 or later.</li><li><strong>It is still a 0.x version</strong> and moving very fast, from 0.1.0 to 0.3.0 in about a week. Any version can bring breaking changes.</li><li><strong>“Compile-time checked” is true, but it has limits.</strong> What the compiler checks is whether your code matches the structs in Rust. It does not connect to the real database at build time. Raw SQL through db::query! is not checked against the schema, and validation rules such as required still run when a request arrives.</li><li><strong>The 18x figure comes from Laravel's own benchmark</strong>, on a deliberately very simple app, and Rocket, another Rust framework, got close to the same result.</li><li><strong>The advice:</strong> go ahead and try it on a new project or a prototype, but do not use it yet for production systems your customers depend on, and do not migrate a running PHP app. If you want a stable full-stack Rust framework today, Loco is still the safer choice.</li></ul><h3 id="what-laravel-rust-is-and-who-makes-it">What Laravel Rust is, and who makes it</h3><p>The name used on the official website and blog is <strong>Laravel Rust</strong>. The README and the Cargo file use “Laravel for Rust”, which is where the name in the news came from. Both names mean the same thing.</p><h3 id="the-basic-facts-that-can-be-confirmed">The basic facts that can be confirmed</h3><ul><li><strong>Developer:</strong> the Laravel company and Taylor Otwell directly. The repo lives under the official GitHub org, laravel.</li><li><strong>Website and docs:</strong> at <a href="https://laravel.com/rust">laravel.com/rust</a> and laravel.com/rust/docs</li><li><strong>GitHub:</strong> split into two repos, <a href="https://github.com/laravel/rust-framework">laravel/rust-framework</a>, the core code, and <a href="https://github.com/laravel/rust">laravel/rust</a>, the starter app.</li><li><strong>Crate:</strong> named laravel-rust on crates.io, but the library name you use in code is laravel</li><li><strong>Announcement date:</strong> December 1, 2026, through the blog post <a href="https://laravel.com/blog/introducing-laravel-for-rust">Introducing Laravel Rust</a>, along with a letter to the Laravel community and a benchmark article on the same day.</li><li><strong>Price:</strong> the framework itself is free. Laravel Cloud is a paid hosting service that you may use or not. You can deploy it yourself on a Linux server.</li><li><strong>What you need on your machine:</strong> Rust 1.99 or later (Cargo.toml sets rust-version = "1.99" and edition 2024), plus Node.js and Git</li></ul><p>The repo's Cargo.toml has axum 0.8 and tokio 1 as dependencies, which matches the official blog's statement that the whole framework is built on Axum and Tokio from end to end. The term public beta is right too. Laravel calls it the “first beta” and anyone can install it, and the installation docs warn that versions before 1.0 may change the API and config in incompatible ways.</p><p>Another interesting detail is that Taylor wrote that he built this framework in about two months, leaning very heavily on cloud agents, but he insists he picked and refined every part of the API by hand. In a podcast summarized by Laravel Daily, he said he had agents working 24 hours a day for weeks, at times running as many as 40 at once.</p><h3 id="watch-out-for-projects-with-similar-names">Watch out for projects with similar names</h3><p>There are several projects around right now with similar names or ideas that <strong>do not belong to the Laravel team</strong>, such as</p><ul><li><a href="https://github.com/wallabydesigns/Larust">Larust</a> by WallabyDesigns, built on Axum, sqlx and tower-sessions</li><li><a href="https://github.com/eas4ai/suprnova">Suprnova</a> by eas4ai, built on hyper, SeaORM and Tokio</li><li><a href="https://github.com/portside-labs/laravel-rust">portside-labs/laravel-rust</a></li></ul><p>If you are going to install it, use only laravel.com/install.sh or the laravel-rust crate that points to github.com/laravel/rust-framework.</p><p>One more thing to know: some articles say Laravel Rust is compatible with existing Laravel PHP apps. <strong>That is not true.</strong> Laravel has not described any path for migrating from PHP.</p><figure><img src="img/1_0O6JYtMAYb9v0zIaB4jHXw.png" alt="" width="1024" height="576"></figure><h3 id="how-real-is-compile-time-checked">How real is “compile-time checked”?</h3><p>This is the point that makes the news sound exciting, and the one that needs the closest reading. The short answer is <strong>partly true on all three counts</strong>. Let's take them one at a time.</p><h3 id="route-checked-when-you-build-a-url-not-when-you-register-the-path">Route: checked when you build a URL, not when you register the path</h3><p>What gets checked is building a URL from a handler function through a macro, such as route!(posts::show, &amp;post) and redirect!(...). As a result, if you change a route's path later, no old broken string URLs are left behind in the code, because every place refers to the handler, not to a piece of text.</p><p>But when you register the route itself, for example route.get("/posts/{post}", ...), the path is still an ordinary string.</p><h3 id="model-checked-against-the-struct-in-rust-not-the-real-database">Model: checked against the struct in Rust, not the real database</h3><p>The model query builder checks column names, operators and value types against the struct declared with #[model]. For example, you write Post::votes.gt(100), and if you compare it with a value of the wrong type, the build fails.</p><p>The point to understand is that it does not connect to the real database at build time the way SQLx's sqlx::query! does (that one uses DATABASE_URL at build time). Laravel Rust's database docs also say clearly that db::query!, used for writing raw SQL, <strong>does not check the SQL against the schema at compile time</strong>. If you misspell a column name, you get an error when the query runs, not when you compile.</p><p>So if you read in the FAQ that a schema mismatch makes the build fail, take it to mean the schema declared in your Rust code. If the migrations and the structs drift apart, the problem can still surface at runtime. (This is an interpretation based on the database docs and the official blog, because the researcher could not open the models documentation page directly.)</p><h3 id="validation-the-compiler-enforces-permissions-but-the-rules-still-run-per-request">Validation: the compiler enforces permissions, but the rules still run per request</h3><p>What the compiler really enforces is that every input struct must declare who may send this data. It can be anyone, authenticated or an authorize function. If you do not declare it, the code does not compile. The data type of each field is type-safe as usual in Rust.</p><p>Rules such as required or max_length(255) are still evaluated when the request arrives. If they fail, you get a redirect back to the form, or a 422 as JSON. That makes sense, because the compiler has no way to know in advance what a user will type.</p><h3 id="in-simple-terms">In simple terms</h3><ul><li>The compiler prevents many mistakes <strong>in our own code</strong>, such as referring to the wrong route, comparing a column with the wrong type, or forgetting to set permissions on a form.</li><li>But it <strong>does not know the real database</strong> and does not know what users will send. Those two still depend on tests and on validation at runtime.</li></ul><figure><img src="img/1_VILA2r7dfEENeMH-Z5MHrQ.png" alt="" width="1024" height="572"></figure><h3 id="whats-inside">What's inside</h3><h3 id="async-across-the-stack-built-into-a-single-binary">Async across the stack, built into a single binary</h3><p>HTTP handlers, middleware, database, HTTP client, Redis, queues, S3, SQS and WebSockets are all non-blocking. Blocking work such as bcrypt and disk I/O is sent to Tokio's blocking thread pool. The whole app, migrations included, is compiled into a single binary.</p><h3 id="routing">Routing</h3><p>Routes are registered in src/routes/web.rs and src/routes/api.rs, and they look familiar to anyone coming from Laravel PHP. There is support for closures, route model binding (call /users/42 and you get User number 42, or a 404 if there is none), dependency injection through the function signature, and resource routes.</p><h3 id="an-orm-written-from-scratch">An ORM written from scratch</h3><p>Laravel Rust does not use SeaORM or Diesel. It has its own ORM, a Laravel crate that sits on top of <strong>SQLx 0.9</strong> as the driver layer. It supports PostgreSQL, MySQL, MariaDB and SQLite.</p><ul><li>A model is a struct marked with #[model]. Each field is a column, and relationships are declared with #[belongs_to] and #[has_many].</li><li>Conditions can be combined directly with &amp;, |, !, and are turned into parameterized SQL with the right parentheses.</li><li>There are db::Enum, db::Json and db::Embed for value objects that span several columns.</li><li><strong>There is no silent lazy loading.</strong> You must load relationships ahead of time with with, a design meant to prevent the N+1 problem from the start.</li><li>db::query! turns the variables in {} into bound parameters at compile time, so it prevents SQL injection by construction, even though it does not check the schema.</li></ul><h3 id="validation-and-input-safety">Validation and input safety</h3><p>An input is a struct marked with #[laravel::input], with field-level rules set by #[validate(...)]. Add fills = Post and it can also be used as the struct that fills a model. The clear benefits are these:</p><ul><li>The handler runs only after every rule has passed.</li><li>It prevents mass assignment, because ..input fills only the columns you declared.</li><li>Sometimes&lt;T&gt; separates “the field was not sent” from “null was sent”, which is very useful with PATCH.</li><li>The Password and PasswordHash types are hidden in logs and cannot be serialized to JSON.</li></ul><h3 id="the-laravel-style-parts-that-came-along">The Laravel-style parts that came along</h3><ul><li><strong>A new CLI called </strong><strong>laravel</strong> replaces php artisan, for example laravel new example-app --rust, laravel migrate, laravel dev (runs the app, the queue worker and Vite together) and laravel reverb:start.</li><li><strong>Migrations</strong> are Rust files in database/migrations/ that are compiled into the binary. There is one schema builder for every database, and they run in a transaction on PostgreSQL and SQLite.</li><li><strong>Queues</strong> use #[derive(Queueable)] together with #[job]. They support database, Redis, SQS and Laravel Cloud's managed queue, with retries, middleware, chains and batches.</li><li><strong>Durable workflows</strong> let you write a flow that takes days as a single async function. It runs on the same queue worker, with no separate orchestration service to set up. This feature is new even on the Laravel PHP side.</li><li><strong>Auth</strong> has login, registration, email verification, policies and social login through Google, GitHub, Microsoft.</li><li><strong>The front end</strong> defaults to Inertia (React, Vue, Svelte with SSR), or you can render on the server with MiniJinja, which uses Jinja-style syntax. <strong>There is no Blade and no Livewire.</strong></li><li><strong>Other things</strong> include mail (Resend, SES), broadcasting with a Reverb server written in Rust, cache, file storage and S3, scheduling, notifications, feature flags, OpenTelemetry tracing, and #[laravel::test], which boots a separate in-memory app and can run tests in parallel.</li></ul><h3 id="ready-for-ai-agents-from-day-one">Ready for AI agents from day one</h3><p>Every new app comes with AGENTS.md, CLAUDE.md and skills under .agents/skills/. The crate also embeds Markdown docs that match the version in Cargo.lock. A Hacker News user noticed that the docs contain notes telling AI agents not to write the Laravel PHP syntax they remember. That is understandable, because most models have seen many times more Laravel PHP code.</p><h3 id="how-to-read-the-18-times-faster-figure">How to read the “18 times faster” figure</h3><p>This is the most widely shared number, and also the one to read most carefully.</p><h3 id="what-laravel-measured-itself">What Laravel measured itself</h3><p>The official benchmark was written by Sam Rose and published on December 1. The results were:</p><ul><li>Laravel Rust reached <strong>1,774 RPS</strong> and Laravel PHP reached <strong>97 RPS</strong>.</li><li>At a constant load of 50 RPS, Laravel Rust used 4.2% CPU and Laravel PHP used 52.4%.</li><li>Rocket reached 1,623 RPS and used less RAM than Laravel Rust at 50 RPS (11M versus 16M).</li></ul><p>What you need to know is that the test app has only two endpoints. Laravel itself says it was kept simple on purpose, and it uses a MySQL dataset of just 200 rows. With Rocket, another Rust framework, less than 10% behind Laravel Rust, it is fair to say that most of the 18x difference comes from <strong>being a compiled language</strong> rather than from how good the framework is.</p><p>Taylor himself later clarified that Laravel Rust and Laravel Go were not created mainly for speed.</p><h3 id="other-peoples-numbers-which-still-contradict-each-other">Other people's numbers, which still contradict each other</h3><ul><li>A developer named Zhan reported on X that Symfony with JIT enabled, running on Swoole, reached about 1,990 RPS on the same workload. So well-tuned PHP is not as slow as the 97 RPS figure makes it feel.</li><li>The repo <a href="https://github.com/saeidraei/laravel-rust-benchmark">saeidraei/laravel-rust-benchmark</a> has Laravel Rust beating Loco on database work. Reading 1 PostgreSQL row, for example, it got 86k versus 50k req/s.</li><li>The creator of Larust claims Larust is about 27 times faster than Laravel Rust on SQLite, but admits that the difference on writes comes from SQLite's concurrent writers setting.</li></ul><p>The last two sources have a stake in the result or tested only briefly, <strong>so they should not be used to make a decision</strong>, whichever side the results favor.</p><figure><img src="img/1_g0fsc5O59Pzg1NVza1yHwg.png" alt="" width="1024" height="584"></figure><h3 id="the-price-you-pay-build-time">The price you pay: build time</h3><p>The clear downside of moving to a compiled language is build time. The reported figures are:</p><ul><li>A cold build on Laravel Cloud takes a median of <strong>3 minutes 1 second</strong>, versus 27 seconds for Laravel PHP.</li><li>An incremental build on an M4 Pro machine takes about 1.1 seconds.</li></ul><p>So you will hardly notice it when developing locally, but in CI that rebuilds everything each time, you need to allow more time or cache the target/ folder.</p><figure><img src="img/1_EbdUgYMOJQ8d7F2X5gqK7w.png" alt="" width="1024" height="575"></figure><h3 id="beta-status-how-fast-it-moves-and-what-is-still-missing">Beta status: how fast it moves, and what is still missing</h3><h3 id="versions-are-moving-very-fast">Versions are moving very fast</h3><ul><li>0.1.0 went up on crates.io around November 30 (New Zealand time).</li><li>0.2.0 followed within five days.</li><li>0.3.0 was out by December 8. The v0.3.0 release of the starter app <a href="https://github.com/laravel/rust/releases">laravel/rust</a> says it requires laravel-rust 0.3, and it switches to a unified db::Transaction.</li></ul><p>The good news is that every release has an upgrade guide embedded in the crate, and there is an agent skill called upgrading-laravel-rust to help with upgrades. The overall picture, though, is that the API is still moving every week.</p><h3 id="what-is-missing-or-incomplete">What is missing or incomplete</h3><p>Taylor's launch post says Laravel Rust is close to feature parity with Laravel PHP and that the small remaining gaps will be closed in a few weeks. But as of the day of writing, what can be confirmed as still missing is:</p><ul><li><strong>Soft deletes:</strong> Taylor posted on X that he is not yet sure how to design them, and issue #897 reports that soft_deletes() adds the column but delete() still really removes the row.</li><li><strong>Global scopes</strong> do not exist yet.</li><li><strong>Blade and Livewire</strong> are not there.</li><li><strong>Hashing</strong> supports only bcrypt (confirmed in issue #888 of laravel/rust-framework).</li><li><strong>Auth</strong> does not issue tokens yet, so some people have had to write their own guard, and migrations are forward-only (from issue #2 of TLB-Labs/web-benchmark).</li><li><strong>The package ecosystem is still thin.</strong> An article on ignathedev.com counted 36 published crates, but 224 gaps remain. Sanctum, Intervention Image and Filament are the missing ones that hurt the most.</li></ul><h3 id="the-roadmap-to-1-0">The roadmap to 1.0</h3><p>In interviews on the Mostly Technical podcast and the Laravel Podcast, which Laravel Daily summarized on December 2, Taylor said he would like the beta to last about <strong>6 to 8 weeks</strong> before a stable release. If that holds, it means around late January to early February 2027. This figure comes from interviews. It is not in the main announcement post.</p><p>For those worried that Laravel PHP will be abandoned, in <a href="https://laravel.com/blog/a-letter-to-the-laravel-community">a letter to the community</a> Taylor confirms that Laravel PHP is not going into maintenance mode and that he will look after both frameworks for as long as he can. It is also worth noting that the next day (December 2) Laravel announced Laravel Go as a beta too.</p><figure><img src="img/1_DGwSyfyONDxYVRVTPmxDBw.png" alt="" width="1024" height="572"></figure><h3 id="compared-with-other-rust-frameworks">Compared with other Rust frameworks</h3><p>Laravel Rust is not the first batteries-included Rust framework, but it is the first one backed directly by a large company and the Laravel community. Here is how they compare.</p><h3 id="loco-rails-for-rust">Loco (“Rails for&nbsp;Rust”)</h3><ul><li>Full-stack in the Rails style, also built on Axum, using SeaORM 2.0</li><li>Released 1.0 in July 2026 and was at 1.3.1 in November 2026</li><li>Has a full set of generators, such as cargo loco generate scaffold, and is more stable</li><li>But it has no first-party durable workflows or Inertia, and no Laravel brand and community behind it</li></ul><h3 id="axum-on-its-own">Axum on its own</h3><ul><li>A router and extractors on Tokio and Tower, stable and widely used</li><li>You choose your own ORM (SQLx, Diesel, SeaORM)</li><li>Put simply, Laravel Rust equals Axum plus everything Axum leaves you to assemble yourself</li></ul><h3 id="actix-web">Actix Web</h3><ul><li>A fast, mature and stable HTTP framework</li><li>But it is not full-stack and has no app-level conventions</li></ul><h3 id="rocket">Rocket</h3><ul><li>Focuses on ergonomics and type-safe routing with macros. Version 0.5.4 (November 2026)</li><li>In Laravel's own benchmark, Rocket got 1,623 RPS versus 1,774 RPS for Laravel Rust, and used less RAM</li><li>Someone on Hacker News commented that Laravel Rust is what Rocket should have been from the start</li></ul><h3 id="leptos-and-dioxus-fullstack">Leptos and Dioxus fullstack</h3><ul><li>The goals differ from the start. These two let you write the UI in Rust (WASM or SSR)</li><li>Laravel Rust uses JavaScript or TypeScript for the front end, through Inertia</li></ul><p>In short, what is really new in Laravel Rust is tying authorization to the type system of the input, built-in durable workflows that do not depend on Temporal, a design made for AI agents from the start, and being able to deploy to Laravel Cloud right away. But measured by stability and the depth of its generators, <strong>Loco still has the edge</strong>.</p><figure><img src="img/1_LupBlhnkfPiVFWrKpahx_w.png" alt="" width="1024" height="572"></figure><h3 id="what-people-in-the-field-are-saying">What people in the field are saying</h3><ul><li><strong>Hacker News:</strong> the main thread, “Laravel, reimagined in Rust”, got 126 points and 24 comments, mostly positive. Some said they had waited a long time for something like this, and Laravel people said this was exactly what they had been waiting for. Some saw it as a marketing strategy for Laravel Cloud, which is VC-backed, and some suggested trying Loco for comparison.</li><li><strong>Criticism:</strong> in the HN thread about Laravel Go, a user opened a file in the Laravel Rust repo and criticized it as low-quality code full of comments that make no sense. It reflects concern about code that AI helped write in two months.</li><li><strong>InfoQ</strong> (December 9) saw it as a serious release, but pointed out that there is no migration path from PHP and that the 18x figure has been questioned.</li><li><strong>The Laravel community:</strong> Laravel News, Flavio Copes, Laravel Daily and several dev.to posts published tutorials right away. Community packages have started to appear (Spatie announced package ports, Flare already supports it, and there is a circuit breaker called Fuse), and there is already an awesome-list. On Laracasts, some people wonder whether it is a passing trend.</li><li><strong>Reddit r/rust:</strong> the researcher found no thread with enough depth to cite. There is only a second-hand report that Aaron Francis said on a podcast that opinion in the Rust community on Reddit was fairly positive. The signals so far therefore come more from the Laravel and PHP side than from the Rust side.</li></ul><h3 id="the-limits-of-the-information-in-this-article">The limits of the information in this article</h3><p>Before you use any of this, we want you to know where each part comes from.</p><ul><li><strong>Figures published by the company itself:</strong> all the RPS, CPU and RAM numbers (1,774 / 97 / 1,623 RPS, CPU 4.2% / 52.4%) come from Laravel's benchmark on a very simple app. Results with real apps will differ. The 1.1-second incremental build time also comes from Laravel.</li><li><strong>Third-party figures:</strong> the Symfony 1,990 RPS figure, the saeidraei benchmark and the 27x figure from Larust's creator have not been through systematic independent testing, and some of the sources have a stake in the result.</li><li><strong>The 6–8 week timeline to 1.0</strong> comes from interviews summarized by secondary sources. It is not a promise in official documents.</li><li><strong>Some of the limitations</strong>, such as bcrypt-only support, no token issuing and the number of missing packages, come partly from unofficial sources.</li><li><strong>The interpretation about models</strong>, that they are checked against structs and not the real database, is based on the database docs and the official blog. It does not come directly from the models documentation page.</li><li>The project is moving very fast. All information is correct as of <strong>December 10, 2026</strong>.</li></ul><h3 id="so-should-you-try-it-practical-advice">So should you try it? Practical advice</h3><h3 id="if-you-are-a-laravel-php-developer-curious-about-rust-go-for-it">If you are a Laravel PHP developer curious about Rust: go for it</h3><p>Right now this is probably the easiest way into Rust for Laravel people. Install Rust 1.99 or later, Node.js and Git, then run these in order:</p><ul><li>curl -fsSL https://laravel.com/install.sh |&nbsp;sh</li><li>laravel new example-app --rust</li><li>laravel migrate</li><li>laravel dev</li></ul><p>Watch out for the laravel command clashing with the one from Herd or Composer. Check with laravel --version, which must say Laravel CLI.</p><h3 id="dont-migrate-a-running-php-app">Don't migrate a running PHP app</h3><p>There is no migration path yet and the ecosystem is still thin. If your problem is performance, Laravel itself suggests running the PHP app and Rust side by side on the same database, then moving only the heavily loaded parts first.</p><h3 id="dont-use-it-in-production-before-1-0">Don't use it in production before 1.0</h3><p>The API changed from 0.1 to 0.3 within a single week. If you really must use it, pin an exact version, such as =0.3.x, and read the upgrade guide every time you upgrade.</p><h3 id="dont-leave-everything-to-the-compiler">Don't leave everything to the compiler</h3><p>Write integration tests that cover your migrations and schema too, and be especially careful with db::query!, because a misspelled column breaks only when it runs.</p><h3 id="if-you-need-something-stable-today">If you need something stable today</h3><p>If you want a full-stack Rust framework that is ready for real use now, Loco 1.x is a better fit. If you only need a thin API, Axum on its own is still the standard choice.</p><h3 id="budget-time-for-ci">Budget time for CI</h3><p>Allow 2–3 minutes for a cold build, or cache the target/ folder. And if you use SQLite for work with many concurrent writes, test the connection settings before real use.</p><p>Personally, I think Laravel Rust is most interesting because it gives a large number of people who have never touched Rust a familiar way in, more than for speed alone. How far it goes, we will have to see at 1.0: whether the API really settles down, and whether the ecosystem catches up.</p><p>If you have already installed it, or are weighing Laravel Rust against Loco, <strong>tell me about it in the comments</strong>. I would like to know where you ran into problems, or which missing feature keeps you from daring to use it.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://laravel.com/blog/introducing-laravel-for-rust">Introducing Laravel Rust (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/a-letter-to-the-laravel-community">A letter to the Laravel community (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/laravel-rust-benchmark">Laravel Rust benchmark (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/laravel-rust-and-laravel-cloud-for-every-framework">Laravel Rust and Laravel Cloud for every framework (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/rust">Laravel Rust: main page and FAQ</a></li><li><a href="https://laravel.com/rust/docs/database">Laravel Rust Docs:&nbsp;Database</a></li><li><a href="https://laravel.com/rust/docs/routing">Laravel Rust Docs:&nbsp;Routing</a></li><li><a href="https://github.com/laravel/rust-framework/blob/0.x/Cargo.toml">laravel/rust-framework: Cargo.toml</a></li><li><a href="https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md">laravel/rust-framework: Installation</a></li><li><a href="https://github.com/laravel/rust/releases">laravel/rust: Releases</a></li><li><a href="https://loco.rs/docs/resources/faq/">Loco: FAQ</a></li><li><a href="https://docs.rs/crate/sqlx/latest">SQLx on docs.rs</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://dev.to/jamilxt/laravel-rust-is-here-what-the-18x-benchmark-really-measured-14le">Laravel Rust is here: what the 18x benchmark really measured&nbsp;(dev.to)</a></li><li><a href="https://dev.to/mrrizwanali/laravel-rust-is-in-beta-what-it-means-for-teams-running-laravel-php-today-jh">Laravel Rust is in beta: what it means for teams running Laravel PHP today&nbsp;(dev.to)</a></li><li><a href="https://theterminal.space/software/laravel-rust-beta-18x-benchmark-build-times">Laravel Rust beta: 18x benchmark and build times (The Terminal)</a></li><li><a href="https://medium.com/@mehdibafdil/laravel-now-runs-on-rust-heres-what-the-benchmarks-don-t-say-out-loud-31bdc30cc7ea">Laravel now runs on Rust: what the benchmarks don’t say out loud&nbsp;(Medium)</a></li><li><a href="https://dsrpt.com.au/think-tank/laravel-rust-what-it-means-for-your-laravel-app">Laravel Rust: what it means for your Laravel app&nbsp;(DSRPT)</a></li><li><a href="https://harun.dev/blog/laravel-released-its-rust-framework">Laravel released its Rust framework (harun.dev)</a></li><li><a href="https://www.marcosmarcolin.com.br/en/blog/what-is-laravel-rust-en">What is Laravel Rust (Marcos Marcolin)</a></li><li><a href="https://umartechtalks.substack.com/p/laravel-rust-is-real-what-you-can">Laravel Rust is real (Umar Tech&nbsp;Talks)</a></li><li><a href="https://www.umerfarooqtech.com/blog/laravel-go-vs-laravel-rust">Laravel Go vs Laravel Rust (Umer&nbsp;Farooq)</a></li><li><a href="https://encore.dev/articles/best-rust-web-frameworks">Best Rust web frameworks (Encore)</a></li><li><a href="https://blog.openreplay.com/getting-started-loco-rust-rails/">Getting started with Loco (OpenReplay)</a></li><li><a href="https://github.com/saeidraei/laravel-rust-benchmark">saeidraei/laravel-rust-benchmark (GitHub)</a></li><li><a href="https://github.com/teneo-be/awesome-laravel-rust">awesome-laravel-rust (GitHub)</a></li><li><a href="https://news.ycombinator.com/item?id=50718151">Hacker News: Laravel, reimagined in&nbsp;Rust</a></li><li><a href="https://news.ycombinator.com/item?id=50720106">Hacker News: Ask HN on whether the source is genuine</a></li><li><a href="https://news.ycombinator.com/item?id=50733083">Hacker News: the Laravel Go thread</a></li><li><a href="https://news.ycombinator.com/item?id=50774087">Hacker News: the Larust benchmark thread</a></li><li><a href="https://laracasts.com/discuss/channels/laravel/laravel-rust-is-it-worth-learning-rust-in-2027">Laracasts: Laravel Rust, is it worth learning Rust in&nbsp;2027?</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://www.infoq.com/news/2026/12/laravel-rust-beta/">InfoQ: Laravel Rust&nbsp;beta</a></li><li><a href="https://laravel-news.com/laravel-rust">Laravel News: Laravel&nbsp;Rust</a></li><li><a href="https://runtimewire.com/article/laravel-launches-a-rust-framework-says-it-s-18x-faster-than-php">RuntimeWire: Laravel launches a Rust framework</a></li><li><a href="https://news.sulat.com/2026/12/01/laravel-rust/">Sulat News: Laravel&nbsp;Rust</a></li><li><a href="https://news.sulat.com/2026/12/02/laravel-rust-guide/">Sulat News: Laravel Rust&nbsp;guide</a></li></ul>
