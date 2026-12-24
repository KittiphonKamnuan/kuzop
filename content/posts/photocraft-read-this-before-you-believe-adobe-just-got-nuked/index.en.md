+++
title = "PhotoCraft: Read This Before You Believe Adobe Just Got Nuked"
description = "What PhotoCraft, ArtCraft’s open-source Rust image editor, actually does today, and where the headlines got ahead of it"
date = 2026-10-16T07:55:47Z
slug = "photocraft-read-this-before-you-believe-adobe-just-got-nuked"

[taxonomies]
tags = ["rust", "open-source", "artificial-intelligence", "photoshop", "software-development"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/photocraft-read-this-before-you-believe-adobe-just-got-nuked-46df209b45d7"
post_id = "46df209b45d7"
story_id = "46df209b45d7"
twin_slug = "photocraft-read-this-before-you-believe-adobe-just-got-nuked"
twin_post_id = "f50ab06ab00c"
reading_minutes = 14
word_count = 3366
cover = "img/1_fKI24A4i1DTjWd5i_OSLgw.png"
cover_width = 1024
cover_height = 572
cover_alt = "Illustration of an orange mechanical crab holding stacked image layers on a workbench, with robot arms and brushes around it"

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "where-photocraft-came-from"
level = 3
text = "Where PhotoCraft came from"

[[extra.headings]]
id = "eleven-days-from-first-commit-to-44-800-stars"
level = 3
text = "Eleven days from first commit to 44,800 stars"

[[extra.headings]]
id = "who-built-it-and-why"
level = 3
text = "Who built it, and why"

[[extra.headings]]
id = "if-its-free-how-does-the-team-make-money"
level = 3
text = "If it’s free, how does the team make money"

[[extra.headings]]
id = "how-much-did-ai-write-and-how"
level = 3
text = "How much did AI write, and how"

[[extra.headings]]
id = "keeping-the-agents-on-the-rails"
level = 3
text = "Keeping the agents on the rails"

[[extra.headings]]
id = "built-in-ten-days-needs-an-asterisk"
level = 3
text = "“Built in ten days” needs an asterisk"

[[extra.headings]]
id = "whats-inside-that-developers-should-look-at"
level = 3
text = "What’s inside that developers should look at"

[[extra.headings]]
id = "engine-first-ui-second"
level = 3
text = "Engine first, UI second"

[[extra.headings]]
id = "psd-two-different-numbers-that-keep-getting-mixed-up"
level = 3
text = "PSD: two different numbers that keep getting mixed up"

[[extra.headings]]
id = "the-control-channel-and-the-mcp-server"
level = 3
text = "The control channel and the MCP server"

[[extra.headings]]
id = "webassembly-and-plug-ins"
level = 3
text = "WebAssembly and plug-ins"

[[extra.headings]]
id = "how-usable-is-it-today"
level = 3
text = "How usable is it today"

[[extra.headings]]
id = "what-the-project-admits"
level = 3
text = "What the project admits"

[[extra.headings]]
id = "what-users-are-running-into"
level = 3
text = "What users are running into"

[[extra.headings]]
id = "clean-room-and-the-legal-questions"
level = 3
text = "Clean-room and the legal questions"

[[extra.headings]]
id = "what-clean-room-means-and-what-it-protects-against"
level = 3
text = "What clean-room means, and what it protects against"

[[extra.headings]]
id = "can-an-llm-count-as-the-team-that-never-saw-the-code"
level = 3
text = "Can an LLM count as the team that never saw the code?"

[[extra.headings]]
id = "how-it-compares-october-2026"
level = 3
text = "How it compares, October 2026"

[[extra.headings]]
id = "limits-of-the-data-in-this-article"
level = 3
text = "Limits of the data in this article"

[[extra.headings]]
id = "what-to-do-with-it-right-now"
level = 3
text = "What to do with it right now"

[[extra.headings]]
id = "if-youre-a-designer-or-photographer"
level = 3
text = "If you’re a designer or photographer"

[[extra.headings]]
id = "if-youre-a-developer"
level = 3
text = "If you’re a developer"

[[extra.headings]]
id = "if-youre-following-the-news"
level = 3
text = "If you’re following the news"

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
id = "1*fKI24A4i1DTjWd5i_OSLgw"
file = "1_fKI24A4i1DTjWd5i_OSLgw.png"
src = "img/1_fKI24A4i1DTjWd5i_OSLgw.png"
width = 1024
height = 572
alt = "Illustration of an orange mechanical crab holding stacked image layers on a workbench, with robot arms and brushes around it"
original_url = "https://cdn-images-1.medium.com/max/1024/1*fKI24A4i1DTjWd5i_OSLgw.png"

[[extra.images]]
id = "1*kryyFJRi0DHfLzJK14C8ug"
file = "1_kryyFJRi0DHfLzJK14C8ug.png"
src = "img/1_kryyFJRi0DHfLzJK14C8ug.png"
width = 1024
height = 572
alt = "PhotoCraft as of 11 Oct 2026: 44.8k GitHub stars, 11 days since the first public commit, 77% of commits co-authored by Claude Opus 5.5, ~45% ready for real work and 1,100-1,800 h left before beta"
original_url = "https://cdn-images-1.medium.com/max/1024/1*kryyFJRi0DHfLzJK14C8ug.png"

[[extra.images]]
id = "1*oOx3aad2edk-5nrLEBIV4Q"
file = "1_oOx3aad2edk-5nrLEBIV4Q.png"
src = "img/1_oOx3aad2edk-5nrLEBIV4Q.png"
width = 1024
height = 572
alt = "Illustration of robots at desks making puzzle pieces for an assembly line with checkpoints, overseen by one person"
original_url = "https://cdn-images-1.medium.com/max/1024/1*oOx3aad2edk-5nrLEBIV4Q.png"

[[extra.images]]
id = "1*tsD9272z3tkWtLaotyLq8A"
file = "1_tsD9272z3tkWtLaotyLq8A.png"
src = "img/1_tsD9272z3tkWtLaotyLq8A.png"
width = 1024
height = 572
alt = "Illustration of one orange engine piped to an app window, a terminal and an image export line, with a robot holding a cable"
original_url = "https://cdn-images-1.medium.com/max/1024/1*tsD9272z3tkWtLaotyLq8A.png"

[[extra.images]]
id = "1*8rIA9mXwtdItdLl2tZBJcg"
file = "1_8rIA9mXwtdItdLl2tZBJcg.png"
src = "img/1_8rIA9mXwtdItdLl2tZBJcg.png"
width = 1024
height = 572
alt = "Clean-room illustration: a researcher studies a machine and passes drawings through a glass wall to a robot building anew"
original_url = "https://cdn-images-1.medium.com/max/1024/1*8rIA9mXwtdItdLl2tZBJcg.png"

[[extra.images]]
id = "1*lpUM32J1HMueWd_T_Bfgyw"
file = "1_lpUM32J1HMueWd_T_Bfgyw.png"
src = "img/1_lpUM32J1HMueWd_T_Bfgyw.png"
width = 1024
height = 573
alt = "Table of seven image editors, October 2026: Photoshop, PhotoCraft (free, alpha, no generative AI, many bugs), GIMP 3.2, Krita, Photopea, Affinity 3.3 and Graphite, with price, strengths and weaknesses"
original_url = "https://cdn-images-1.medium.com/max/1024/1*lpUM32J1HMueWd_T_Bfgyw.png"
+++

<figure><img src="img/1_fKI24A4i1DTjWd5i_OSLgw.png" alt="Illustration of an orange mechanical crab holding stacked image layers on a workbench, with robot arms and brushes around it" width="1024" height="572"></figure><p>On the evening of October 6, 2026, Eric S. Raymond, one of the best-known voices in open source, posted on X that “Adobe just got nuked.” He was linking to a GitHub repo called storytold/photocraft. The post page showed 3.8 million views, and the same day the repo hit number one on GitHub trending across all languages.</p><p>Four days later, the team behind it added a new ROADMAP.md to the same repo. In it, they rate their own app at roughly 45% “ready for real work,” with an estimated 1,100 to 1,800 more hours of work before it reaches beta.</p><p>This article is about the gap between those two moments. PhotoCraft is a real and in places impressive piece of engineering. It is also a long way from replacing Photoshop, and the part developers should pay the most attention to has nothing to do with how much it looks like Photoshop.</p><h3 id="the-short-version">The short&nbsp;version</h3><ul><li><strong>What it is:</strong> an open-source image editor written entirely in Rust, which its authors describe as a clean-room reimplementation of Adobe Photoshop. Free, dual-licensed MIT/Apache-2.0.</li><li><strong>How fast it grew:</strong> the repo went public on September 30, 2026. By October 11 it had about 44,800 stars and had shipped up to v0.7.0.</li><li><strong>How much AI wrote:</strong> by MadRobot’s count, about 77% of commits across the team’s seven apps list Claude Opus 5.5 as a co-author.</li><li><strong>Can you use it for real work:</strong> not yet. The README says so itself, and users are reporting plenty of bugs.</li><li><strong>The part worth a developer’s time:</strong> more than 500 commands live in one registry, reachable from the UI, a CLI, a control channel and an MCP server, so an AI agent can drive an image editor directly.</li><li><strong>The legal side:</strong> as of October 11, Adobe had not commented and no lawsuit had been reported.</li></ul><h3 id="where-photocraft-came-from">Where PhotoCraft came&nbsp;from</h3><h3 id="eleven-days-from-first-commit-to-44-800-stars">Eleven days from first commit to 44,800&nbsp;stars</h3><p>Here is the timeline as far as it can be checked against the repo and GitHub tracking sites:</p><ul><li><strong>Sep 30, 2026:</strong> first visible commit in the repo, by Brandon Thomas</li><li><strong>Oct 2:</strong> v0.1.0 released</li><li><strong>Oct 3–6:</strong> according to Trendshift, the repo gained 194, 355, 1,316 and 4,373 stars on consecutive days, reaching number one on trending on the 6th</li><li><strong>Weekend of Oct 4–5:</strong> Thomas announced on Reddit that he had built open-source Rust clones of seven Adobe apps, and the story spread to Hacker News</li><li><strong>Oct 6:</strong> Eric S. Raymond’s post on X</li><li><strong>Oct 7–8:</strong> coverage from Ars Technica, PetaPixel, TechSpot, OMG! Ubuntu and Phoronix</li><li><strong>Oct 10:</strong> a new ROADMAP.md measuring parity against Photoshop 2026 (27.11.0)</li><li><strong>Oct 10–11:</strong> v0.7.0, the latest release</li></ul><p>On October 11 the repo page showed roughly 44,800 stars, 6,900 forks, 1,424 commits, 705 open issues and 392 open pull requests. If you remember the 17,000-star figure from early coverage, it is already out of date.</p><figure><img src="img/1_kryyFJRi0DHfLzJK14C8ug.png" alt="PhotoCraft as of 11 Oct 2026: 44.8k GitHub stars, 11 days since the first public commit, 77% of commits co-authored by Claude Opus 5.5, ~45% ready for real work and 1,100-1,800 h left before beta" width="1024" height="572"></figure><h3 id="who-built-it-and-why">Who built it, and&nbsp;why</h3><p>Brandon Thomas goes by echelon on GitHub, lives in Atlanta, and lists himself as founder of ArtCraft, Storyteller.ai and FakeYou. PetaPixel reports he was previously CEO of Storyteller.ai and an engineer at Square. He says he has 15 years in the industry and about a decade of Rust.</p><p>ArtCraft started last year as an AI studio for artists, used to generate and edit images and video. It then expanded into a suite the team calls Crafting Apps, seven programs each paired with an Adobe product:</p><ul><li>PhotoCraft for Photoshop</li><li>VectorCraft for Illustrator</li><li>FilmCraft for Premiere</li><li>LightCraft for Lightroom</li><li>PdfCraft for Acrobat</li><li>EffectCraft for After Effects</li><li>DesignCraft for InDesign</li></ul><p>The motive Thomas gave on Reddit was personal: he says Adobe charged him its cancellation fee more than once and he has disliked the company ever since. There is context for that. The US Department of Justice sued Adobe in June 2024, alleging it hid early termination fees and made subscriptions hard to cancel. In March 2026 Adobe agreed to pay $150 million without admitting wrongdoing, split between a $75 million civil penalty and $75 million in free services for customers. CineD notes the settlement still needs a federal judge’s approval.</p><h3 id="if-its-free-how-does-the-team-make-money">If it’s free, how does the team make&nbsp;money</h3><p>All of the Crafting Apps are free. The team’s revenue comes from AI credits in the ArtCraft studio, sold in three plans:</p><ul><li>Basic: $10 a month for 1,000 credits</li><li>Pro: $35 for 3,750 credits</li><li>Max: $60 for 6,600 credits</li></ul><p>There are also top-up packs that don’t expire, and you can bring your own key or subscription. Worth knowing: OMG! Ubuntu found that PhotoCraft itself has no generative AI features that use these credits yet. On longevity, Thomas says the team already earns money from software for filmmakers and that supporting this project is fully funded.</p><h3 id="how-much-did-ai-write-and-how">How much did AI write, and&nbsp;how</h3><figure><img src="img/1_oOx3aad2edk-5nrLEBIV4Q.png" alt="Illustration of robots at desks making puzzle pieces for an assembly line with checkpoints, overseen by one person" width="1024" height="572"></figure><p>What the commits say</p><p>Commits in the repo end with a Co-Authored-By line naming the model. MadRobot counted across all seven apps and found that 3,876 of 5,031 commits, about 77%, credit Claude Opus 5.5. The rest credit Claude Sonnet 5.5, Claude Fable 5.1, OpenAI Codex and GitHub Copilot. In PhotoCraft alone, those commits added more than 244,000 lines of code.</p><p>Read the 77% carefully. It is the share of commits with a model’s name on them, not the share of lines in the codebase, and the team hasn’t published an official total line count.</p><h3 id="keeping-the-agents-on-the-rails">Keeping the agents on the&nbsp;rails</h3><p>Thomas says he ran several Opus 5.5 agents in parallel to build out menus and features. What keeps a project this size from collapsing is less the model than the scaffolding around it:</p><ul><li><strong>AGENTS.md:</strong> a file that tells agents to read the Photoshop parity assessment before picking a task, to update the numbers when they change something, and which reference sources are allowed</li><li><strong>xtask:</strong> built-in checks for crate layering, the wasm build, the PSD corpus, parity scoring and performance</li><li><strong>A corpus of real PSD files:</strong> kept in a separate repo, photocraft-corpus, for comparing output against real files</li><li><strong>“Never crash” PRs:</strong> a series of changes making individual crates panic-free</li><li><strong>Tests:</strong> the README claims more than 1,700</li></ul><p>FilmCraft goes further, with a work loop in which an agent picks its own task, writes the test first, then verifies the result by driving the running app. It only asks a human about licensing, money or publishing.</p><h3 id="built-in-ten-days-needs-an-asterisk">“Built in ten days” needs an&nbsp;asterisk</h3><p>The repo’s public history does start on September 30. But a report summarizing Ars Technica says Thomas has spent about a decade on large Rust projects and has coded only with AI since February. So the story where anyone types prompts for ten days and gets Photoshop doesn’t match the facts. The person steering this has deep experience in both Rust and agent workflows.</p><p>Hacker News split into two camps. Critics see the usual symptoms of a vibe-coded project that cares more about optics than function. Supporters point to the test corpus, the pixel comparisons against reference output, and a self-assessment document that is unusually candid, which looks more serious than typical vibe coding.</p><h3 id="whats-inside-that-developers-should-look-at">What’s inside that developers should look&nbsp;at</h3><figure><img src="img/1_tsD9272z3tkWtLaotyLq8A.png" alt="Illustration of one orange engine piped to an app window, a terminal and an image export line, with a robot holding a cable" width="1024" height="572"></figure><h3 id="engine-first-ui-second">Engine first, UI&nbsp;second</h3><p>The README describes the design as a pure-data document model and a command engine, with a thin egui UI on top. The code is split into 24 crates, with layering enforced at build time. Other details from the README:</p><ul><li>65 tools, 16 adjustment layers, 27 blend modes plus 6 from Paint.NET</li><li>Bit depth (8/16/32) and colour model (RGB, Gray, CMYK, Lab) are runtime data, so every tool works at every depth</li><li>ICC colour management in pure Rust, with soft proofing and a GPU gamut warning</li><li>A GPU compositor on wgpu targeting Metal, Vulkan, DX12 and WebGPU, with a CPU compositor as the reference path</li><li>Copy-on-write tiles for cheap undo, and multithreaded filters</li></ul><p>The README also claims a radius-180 Gaussian blur on a 3.6-megapixel image takes under a second. That figure comes from the team, and I haven’t seen anyone reproduce it independently.</p><h3 id="psd-two-different-numbers-that-keep-getting-mixed-up">PSD: two different numbers that keep getting mixed&nbsp;up</h3><p>PSD support lives in a separate crate, photocraft-psd, written from Adobe’s public specification. There are two sets of numbers, and they mean different things:</p><ul><li><strong>The full app:</strong> open and re-save, and 307 of 309 files in the psd-tools test set still render correctly. The saved files aren’t byte-identical, because the app rewrites several parts of the file.</li><li><strong>The crate on its own:</strong> reads and writes files back byte for byte. Early docs said 134 of 135 files; the current README says every parseable file in the corpus.</li></ul><p>Both measure how many test files pass. Neither measures what percentage of Photoshop’s features work. One user on X called this out directly. Another pair of numbers puts it in perspective: shape layers match Photoshop’s pixels in 116 of 116 cases, but smart filters recomputed by PhotoCraft’s own engine match Photoshop in only 5 of 30.</p><h3 id="the-control-channel-and-the-mcp-server">The control channel and the MCP&nbsp;server</h3><p>This is, to me, the most interesting part of the project. More than 500 commands sit in a single registry, and every entry point calls into it: the UI, the CLI and agents alike.</p><p>The first entry point is the control channel, started with <code>photocraft --control</code>. It speaks JSON lines over TCP, listening only on 127.0.0.1. Here's the example from the project's development docs:</p><pre>photocraft --control 7878 --control-token-file /private/path/photocraft-control.token \<br>  --automation-read-root /work/project --automation-write-root /work/project</pre><pre>{"id":"auth","method":"auth","params":{"token":"&lt;TOKEN&gt;"}}<br>{"id":1,"method":"engine.execute","params":{"command":"layer.newAdjustmentLayer.hueSaturation","params":{"hue":30}}}<br>{"id":2,"method":"ui.screenshot","params":{"path":"evidence/shot.png"}}</pre><p>There are methods at both the engine and UI level: inspecting UI state, invoking menus, sending pointer events with pressure, typing text and taking screenshots. The README says every image in the README itself was rendered through this channel.</p><p>A few security points to know. Bearer-token authentication (256-bit) was only added around v0.2.0; earlier docs said the port had no authentication at all. The protocol is not encrypted, and file access is refused unless you set the folders it may read and write.</p><p>The second entry point is the MCP server, in the photocraft-automation crate. It has two modes:</p><ul><li><strong>Headless:</strong> <code>photocraft-cli mcp</code> runs a session in-process with no window</li><li><strong>Bridge:</strong> connects to a running app through the control channel, so an agent can inspect the screen, take screenshots and send pointer events to the real app</li></ul><p>The tools exposed to agents cover running single commands or batches, opening, saving and exporting documents, and getting a PNG preview back. If you’d rather script it from a shell without an agent, the CLI works too. From the README:</p><pre>photocraft-cli run wave.psd \<br>  --cmd filter.sharpen.smartSharpen --params '{"amount":80}' \<br>  --cmd layer.newAdjustmentLayer.curves --params '{"points":[[0,0],[64,48],[192,212],[255,255]]}' \<br>  --out wave-final.png</pre><p>Known snags: on macOS the CLI isn’t inside the&nbsp;.app, and on Windows the MSI installer doesn’t add the CLI to PATH. The&nbsp;.mcpb extension for Claude Desktop that’s circulating was made by a third party, not the team.</p><h3 id="webassembly-and-plug-ins">WebAssembly and&nbsp;plug-ins</h3><p>The whole engine and UI compile to WebAssembly, and releases include a zipped web build; the v0.6.0 wasm file is around 25MB. Plug-ins also run as sandboxed WebAssembly. There’s a clean-room camera raw decoder for DNG and CR2,&nbsp;.abr brush import, pen pressure and tilt support, and read-only opening of Affinity files.</p><h3 id="how-usable-is-it-today">How usable is it&nbsp;today</h3><h3 id="what-the-project-admits">What the project&nbsp;admits</h3><p>The README says plainly that the app is “not yet a Photoshop replacement for daily professional work.” The October 10 ROADMAP gives these self-assessed numbers:</p><ul><li>Feature breadth around 76% (menus 628 of 628, tools 53 of 68, panels 30 of 35)</li><li>Ready for real work around 45%, in a 40–50% range</li><li>Around 61% for the “Essentials” user group</li><li>Roughly 1,100–1,800 hours of work left before beta</li></ul><p>The ROADMAP itself warns that counting menus says nothing about behaviour. Having all 628 menu items wired up doesn’t mean they all behave like Photoshop. What’s still missing, per the team’s own docs: generative AI, a number of tools, shallow typography and pro workflows, and support for Photoshop-style plug-ins.</p><p>Thomas’s timeline has also moved. At first he said they’d reach 100% parity within a month. Later, on Hacker News, he revised that to 99% parity in “months and not years,” and acknowledged the whole suite is still very early alpha.</p><h3 id="what-users-are-running-into">What users are running&nbsp;into</h3><ul><li>A Hacker News user who says they’ve worked in design and film for years reported laggy controls, text that couldn’t be edited, and shortcuts that didn’t work</li><li>OMG! Ubuntu tested it on a Chuwi laptop with an m3–8100y and found it launched very quickly, but RAM use climbed to 5GB a few minutes after opening a PSD</li><li>A Japanese user reported on X that they couldn’t type Japanese. Complex scripts like Thai, with stacked vowels and tone marks, deserve a test too; I haven’t found any report on that yet</li><li>Drag and drop doesn’t work on Wayland; the workaround is running under XWayland with <code>WAYLAND_DISPLAY= photocraft</code></li><li>HEIC is read-only, AVIF is write-only, and there’s no JPEG XL support</li></ul><p>The OMG! Ubuntu reviewer concluded that the look and menu layout come closer to the real thing than previous attempts to make GIMP look like Photoshop, but filter and blend output still differ from Photoshop, and overall it’s some way off feeling like you’re using Photoshop.</p><h3 id="clean-room-and-the-legal-questions">Clean-room and the legal questions</h3><figure><img src="img/1_8rIA9mXwtdItdLl2tZBJcg.png" alt="Clean-room illustration: a researcher studies a machine and passes drawings through a glass wall to a robot building anew" width="1024" height="572"></figure><h3 id="what-clean-room-means-and-what-it-protects-against">What clean-room means, and what it protects&nbsp;against</h3><p>In the classic sense, clean-room means splitting people into two teams. One studies how the original software behaves and writes a specification. The other, which has never seen the original code, writes new code from that spec. The goal is to avoid copyright infringement on the code; the textbook example is IBM PC-compatible BIOSes. PhotoCraft’s README says it was built from public specs and observed behaviour only, and AGENTS.md lists the allowed references, such as Adobe’s PSD spec, ICC, ISO 32000 blend modes and published research.</p><p>Several layers of risk remain. To be clear, this is a summary of what press and community have raised, not legal advice:</p><ul><li><strong>Trade dress:</strong> Ars Technica points out that reimplementing function is generally fine, but copying a recognizable look and feel could invite a trade dress claim</li><li><strong>UI copyright:</strong> in the US, Lotus v. Borland (1995) treated a menu hierarchy as a method of operation, which helps the project, but icons, artwork and trademarks are still protected</li><li><strong>Patents:</strong> clean-room only addresses copyright; it does nothing against algorithm patents</li><li><strong>Cost of litigation:</strong> a defensible position doesn’t mean you won’t get sued</li></ul><p>As of October 11, 2026, several outlets reported that Adobe had not commented and no lawsuit had been reported.</p><h3 id="can-an-llm-count-as-the-team-that-never-saw-the-code">Can an LLM count as the team that never saw the&nbsp;code?</h3><p>This is the most argued-over question. Eric S. Raymond speculated that the team might have decompiled Photoshop and turned it into a spec before feeding it to an LLM. There’s no evidence for that, and several write-ups say clearly it is only speculation.</p><p>The question that remains open is a different one. These models were trained on internet data that includes a great deal of knowledge about Photoshop. Does the requirement that the authors never saw the original still hold? No court has ruled on that.</p><h3 id="how-it-compares-october-2026">How it compares, October&nbsp;2026</h3><figure><img src="img/1_lpUM32J1HMueWd_T_Bfgyw.png" alt="Table of seven image editors, October 2026: Photoshop, PhotoCraft (free, alpha, no generative AI, many bugs), GIMP 3.2, Krita, Photopea, Affinity 3.3 and Graphite, with price, strengths and weaknesses" width="1024" height="573"></figure><ul><li><strong>Photoshop 2026 (27.11):</strong> subscription. The industry standard, with Firefly, plugins and a full ecosystem. Closed source, no Linux, requires an Adobe ID.</li><li><strong>PhotoCraft:</strong> free, MIT/Apache, alpha. Strengths: Photoshop-style UI and shortcuts, native Rust, Linux and FreeBSD support, CLI and MCP. Weaknesses: no generative AI, missing tools, no Photoshop plug-ins or actions, lots of bugs.</li><li><strong>GIMP 3.2:</strong> free, GPL, stable. Version 3.2, released March 14, 2026, added non-destructive Link Layers and Vector Layers. Different UI from Photoshop, partial PSD support.</li><li><strong>Krita:</strong> free, GPL. Strong at painting and brushes, but focused on painting more than photo editing.</li><li><strong>Photopea:</strong> free with ads. Runs in the browser, Photoshop-style UI, good PSD support. Closed source and needs to be online.</li><li><strong>Affinity 3.3 (Canva):</strong> free with a Canva account, AI features paid. Professional grade, but no native Linux and closed source.</li><li><strong>Graphite:</strong> free, open source, also written in Rust. Node-based, and not trying to clone the Photoshop UI.</li></ul><p>Looking at this list, “free” alone no longer sets PhotoCraft apart, since Affinity is free too. What no one else offers is a native, open-source editor that runs on Linux and FreeBSD and was designed from day one to be driven by agents.</p><h3 id="limits-of-the-data-in-this-article">Limits of the data in this&nbsp;article</h3><p>The numbers in this story don’t all carry the same weight. Here’s where they come from:</p><ul><li><strong>Announced by the team itself:</strong> 65 tools, 1,700+ tests, 24 crates, 500+ commands, both sets of PSD results, the Gaussian blur speed, and every figure in the ROADMAP</li><li><strong>Counted by outsiders from public data:</strong> the 77% and 244,000 lines come from MadRobot, the daily star counts from Trendshift. Contributor counts don’t agree: MadRobot counted more than 150 accounts in PhotoCraft, while Digital Trends counted 230 across all seven repos</li><li><strong>Independent testing:</strong> very little. Mainly OMG! Ubuntu’s hands-on on a single machine, plus user reports on Hacker News and X. There’s no systematic benchmark against other editors yet</li><li><strong>Numbers that contradict each other:</strong> tool count appears as 34 in early coverage, 65 in the current README, and 53 of 68 in the ROADMAP’s parity count. Crate count is 24 or 26 depending on how you count</li><li><strong>Freshness:</strong> everything here is as of October 11, 2026. The project ships several releases a week, so numbers and docs change fast</li><li><strong>Secondhand material:</strong> some Hacker News and Reddit quotes are cited via other outlets, and reports that the team has also launched Office clones are unconfirmed, so I haven’t treated them as fact</li></ul><h3 id="what-to-do-with-it-right-now">What to do with it right&nbsp;now</h3><h3 id="if-youre-a-designer-or-photographer">If you’re a designer or photographer</h3><p>Play with it, but don’t move real work over yet, and don’t cancel the tools that pay your bills. If your goal is to stop paying for a subscription today, GIMP 3.2, Photopea and Affinity are more stable. Download only from GitHub releases or getartcraft.com, because several lookalike sites that aren’t run by the team have appeared.</p><h3 id="if-youre-a-developer">If you’re a developer</h3><ul><li><strong>Try the MCP server:</strong> start in headless mode, then try bridge mode, and always keep the allowed read and write folders as narrow as possible, since you’re giving an agent access to files on your machine</li><li><strong>Read AGENTS.md and xtask:</strong> they’re a working example of how to put guardrails around agents on a large codebase, and the ideas transfer to your own projects</li><li><strong>Look at the photocraft-psd crate:</strong> if you already handle PSD files in Rust, it’s designed to be used separately from the app</li><li><strong>Build it yourself:</strong> you’ll need Rust 1.90 or newer</li></ul><pre>git clone https://github.com/storytold/photocraft &amp;&amp; cd photocraft<br>cargo run --release -p photocraft -- image.psd</pre><h3 id="if-youre-following-the-news">If you’re following the&nbsp;news</h3><p>When you see posts saying “software is over” or “closed source is dead,” open the project’s ROADMAP.md alongside them. The team’s own document is far more careful than the viral posts. Another point worth hearing came up on Hacker News: what really protects Adobe is presets, plugins, tutorials and the habits of entire teams, none of which can be cloned with code.</p><p>The bigger picture is still unsettled. Thomas has said he’ll go after Microsoft Office, AutoCAD and SolidWorks next. OMG! Ubuntu warns that when anyone can fork and build on a project this easily, commitment from both users and maintainers may be weaker than ever. And Google paused accepting reports in its OSS VRP vulnerability program from October 1, 2026, citing a surge in automated submissions that were mostly invalid. Fast agent-written code has real costs, and open-source maintainers feel them first.</p><p>If you’ve tried PhotoCraft, especially typing a non-Latin script in the Type tool or hooking the MCP server up to your own agent, tell me how it went in the comments. And if any number here has changed since, let me know and I’ll correct it.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://github.com/storytold/photocraft">GitHub: storytold/photocraft (README)</a></li><li><a href="https://github.com/storytold/photocraft/blob/main/ROADMAP.md">ROADMAP.md</a></li><li><a href="https://github.com/storytold/photocraft/blob/main/AGENTS.md">AGENTS.md</a></li><li><a href="https://github.com/storytold/photocraft/releases">GitHub Releases</a></li><li><a href="https://github.com/storytold/photocraft/blob/main/docs/development.md">docs/development.md</a></li><li><a href="https://github.com/storytold/photocraft/blob/main/docs/control-protocol.md">docs/control-protocol.md</a></li><li><a href="https://github.com/storytold/photocraft/issues/2903">Issue #2903 (CLI not on PATH)</a></li><li><a href="https://getartcraft.com/apps/photocraft">getartcraft.com: PhotoCraft</a></li><li><a href="https://getartcraft.com/pricing">getartcraft.com: Pricing</a></li><li><a href="https://github.com/echelon">GitHub: Brandon Thomas (echelon)</a></li><li><a href="https://x.com/esrtweet/status/2107561430568571363">Eric S. Raymond’s post on X</a></li><li><a href="https://www.gimp.org/news/2026/03/14/gimp-3-2-released/">GIMP 3.2 Released</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://madrobot.blog/2026/10/10/artcraft-photocraft-free-adobe-photoshop-alternatives-built-with-claude-opus/">MadRobot: ArtCraft PhotoCraft built with Claude Opus</a></li><li><a href="https://www.omgubuntu.co.uk/2026/10/artcraft-free-photoshop-ai-clone">OMG! Ubuntu: PhotoCraft review</a></li><li><a href="https://www.digitaltrends.com/computing/artcraft-free-adobe-clones-have-promise-but-are-they-ready/">Digital Trends: ArtCraft’s free Adobe clones have promise, but are they ready?</a></li><li><a href="https://daily.dev/posts/vibe-coded-photoshop-arrived-and-it-s-in-rust-tdpe4ndax">daily.dev: Vibe-coded Photoshop arrived and it’s in Rust</a></li><li><a href="https://explainx.ai/blog/photocraft-open-source-clean-room-photoshop-rust-esr-closed-source-dead-2026">explainx: PhotoCraft, clean-room and ESR’s claims</a></li><li><a href="https://www.techfounderstack.com/p/your-moat-is-dead-anyone-can-rebuild">Tech Founder Stack: Your moat is dead</a></li><li><a href="https://pasqualepillitteri.it/en/news/21619/free-adobe-clones-artcraft-claude-opus-5-5">Pasquale Pillitteri: Free Adobe clones, ArtCraft and Claude Opus 5.5</a></li><li><a href="https://trendshift.io/repositories/278138">Trendshift: repo star history</a></li><li><a href="https://news.ycombinator.com/item?id=49938443">Hacker News: thread 1</a></li><li><a href="https://news.ycombinator.com/item?id=49958850">Hacker News: thread 2</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://petapixel.com/2026/10/07/someone-rebuilt-free-open-source-versions-of-photoshop-premiere-and-lightroom-using-ai/">PetaPixel</a></li><li><a href="https://www.techspot.com/news/114136-software-over-developer-uses-ai-build-free-adobe.html">TechSpot</a></li><li><a href="https://www.phoronix.com/news/Photocraft-Filmcraft-AI">Phoronix</a></li><li><a href="https://tbreak.com/artcraft-open-source-adobe-alternatives/">tbreak</a></li><li><a href="https://www.martincid.com/technology-sv/adobe-cancellation-fee-ai-photoshop-clones-artcraft/">Martin Cid Magazine</a></li><li><a href="https://aiweekly.co/alerts/photocraft-ships-rust-photoshop-clone-with-mcp-agent-server">AI Weekly</a></li><li><a href="https://www.cgchannel.com/2026/09/canva-releases-affinity-3-3/">CG Channel: Canva releases Affinity 3.3</a></li></ul>
