+++
title = "People Keep Rewriting Minecraft in Rust. Why Only One Project Is Still Moving in Late 2026"
description = "A look at Pumpkin, Valence, FerrumC and the rest as of December 2026: what works, what has stalled, and who should try them."
date = 2026-12-24T15:49:54Z
updated = 2026-12-24T15:49:54Z
slug = "people-keep-rewriting-minecraft-in-rust-why-only-one-project-is-still-moving-in-late-2026"

[taxonomies]
tags = ["open-source", "software-architecture", "game-development", "minecraft", "rust"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/people-keep-rewriting-minecraft-in-rust-why-only-one-project-is-still-moving-in-late-2026-80c7f9cff997"
post_id = "80c7f9cff997"
story_id = "80c7f9cff997"
twin_slug = "people-keep-rewriting-minecraft-in-rust-why-only-one-project-is-still-moving-in-late-2026"
twin_post_id = "bd5e6c6b6ec4"
reading_minutes = 18
word_count = 4255
cover = "img/1_D87Zvo0h7MIWiFa7VJtbMQ.png"
cover_width = 1462
cover_height = 822
cover_alt = ""

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "what-minecraft-in-rust-actually-means"
level = 3
text = "What “Minecraft in Rust” actually means"

[[extra.headings]]
id = "why-rust"
level = 3
text = "Why Rust?"

[[extra.headings]]
id = "is-any-of-this-legal"
level = 3
text = "Is any of this legal?"

[[extra.headings]]
id = "pumpkin-the-one-still-running"
level = 3
text = "Pumpkin: the one still running"

[[extra.headings]]
id = "how-fast-does-it-keep-up-with-new-versions"
level = 3
text = "How fast does it keep up with new versions?"

[[extra.headings]]
id = "an-expensive-lesson-from-async-back-to-sync"
level = 3
text = "An expensive lesson: from async back to sync"

[[extra.headings]]
id = "how-close-is-it-to-vanilla"
level = 3
text = "How close is it to vanilla?"

[[extra.headings]]
id = "plugins-webassembly-and-patchbukkit"
level = 3
text = "Plugins: WebAssembly and PatchBukkit"

[[extra.headings]]
id = "1000x-and-18x-how-much-should-you-trust-them"
level = 3
text = "1000x and 18x: how much should you trust them?"

[[extra.headings]]
id = "where-did-everyone-else-go"
level = 3
text = "Where did everyone else go?"

[[extra.headings]]
id = "ferrumc-speed-first-then-silence"
level = 3
text = "FerrumC: speed first, then silence"

[[extra.headings]]
id = "valence-a-framework-stuck-mid-rebuild"
level = 3
text = "Valence: a framework stuck mid-rebuild"

[[extra.headings]]
id = "feather-and-graphite-the-pioneers"
level = 3
text = "Feather and Graphite: the pioneers"

[[extra.headings]]
id = "the-ones-that-survived-by-staying-narrow"
level = 3
text = "The ones that survived by staying narrow"

[[extra.headings]]
id = "what-about-clients"
level = 3
text = "What about clients?"

[[extra.headings]]
id = "why-rewriting-minecraft-is-harder-than-it-looks"
level = 3
text = "Why rewriting Minecraft is harder than it looks"

[[extra.headings]]
id = "matching-vanilla-line-by-line"
level = 3
text = "Matching vanilla line by line"

[[extra.headings]]
id = "redstone-and-its-quirks"
level = 3
text = "Redstone and its quirks"

[[extra.headings]]
id = "same-seed-same-world"
level = 3
text = "Same seed, same world"

[[extra.headings]]
id = "keeping-up-with-versions"
level = 3
text = "Keeping up with versions"

[[extra.headings]]
id = "getting-concurrency-right"
level = 3
text = "Getting concurrency right"

[[extra.headings]]
id = "is-anyone-using-it-for-real"
level = 3
text = "Is anyone using it for real?"

[[extra.headings]]
id = "limits-of-the-data-in-this-article"
level = 3
text = "Limits of the data in this article"

[[extra.headings]]
id = "so-what-should-you-do"
level = 3
text = "So what should you do?"

[[extra.headings]]
id = "if-you-run-a-survival-or-smp-server-with-plugins"
level = 3
text = "If you run a survival or SMP server with plugins"

[[extra.headings]]
id = "if-you-want-to-try-pumpkin"
level = 3
text = "If you want to try Pumpkin"

[[extra.headings]]
id = "if-youre-a-developer-building-minigames-or-a-specialized-server"
level = 3
text = "If you’re a developer building minigames or a specialized server"

[[extra.headings]]
id = "if-you-have-a-specialized-need"
level = 3
text = "If you have a specialized need"

[[extra.headings]]
id = "what-not-to-do"
level = 3
text = "What not to do"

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
id = "news-and-community"
level = 3
text = "News and community"

[[extra.images]]
id = "1*D87Zvo0h7MIWiFa7VJtbMQ"
file = "1_D87Zvo0h7MIWiFa7VJtbMQ.png"
src = "img/1_D87Zvo0h7MIWiFa7VJtbMQ.png"
width = 1462
height = 822
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*D87Zvo0h7MIWiFa7VJtbMQ.png"

[[extra.images]]
id = "1*oR2KRGpIjGXaDZNBB0Pb3Q"
file = "1_oR2KRGpIjGXaDZNBB0Pb3Q.png"
src = "img/1_oR2KRGpIjGXaDZNBB0Pb3Q.png"
width = 1024
height = 569
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*oR2KRGpIjGXaDZNBB0Pb3Q.png"

[[extra.images]]
id = "1*E63MlNNM4yziES2C_eviAg"
file = "1_E63MlNNM4yziES2C_eviAg.png"
src = "img/1_E63MlNNM4yziES2C_eviAg.png"
width = 1024
height = 577
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*E63MlNNM4yziES2C_eviAg.png"

[[extra.images]]
id = "1*cBgTO4aJ16Go0K3zWMtcJg"
file = "1_cBgTO4aJ16Go0K3zWMtcJg.png"
src = "img/1_cBgTO4aJ16Go0K3zWMtcJg.png"
width = 1024
height = 570
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*cBgTO4aJ16Go0K3zWMtcJg.png"

[[extra.images]]
id = "1*NhqPS6O0qql18HFMDtDFvQ"
file = "1_NhqPS6O0qql18HFMDtDFvQ.png"
src = "img/1_NhqPS6O0qql18HFMDtDFvQ.png"
width = 1024
height = 577
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*NhqPS6O0qql18HFMDtDFvQ.png"

[[extra.images]]
id = "1*QMplFYahKUX3eslfptOmgw"
file = "1_QMplFYahKUX3eslfptOmgw.png"
src = "img/1_QMplFYahKUX3eslfptOmgw.png"
width = 1024
height = 578
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*QMplFYahKUX3eslfptOmgw.png"

[[extra.images]]
id = "1*Nzxo2TVA1DQJ9drbQSf89Q"
file = "1_Nzxo2TVA1DQJ9drbQSf89Q.png"
src = "img/1_Nzxo2TVA1DQJ9drbQSf89Q.png"
width = 1024
height = 582
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*Nzxo2TVA1DQJ9drbQSf89Q.png"
+++

<figure><img src="img/1_D87Zvo0h7MIWiFa7VJtbMQ.png" alt="" width="1462" height="822"></figure><p>On September 26, 2026, Alexander Medvedev, founder of Pumpkin, the most-starred Minecraft server written in Rust, published a blog post admitting that running the game loop and entity ticks on Tokio was “probably the single worst architectural decision we made.” He then walked through the four phases it took to rip that design out of the&nbsp;core.</p><p>At the same time, the pumpkinmc.org homepage still leads with startup that is 1000x faster and memory use that is 18x lower. And the project’s own benchmark page says the comparison against Vanilla, Paper, Purpur and Minestom isn’t fair, because Pumpkin implements fewer features than any of&nbsp;them.</p><p>All three things are true at once. To understand where “Minecraft rewritten in Rust” stands at the end of 2026, you have to understand how that can be. This piece is built from a research report that pulled together READMEs, release notes, GitHub issues, posts from the developers themselves, and write-ups from hosting providers. Everything here reflects the state of things in early December&nbsp;2026.</p><h3 id="the-short-version">The short&nbsp;version</h3><ul><li><strong>Pumpkin is the only project still under serious development.</strong> It supports Java 26.3 and Bedrock from a single server, is licensed under GPLv3, has a WebAssembly plugin system, and can run some Bukkit plugins through PatchBukkit. It hasn’t reached&nbsp;1.0.</li><li><strong>Most of the earlier projects have stopped.</strong> Feather says it’s inactive, Graphite is on hiatus, FerrumC has carried a “not actively maintained” notice since November 4, 2026, and Valence is stuck partway through a rewrite, last updated June 15,&nbsp;2026.</li><li><strong>The survivors keep their scope narrow.</strong> MCHPRS (a redstone server), Hyperion (an engine for huge player events) and Azalea (a bot library) are still&nbsp;active.</li><li><strong>Every performance figure comes from the developers.</strong> Nobody has published an independent benchmark against Paper under real survival gameplay.</li><li><strong>If you run a survival server with plugins,</strong> stay on Paper/Purpur or Folia for now. Pumpkin is worth playing with, but don’t move a live server to it&nbsp;yet.</li></ul><h3 id="what-minecraft-in-rust-actually-means">What “Minecraft in Rust” actually&nbsp;means</h3><p>The phrase sounds like someone rebuilt the whole game. In practice, nearly every project in this space rewrites only the <strong>server side</strong> of Minecraft: Java Edition. Players still launch Mojang’s official client and connect as usual, because these servers speak the same network protocol as the real&nbsp;one.</p><p>Grouped by goal, they fall into roughly four&nbsp;buckets:</p><ul><li><strong>Drop-in replacements for the vanilla server:</strong> Pumpkin, FerrumC, and Feather (now abandoned).</li><li><strong>Frameworks for building your own server:</strong> Valence (and its fork ChunkEdge), Graphite, and Hyperion. The idea is close to Minestom on the Java side: there’s no vanilla gameplay out of the box, so you write the game rules yourself.</li><li><strong>Specialized servers:</strong> MCHPRS, a creative-mode server built for computational redstone.</li><li><strong>Clients and libraries:</strong> Azalea for bots and headless clients, plus Stevenarella and Leafish, graphical clients that are no longer developed.</li></ul><p>People start new Rust Minecraft servers so often that someone built a joke site, dayssincelastrustmcserver.com, to count the days between them. In an October 2024 Hacker News thread, one commenter put together a table of seven: feather, mchprs, graphite, valence, hyperion, pumpkin and ferrumc. Two years later, that table looks very different.</p><h3 id="why-rust">Why Rust?</h3><p>The same three reasons come up again and&nbsp;again.</p><ul><li><strong>No JVM, no garbage collector.</strong> Pumpkin ships as a single executable. There’s no Java to install, no flags like -Xmx to tune, and no stutter when garbage collection kicks&nbsp;in.</li><li><strong>Actually using more than one core.</strong> Vanilla and Paper process world ticks on a single main thread, so adding cores does little for tick speed. Folia works around this by splitting the world into regions and ticking them in parallel, at the cost of plugin compatibility. The Rust servers are designed for parallelism from day&nbsp;one.</li><li><strong>Memory safety.</strong> Rust rules out whole classes of bugs, like use-after-free and data races, at compile time. Pumpkin lists security and protection against known exploits among its core&nbsp;goals.</li></ul><h3 id="is-any-of-this-legal">Is any of this&nbsp;legal?</h3><p>This question comes up every time an alternative server is mentioned. The short answer: <strong>none of these projects contains Mojang’s server code.</strong> Supercraft’s analysis points out that Pumpkin, FerrumC and Minestom don’t include any of it, so they don’t count as the kind of “modded server” the EULA forbids distributing.</p><p>That doesn’t put server operators outside the rules. Players still use Mojang’s client and accounts, so whoever runs the server still has to follow the EULA and the Minecraft Usage Guidelines. Glowstone, a clean-room Java server, answers the same question the same way in its docs. The EULA also says third-party tools must not present themselves as official, and Mojang reserves the right to change or withdraw the Usage Guidelines.</p><p>There’s one gray area worth knowing about. Pumpkin pulls game data such as blocks, items and entities through a tool called Extractor, and the first build downloads data from Mojang. Pumpkin’s code review guidelines also ask reviewers to check PRs against the decompiled vanilla source. FerrumC uses exactly this point to set itself apart in its FAQ, describing itself as performance-first and clean-room, and Pumpkin as vanilla-accurate and willing to reference decompiled code.</p><p>I couldn’t find any report of Mojang taking action against these projects. If you plan to use one commercially, talk to a lawyer first. I’m not one, and this section only summarizes public documents.</p><h3 id="pumpkin-the-one-still-running">Pumpkin: the one still&nbsp;running</h3><p>By popularity, Pumpkin is far ahead of everything else. The Pumpkin-MC organization page on GitHub shows <strong>13,233 stars and 1,078 forks</strong>, with an update on December 9, 2026. bestgithubrepositories.com counts 319 contributors and more than 3,200 commits, and tracks the star count rising from 7,659 to 13,232 between June 12, 2026 and December 9,&nbsp;2026.</p><p>Back in that October 2024 HN thread, Pumpkin had 965 stars. That’s roughly 13x growth in two years, and it now has more stars than all the other Rust projects combined. A small ecosystem is forming around it too: Vine (a proxy), BotMark (a stress-testing tool) and ppm (a package manager).</p><p>The project lives under the Pumpkin-MC organization, founded by Alexander Medvedev (GitHub: Snowiiii). The server itself is GPLv3, while the Plugin API is licensed separately under MIT or Apache-2.0, so plugin authors can choose their own&nbsp;license.</p><h3 id="how-fast-does-it-keep-up-with-new-versions">How fast does it keep up with new versions?</h3><p>Pumpkin puts the supported game versions right in its tag names. 0.2.0+26.3-26.51 shipped on September 20, 2026 with support for Java 26.3 and Bedrock 26.51. Mojang released Java 26.3 on September 15, so Pumpkin caught up within five&nbsp;days.</p><p>The latest release, 0.2.2+26.3-26.60, came out on November 8, 2026. It moved Bedrock support to 1.26.60 and switched the networking layer from RakNet to NetherNet. Since 0.2.0, support for multiple Java client versions has moved out of the core into a separate plugin, pumpkin-java-multiversion.</p><p>There’s a reasonable set of operator features: Velocity and BungeeCord forwarding, RCON, Query, and the Minecraft Server Management Protocol (MSMP). Configuration lives in pumpkin.toml, and there are binaries for Linux, Windows, macOS and Android, plus a Docker&nbsp;image.</p><h3 id="an-expensive-lesson-from-async-back-to-sync">An expensive lesson: from async back to&nbsp;sync</h3><figure><img src="img/1_oR2KRGpIjGXaDZNBB0Pb3Q.png" alt="" width="1024" height="569"></figure><p>Back to the story from the top. Pumpkin’s contributor guide now describes a <strong>hybrid model</strong>: <strong>Tokio handles I/O</strong> (TCP/UDP, packet streams, HTTP authentication, timers), and <strong>Rayon handles CPU-heavy work</strong> (chunk generation, lighting, packet compression, pathfinding and physics). The guide is firm that CPU-heavy work must never block Tokio’s worker&nbsp;threads.</p><p>The team got there by going the wrong way first. The “From Async to Sync” post explains that every entity tick and the game loop used to run on Tokio, which caused three problems:</p><ul><li>Spawning a task for every entity on every tick meant the CPU spent more time in the scheduler than on actual&nbsp;physics.</li><li>Long-running computations hogged worker threads, so player packets got stuck behind&nbsp;them.</li><li>The code filled up with Arc&lt;Mutex&lt;…&gt;&gt;, to the point of locking individual slots in a player's inventory.</li></ul><p>The fix was a four-phase refactor, covering World::tick, entities and projectiles, inventories and commands, and block entities, that turned all of it back into synchronous code. Entity ticks are now split into batches of 16 using Rayon’s par_chunks, every 50 ms (20 TPS). Tokio only works at the network&nbsp;edge.</p><p>I think this is the most useful lesson to come out of the whole scene, and it applies to game servers in any language: <strong>async doesn’t make a game loop faster.</strong> Keep the game loop synchronous, parallelize it with data parallelism, and save async for&nbsp;I/O.</p><h3 id="how-close-is-it-to-vanilla">How close is it to&nbsp;vanilla?</h3><figure><img src="img/1_E63MlNNM4yziES2C_eviAg.png" alt="" width="1024" height="577"></figure><p>Pumpkin keeps a public tracker of what’s implemented. The figures below come from the tracker at commit 742beaf, dated September 30, 2026, which lists 564 items in total: 72% done, 26% partial and 2% planned. Broken down by category, the picture gets&nbsp;clearer:</p><ul><li>Commands: 96%</li><li>Items: 93%</li><li>Redstone: 93%</li><li>Combat: 93%</li><li>Blocks: 83%</li><li>World: 81%</li><li><strong>Entities: 31%</strong></li></ul><p>Entities are the obvious bottleneck. Only 6 of the 40 hostile mob types are fully implemented, and the Ender Dragon and Wither are partial. The tracker itself warns that a green mark means the code exists, not that every edge case matches&nbsp;vanilla.</p><p><strong>Redstone</strong> looks almost done, with wire, repeaters, comparators, observers and hoppers all checked off. But <strong>pistons are listed as currently broken</strong>, and the daylight detector isn’t finished. Pistons alone are enough to break automatic farms and piston doors. Anyone who plays technical Minecraft knows that’s not a small&nbsp;gap.</p><p><strong>World generation</strong> is where Pumpkin has gone furthest. The tracking issue for it is closed with every phase checked: noise terrain, Overworld/Nether/End biomes, carvers, features, ores and every structure type. The founder announced back in late 2024 that the same seed produces the same terrain as vanilla. Even so, the 0.2.0 release notes still include fixes like Overworld biomes leaking into the Nether and the&nbsp;End.</p><p>On world files, Pumpkin reads standard Anvil&nbsp;.mca files and also has its own "linear" and "pump" formats. It only supports the latest world format, though, so older worlds need to be upgraded with vanilla&nbsp;first.</p><h3 id="plugins-webassembly-and-patchbukkit">Plugins: WebAssembly and PatchBukkit</h3><p>Pumpkin’s main plugin system uses <strong>WebAssembly components</strong>, sandboxed through Wasmtime. The upside is language choice: the website lists nine, namely Rust, Kotlin, Python, Go, C#, C, D, Zig and TypeScript. Native Rust plugins are a secondary option.</p><p>The other route is <strong>PatchBukkit</strong>, a separate repo created on January 21, 2026 with around 197 stars. It embeds a JVM inside Pumpkin and runs Bukkit plugins through JNI/FFI. The&nbsp;catches:</p><ul><li>It requires Java 25 or&nbsp;newer.</li><li>Plugins that depend on NMS or bytecode manipulation may not&nbsp;work.</li><li>Once you embed a JVM, the “no Java needed” advantage is&nbsp;gone.</li><li>Forge and Fabric mods don’t work at&nbsp;all.</li></ul><h3 id="1000x-and-18x-how-much-should-you-trust-them">1000x and 18x: how much should you trust&nbsp;them?</h3><figure><img src="img/1_cBgTO4aJ16Go0K3zWMtcJg.png" alt="" width="1024" height="570"></figure><p>This is the part that gets shared the most. Here’s what’s publicly available:</p><ul><li><strong>pumpkinmc.org (the project’s own claim):</strong> Pumpkin boots in 0.005 seconds versus 15 seconds for vanilla, and uses about 100 MB of RAM at idle with a world loaded, while vanilla sits near 1.8 GB before anyone has&nbsp;joined.</li><li><strong>RespawnHost (quoting the project’s figures):</strong> Paper takes around 10 seconds to boot and about 1.4 GB of&nbsp;RAM.</li><li><strong>TickHosting:</strong> Paper uses about 1 GB of RAM at idle and boots in about 5 seconds; Pumpkin’s idle CPU sits around&nbsp;0.1%.</li><li><strong>Pumpkin’s 1.0 roadmap:</strong> marks a stress test with 1000+ simulated players as&nbsp;passed.</li></ul><p>The problem is that Pumpkin’s own benchmark page admits the comparison is unfair, because Pumpkin has fewer features. The test uses players standing still with only 8 chunks loaded, and when LegionMC reported on it, the result fields on that page were still&nbsp;empty.</p><p>A fair reading: <strong>the startup and idle-RAM numbers are believable in direction</strong>, since there’s no JVM to warm up. But <strong>there’s no independent evidence on TPS under real load</strong>, meaning a survival server with a full set of mobs, which is what server operators actually care about. Also note that RespawnHost calls itself an official Pumpkin partner and TickHosting sells Pumpkin plans, so neither is a fully neutral&nbsp;tester.</p><h3 id="where-did-everyone-else-go">Where did everyone else&nbsp;go?</h3><p>If Pumpkin is the one still running, most of the others have stopped. Each stopped for a different reason, and those reasons say a&nbsp;lot.</p><figure><img src="img/1_NhqPS6O0qql18HFMDtDFvQ.png" alt="" width="1024" height="577"></figure><h3 id="ferrumc-speed-first-then-silence">FerrumC: speed first, then&nbsp;silence</h3><p>FerrumC aimed to be a fully multithreaded 1.21.8 server (protocol 772). It uses Tokio with <strong>Bevy ECS</strong>, its own Anvil and NBT code, and stores chunks in <strong>LMDB</strong>, a key-value store. The master branch can import vanilla worlds. It’s MIT licensed, maintained mainly by Sweattypalms and&nbsp;Recore.</p><p>Where it differs from Pumpkin is that it <strong>doesn’t chase 100% vanilla behavior</strong>. Its FAQ says terrain generation is still very basic and that accuracy won’t be pursued at the expense of performance. Asked whether Paper plugins or Forge mods work, the answer is no, because the internals are completely different. The plan was Rust plugins over&nbsp;FFI.</p><p>The v2 rewrite branch only supports flat worlds and offline mode, lighting is a placeholder, and there’s no survival, no mobs and no redstone.</p><p>As for status: there are only two tags, v0.1.0-rc1 and rc2 (February 16, 2026). The master branch was last touched on June 6, 2026. PR #359, merged on November 4, 2026, added a README notice saying FerrumC <strong>“isn’t actively maintained”</strong>, with a warning about security vulnerabilities if you run it as a public server. The v2 rewrite is on hold and may never be finished.</p><p>FerrumC’s website still shows off performance numbers, with a note that they come from internal testing and no description of how they were measured.</p><h3 id="valence-a-framework-stuck-mid-rebuild">Valence: a framework stuck mid-rebuild</h3><p>Valence never tried to be a ready-made server. It calls itself a game engine for Minecraft servers, built on <strong>Bevy ECS</strong>. Out of the box it does almost nothing; you write gameplay yourself through Bevy’s plugin system. What it does provide is the plumbing: authentication, encryption, compression, block states, chunks, entities, a BVH for spatial entity queries, the player list and skins. It also has a Fabric mod that extracts game data and generates Rust code from&nbsp;it.</p><p>Valence only targets the latest version. If you want older clients to connect, the suggestion is a proxy with ViaBackwards. The README claims it can handle thousands of players at once without lag (bandwidth permitting), but there’s no verifiable benchmark behind&nbsp;that.</p><p>Trouble began when lead maintainer Ryan Johnson (rj00a) ran into bevy_ecs’s limits on guaranteeing packet processing order, which forced him to build a separate schedule. In January 2024 he opened issue #596 proposing to “burn it all to the ground and start over” with a custom ECS called <strong>evenio</strong>. PR #599 was closed in June 2024, and issue #620 still tracks unfinished work, such as updating the extractor to the latest&nbsp;version.</p><p>Valence now has about 3,280 stars. It isn’t archived, but its last update was June 15, 2026, and the only GitHub release is v0.1.0. In practice, it has stalled. The community forked it as <strong>ChunkEdge</strong>, which merged pending protocol-update PRs, now supports 1.21.5, and started moving issues over from Valence in June&nbsp;2026.</p><h3 id="feather-and-graphite-the-pioneers">Feather and Graphite: the&nbsp;pioneers</h3><p><strong>Feather</strong> was a 1.16.5 server built on ECS, with Quill as a WebAssembly plugin API (now archived). It has about 2,700 stars. Its README states plainly that the project is inactive and suggests contributing to Valence instead. It was last updated April 12, 2024. In hindsight that’s a little ironic, since Valence stalled&nbsp;too.</p><p><strong>Graphite</strong>, by Moulberry, was a 1.19.1 server using bevy_ecs 0.7 with <strong>io_uring</strong>, which means it only runs on recent Linux kernels. Its README says it’s on hiatus. It has about 181&nbsp;stars.</p><h3 id="the-ones-that-survived-by-staying-narrow">The ones that survived by staying&nbsp;narrow</h3><p>Here’s what stands out: apart from Pumpkin, every Rust project still alive has given up on being the whole of Minecraft.</p><p><strong>MCHPRS</strong> (Minecraft High-Performance Redstone Server) is a 1.20.4 creative server for computational redstone. It splits the world into 256×256 plots and runs each plot on its own thread. The highlight is <strong>Redpiler</strong>, a redstone compiler that runs circuits many times faster than vanilla, fast enough to run programs on CPUs built out of redstone. In exchange, it drops a lot of vanilla features. There are no mobs, for example, so entity-based farms won’t work. It has about 2,340 stars, is MIT licensed, was last updated November 2, 2026, and still has real users in communities like Open Redstone Engineers. To me it’s the clearest proof that a Rust rewrite can work in production when the scope is narrow&nbsp;enough.</p><p><strong>Hyperion</strong> describes itself as an engine for massive custom events, aiming for 10,000+ players in a single world. Its README says it hopes to break the PvP Guinness World Record set by EVE Online. According to Guinness World Records, that was the “Fury at FWST-8” battle on October 6, 2020, with 8,825 players in total and 6,557 at the concurrent peak. Hyperion supports 1.20.1 and uses Velocity as a proxy. It originally used the flecs ECS, and the current README says it has moved to Bevy ECS. Most per-player work, such as regional multicasting, has been pushed down into the proxy layer, which scales horizontally.</p><p>Hyperion’s self-published benchmark used synthetic bots on a 14-core 2023 MacBook Pro at render distance 32: 5,000 players took about 1.42 ms per tick, and the team estimates a ceiling of around 176,056 players. To be clear, those are bots with almost no gameplay, and nobody has verified the numbers independently. Hyperion has 1,100 stars and 34 forks, is Apache-2.0 licensed, and has seen activity in&nbsp;2026.</p><p><strong>Azalea</strong>, by mat-1, is a set of crates for building bots, clients and tools, using Tokio and a plugin/ECS architecture. Its goal is to do everything a vanilla client can do without tripping anticheat, with pathfinding and physics that match vanilla. The latest README says it supports 26.2, and on crates.io it’s at v0.16.0+mc26.1. Real bots run on it, including a pearl stasis bot and the Discord chat bridge for the LiveOverflow SMP.</p><h3 id="what-about-clients">What about&nbsp;clients?</h3><p>If you were hoping for a Rust-written Minecraft you could play instead of the Java client, the news isn’t great. Stevenarella supported multiple protocols from 1.7.10 to 1.18.2 using OpenGL, and development stopped in late 2022. Leafish, its fork (1.7.10 to 1.16.5), stopped on July 7, 2024, according to the Minecraft Wiki.</p><p>So, <strong>as of late 2026 there’s no Rust Minecraft client that actually plays the current version.</strong> Azalea is the liveliest project on the client side, but it has no graphics.</p><h3 id="why-rewriting-minecraft-is-harder-than-it-looks">Why rewriting Minecraft is harder than it&nbsp;looks</h3><figure><img src="img/1_QMplFYahKUX3eslfptOmgw.png" alt="" width="1024" height="578"></figure><p>Look across all these projects and the same five problems keep showing&nbsp;up.</p><h3 id="matching-vanilla-line-by-line">Matching vanilla line by&nbsp;line</h3><p>In one Pumpkin PR, a reviewer checked the code against the 26.3 server bytecode and caught a small difference in how the Happy Ghast picks a position after 64 random attempts. If a single mob needs that level of detail, multiply it by nearly a hundred mob types and it’s easy to see why Pumpkin’s entity category sits at&nbsp;31%.</p><h3 id="redstone-and-its-quirks">Redstone and its&nbsp;quirks</h3><p>Technical players build machines that rely on vanilla’s specific behavior: tick order, quasi-connectivity, the update order of pistons. If a server behaves even slightly differently, the machine breaks. One Pumpkin fork went as far as building a redstone-compare tool to check timing against a vanilla&nbsp;server.</p><h3 id="same-seed-same-world">Same seed, same&nbsp;world</h3><p>The noise router, biomes and structures all have to match. Pumpkin has this working at the core level. FerrumC chose not to chase it from the&nbsp;start.</p><h3 id="keeping-up-with-versions">Keeping up with&nbsp;versions</h3><p>Mojang now ships updates more often under year-based version numbers (26.x). Every project needs a tool to extract game data: Pumpkin uses an Extractor written in Kotlin, and Valence uses a Fabric mod. Looking at the whole picture, falling behind on versions is the main reason Valence and Feather&nbsp;stopped.</p><h3 id="getting-concurrency-right">Getting concurrency right</h3><p>Valence hit the limits of bevy_ecs. Pumpkin hit the problems of async on Tokio. Both had to tear up their architecture, and both landed in the same place: the game loop should be synchronous and parallelized with data parallelism.</p><h3 id="is-anyone-using-it-for-real">Is anyone using it for&nbsp;real?</h3><p>Pumpkin’s timeline has some conflicting information. LegionMC reported on August 29, 2026 that Pumpkin had opened a public beta after 28 months of development and said version 1.0 was due on September 4, 2026. What actually shipped that day was 0.1.0-dev+26.2-26.45, followed by 0.2.0 and 0.2.2. The 1.0 roadmap issue (updated September 5, 2026) still has two unchecked items: a stable plugin ABI and a private community test&nbsp;run.</p><p>So <strong>Pumpkin hasn’t reached 1.0</strong>, and the team’s goal for 1.0 is being able to play the game from start to finish, not 100% vanilla&nbsp;parity.</p><p>On the hosting side, a few providers already offer Pumpkin. TickHosting has a free beta plan, and RespawnHost calls itself an official partner. Even so, RespawnHost’s own page says Pumpkin doesn’t have mobs yet and its redstone simulation is incomplete. Supercraft, a large host, says outright that it doesn’t offer Pumpkin, FerrumC or Minestom, because they’re still pre-release or alpha software.</p><p>Pumpkin also runs a public test server (pumpkin.kralverde.dev) built from the latest master, and people have started forking it for private servers with friends, including one fork written entirely by&nbsp;AI.</p><p>The overall picture: <strong>real use so far means small or experimental servers.</strong> No well-known large network runs Pumpkin as its main server. MCHPRS, on the other hand, has been in real use in its niche community for a long&nbsp;time.</p><p>The question server operators have been asking on HN since “Show HN: Pumpkin” in October 2024 is still the same today: if it isn’t a drop-in replacement, does it still count as a Minecraft server?</p><h3 id="limits-of-the-data-in-this-article">Limits of the data in this&nbsp;article</h3><p>Please read this section before sharing any of the&nbsp;numbers.</p><ul><li><strong>Every performance figure comes from the developers.</strong> That includes Pumpkin’s startup and RAM numbers, Hyperion’s 5,000 bots, and the numbers on FerrumC’s website. There’s no independent benchmark against Paper with equivalent gameplay.</li><li><strong>Hosting providers aren’t fully neutral.</strong> RespawnHost is an official Pumpkin partner, and TickHosting sells Pumpkin&nbsp;plans.</li><li><strong>GitHub star counts</strong> come from GitHub pages and third-party snapshots between October and December 2026. They’re rounded and don’t always match. Pumpkin shows both 12.8k and 13.2k, for example. Treat them as a popularity ranking rather than exact&nbsp;figures.</li><li><strong>Some articles online contradict the primary sources,</strong> such as a blog claiming FerrumC is actively maintained when its README says the opposite, or one claiming Valence handles thousands of players without evidence. This piece relies mainly on each project’s README, release notes and&nbsp;issues.</li><li><strong>Hyperion’s docs disagree with each other</strong> on its ECS (flecs vs. Bevy). I went with the current README. Its last-update date also differs between GitHub pages (August 27 vs. October 29,&nbsp;2026).</li><li><strong>Pumpkin’s completeness figures</strong> come from the tracker as of September 30, 2026, and may have moved by the time you read&nbsp;this.</li><li><strong>The legal section</strong> summarizes public documents and isn’t legal advice. Mojang can change or withdraw the Usage Guidelines without&nbsp;notice.</li></ul><h3 id="so-what-should-you-do">So what should you&nbsp;do?</h3><figure><img src="img/1_Nzxo2TVA1DQJ9drbQSf89Q.png" alt="" width="1024" height="582"></figure><p>It depends on who you&nbsp;are.</p><h3 id="if-you-run-a-survival-or-smp-server-with-plugins">If you run a survival or SMP server with&nbsp;plugins</h3><ul><li>Stay on <strong>Paper or Purpur</strong>. Paper supported 26.3 on the day Mojang released&nbsp;it.</li><li>If your problem is the single main thread and you have 16 or more CPU cores, look at <strong>Folia</strong>, which keeps your existing world and vanilla mechanics. Plugins have to declare Folia support,&nbsp;though.</li><li>Don’t move to Pumpkin until it hits 1.0 and pistons and mob AI work properly.</li></ul><h3 id="if-you-want-to-try-pumpkin">If you want to try&nbsp;Pumpkin</h3><ul><li>Run it on a spare machine, with a <strong>copy</strong> of a world that’s already been upgraded to the 26.3&nbsp;format.</li><li>Back up before every&nbsp;test.</li><li>Test plugins through PatchBukkit one at a time, not as a whole&nbsp;batch.</li><li>Follow progress on the tracker at pumpkinmc.org/tracker rather than the benchmark numbers on the homepage.</li></ul><h3 id="if-youre-a-developer-building-minigames-or-a-specialized-server">If you’re a developer building minigames or a specialized server</h3><ul><li>You can write WASM plugins for Pumpkin, as long as you accept that the API can still&nbsp;change.</li><li>If you like the Valence-style framework approach, look at ChunkEdge instead of the main Valence&nbsp;repo.</li><li>If your team can use Java, <strong>Minestom</strong> is still the more mature option for minigame servers, with 3,321 stars, 26.2 support and active development.</li></ul><h3 id="if-you-have-a-specialized-need">If you have a specialized need</h3><ul><li>Computational redstone: use&nbsp;<strong>MCHPRS</strong>.</li><li>Bots and automation: use&nbsp;<strong>Azalea</strong>.</li><li>A Bedrock server in another language: Dragonfly (Go) supports 1.26.60 and is still&nbsp;active.</li></ul><h3 id="what-not-to-do">What not to&nbsp;do</h3><ul><li>Don’t start a new project on FerrumC, Feather, Graphite or the main Valence repo. None of them has an active maintainer, and FerrumC itself warns about security&nbsp;risks.</li></ul><p>Personally, I don’t think the thing to watch in 2027 is how many more milliseconds Pumpkin shaves off startup. It’s how far the entity category moves from 31%, and whether anyone finally runs an independent benchmark against Paper under real survival&nbsp;load.</p><p>If you’ve tried Pumpkin or one of the other Rust servers, what did you run into? What RAM numbers did you measure yourself, and which plugins worked through PatchBukkit? Tell me in the comments. I’d like to know how real-world use compares with what the developers claim.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://pumpkinmc.org/">Pumpkin: official&nbsp;website</a></li><li><a href="https://github.com/Pumpkin-MC">Pumpkin-MC on&nbsp;GitHub</a></li><li><a href="https://github.com/Pumpkin-MC/Pumpkin/releases/tag/0.2.2%2B26.3-26.60">Pumpkin release 0.2.2+26.3–26.60</a></li><li><a href="https://blog.pumpkinmc.org/2026-09-26-from-async-to-sync/">Pumpkin Blog: From Async to&nbsp;Sync</a></li><li><a href="https://docs.pumpkinmc.org/developer/contributing">Pumpkin Docs: Contributing</a></li><li><a href="https://github.com/Pumpkin-MC/Pumpkin/pull/4655">Pumpkin PR #4655 (example of review against&nbsp;vanilla)</a></li><li><a href="https://github.com/ferrumc-rs/ferrumc">FerrumC on&nbsp;GitHub</a></li><li><a href="https://github.com/ferrumc-rs/ferrumc/pull/359">FerrumC PR #359 (not actively maintained notice)</a></li><li><a href="https://ferrumc.com/">FerrumC: official&nbsp;website</a></li><li><a href="https://github.com/valence-rs/valence">Valence on&nbsp;GitHub</a></li><li><a href="https://github.com/valence-rs/valence/issues/596">Valence issue #596 (evenio rewrite proposal)</a></li><li><a href="https://github.com/valence-rs/valence/issues/620">Valence issue&nbsp;#620</a></li><li><a href="https://github.com/Shyrogan/ChunkEdge">ChunkEdge on&nbsp;GitHub</a></li><li><a href="https://github.com/feather-rs/feather">Feather on&nbsp;GitHub</a></li><li><a href="https://github.com/hyperion-mc/hyperion/blob/main/README.md">Hyperion README</a></li><li><a href="https://github.com/MCHPR/MCHPRS">MCHPRS on&nbsp;GitHub</a></li><li><a href="https://github.com/azalea-rs/azalea">Azalea on&nbsp;GitHub</a></li><li><a href="https://github.com/Minestom">Minestom on&nbsp;GitHub</a></li><li><a href="https://github.com/df-mc/dragonfly/pull/1481">Dragonfly PR #1481 (1.26.60&nbsp;support)</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://supercraft.host/wiki/minecraft/pumpkin_ferrumc_minestom/">Supercraft: Pumpkin vs. FerrumC vs.&nbsp;Minestom</a></li><li><a href="https://botmonster.com/self-hosting/pumpkin-minecraft-server-in-rust-status/">Botmonster: Pumpkin Minecraft server&nbsp;status</a></li><li><a href="https://minecraft.wiki/w/Tutorial:Programs_and_editors/Client_reimplementations">Minecraft Wiki: Client reimplementations</a></li><li><a href="https://bestgithubrepositories.com/Pumpkin-MC/Pumpkin">bestgithubrepositories: Pumpkin&nbsp;stats</a></li><li><a href="https://discourse.openredstone.org/t/minecraft-high-performance-redstone-server/167">Open Redstone Engineers: MCHPRS&nbsp;thread</a></li></ul><h3 id="news-and-community">News and community</h3><ul><li><a href="https://legionminecraft.com/blog/pumpkinmc-rust-server-beta">LegionMC: Pumpkin public&nbsp;beta</a></li><li><a href="https://news.ycombinator.com/item?id=41848742">Hacker News: Show HN Pumpkin (October&nbsp;2024)</a></li><li><a href="https://news.ycombinator.com/item?id=42542263">Hacker News: Pumpkin got Minecraft terrain generation</a></li><li><a href="https://query.rs/posts/2026-02-01/1qtbfga/pumpkin-rust-minecraft-server-got-support-for-original-java-plugins">query.rs: Pumpkin adds support for Java&nbsp;plugins</a></li><li><a href="https://respawnhost.com/en/pumpkin-minecraft-server-hosting/">RespawnHost: Pumpkin server&nbsp;hosting</a></li><li><a href="https://tickhosting.com/portal/pumpkin">TickHosting: Pumpkin</a></li></ul>
