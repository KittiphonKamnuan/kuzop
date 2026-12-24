+++
title = "Laravel Rust Is in Public Beta: How Much Does It Really Check at Compile Time?"
description = "What the compiler actually verifies for routes, models and validation, which numbers come from Laravel itself, and who should try it now"
date = 2026-12-23T10:04:04Z
updated = 2026-12-23T10:04:04Z
slug = "laravel-rust-is-in-public-beta-how-much-does-it-really-check-at-compile-time"

[taxonomies]
tags = ["programming", "web-development", "php", "rust", "laravel"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/laravel-rust-is-in-public-beta-how-much-does-it-really-check-at-compile-time-08b58a0c94c7"
post_id = "08b58a0c94c7"
story_id = "08b58a0c94c7"
twin_slug = "laravel-rust-is-in-public-beta-how-much-does-it-really-check-at-compile-time"
twin_post_id = "b27c9d74f333"
reading_minutes = 15
word_count = 3495
cover = "img/1_r-I9C2uJyR10OCZzo957NA.png"
cover_width = 1462
cover_height = 822
cover_alt = "Drawing of a web app window driven by two connected gears, a large orange one and a small teal one"

[[extra.headings]]
id = "tl-dr"
level = 3
text = "TL;DR"

[[extra.headings]]
id = "what-laravel-rust-is-and-who-builds-it"
level = 3
text = "What Laravel Rust is, and who builds it"

[[extra.headings]]
id = "the-verified-basics"
level = 3
text = "The verified basics"

[[extra.headings]]
id = "watch-out-for-look-alike-projects"
level = 3
text = "Watch out for look-alike projects"

[[extra.headings]]
id = "how-much-is-really-checked-at-compile-time"
level = 3
text = "How much is really checked at compile time?"

[[extra.headings]]
id = "routes-checked-when-you-build-urls-not-when-you-register-paths"
level = 3
text = "Routes: checked when you build URLs, not when you register paths"

[[extra.headings]]
id = "models-checked-against-rust-structs-not-your-real-database"
level = 3
text = "Models: checked against Rust structs, not your real database"

[[extra.headings]]
id = "validation-the-compiler-enforces-permissions-but-rules-still-run-per-request"
level = 3
text = "Validation: the compiler enforces permissions, but rules still run per request"

[[extra.headings]]
id = "the-simple-version"
level = 3
text = "The simple version"

[[extra.headings]]
id = "whats-inside"
level = 3
text = "What’s inside"

[[extra.headings]]
id = "async-all-the-way-down-built-as-a-single-binary"
level = 3
text = "Async all the way down, built as a single binary"

[[extra.headings]]
id = "routing"
level = 3
text = "Routing"

[[extra.headings]]
id = "a-home-grown-orm"
level = 3
text = "A home-grown ORM"

[[extra.headings]]
id = "validation-and-input-safety"
level = 3
text = "Validation and input safety"

[[extra.headings]]
id = "the-laravel-style-extras"
level = 3
text = "The Laravel-style extras"

[[extra.headings]]
id = "built-for-ai-agents-from-day-one"
level = 3
text = "Built for AI agents from day one"

[[extra.headings]]
id = "how-to-read-the-18x-faster-number"
level = 3
text = "How to read the “18x faster” number"

[[extra.headings]]
id = "the-numbers-laravel-measured-itself"
level = 3
text = "The numbers Laravel measured itself"

[[extra.headings]]
id = "numbers-from-others-which-disagree-with-each-other"
level = 3
text = "Numbers from others, which disagree with each other"

[[extra.headings]]
id = "the-price-you-pay-build-time"
level = 3
text = "The price you pay: build time"

[[extra.headings]]
id = "beta-status-how-fast-its-moving-and-whats-missing"
level = 3
text = "Beta status: how fast it’s moving, and what’s missing"

[[extra.headings]]
id = "versions-are-moving-very-fast"
level = 3
text = "Versions are moving very fast"

[[extra.headings]]
id = "whats-missing-or-incomplete"
level = 3
text = "What’s missing or incomplete"

[[extra.headings]]
id = "the-road-to-1-0"
level = 3
text = "The road to 1.0"

[[extra.headings]]
id = "how-it-compares-with-other-rust-frameworks"
level = 3
text = "How it compares with other Rust frameworks"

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
id = "what-the-community-is-saying"
level = 3
text = "What the community is saying"

[[extra.headings]]
id = "limits-of-the-data-in-this-article"
level = 3
text = "Limits of the data in this article"

[[extra.headings]]
id = "should-you-try-it-practical-advice"
level = 3
text = "Should you try it? Practical advice"

[[extra.headings]]
id = "if-youre-a-laravel-php-developer-curious-about-rust-go-ahead"
level = 3
text = "If you’re a Laravel PHP developer curious about Rust: go ahead"

[[extra.headings]]
id = "dont-port-a-running-php-app"
level = 3
text = "Don’t port a running PHP app"

[[extra.headings]]
id = "dont-use-it-in-production-before-1-0"
level = 3
text = "Don’t use it in production before 1.0"

[[extra.headings]]
id = "dont-leave-everything-to-the-compiler"
level = 3
text = "Don’t leave everything to the compiler"

[[extra.headings]]
id = "if-you-need-something-stable-today"
level = 3
text = "If you need something stable today"

[[extra.headings]]
id = "budget-for-ci-time"
level = 3
text = "Budget for CI time"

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
id = "1*r-I9C2uJyR10OCZzo957NA"
file = "1_r-I9C2uJyR10OCZzo957NA.png"
src = "img/1_r-I9C2uJyR10OCZzo957NA.png"
width = 1462
height = 822
alt = "Drawing of a web app window driven by two connected gears, a large orange one and a small teal one"
original_url = "https://cdn-images-1.medium.com/max/1024/1*r-I9C2uJyR10OCZzo957NA.png"

[[extra.images]]
id = "1*kgCAMwhdBqPpGFfzN7jDXQ"
file = "1_kgCAMwhdBqPpGFfzN7jDXQ.png"
src = "img/1_kgCAMwhdBqPpGFfzN7jDXQ.png"
width = 1024
height = 581
alt = "Drawing of a magnifying glass held over packages on a screen; one passes with a tick, the cracked red one gets a cross"
original_url = "https://cdn-images-1.medium.com/max/1024/1*kgCAMwhdBqPpGFfzN7jDXQ.png"

[[extra.images]]
id = "1*88W-vrITVZDLsI7KrzdIxQ"
file = "1_88W-vrITVZDLsI7KrzdIxQ.png"
src = "img/1_88W-vrITVZDLsI7KrzdIxQ.png"
width = 1024
height = 575
alt = "Drawing of two kinds of checks: a machine that discards bad pieces as it works, and a gate that scans passing boxes"
original_url = "https://cdn-images-1.medium.com/max/1024/1*88W-vrITVZDLsI7KrzdIxQ.png"

[[extra.images]]
id = "1*fcOEOVR_QhN_6C6kij9Dzw"
file = "1_fcOEOVR_QhN_6C6kij9Dzw.png"
src = "img/1_fcOEOVR_QhN_6C6kij9Dzw.png"
width = 1024
height = 573
alt = "Vendor-run benchmark, Dec 1, 2026: Laravel Rust handles 1,774 requests/sec, Rocket 1,623 and Laravel PHP 97; at 50 RPS Laravel Rust uses 4.2% CPU and 16M of memory, Rocket 11M, Laravel PHP 52.4% CPU"
original_url = "https://cdn-images-1.medium.com/max/1024/1*fcOEOVR_QhN_6C6kij9Dzw.png"

[[extra.images]]
id = "1*f-xlUBA5lWCDwLaSCw38QQ"
file = "1_f-xlUBA5lWCDwLaSCw38QQ.png"
src = "img/1_f-xlUBA5lWCDwLaSCw38QQ.png"
width = 1024
height = 575
alt = "Table and bar chart of build times: Laravel Rust needs 3 min 1 sec for a median cold build on Laravel Cloud against 27 sec for Laravel PHP, but about 1.1 sec for an incremental build on M4 Pro"
original_url = "https://cdn-images-1.medium.com/max/1024/1*f-xlUBA5lWCDwLaSCw38QQ.png"

[[extra.images]]
id = "1*6mZuY_yejc-luSeAmDhcpg"
file = "1_6mZuY_yejc-luSeAmDhcpg.png"
src = "img/1_6mZuY_yejc-luSeAmDhcpg.png"
width = 1024
height = 572
alt = "Release timeline: Laravel Rust 0.1.0 about Nov 30, 2026, 0.2.0 within 5 days, 0.3.0 by Dec 8, then a dashed 1.0 target after about 6-8 weeks of beta, taken from an interview"
original_url = "https://cdn-images-1.medium.com/max/1024/1*6mZuY_yejc-luSeAmDhcpg.png"

[[extra.images]]
id = "1*Yyzkva064Y-TCPdQoQvwWQ"
file = "1_Yyzkva064Y-TCPdQoQvwWQ.png"
src = "img/1_Yyzkva064Y-TCPdQoQvwWQ.png"
width = 1024
height = 577
alt = "Drawing of a person choosing between two paths, one to a house still under construction and one to a completed building"
original_url = "https://cdn-images-1.medium.com/max/1024/1*Yyzkva064Y-TCPdQoQvwWQ.png"
+++

<figure><img src="img/1_r-I9C2uJyR10OCZzo957NA.png" alt="Drawing of a web app window driven by two connected gears, a large orange one and a small teal one" width="1462" height="822"></figure><p>On the day Laravel Rust launched, someone opened an Ask HN thread on Hacker News with a blunt question: is this real, or a supply-chain attack hiding behind the Laravel name? It was a fair thing to ask. People had spotted a GitHub account called taylororwell, one letter away from the name of Laravel’s creator.</p><p>It turned out to be genuine. <strong>Laravel Rust is an official project from the Laravel team</strong>, led by Taylor Otwell himself. The first beta was announced on December 1, 2026. It is built on Axum and Tokio, as the headlines said, and it does check routes, models and validation at compile&nbsp;time.</p><p>But “checked at compile time” covers less ground than many headlines suggest, and the “18x faster than PHP” figure that went around comes with context worth knowing before you repeat it. This article goes through each claim: what is true, what is only partly true, and how a Laravel developer curious about Rust should get&nbsp;started.</p><h3 id="tl-dr">TL;DR</h3><ul><li><strong>The news is accurate in substance.</strong> Laravel Rust is an official Laravel framework, not a community project. It is MIT licensed and free, built on Axum, Tokio and SQLx, and requires Rust 1.99 or&nbsp;newer.</li><li><strong>It is still 0.x</strong> and moving fast. It went from 0.1.0 to 0.3.0 in about a week, and any release can include breaking&nbsp;changes.</li><li><strong>Compile-time checks are real but limited.</strong> The compiler checks your code against the structs you declared in Rust. It does not connect to your actual database at build time. Raw SQL through db::query! is not checked against the schema, and rules like required still run when a request comes&nbsp;in.</li><li><strong>The 18x figure comes from Laravel’s own benchmark</strong> on a deliberately simple app, and Rocket, another Rust framework, scored close to&nbsp;it.</li><li><strong>Recommendation:</strong> try it on a new project or a prototype, but hold off on customer-facing production systems and don’t port a running PHP app. If you want a stable batteries-included Rust framework today, Loco is still the safer&nbsp;pick.</li></ul><h3 id="what-laravel-rust-is-and-who-builds-it">What Laravel Rust is, and who builds&nbsp;it</h3><p>The website and blog call it <strong>Laravel Rust</strong>. The README and Cargo files use “Laravel for Rust”, which is where the headline name came from. Both names refer to the same&nbsp;project.</p><h3 id="the-verified-basics">The verified&nbsp;basics</h3><ul><li><strong>Developer:</strong> Laravel the company and Taylor Otwell directly. The repositories live under the official laravel GitHub organization.</li><li><strong>Website and docs:</strong> <a href="https://laravel.com/rust">laravel.com/rust</a> and laravel.com/rust/docs.</li><li><strong>GitHub:</strong> two repositories, <a href="https://github.com/laravel/rust-framework">laravel/rust-framework</a> for the framework core and <a href="https://github.com/laravel/rust">laravel/rust</a> for the starter&nbsp;app.</li><li><strong>Crate:</strong> laravel-rust on crates.io, though the library name you use in code is&nbsp;laravel.</li><li><strong>Announcement:</strong> December 1, 2026, in the blog post <a href="https://laravel.com/blog/introducing-laravel-for-rust">Introducing Laravel Rust</a>, published alongside a letter to the Laravel community and a benchmark post.</li><li><strong>Price:</strong> the framework is free. Laravel Cloud is an optional paid hosting service, and you can deploy to your own Linux server&nbsp;instead.</li><li><strong>Requirements:</strong> Rust 1.99 or newer (Cargo.toml sets rust-version = "1.99" and edition 2024), plus Node.js and&nbsp;Git.</li></ul><p>The repo’s Cargo.toml lists axum 0.8 and tokio 1 as dependencies, matching the official blog’s claim that the framework is built on Axum and Tokio end to end. “Public beta” is accurate too: Laravel calls it the first beta and anyone can install it. The installation docs warn that releases before 1.0 may change APIs and configuration in incompatible ways.</p><p>One more detail stands out. Taylor wrote that he built the framework in about two months, leaning heavily on cloud agents, while insisting he hand-picked and tuned every API himself. In a podcast summarized by Laravel Daily, he described agents running around the clock for weeks, sometimes 40 of them at&nbsp;once.</p><h3 id="watch-out-for-look-alike-projects">Watch out for look-alike projects</h3><p>Several projects with similar names or ideas are <strong>not from the Laravel team</strong>, including:</p><ul><li><a href="https://github.com/wallabydesigns/Larust">Larust</a> by WallabyDesigns, built on Axum, sqlx and tower-sessions</li><li><a href="https://github.com/eas4ai/suprnova">Suprnova</a> by eas4ai, built on hyper, SeaORM and&nbsp;Tokio</li><li><a href="https://github.com/portside-labs/laravel-rust">portside-labs/laravel-rust</a></li></ul><p>To install, use laravel.com/install.sh or the laravel-rust crate that points to github.com/laravel/rust-framework, and nothing&nbsp;else.</p><p>Also note that some articles claim Laravel Rust is compatible with existing Laravel PHP apps. <strong>That is not true.</strong> Laravel has not described any migration path from&nbsp;PHP.</p><figure><img src="img/1_kgCAMwhdBqPpGFfzN7jDXQ.png" alt="Drawing of a magnifying glass held over packages on a screen; one passes with a tick, the cracked red one gets a cross" width="1024" height="581"></figure><h3 id="how-much-is-really-checked-at-compile-time">How much is really checked at compile&nbsp;time?</h3><p>This is what made the news sound exciting, and it deserves the closest reading. The short answer: <strong>all three claims are partly true.</strong> Here they are one at a&nbsp;time.</p><h3 id="routes-checked-when-you-build-urls-not-when-you-register-paths">Routes: checked when you build URLs, not when you register&nbsp;paths</h3><p>What gets checked is URL generation from handler functions, through macros like route!(posts::show, &amp;post) and redirect!(...). If you later change a route’s path, no stale URL strings are left behind, because every reference points to the handler, not to a piece of&nbsp;text.</p><p>Route registration itself, such as route.get("/posts/{post}",&nbsp;...), still uses a plain string for the&nbsp;path.</p><h3 id="models-checked-against-rust-structs-not-your-real-database">Models: checked against Rust structs, not your real&nbsp;database</h3><p>The model query builder checks column names, operators and value types against the struct declared with #[model]. Write Post::votes.gt(100) and compare it with a value of the wrong type, and the build&nbsp;fails.</p><p>The key point is that it does not connect to a real database at build time the way SQLx’s sqlx::query! does (that macro uses DATABASE_URL during the build). Laravel Rust’s database docs say plainly that db::query!, used for raw SQL, <strong>does not check the SQL against your schema when you compile</strong>. Misspell a column and you find out when the query runs, not at compile&nbsp;time.</p><p>So when the FAQ says schema mismatches fail the build, read it as the schema declared in your Rust code. If your migrations and structs drift apart, the problem can still show up at runtime. (This reading is based on the database docs and the official blog. The researchers could not open the models documentation page directly.)</p><h3 id="validation-the-compiler-enforces-permissions-but-rules-still-run-per-request">Validation: the compiler enforces permissions, but rules still run per&nbsp;request</h3><p>What the compiler does enforce is that every input struct declares who may submit it: anyone, authenticated, or an authorize function. Skip that and it won’t compile. Field types are type-safe, as you would expect in&nbsp;Rust.</p><p>Rules like required or max_length(255) are still evaluated when a request arrives. A failure either redirects back to the form or returns a 422 JSON response. That makes sense, since no compiler can know in advance what a user will&nbsp;type.</p><h3 id="the-simple-version">The simple&nbsp;version</h3><ul><li>The compiler catches many mistakes <strong>in your own code</strong>: a wrong route reference, a column compared with the wrong type, a form with no permission rule.</li><li>It <strong>knows nothing about your actual database</strong> or what users will send. Those still need tests and runtime validation.</li></ul><figure><img src="img/1_88W-vrITVZDLsI7KrzdIxQ.png" alt="Drawing of two kinds of checks: a machine that discards bad pieces as it works, and a gate that scans passing boxes" width="1024" height="575"></figure><h3 id="whats-inside">What’s inside</h3><h3 id="async-all-the-way-down-built-as-a-single-binary">Async all the way down, built as a single&nbsp;binary</h3><p>HTTP handlers, middleware, the database, the HTTP client, Redis, queues, S3, SQS and WebSockets are all non-blocking. Blocking work such as bcrypt and disk I/O is handed off to Tokio’s blocking thread pool. The whole app, migrations included, compiles into one&nbsp;binary.</p><h3 id="routing">Routing</h3><p>Routes are registered in src/routes/web.rs and src/routes/api.rs, which will feel familiar to anyone coming from Laravel PHP. It supports closures, route model binding (request /users/42 and you get User 42, or a 404 if it doesn’t exist), dependency injection through function signatures, and resource&nbsp;routes.</p><h3 id="a-home-grown-orm">A home-grown ORM</h3><p>Laravel Rust doesn’t use SeaORM or Diesel. Laravel wrote its own ORM crates on top of <strong>SQLx 0.9</strong>, which acts as the driver layer. It supports PostgreSQL, MySQL, MariaDB and&nbsp;SQLite.</p><ul><li>A model is a struct marked #[model]. Each field is a column, and relationships are declared with #[belongs_to] and #[has_many].</li><li>Conditions combine directly with &amp;, | and&nbsp;!, and become parameterized SQL with correct parentheses.</li><li>There are db::Enum, db::Json and db::Embed for value objects that span several&nbsp;columns.</li><li><strong>No silent lazy loading.</strong> Relationships must be loaded up front with with, a design choice that prevents N+1 queries from the&nbsp;start.</li><li>db::query! turns variables inside {} into bound parameters at compile time, so it blocks SQL injection by construction, even though it doesn’t check the&nbsp;schema.</li></ul><h3 id="validation-and-input-safety">Validation and input&nbsp;safety</h3><p>An input is a struct marked #[laravel::input], with field rules set by #[validate(...)]. Add fills = Post and it can fill a model directly. The clear&nbsp;wins:</p><ul><li>The handler only runs once every rule&nbsp;passes.</li><li>Mass assignment is blocked, because&nbsp;..input fills only the declared&nbsp;columns.</li><li>Sometimes&lt;T&gt; tells “field not sent” apart from “field sent as null”, which is very handy for&nbsp;PATCH.</li><li>The Password and PasswordHash types are redacted in logs and cannot be serialized to&nbsp;JSON.</li></ul><h3 id="the-laravel-style-extras">The Laravel-style extras</h3><ul><li><strong>A new CLI called </strong><strong>laravel</strong> replaces php artisan, with commands like laravel new example-app --rust, laravel migrate, laravel dev (runs the app, a queue worker and Vite together) and laravel reverb:start.</li><li><strong>Migrations</strong> are Rust files in database/migrations/, compiled into the binary, with one schema builder for every database. They run inside a transaction on PostgreSQL and&nbsp;SQLite.</li><li><strong>Queues</strong> use #[derive(Queueable)] with #[job], support database, Redis, SQS and Laravel Cloud’s managed queue, and include retries, middleware, chains and&nbsp;batches.</li><li><strong>Durable workflows</strong> let you write a flow that spans days as a single async function, running on your existing queue workers with no separate orchestration service. This feature is new even to Laravel&nbsp;PHP.</li><li><strong>Auth</strong> covers login, registration, email verification, policies, and social login via Google, GitHub and Microsoft.</li><li><strong>Frontend:</strong> Inertia (React, Vue, Svelte with SSR) by default, or server-side rendering with MiniJinja, which uses Jinja syntax. <strong>There is no Blade and no Livewire.</strong></li><li><strong>Also included:</strong> mail (Resend, SES), broadcasting with a Reverb server written in Rust, cache, file storage and S3, scheduling, notifications, feature flags, OpenTelemetry tracing, and #[laravel::test], which boots an isolated in-memory app and runs tests in parallel.</li></ul><h3 id="built-for-ai-agents-from-day-one">Built for AI agents from day&nbsp;one</h3><p>Every new app ships with AGENTS.md, CLAUDE.md and skills under&nbsp;.agents/skills/, and the crate embeds Markdown docs that match the version in Cargo.lock. One Hacker News commenter noticed the docs tell AI agents not to write Laravel PHP syntax from memory. That makes sense: most models have seen far more Laravel PHP code than Laravel&nbsp;Rust.</p><h3 id="how-to-read-the-18x-faster-number">How to read the “18x faster”&nbsp;number</h3><p>This is the most-shared figure, and also the one that needs the most&nbsp;care.</p><h3 id="the-numbers-laravel-measured-itself">The numbers Laravel measured&nbsp;itself</h3><p>The official benchmark, written by Sam Rose and published December 1, reported:</p><ul><li>Laravel Rust at <strong>1,774 RPS</strong> versus Laravel PHP at <strong>97&nbsp;RPS</strong></li><li>At a steady 50 RPS, Laravel Rust used 4.2% CPU versus 52.4% for Laravel&nbsp;PHP</li><li>Rocket at 1,623 RPS, using less RAM than Laravel Rust at 50 RPS (11M versus&nbsp;16M)</li></ul><p>The catch: the test app had only two endpoints, which Laravel describes as deliberately simple, and a MySQL dataset of just 200 rows. With Rocket, another Rust framework, less than 10% behind Laravel Rust, it is fair to say most of the 18x gap comes from <strong>being a compiled language</strong>, not from the framework itself.</p><p>Taylor later clarified that Laravel Rust and Laravel Go are not primarily about&nbsp;speed.</p><h3 id="numbers-from-others-which-disagree-with-each-other">Numbers from others, which disagree with each&nbsp;other</h3><ul><li>A developer named Zhan reported on X that Symfony with JIT on Swoole reached around 1,990 RPS on the same workload. In other words, well-tuned PHP is not as slow as the 97 RPS figure makes it&nbsp;feel.</li><li>The <a href="https://github.com/saeidraei/laravel-rust-benchmark">saeidraei/laravel-rust-benchmark</a> repo shows Laravel Rust beating Loco on database work, for example 86k versus 50k req/s for a single PostgreSQL row.</li><li>The creator of Larust claims Larust is about 27x faster than Laravel Rust on SQLite, but admits the write-side gap comes from SQLite’s concurrent-writer settings.</li></ul><p>The last two sources either have a stake in the result or ran short tests. <strong>Don’t base a decision on them</strong>, whichever side they&nbsp;favor.</p><figure><img src="img/1_fcOEOVR_QhN_6C6kij9Dzw.png" alt="Vendor-run benchmark, Dec 1, 2026: Laravel Rust handles 1,774 requests/sec, Rocket 1,623 and Laravel PHP 97; at 50 RPS Laravel Rust uses 4.2% CPU and 16M of memory, Rocket 11M, Laravel PHP 52.4% CPU" width="1024" height="573"></figure><h3 id="the-price-you-pay-build-time">The price you pay: build&nbsp;time</h3><p>The obvious downside of moving to a compiled language is build time. The reported&nbsp;figures:</p><ul><li>Cold builds on Laravel Cloud take a median of <strong>3 minutes 1 second</strong>, versus 27 seconds for Laravel&nbsp;PHP</li><li>Incremental builds on an M4 Pro take about 1.1&nbsp;seconds</li></ul><p>So you will barely notice it during local development, but in CI pipelines that rebuild from scratch every time, budget extra time or cache the target/&nbsp;folder.</p><figure><img src="img/1_f-xlUBA5lWCDwLaSCw38QQ.png" alt="Table and bar chart of build times: Laravel Rust needs 3 min 1 sec for a median cold build on Laravel Cloud against 27 sec for Laravel PHP, but about 1.1 sec for an incremental build on M4 Pro" width="1024" height="575"></figure><h3 id="beta-status-how-fast-its-moving-and-whats-missing">Beta status: how fast it’s moving, and what’s&nbsp;missing</h3><h3 id="versions-are-moving-very-fast">Versions are moving very&nbsp;fast</h3><ul><li>0.1.0 hit crates.io around November 30 (New Zealand&nbsp;time)</li><li>0.2.0 followed within five&nbsp;days</li><li>0.3.0 shipped by December 8. The <a href="https://github.com/laravel/rust/releases">laravel/rust</a> starter v0.3.0 requires laravel-rust 0.3 and switches to a unified db::Transaction</li></ul><p>The good news is that every release ships an upgrade guide inside the crate, plus an agent skill called upgrading-laravel-rust. Still, the API is changing week to&nbsp;week.</p><h3 id="whats-missing-or-incomplete">What’s missing or incomplete</h3><p>Taylor’s launch post says Laravel Rust is close to feature parity with Laravel PHP and the remaining small gaps will close within weeks. As of this writing, these gaps are confirmed:</p><ul><li><strong>Soft deletes:</strong> Taylor posted on X that he isn’t sure how to design them yet, and issue #897 reports that soft_deletes() adds the column but delete() still removes the&nbsp;row.</li><li><strong>Global scopes:</strong> not available.</li><li><strong>Blade and Livewire:</strong> not included.</li><li><strong>Hashing:</strong> bcrypt only (confirmed in issue #888 on laravel/rust-framework).</li><li><strong>Auth:</strong> no token issuing yet, so some people write their own guard, and migrations are forward-only (per issue #2 on TLB-Labs/web-benchmark).</li><li><strong>A thin package ecosystem:</strong> an ignathedev.com article counted 36 published crates but 224 gaps, with Sanctum, Intervention Image and Filament as the most painful missing&nbsp;pieces.</li></ul><h3 id="the-road-to-1-0">The road to&nbsp;1.0</h3><p>Taylor appeared on the Mostly Technical podcast and the Laravel Podcast. Laravel Daily’s December 2 summary quotes him as wanting about <strong>6 to 8 weeks</strong> of beta before a stable release. If that holds, 1.0 would land around late January to early February 2027. This timeline comes from interviews, not from the main announcement post.</p><p>For anyone worried that Laravel PHP will be abandoned, Taylor’s <a href="https://laravel.com/blog/a-letter-to-the-laravel-community">letter to the community</a> says Laravel PHP is not entering maintenance mode and that he will maintain both frameworks for as long as he is able. Notably, the next day (December 2) Laravel also announced Laravel Go in&nbsp;beta.</p><figure><img src="img/1_6mZuY_yejc-luSeAmDhcpg.png" alt="Release timeline: Laravel Rust 0.1.0 about Nov 30, 2026, 0.2.0 within 5 days, 0.3.0 by Dec 8, then a dashed 1.0 target after about 6-8 weeks of beta, taken from an interview" width="1024" height="572"></figure><h3 id="how-it-compares-with-other-rust-frameworks">How it compares with other Rust frameworks</h3><p>Laravel Rust is not the first batteries-included Rust framework, but it is the first backed directly by a major company and the Laravel community. Here is how it lines&nbsp;up.</p><h3 id="loco-rails-for-rust">Loco (“Rails for&nbsp;Rust”)</h3><ul><li>A Rails-style full-stack framework, also built on Axum, using SeaORM&nbsp;2.0</li><li>Reached 1.0 in July 2026 and was at 1.3.1 by November&nbsp;2026</li><li>Has complete generators such as cargo loco generate scaffold, and is more&nbsp;stable</li><li>Lacks first-party durable workflows and Inertia, and has no Laravel brand or community behind&nbsp;it</li></ul><h3 id="axum-on-its-own">Axum on its&nbsp;own</h3><ul><li>A router and extractors on Tokio and Tower, stable and widely&nbsp;used</li><li>You choose the ORM yourself (SQLx, Diesel,&nbsp;SeaORM)</li><li>Put simply, Laravel Rust is Axum plus everything Axum leaves you to&nbsp;assemble</li></ul><h3 id="actix-web">Actix Web</h3><ul><li>A fast, mature HTTP framework, stable</li><li>Not full-stack, and no app-level conventions</li></ul><h3 id="rocket">Rocket</h3><ul><li>Focused on ergonomics and macro-based type-safe routing, version 0.5.4 (November 2026)</li><li>In Laravel’s own benchmark, Rocket hit 1,623 RPS versus 1,774 for Laravel Rust, while using less&nbsp;RAM</li><li>One Hacker News commenter said Laravel Rust is what Rocket was always meant to&nbsp;be</li></ul><h3 id="leptos-and-dioxus-fullstack">Leptos and Dioxus fullstack</h3><ul><li>Different goals from the start: these let you write the UI itself in Rust (WASM or&nbsp;SSR)</li><li>Laravel Rust uses a JavaScript or TypeScript frontend through&nbsp;Inertia</li></ul><p>What is genuinely new in Laravel Rust is tying authorization to the input type system, built-in durable workflows with no need for Temporal, a design aimed at AI agents from the start, and one-step deployment to Laravel Cloud. On stability and generator depth, though, <strong>Loco still has the&nbsp;edge.</strong></p><figure><img src="img/1_Yyzkva064Y-TCPdQoQvwWQ.png" alt="Drawing of a person choosing between two paths, one to a house still under construction and one to a completed building" width="1024" height="577"></figure><h3 id="what-the-community-is-saying">What the community is&nbsp;saying</h3><ul><li><strong>Hacker News:</strong> the main thread, “Laravel, reimagined in Rust”, got 126 points and 24 comments, mostly positive. Some said they had wanted something like this for years, and Laravel developers said it was exactly what they were waiting for. Others saw it as marketing for VC-backed Laravel Cloud, and some suggested comparing it with&nbsp;Loco.</li><li><strong>Criticism:</strong> in the Laravel Go thread on HN, one user opened files in the Laravel Rust repo and called the code low quality, full of comments that made no sense. That reflects concern about AI-assisted code written in two&nbsp;months.</li><li><strong>InfoQ</strong> (December 9) called it a serious release but noted there is no migration path from PHP and that the 18x figure has been questioned.</li><li><strong>The Laravel community:</strong> Laravel News, Flavio Copes, Laravel Daily and many dev.to authors published tutorials right away. Community packages are appearing (Spatie announced ports, Flare added support, and there is a circuit breaker called Fuse), and an awesome-list already exists. On Laracasts, some wonder whether it is a passing&nbsp;trend.</li><li><strong>Reddit r/rust:</strong> the researchers found no thread detailed enough to cite. There is only a second-hand report that Aaron Francis said on a podcast that the Rust community on Reddit was fairly positive. For now, the signal comes mostly from the Laravel and PHP side rather than the Rust&nbsp;side.</li></ul><h3 id="limits-of-the-data-in-this-article">Limits of the data in this&nbsp;article</h3><p>Before you reuse anything here, know where each piece comes&nbsp;from:</p><ul><li><strong>Vendor-reported numbers:</strong> all RPS, CPU and RAM figures (1,774 / 97 / 1,623 RPS, CPU 4.2% / 52.4%) come from Laravel’s benchmark on a very simple app. Real-world apps will differ. The 1.1-second incremental build time also comes from&nbsp;Laravel.</li><li><strong>Third-party numbers:</strong> the Symfony 1,990 RPS figure, the saeidraei benchmark and the Larust creator’s 27x claim have not gone through systematic independent testing, and some sources have a stake in the&nbsp;outcome.</li><li><strong>The 6–8 week path to 1.0</strong> comes from interviews summarized by secondary sources, not from a commitment in official&nbsp;docs.</li><li><strong>Some limitations</strong>, such as bcrypt-only hashing, no token issuing and the count of missing packages, come partly from unofficial sources.</li><li><strong>The reading on models</strong>, that checks run against structs rather than the real database, is based on the database docs and the official blog, not the models docs page&nbsp;itself.</li><li>The project moves fast. Everything here is accurate as of <strong>December 10,&nbsp;2026</strong>.</li></ul><h3 id="should-you-try-it-practical-advice">Should you try it? Practical advice</h3><h3 id="if-youre-a-laravel-php-developer-curious-about-rust-go-ahead">If you’re a Laravel PHP developer curious about Rust: go&nbsp;ahead</h3><p>This is probably the easiest way into Rust for Laravel developers right now. Install Rust 1.99 or newer, Node.js and Git, then run these in&nbsp;order:</p><ul><li>curl -fsSL https://laravel.com/install.sh |&nbsp;sh</li><li>laravel new example-app --rust</li><li>laravel migrate</li><li>laravel dev</li></ul><p>Watch for the laravel command clashing with the one from Herd or Composer. Check with laravel --version, which should say Laravel&nbsp;CLI.</p><h3 id="dont-port-a-running-php-app">Don’t port a running PHP&nbsp;app</h3><p>There is no migration path and the ecosystem is still thin. If performance is the problem, Laravel itself suggests running the PHP and Rust apps side by side on the same database and moving only the heavy-load parts&nbsp;first.</p><h3 id="dont-use-it-in-production-before-1-0">Don’t use it in production before&nbsp;1.0</h3><p>The API went from 0.1 to 0.3 in a single week. If you must use it for real, pin an exact version such as =0.3.x and read the upgrade guide every time you&nbsp;upgrade.</p><h3 id="dont-leave-everything-to-the-compiler">Don’t leave everything to the&nbsp;compiler</h3><p>Write integration tests that cover your migrations and schema, and be especially careful with db::query!, where a misspelled column breaks at&nbsp;runtime.</p><h3 id="if-you-need-something-stable-today">If you need something stable&nbsp;today</h3><p>For a production-ready Rust full-stack framework right now, Loco 1.x is the better fit. For a thin API, plain Axum is still the standard&nbsp;choice.</p><h3 id="budget-for-ci-time">Budget for CI&nbsp;time</h3><p>Allow 2–3 minutes for cold builds, or cache the target/ folder. If you use SQLite under heavy concurrent writes, test your connection settings before going&nbsp;live.</p><p>Personally, I think the most interesting thing about Laravel Rust is less the speed and more that it gives a huge number of people who have never touched Rust a familiar way in. How far it goes depends on whether the API settles down at 1.0 and whether the ecosystem catches&nbsp;up.</p><p>If you’ve installed it already, or you’re weighing Laravel Rust against Loco, <strong>tell me in the comments.</strong> I’d like to know where you got stuck, or which missing feature is keeping you from using&nbsp;it.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://laravel.com/blog/introducing-laravel-for-rust">Introducing Laravel Rust (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/a-letter-to-the-laravel-community">A letter to the Laravel community (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/laravel-rust-benchmark">Laravel Rust benchmark (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/blog/laravel-rust-and-laravel-cloud-for-every-framework">Laravel Rust and Laravel Cloud for every framework (Laravel&nbsp;Blog)</a></li><li><a href="https://laravel.com/rust">Laravel Rust: home page and&nbsp;FAQ</a></li><li><a href="https://laravel.com/rust/docs/database">Laravel Rust Docs:&nbsp;Database</a></li><li><a href="https://laravel.com/rust/docs/routing">Laravel Rust Docs:&nbsp;Routing</a></li><li><a href="https://github.com/laravel/rust-framework/blob/0.x/Cargo.toml">laravel/rust-framework: Cargo.toml</a></li><li><a href="https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md">laravel/rust-framework: Installation</a></li><li><a href="https://github.com/laravel/rust/releases">laravel/rust: Releases</a></li><li><a href="https://loco.rs/docs/resources/faq/">Loco: FAQ</a></li><li><a href="https://docs.rs/crate/sqlx/latest">SQLx on&nbsp;docs.rs</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://dev.to/jamilxt/laravel-rust-is-here-what-the-18x-benchmark-really-measured-14le">Laravel Rust is here: what the 18x benchmark really measured&nbsp;(dev.to)</a></li><li><a href="https://dev.to/mrrizwanali/laravel-rust-is-in-beta-what-it-means-for-teams-running-laravel-php-today-jh">Laravel Rust is in beta: what it means for teams running Laravel PHP today&nbsp;(dev.to)</a></li><li><a href="https://theterminal.space/software/laravel-rust-beta-18x-benchmark-build-times">Laravel Rust beta: 18x benchmark and build times (The Terminal)</a></li><li><a href="https://medium.com/@mehdibafdil/laravel-now-runs-on-rust-heres-what-the-benchmarks-don-t-say-out-loud-31bdc30cc7ea">Laravel now runs on Rust: what the benchmarks don’t say out loud&nbsp;(Medium)</a></li><li><a href="https://dsrpt.com.au/think-tank/laravel-rust-what-it-means-for-your-laravel-app">Laravel Rust: what it means for your Laravel app&nbsp;(DSRPT)</a></li><li><a href="https://harun.dev/blog/laravel-released-its-rust-framework">Laravel released its Rust framework (harun.dev)</a></li><li><a href="https://www.marcosmarcolin.com.br/en/blog/what-is-laravel-rust-en">What is Laravel Rust (Marcos Marcolin)</a></li><li><a href="https://umartechtalks.substack.com/p/laravel-rust-is-real-what-you-can">Laravel Rust is real (Umar Tech&nbsp;Talks)</a></li><li><a href="https://www.umerfarooqtech.com/blog/laravel-go-vs-laravel-rust">Laravel Go vs Laravel Rust (Umer&nbsp;Farooq)</a></li><li><a href="https://encore.dev/articles/best-rust-web-frameworks">Best Rust web frameworks (Encore)</a></li><li><a href="https://blog.openreplay.com/getting-started-loco-rust-rails/">Getting started with Loco (OpenReplay)</a></li><li><a href="https://github.com/saeidraei/laravel-rust-benchmark">saeidraei/laravel-rust-benchmark (GitHub)</a></li><li><a href="https://github.com/teneo-be/awesome-laravel-rust">awesome-laravel-rust (GitHub)</a></li><li><a href="https://news.ycombinator.com/item?id=50718151">Hacker News: Laravel, reimagined in&nbsp;Rust</a></li><li><a href="https://news.ycombinator.com/item?id=50720106">Hacker News: Ask HN on whether the source is&nbsp;genuine</a></li><li><a href="https://news.ycombinator.com/item?id=50733083">Hacker News: Laravel Go&nbsp;thread</a></li><li><a href="https://news.ycombinator.com/item?id=50774087">Hacker News: Larust benchmark thread</a></li><li><a href="https://laracasts.com/discuss/channels/laravel/laravel-rust-is-it-worth-learning-rust-in-2027">Laracasts: Laravel Rust, is it worth learning Rust in&nbsp;2027?</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://www.infoq.com/news/2026/12/laravel-rust-beta/">InfoQ: Laravel Rust&nbsp;beta</a></li><li><a href="https://laravel-news.com/laravel-rust">Laravel News: Laravel&nbsp;Rust</a></li><li><a href="https://runtimewire.com/article/laravel-launches-a-rust-framework-says-it-s-18x-faster-than-php">RuntimeWire: Laravel launches a Rust framework</a></li><li><a href="https://news.sulat.com/2026/12/01/laravel-rust/">Sulat News: Laravel&nbsp;Rust</a></li><li><a href="https://news.sulat.com/2026/12/02/laravel-rust-guide/">Sulat News: Laravel Rust&nbsp;guide</a></li></ul>
