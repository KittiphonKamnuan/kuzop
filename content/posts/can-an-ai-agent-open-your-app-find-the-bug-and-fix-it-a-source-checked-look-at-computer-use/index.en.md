+++
title = "Can an AI Agent Open Your App, Find the Bug, and Fix It? A Source-Checked Look at Computer Use"
description = "Who can drive browsers and desktops, how it works under the hood, what the benchmarks say, where the risks are, and how to try it without betting your own machine"
date = 2026-12-20T17:34:13Z
updated = 2026-12-20T17:34:13Z
slug = "can-an-ai-agent-open-your-app-find-the-bug-and-fix-it-a-source-checked-look-at-computer-use"

[taxonomies]
tags = []

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/can-an-ai-agent-open-your-app-find-the-bug-and-fix-it-a-source-checked-look-at-computer-use-56fee0bd7aa3"
post_id = "56fee0bd7aa3"
story_id = "56fee0bd7aa3"
twin_slug = "can-an-ai-agent-open-your-app-find-the-bug-and-fix-it-a-source-checked-look-at-computer-use"
twin_post_id = "d666ff014d69"
reading_minutes = 21
word_count = 4952
cover = "img/1_3R7VK3u6v5YHskhN2eiipw.png"
cover_width = 1454
cover_height = 1080
cover_alt = ""

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "before-you-read-on-where-these-numbers-come-from"
level = 3
text = "Before you read on: where these numbers come from"

[[extra.headings]]
id = "fact-checking-whats-going-around"
level = 3
text = "Fact-checking what’s going around"

[[extra.headings]]
id = "codex-cloud-gets-a-browser-and-a-desktop"
level = 3
text = "Codex Cloud gets a browser and a desktop"

[[extra.headings]]
id = "cursor-becomes-grok-build"
level = 3
text = "Cursor becomes Grok Build"

[[extra.headings]]
id = "three-github-repos-people-are-talking-about"
level = 3
text = "Three GitHub repos people are talking about"

[[extra.headings]]
id = "who-can-control-what-right-now"
level = 3
text = "Who can control what right now"

[[extra.headings]]
id = "under-the-hood-how-an-agent-sees-the-screen"
level = 3
text = "Under the hood: how an agent “sees” the screen"

[[extra.headings]]
id = "2-dom-accessibility-tree-refs"
level = 3
text = "2. DOM / accessibility tree + refs"

[[extra.headings]]
id = "3-playwright-cdp-webdriver-bidi-directly"
level = 3
text = "3. Playwright / CDP / WebDriver BiDi directly"

[[extra.headings]]
id = "4-mcp-server-or-cli-skill"
level = 3
text = "4. MCP server or CLI + skill"

[[extra.headings]]
id = "the-mcp-vs-cli-token-debate-and-why-the-old-numbers-mislead"
level = 3
text = "The MCP vs. CLI token debate, and why the old numbers mislead"

[[extra.headings]]
id = "what-its-actually-good-for-and-where-it-still-breaks"
level = 3
text = "What it’s actually good for, and where it still breaks"

[[extra.headings]]
id = "examples-with-evidence"
level = 3
text = "Examples with evidence"

[[extra.headings]]
id = "where-it-still-breaks"
level = 3
text = "Where it still breaks"

[[extra.headings]]
id = "what-the-benchmarks-tell-us-and-what-they-dont"
level = 3
text = "What the benchmarks tell us (and what they don’t)"

[[extra.headings]]
id = "speed-cost-and-captchas"
level = 3
text = "Speed, cost, and CAPTCHAs"

[[extra.headings]]
id = "the-thing-to-worry-about-most-security"
level = 3
text = "The thing to worry about most: security"

[[extra.headings]]
id = "how-each-vendor-guards-against-it"
level = 3
text = "How each vendor guards against it"

[[extra.headings]]
id = "try-it-today-an-agent-opens-your-app-finds-a-bug-fixes-it-and-proves-it"
level = 3
text = "Try it today: an agent opens your app, finds a bug, fixes it, and proves it"

[[extra.headings]]
id = "option-b-playwright-mcp"
level = 3
text = "Option B: Playwright MCP"

[[extra.headings]]
id = "option-c-codex-cloud"
level = 3
text = "Option C: Codex Cloud"

[[extra.headings]]
id = "option-d-desktop-apps"
level = 3
text = "Option D: Desktop apps"

[[extra.headings]]
id = "8-things-to-do-before-you-let-an-agent-click-on-its-own"
level = 3
text = "8 things to do before you let an agent click on its own"

[[extra.headings]]
id = "where-this-is-heading-in-2027"
level = 3
text = "Where this is heading in 2027"

[[extra.headings]]
id = "if-you-start-tomorrow-do-just-this"
level = 3
text = "If you start tomorrow, do just this"

[[extra.headings]]
id = "references"
level = 3
text = "References"

[[extra.headings]]
id = "official-sources"
level = 3
text = "Official sources"

[[extra.headings]]
id = "analysis-and-research"
level = 3
text = "Analysis and research"

[[extra.headings]]
id = "news"
level = 3
text = "News"

[[extra.images]]
id = "1*3R7VK3u6v5YHskhN2eiipw"
file = "1_3R7VK3u6v5YHskhN2eiipw.png"
src = "img/1_3R7VK3u6v5YHskhN2eiipw.png"
width = 1454
height = 1080
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*3R7VK3u6v5YHskhN2eiipw.png"

[[extra.images]]
id = "1*TV44uzJNyYKPr1CEiUmRag"
file = "1_TV44uzJNyYKPr1CEiUmRag.png"
src = "img/1_TV44uzJNyYKPr1CEiUmRag.png"
width = 1024
height = 725
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*TV44uzJNyYKPr1CEiUmRag.png"

[[extra.images]]
id = "1*yEwhF7wQSbj6Gt6_Z8N1YQ"
file = "1_yEwhF7wQSbj6Gt6_Z8N1YQ.png"
src = "img/1_yEwhF7wQSbj6Gt6_Z8N1YQ.png"
width = 1024
height = 757
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*yEwhF7wQSbj6Gt6_Z8N1YQ.png"

[[extra.images]]
id = "1*JPVjNp098uFg7oSVv8iWTg"
file = "1_JPVjNp098uFg7oSVv8iWTg.png"
src = "img/1_JPVjNp098uFg7oSVv8iWTg.png"
width = 1024
height = 763
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*JPVjNp098uFg7oSVv8iWTg.png"

[[extra.images]]
id = "1*CjHtpmYxw5S_KIBj87QLjw"
file = "1_CjHtpmYxw5S_KIBj87QLjw.png"
src = "img/1_CjHtpmYxw5S_KIBj87QLjw.png"
width = 1024
height = 664
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*CjHtpmYxw5S_KIBj87QLjw.png"

[[extra.images]]
id = "1*tigzaagXYh19rbf3LGldNw"
file = "1_tigzaagXYh19rbf3LGldNw.png"
src = "img/1_tigzaagXYh19rbf3LGldNw.png"
width = 1024
height = 700
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*tigzaagXYh19rbf3LGldNw.png"

[[extra.images]]
id = "1*OlrI4vVWEsGuYFiu82nNUg"
file = "1_OlrI4vVWEsGuYFiu82nNUg.png"
src = "img/1_OlrI4vVWEsGuYFiu82nNUg.png"
width = 1024
height = 609
alt = ""
original_url = "https://cdn-images-1.medium.com/max/1024/1*OlrI4vVWEsGuYFiu82nNUg.png"
+++

<figure><img src="img/1_3R7VK3u6v5YHskhN2eiipw.png" alt="" width="1454" height="1080"></figure><p>On November 30, 2026, two announcements landed on the same&nbsp;day.</p><p>The first came from OpenAI. The @OpenAIDevs account posted that Codex can now use a browser and a desktop inside Codex Cloud. You can ask it to build a feature, test it, or reproduce a bug on a cloud VM, then try the app yourself through a private preview link or connect over&nbsp;SSH.</p><p>The second came from grok.com. Cursor, which SpaceX had bought in mid-August, was merged with SpaceXSI’s coding products under a single name: <strong>Grok Build</strong>. The same announcement said Grok Build agents can drive desktop apps and check UI work, either on your machine or on cloud&nbsp;VMs.</p><p>Both stories point the same way. Coding agents no longer stop at writing code and waiting for you to hit run. They open the app, click around, look at the result, and send back screenshots or video as evidence. So the useful question for developers is no longer “can it do this?” It is “how well, for which jobs, and what do I need to lock down&nbsp;first?”</p><p>This piece is based on checking official docs, changelogs, GitHub repos, and SEC filings. Throughout, I say plainly which parts are confirmed at the source and which are only reported or&nbsp;opinion.</p><h3 id="the-short-version">The short&nbsp;version</h3><ul><li><strong>Codex Cloud now has Browser Use and Computer Use.</strong> Since November 30, 2026 you get a private preview link and SSH, but OpenAI’s own docs say it is not available in every cloud task&nbsp;yet.</li><li><strong>Cursor really did become Grok Build.</strong> SpaceX closed the deal on August 14, 2026 according to its 8-K. The rename came later, on November 30, 2026, not at the time of the acquisition.</li><li><strong>The technique is moving from “look at screenshots” to “read the accessibility tree.”</strong> It is faster, more stable, and needs no pixel guessing. Vision is still needed for canvas, games, and apps with no tree to&nbsp;read.</li><li><strong>Short tasks work well. Long tasks still fail a lot.</strong> On OSWorld 2.0, where tasks average about 1.6 hours of human time, the best model completes only&nbsp;20.6%.</li><li><strong>Nobody has solved prompt injection.</strong> OpenAI itself says it probably never will be fully solved. What actually helps is a sandbox, test accounts, a domain allowlist, and human review before&nbsp;merge.</li></ul><h3 id="before-you-read-on-where-these-numbers-come-from">Before you read on: where these numbers come&nbsp;from</h3><p>This space moves fast. Much of the information is only one to three weeks old, and Codex Cloud and the Grok Build Agents Window are still in beta, so docs can change at any time. I use three levels of confidence:</p><ul><li><strong>Confirmed</strong> means it comes straight from official docs, a company announcement, a repo, or an SEC&nbsp;filing.</li><li><strong>Reported</strong> means it comes from media or analysis that read the original source, or from user&nbsp;reports.</li><li><strong>Opinion or prediction</strong> is labeled as&nbsp;such.</li></ul><p>One more caveat: <strong>many of the benchmark and security numbers are reported by the vendors themselves, from their own internal tests</strong>, not from independent testing. I flag this every time it comes up. GitHub star counts also change quickly and differ between sites, so if you quote one, check GitHub yourself on the day you use&nbsp;it.</p><h3 id="fact-checking-whats-going-around">Fact-checking what’s going&nbsp;around</h3><h3 id="codex-cloud-gets-a-browser-and-a-desktop">Codex Cloud gets a browser and a&nbsp;desktop</h3><p>This is mostly correct. The only fix is the date: the announcement came on November 30, 2026, not in early December as some retellings say.</p><ul><li><strong>Browser and desktop on a cloud VM (confirmed).</strong> The @OpenAIDevs post says you can use it to build and test features or reproduce bugs. It is available to Plus, Pro, and Business&nbsp;users.</li><li><strong>Two separate tools (confirmed).</strong> OpenAI’s docs split Browser Use, for opening URLs, working with pages, and checking results, from Computer Use, for controlling other apps on the cloud machine. Both run in the cloud, and you don’t need to install Playwright yourself.</li><li><strong>Three ways to see and reach the app (confirmed; UI details reported).</strong> A Desktop view where you can watch the VM screen and hit Take over, HTTP Previews with a private HTTPS link, and SSH set up through the desktop&nbsp;app.</li><li><strong>Not in every task (confirmed).</strong> The limitations section of OpenAI’s Cloud environments docs says Browser Use and Computer Use aren’t available in every cloud task, and that access to the Desktop viewer depends on app version and workspace.</li><li><strong>Keeps working after you close your laptop (reported).</strong> Several outlets say so, but it isn’t stated directly in the official&nbsp;docs.</li><li><strong>Less VM memory on Plus (reported, unconfirmed).</strong> There are reports that Plus tasks get half the VM memory of Pro and Business, but I couldn’t find a primary source for&nbsp;it.</li></ul><p>OpenAI has also kept shipping Codex Cloud updates since DevDay 2026, including short-lived credentials via OIDC, TCP over Tailscale for database access, GitHub Enterprise Cloud and GitLab support, and HIPAA eligibility. In Enterprise workspaces, both Browser Use and Computer Use fall under the organization’s Global Agent Security&nbsp;rules.</p><h3 id="cursor-becomes-grok-build">Cursor becomes Grok&nbsp;Build</h3><p>This is probably the claim people doubt most. The answer: <strong>it’s true, and both steps are confirmed by primary sources</strong>. You just need the timeline&nbsp;right.</p><ul><li><strong>The acquisition (confirmed by SEC filing).</strong> SpaceX’s 8-K says the merger became effective on August 14, 2026. Cursor shares were converted into 389,289,254 SpaceX Class A shares, based on an implied Cursor equity value of $60.0 billion, and Cursor continues as a wholly owned subsidiary. The merger agreement was signed on June 16,&nbsp;2026.</li><li><strong>$60 billion is not the accounting number.</strong> A later financial report filed with the SEC puts the GAAP purchase consideration at $42.5 billion. If you quote the deal value, say which figure you&nbsp;mean.</li><li><strong>The rename (confirmed by company announcement).</strong> The grok.com announcement on November 30, 2026 says the Cursor desktop app becomes the Grok Build desktop app, and the Grok Build TUI is the terminal tool that runs Cursor’s agent&nbsp;harness.</li><li><strong>Computer use comes with it (confirmed by company announcement).</strong> Agents can drive desktop apps and check UI work on your machine or on cloud&nbsp;VMs.</li><li><strong>What Cursor users need to know.</strong> If you tag @Cursor in Slack, GitHub, Linear, or Jira, switch to @Build starting December 7. CLI and API automations keep working as written, and the rewritten Agents Window is still in open&nbsp;beta.</li></ul><h3 id="three-github-repos-people-are-talking-about">Three GitHub repos people are talking&nbsp;about</h3><p>All three repos are real and active (confirmed from the repos). The claim that they were “trending in November” is reported only, since I couldn’t find the GitHub Trending page for that&nbsp;period.</p><ul><li><strong>vercel-labs/agent-desktop</strong> is a Rust CLI and C library that lets agents read the accessibility tree of desktop apps on macOS, Windows, and Linux as JSON, with a ref for each element. No screenshots, and no model inside. v1.0.2 shipped around the end of October&nbsp;2026.</li><li><strong>vercel-labs/agent-browser</strong> is a native Rust CLI that lets agents open pages, read them as an accessibility tree, and act on elements from the shell. It supports CDP, Firefox via WebDriver BiDi, and has an MCP&nbsp;mode.</li><li><strong>pingdotgg/t3code</strong> doesn’t control a browser itself. It is one interface for running several agents, such as Claude Code, Codex, Antigravity, and Copilot, from a computer or a phone. Still pre-1.0 (v0.1.x), MIT licensed.</li></ul><h3 id="who-can-control-what-right-now">Who can control what right&nbsp;now</h3><p>Medium can’t render tables, so here is the landscape tool by tool, covering what it controls, where it runs, how to get it, and how mature it is. (The image below this section has it as a&nbsp;table.)</p><ul><li><strong>OpenAI Codex (Cloud).</strong> Controls a browser and other apps inside a VM, with a preview link and SSH. Runs on OpenAI’s cloud VMs. Available on Plus (reported at $20/month), Pro, and Business; Enterprise goes through Global Agent Security. Very new and not in every task&nbsp;yet.</li><li><strong>OpenAI Codex (desktop app).</strong> Uses Computer Use with the built-in browser and Chrome on your machine, invoked with @Browser. Available with ChatGPT&nbsp;plans.</li><li><strong>Claude Code / Claude computer use.</strong> Controls the real screen, mouse, and keyboard. For web tasks it prefers Claude in Chrome. Runs locally (macOS and Windows through Claude Desktop; the CLI is macOS only), and there’s a computer use tool in the API. Available on Pro, Max, and Ultra, but not through Bedrock or Vertex. Still a research preview since its March 23, 2026 announcement, with a background mode since September 2026.</li><li><strong>Claude in Chrome.</strong> Controls the user’s Chrome through an extension. Reportedly available on all paid plans since August 26,&nbsp;2026.</li><li><strong>Google Antigravity.</strong> Has a Browser Subagent and built-in browser use that can test localhost. Computer use for macOS apps is in the Insiders build (reported), and the Gemini API docs say the Antigravity agent in the API doesn’t support computer use yet (confirmed). The Pro plan is around $20/month, and users have complained about&nbsp;quotas.</li><li><strong>Devin (Cognition).</strong> Got a full Linux desktop with Devin 2.2 (February 24, 2026) and a Windows VM on May 21, 2026. Runs on Cognition’s cloud, with Devin Desktop (formerly Windsurf) for local work. Sends back test videos. In production use, but tests only one flow per&nbsp;PR.</li><li><strong>Grok Build (formerly Cursor).</strong> Computer use on your machine and on cloud VMs, plus agents over SSH. The Agents Window is in open&nbsp;beta.</li><li><strong>GitHub Copilot coding agent.</strong> Has Playwright MCP on by default, uses it to run the app and attach screenshots to the PR. Runs in a GitHub Actions sandbox (reportedly limited to localhost). Generally available.</li><li><strong>Playwright MCP / Playwright CLI.</strong> Free. Controls a browser through accessibility snapshots and screenshots, locally or in CI. The most mature option in this&nbsp;group.</li><li><strong>agent-browser / agent-desktop.</strong> Free (Apache-2.0). The first controls a browser, the second controls desktop apps through accessibility APIs. New but growing&nbsp;fast.</li></ul><figure><img src="img/1_TV44uzJNyYKPr1CEiUmRag.png" alt="" width="1024" height="725"></figure><p>A simple way to read this: if you want the agent to keep working after you close your laptop, fully separated from your machine, look at Codex Cloud, Devin, or Grok Build on cloud VMs. If you want it to drive apps on your own computer, Claude Code and Claude Desktop are the most complete, and also the riskiest, because they work on a real desktop that holds your files and accounts. If your team doesn’t want to commit to one vendor, Playwright CLI/MCP or agent-browser work with any&nbsp;agent.</p><h3 id="under-the-hood-how-an-agent-sees-the-screen">Under the hood: how an agent “sees” the&nbsp;screen</h3><p>Every tool above has to solve the same problem: how does a language model know what’s on screen, and how does it act on it? There are four main approaches, each with trade-offs.</p><figure><img src="img/1_yEwhF7wQSbj6Gt6_Z8N1YQ.png" alt="" width="1024" height="757"></figure><ol><li>Screenshot +&nbsp;vision</li></ol><p>Send the model a screenshot, and it replies with coordinates to click or type at. Claude computer use, OpenAI’s CUA, Gemini Computer Use, and Devin’s desktop work this&nbsp;way.</p><ul><li><strong>Pros:</strong> works with any app, including canvas, games, and legacy apps with no structure to&nbsp;read.</li><li><strong>Cons:</strong> slow and expensive because every step sends an image, clicks can miss, and it opens the door to prompt injection hidden in&nbsp;images.</li></ul><h3 id="2-dom-accessibility-tree-refs">2. DOM / accessibility tree +&nbsp;refs</h3><p>Instead of looking at pixels, read the screen’s structure: each element’s role, name, and state as YAML or JSON with a ref, then act through that ref. Playwright MCP (snapshot mode), agent-browser, and agent-desktop work this&nbsp;way.</p><ul><li><strong>Pros:</strong> no pixel guessing, more consistent results, and agent-desktop runs headless by default so it doesn’t take over your&nbsp;mouse.</li><li><strong>Cons:</strong> apps without an accessibility tree are invisible, buttons without accessible names all look the same, and Electron apps tend to have huge&nbsp;trees.</li></ul><h3 id="3-playwright-cdp-webdriver-bidi-directly">3. Playwright / CDP / WebDriver BiDi&nbsp;directly</h3><p>Let the agent write or run automation code itself. It’s fast, repeatable, and turns into a test right away. But you need to know the selectors, and when the UI changes the test breaks, the same old problem anyone writing E2E tests knows&nbsp;well.</p><h3 id="4-mcp-server-or-cli-skill">4. MCP server or CLI +&nbsp;skill</h3><p>This isn’t a way of seeing the screen; it’s how the browser is handed to the agent. Expose it as an MCP tool, which works with any host, or let the agent call it from the shell, which avoids loading a large tool schema into context. This is also where a lot of outdated information is circulating.</p><h3 id="the-mcp-vs-cli-token-debate-and-why-the-old-numbers-mislead">The MCP vs. CLI token debate, and why the old numbers&nbsp;mislead</h3><p>The most-cited figure is that the same task used about 114,000 tokens through MCP versus about 27,000 through the CLI, roughly a 4x difference. Playwright MCP’s own README recommends the CLI for coding agents. (All of this is reported.)</p><p>That data is getting stale. Re-tests in 2026 (reported) found&nbsp;that:</p><ul><li>From Playwright MCP 0.0.69 on, the navigate response no longer returns the whole page. Measuring MCP 0.0.85 against CLI 0.1.24, the difference was 25 tokens or less per&nbsp;step.</li><li>The real remaining gap is MCP’s tool schema, about 4,400 tokens attached to every&nbsp;request.</li><li>Slack Engineering measured over 200 runs and found that on long flows the CLI used about 6M tokens versus about 3.8M for MCP, because the CLI needed more tool calls. Ranger’s tests also found MCP finished about twice as&nbsp;fast.</li></ul><figure><img src="img/1_JPVjNp098uFg7oSVv8iWTg.png" alt="" width="1024" height="763"></figure><p>My take: don’t pick a tool based on the outdated “4x” number. For short tasks in a coding agent that already has a shell, use the CLI or agent-browser. For long multi-step exploration, MCP may be the better deal. For desktop apps, try the accessibility tree first (for example with agent-desktop) and fall back to vision only when there’s really no tree to read. This matches Claude Code’s docs, which order tools as connector first, then shell, then browser, with computer use last because it’s the broadest and slowest option (reported).</p><h3 id="what-its-actually-good-for-and-where-it-still-breaks">What it’s actually good for, and where it still&nbsp;breaks</h3><h3 id="examples-with-evidence">Examples with&nbsp;evidence</h3><ul><li><strong>UI verification with evidence in the PR (confirmed, GitHub Blog).</strong> GitHub suggests having Copilot coding agent use Playwright MCP to run your app in a browser and attach screenshots to the pull request, so reviewers can see the result before checking out the&nbsp;branch.</li><li><strong>Agentic UI debugging (confirmed, GitHub Blog).</strong> In the OctoArcade case study, Copilot agent mode used Playwright MCP to find why the navigation header overlapped the game content, then fixed it across the&nbsp;app.</li><li><strong>E2E tests for desktop apps (confirmed, Cognition).</strong> After opening a PR, Devin 2.2 offers to test on its own desktop and sends back screen recordings. On the Windows VM it can do QA for&nbsp;.NET&nbsp;apps.</li><li><strong>Migration with a recorded check (reported).</strong> Devin reportedly migrated Cognition’s marketing site from Astro to Next.js and recorded video of the verification.</li><li><strong>Exploratory bug reproduction (reported).</strong> Codex Cloud is pitched for jobs like “turn on email reminders, reload, see if the setting stuck,” which fit Browser Use better than writing a Playwright suite from&nbsp;scratch.</li><li><strong>Jobs with no API.</strong> agent-desktop can read Finder, Slack, or Visual Studio through the accessibility tree, and Anthropic positions Claude computer use for cases where there’s no connector to use (confirmed).</li></ul><h3 id="where-it-still-breaks">Where it still&nbsp;breaks</h3><ul><li>Devin tests only one flow per PR, so it doesn’t catch regressions elsewhere. You still need CI (reported).</li><li>Within a day of launch, one user reported that the Codex Cloud browser couldn’t validate a URL and abandoned the task (a single user’s experience).</li><li>Buttons without accessible names all look alike in a snapshot, so tree-reading agents can’t tell them apart (reported).</li><li>Playwright MCP in Copilot can’t open a browser if the machine has no Chrome, and the agent sometimes doesn’t do exactly what it was asked (reported).</li></ul><h3 id="what-the-benchmarks-tell-us-and-what-they-dont">What the benchmarks tell us (and what they&nbsp;don’t)</h3><p>OSWorld is the most widely used benchmark for desktop agents, but there are now several versions and leaderboards, so read the numbers carefully.</p><figure><img src="img/1_CjHtpmYxw5S_KIBj87QLjw.png" alt="" width="1024" height="664"></figure><p><strong>Original OSWorld.</strong> The paper measured a human baseline of 72.36%; in 2024 the best model reached only 12.24% (paper figures, read via secondary sources).</p><ul><li><strong>OSWorld-Verified.</strong> The top entry on the official board is Intelligence-Indeed Agent at 90.19% (run on July 25, 2026). The highest vendor-reported model numbers are Claude Fable 5 at 85.0% and GPT-5.4 at 75% in March 2026 (reported; model numbers are self-reported by the vendors). Note that Verified runs at step budgets of 15, 50, or 100, and the same agent can gain 5 to 10 points with a larger&nbsp;budget.</li><li><strong>OSWorld 2.0 (June 2026).</strong> 108 long tasks across seven professions, with a median of about 1.6 hours of human time per task and 69.6% of tasks taking over an hour. The official OSWorld 2.0 site (XLANG Lab, HKU) says that at 500 steps Claude Opus 4.8 did best but completed only 20.6% of tasks, with a partial score of 54.8%. GPT-5.5 was around 14% (confirmed).</li><li><strong>Conflicting numbers.</strong> Other sources report higher OSWorld 2.0 scores, such as 31.43% (Claude Opus 5 on release v2026.08.08), and another says the best is 44%. The likely cause is different releases of the test suite. These haven’t been reconciled yet.</li></ul><p>In plain terms: short desktop tasks are effectively “solved” at the benchmark level, but long multi-step tasks still fail more than half the time. That matches real use. Agents handle a single flow well, but they’re not ready to replace a full regression suite.</p><h3 id="speed-cost-and-captchas">Speed, cost, and&nbsp;CAPTCHAs</h3><ul><li><strong>Speed.</strong> The vision approach captures a screenshot at every step, so it’s inherently slower than the accessibility-tree approach. Devin reportedly sees the screen at only 1024x768.</li><li><strong>Cost.</strong> It depends more on how many rounds the agent needs than on the price per call. The Slack example above shows that a tool that looks cheaper per step can cost more across a whole&nbsp;flow.</li><li><strong>CAPTCHAs.</strong> The Gemini computer use docs say the model must never try to solve or bypass a CAPTCHA, and OpenAI Operator hands control back to the user when it hits one (reported). Yet SPLX showed it could trick ChatGPT agent into solving reCAPTCHA V2 Enterprise by telling it the CAPTCHA was fake (reported by SecurityWeek). The takeaway for developers: <strong>don’t design E2E flows that have to pass a real CAPTCHA</strong>. Disable it or use test keys in your test environment.</li></ul><h3 id="the-thing-to-worry-about-most-security">The thing to worry about most:&nbsp;security</h3><p>Once an agent can open web pages, every bit of text on those pages becomes something the model reads. If a page hides instructions, the model may follow them. That’s prompt injection, and nobody has fully solved&nbsp;it.</p><figure><img src="img/1_tigzaagXYh19rbf3LGldNw.png" alt="" width="1024" height="700"></figure><p>What researchers and vendors warn&nbsp;about</p><ul><li><strong>The vendors admit it (confirmed).</strong> In a December 2025 post on hardening ChatGPT Atlas, OpenAI compared prompt injection to scams and social engineering on the web and wrote that it is “unlikely to ever be fully ‘solved’”.</li><li><strong>Adaptive attacks still succeed often (preprint).</strong> A meta-analysis of 78 studies found that when attackers adapt to the defense, success rates against the latest defenses exceed&nbsp;85%.</li><li><strong>Bypassing the same-origin policy (research).</strong> Researchers at the University of Washington showed how a malicious site could combine prompt injection with a browser agent’s cross-origin access to pull data from other&nbsp;sites.</li><li><strong>Attacks on agents in CI (reported, not checked against the original advisories).</strong> In April 2026, crafted comments, PR titles, and issues reportedly hijacked Claude Code, Gemini CLI, and Copilot agents running in GitHub Actions, and Orca Security disclosed a technique that made Copilot coding agent leak its GITHUB_TOKEN.</li><li><strong>A desktop agent holds your whole account.</strong> One analysis concludes that an agent with agent-desktop plus shell access effectively holds your user account (reported), and agent-desktop’s own FAQ warns that snapshots, the clipboard, and screenshots may contain personal data (confirmed).</li></ul><h3 id="how-each-vendor-guards-against-it">How each vendor guards against&nbsp;it</h3><ul><li><strong>Codex Cloud</strong> has Agent Security settings that control which sites the agent can reach, preview links only you can access, short-lived credentials via OIDC, and in Enterprise the Global Agent Security rules with a requirements.toml file (confirmed by docs and official posts). One reported caveat: disabling SSH may not cut connections that are already&nbsp;open.</li><li><strong>Claude in Chrome / computer use</strong> uses RL training, classifiers that check both incoming content and every action, fine-grained permissions, and a site blocklist. Anthropic reports the attack success rate dropped from 23.6% to 11.2% in August 2025 and is now below 0.08% with Claude Opus 4.8, while stressing that the risk is not zero (<strong>all of these numbers come from Anthropic’s internal testing</strong>).</li><li><strong>Antigravity</strong> lets the user choose what to log in to, and downloads pause for approval (reported).</li><li><strong>Copilot coding agent</strong> limits Playwright to localhost or 127.0.0.1 inside the agent’s environment (reported).</li><li><strong>agent-desktop</strong> requires the Accessibility permission on macOS, and TMPDIR must belong to the user with mode&nbsp;0700.</li><li><strong>Playwright MCP</strong> has a tool called browser_run_code_unsafe that is described as equivalent to RCE. Don’t enable it unless you need it (reported).</li></ul><p>Read these numbers with care. A figure as low as 0.08% comes from a test set the vendor built itself, while independent research using adaptive attacks gets much worse results. <strong>What you can actually rely on is system design</strong>: run in a sandbox, keep real credentials off the machine, restrict egress, and have a human review before merge. Don’t count on the model not being&nbsp;fooled.</p><h3 id="try-it-today-an-agent-opens-your-app-finds-a-bug-fixes-it-and-proves-it">Try it today: an agent opens your app, finds a bug, fixes it, and proves&nbsp;it</h3><p>This example uses a simple made-up bug: a Next.js todo app on localhost:3000 where checking "Email reminders" on the Settings page and reloading loses the setting. We'll have the agent find the bug, fix it, and leave a test&nbsp;behind.</p><figure><img src="img/1_OlrI4vVWEsGuYFiu82nNUg.png" alt="" width="1024" height="609"></figure><p>Option A: Local, with agent-browser</p><p>Works with Claude Code, Codex CLI, Grok Build, Copilot, or Gemini CLI. Install it like&nbsp;this:</p><pre>npm install -g agent-browser<br>agent-browser install                      # installs Chromium<br>npx skills add vercel-labs/agent-browser   # installs the skill for your agent<br>npm run dev                                # runs the app on localhost:3000</pre><p>Then give your agent a prompt along these&nbsp;lines:</p><blockquote><em>Use agent-browser to open </em><a href="http://localhost:3000/settings,"><em>http://localhost:3000/settings,</em></a><em> check “Email reminders”, then reload. Use agent-browser snapshot to see whether the setting persisted. If the bug reproduces, find the cause in the code, fix it, then repeat the same steps to confirm. Then write a Playwright test in tests/settings.spec.ts that catches this bug, and attach agent-browser screenshot — annotate from before and after the&nbsp;fix.</em></blockquote><p>The main commands the agent will call are open, snapshot (returns the accessibility tree with refs), click @ref, fill, and screenshot --annotate, per the agent-browser README.</p><h3 id="option-b-playwright-mcp">Option B: Playwright MCP</h3><p>Add @playwright/mcp as an MCP server in Claude Code or Copilot in VS Code, then use the same prompt. One reported gotcha: screenshots are saved to a&nbsp;.playwright-mcp folder inside the repo, and the agent may commit them by accident. Add that folder to&nbsp;.gitignore up&nbsp;front.</p><h3 id="option-c-codex-cloud">Option C: Codex&nbsp;Cloud</h3><p>Start a new task, choose Work in → Cloud, and pick an environment linked to your repo or the Default environment. Tell Codex to start the server and say which port it uses. Then watch it work in the Desktop panel, open the HTTP Preview to try it yourself, or SSH in to look at the code. Keep in mind the feature may not be enabled for your task or workspace yet.</p><h3 id="option-d-desktop-apps">Option D: Desktop&nbsp;apps</h3><pre>npm install -g agent-desktop<br>agent-desktop permissions --guide               # macOS<br>agent-desktop snapshot --app "YourApp" -i --compact</pre><p>Look at the snapshot first to see whether your app exposes a readable accessibility tree. If your buttons have no names, the agent will be as lost as you would&nbsp;be.</p><h3 id="8-things-to-do-before-you-let-an-agent-click-on-its-own">8 things to do before you let an agent click on its&nbsp;own</h3><ul><li><strong>Isolate the environment.</strong> Use a separate VM, container, or browser profile with test accounts and synthetic data. Never a copy of production.</li><li><strong>Handle credentials carefully.</strong> Use short-lived tokens such as OIDC, and never let the agent type passwords, 2FA codes, or card numbers&nbsp;itself.</li><li><strong>Set an egress allowlist.</strong> Allow only your app’s domains and package registries.</li><li><strong>Keep a human in the loop.</strong> Require approval before irreversible actions, and review the preview and the diff before every&nbsp;merge.</li><li><strong>Turn what the agent finds into tests.</strong> Every bug the agent finds should end as a Playwright test that runs in CI, because computer use itself isn’t deterministic.</li><li><strong>Set a budget.</strong> Cap steps and tokens per task, since long tasks tend to both fail and burn&nbsp;money.</li><li><strong>Make your app agent-friendly.</strong> Give every button an accessible name. It helps screen reader users and tree-reading agents&nbsp;alike.</li><li><strong>Be careful with outside input in CI.</strong> Don’t let an agent holding a repo-write token read issues or comments from outsiders without filtering.</li></ul><h3 id="where-this-is-heading-in-2027">Where this is heading in&nbsp;2027</h3><ul><li><strong>From pixels to structure.</strong> The agent-desktop launch has been described as the clearest public signal yet that desktop computer use is shifting from vision plus a synthetic mouse to a structured accessibility tree (reported). I expect the main tools to go hybrid: read the tree first, use vision when needed (opinion).</li><li><strong>Agents with their own cloud computers.</strong> OpenAI, Cognition, and SpaceXSI are all moving toward per-task VMs that keep working after you close your laptop (this is where their current products already are), and Google is preparing Computer Use for macOS apps in Antigravity (reported).</li><li><strong>Analyst numbers (predictions).</strong> Gartner (press release, May 20, 2026) predicts that by 2027 over 65% of engineering teams using agentic coding will treat IDEs as optional, shifting control, governance, and validation to automated platforms. IDC FutureScape 2026 predicts that by 2027 agent use among G2000 companies will grow 10x and token or call loads&nbsp;1,000x.</li><li><strong>New benchmarks.</strong> With OSWorld-Verified saturated, the field is moving to OSWorld 2.0 and longer tasks (reported).</li><li><strong>Security will decide whether companies adopt it.</strong> Since vendors admit prompt injection won’t go away, expect more organization-level permission models like Codex’s requirements.toml and more information-flow control for browser agents. On the research side, work like SPIDES and cellmate is already out (opinion).</li><li><strong>Don’t treat scenarios as facts.</strong> Forecasts like AI 2027, which predicted a “superhuman coder” in early 2027, are scenarios, and the authors have already pushed their median&nbsp;back.</li></ul><h3 id="if-you-start-tomorrow-do-just-this">If you start tomorrow, do just&nbsp;this</h3><p>Boiled down to what you can act on right&nbsp;away:</p><ul><li><strong>Start with small jobs that are easy to verify.</strong> Reproduce one bug, or smoke-test one page on localhost. Don’t start with a long flow that logs into several&nbsp;systems.</li><li><strong>Use computer use to explore and prove, then turn the result into a test.</strong> Let the agent find the bug and show evidence, but what lives in CI should be a Playwright test that gives the same result every&nbsp;run.</li><li><strong>Prefer the accessibility tree over vision.</strong> Try agent-browser or Playwright CLI/MCP for the web and agent-desktop for desktop apps. Use screenshots only when nothing else&nbsp;works.</li><li><strong>Run it where breakage doesn’t hurt.</strong> A VM or container with test accounts, no production credentials, and limited domain&nbsp;access.</li><li><strong>Re-check the docs before you commit.</strong> Most features in this article are only weeks old, and many are still in beta or research&nbsp;preview.</li></ul><p>Have you tried any of these? How did it go? Did the agent actually find the bug, or where did it get stuck? Tell me in the comments. I’d especially like to hear from anyone who used Codex Cloud or Grok Build in their first week on a real&nbsp;project.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li>OpenAI Developers (@OpenAIDevs), post announcing browser and desktop in Codex Cloud, Nov 30, 2026: <a href="https://x.com/OpenAIDevs/status/2127535412822659537">x.com/OpenAIDevs</a></li><li>OpenAI, Codex docs: Browser: <a href="https://developers.openai.com/codex/app/browser">developers.openai.com/codex/app/browser</a></li><li>OpenAI Developer Community, ICYMI: Codex Cloud gets a browser and desktop: <a href="https://community.openai.com/t/icymi-codex-cloud-gets-a-browser-and-desktop/1423525">community.openai.com</a></li><li>OpenAI, Continuously hardening ChatGPT Atlas against prompt injection, Dec 2025: <a href="https://openai.com/index/hardening-atlas-against-prompt-injection/">openai.com</a></li><li>SpaceX, Form 8-K filed with the SEC, Aug 14, 2026:&nbsp;<a href="https://www.sec.gov/Archives/edgar/data/0001181412/000162828026056945/spcx-20260814.htm">sec.gov</a></li><li>SpaceX, financial report filed with the SEC (GAAP purchase consideration): <a href="https://www.sec.gov/Archives/edgar/data/0001181412/000162828026066482/spaceexplorationtechnologi.htm">sec.gov</a></li><li>grok.com, Cursor is now Grok Build, Nov 30, 2026: <a href="https://grok.com/news/cursor-is-now-grok-build">grok.com/news/cursor-is-now-grok-build</a></li><li>vercel-labs/agent-desktop (GitHub): <a href="https://github.com/vercel-labs/agent-desktop">github.com/vercel-labs/agent-desktop</a></li><li>vercel-labs/agent-desktop FAQ: <a href="https://github.com/vercel-labs/agent-desktop/blob/main/docs/faq.md">github.com/vercel-labs/agent-desktop/blob/main/docs/faq.md</a></li><li>vercel-labs/agent-browser (GitHub): <a href="https://github.com/vercel-labs/agent-browser">github.com/vercel-labs/agent-browser</a></li><li>vercel-labs/agent-browser README: <a href="https://github.com/vercel-labs/agent-browser/blob/main/README.md">github.com/vercel-labs/agent-browser/blob/main/README.md</a></li><li>pingdotgg/t3code releases (GitHub): <a href="https://github.com/pingdotgg/t3code/releases">github.com/pingdotgg/t3code/releases</a></li><li>Claude Code Docs, Computer use: <a href="https://code.claude.com/docs/en/computer-use">code.claude.com/docs/en/computer-use</a></li><li>Claude, Dispatch and computer use: <a href="https://claude.com/resources/articles/dispatch-and-computer-use">claude.com/resources/articles/dispatch-and-computer-use</a></li><li>Claude Help Center, Use Claude in Chrome safely: <a href="https://support.claude.com/en/articles/12902428-use-claude-in-chrome-safely">support.claude.com</a></li><li>Claude Blog, Claude for Chrome: <a href="https://claude.com/blog/claude-for-chrome">claude.com/blog/claude-for-chrome</a></li><li>Google AI for Developers, Gemini API: Antigravity agent: <a href="https://ai.google.dev/gemini-api/docs/antigravity-agent">ai.google.dev/gemini-api/docs/antigravity-agent</a></li><li>Cognition, Introducing Devin 2.2, Feb 24, 2026: <a href="https://cognition.com/blog/introducing-devin-2-2">cognition.com/blog/introducing-devin-2–2</a></li><li>Cognition (@cognition), post announcing Devin’s Windows VM: <a href="https://x.com/cognition/status/2057496130225668360">x.com/cognition</a></li><li>GitHub Blog, 5 ways to integrate GitHub Copilot coding agent into your workflow: <a href="https://blog.github.com/ai-and-ml/github-copilot/5-ways-to-integrate-github-copilot-coding-agent-into-your-workflow/">blog.github.com</a></li><li>GitHub Blog, Debugging UI with AI: GitHub Copilot agent mode meets MCP servers: <a href="https://blog.github.com/ai-and-ml/github-copilot/debugging-ui-with-ai-github-copilot-agent-mode-meets-mcp-servers/">blog.github.com</a></li></ul><h3 id="analysis-and-research">Analysis and&nbsp;research</h3><ul><li>Roesner &amp; Kohlbrenner (University of Washington), browser agents and the same-origin policy, ICLR 2026 Workshop: <a href="https://homes.cs.washington.edu/~franzi/pdf/roesner_kohlbrenner_2026_agentic_sop.pdf">homes.cs.washington.edu</a></li><li>Prompt Injection Attacks on Agentic Coding Assistants: A Systematic Analysis (preprint): <a href="https://www.researchgate.net/publication/400083700_Prompt_Injection_Attacks_on_Agentic_Coding_Assistants_A_Systematic_Analysis_of_Vulnerabilities_in_Skills_Tools_and_Protocol_Ecosystems">researchgate.net</a></li><li>arXiv 2610.24277 (cited in the 2027 section on browser-agent security research): <a href="https://arxiv.org/pdf/2610.24277">arxiv.org</a></li><li>Playwright MCP vs CLI: token cost per step is now the same (DEV):&nbsp;<a href="https://dev.to/garyparker/playwright-mcp-vs-cli-token-cost-per-step-is-now-the-same-1kj7">dev.to</a></li><li>Octomind, Playwright MCP vs CLI: <a href="https://octomind.run/blog/playwright-mcp-vs-cli">octomind.run</a></li><li>Ranger, The hidden cost of fewer tokens: <a href="https://outpost.ranger.net/post/the-hidden-cost-of-fewer-tokens/">outpost.ranger.net</a></li><li>TestCollab, Playwright CLI: <a href="https://testcollab.com/blog/playwright-cli">testcollab.com</a></li><li>Bug0, Playwright CLI vs Playwright MCP (2026):&nbsp;<a href="https://bug0.com/blog/playwright-cli-vs-playwright-mcp-ai-browser-testing-2026">bug0.com</a></li><li>TestingBot, Set up Playwright MCP: <a href="https://testingbot.com/resources/courses/ai-test-automation/set-up-playwright-mcp">testingbot.com</a></li><li>Vercel agent-desktop: computer use for coding agents through the accessibility tree (DEV):&nbsp;<a href="https://dev.to/piekwerk/vercel-agent-desktop-computer-use-for-coding-agents-through-the-accessibility-tree-5fap">dev.to</a></li><li>Vercel agent-desktop ships computer use via UIA trees, not pixels (DEV):&nbsp;<a href="https://dev.to/madnessbrains_i/vercel-agent-desktop-ships-computer-use-via-uia-trees-not-pixels-21k9">dev.to</a></li><li>Denker, Claude computer use alternatives: <a href="https://www.denker.ai/blog/claude-computer-use-alternatives">denker.ai</a></li><li>Streaver, Devin AI review: <a href="https://streaver.com/insights/blogs/devin-ai-review">streaver.com</a></li><li>The Backend Tech Lead, Your AI coding agent is your new attack surface (Substack): <a href="https://thebackendtechlead.substack.com/p/your-ai-coding-agent-is-your-new">thebackendtechlead.substack.com</a></li><li>Best AI Agent Tools, Browser automation for coding agents: <a href="https://bestaiagenttools.com/browser-automation-for-coding-agents/">bestaiagenttools.com</a></li><li>Benchmarking Agents, OSWorld: <a href="https://benchmarkingagents.com/osworld/">benchmarkingagents.com</a></li><li>LLM Learner, OSWorld-Verified rankings: <a href="https://llmlearner.com/rankings/osworld-verified">llmlearner.com</a></li><li>Agents Directory, OSWorld benchmarks: <a href="https://agentsdirectory.dev/benchmarks/osworld/">agentsdirectory.dev</a></li><li>Decode the Future, AI agent benchmarks 2026: <a href="https://decodethefuture.org/en/ai-agent-benchmarks-2026/">decodethefuture.org</a></li><li>AI 2027 (scenario): <a href="https://ai-2027.com/">ai-2027.com</a></li></ul><h3 id="news">News</h3><ul><li>DEV, OpenAI rebuilt Codex Cloud: your coding agent now has its own browser and desktop:&nbsp;<a href="https://dev.to/paullovelace/openai-rebuilt-codex-cloud-your-coding-agent-now-has-its-own-browser-and-desktop-107l">dev.to</a></li><li>enjoy.dev, Codex Cloud browser and SSH: <a href="https://enjoy.dev/blog/codex-cloud-browser-ssh/">enjoy.dev</a></li><li>DataNorth, Codex Cloud browser and desktop use: <a href="https://datanorth.ai/news/codex-cloud-browser-desktop-use">datanorth.ai</a></li><li>i10x, Codex Cloud browser and desktop computer use: what teams should check:&nbsp;<a href="https://i10x.ai/news/codex-cloud-browser-desktop-computer-use-what-teams-should-check">i10x.ai</a></li><li>wpnews, Codex gains browser and desktop control: <a href="https://wpnews.pro/news/codex-gains-browser-and-desktop-control-letting-it-build-and-test-web-apps">wpnews.pro</a></li><li>TestingCatalog, Cursor becomes Grok Build with a rewritten Agents Window: <a href="https://www.testingcatalog.com/cursor-becomes-grok-build-with-a-rewritten-agents-window/">testingcatalog.com</a></li><li>GetAIBook, Cursor renamed Grok Build: <a href="https://getaibook.com/news/cursor-renamed-grok-build-desktop-agents-window-build-dec-7/">getaibook.com</a></li><li>TestingCatalog, Google prepares Computer Use for Antigravity on macOS: <a href="https://www.testingcatalog.com/google-prepares-computer-use-for-antigravity-on-macos/">testingcatalog.com</a></li><li>AlphaSignal, Cognition’s Devin gets a Windows PC: <a href="https://alphasignal.ai/news/cognition-s-devin-gets-a-windows-pc-to-tackle-enterprise-legacy-code">alphasignal.ai</a></li><li>RuntimeWire, Devin migration from Astro to Next.js with recorded testing, Aug 2026: <a href="https://runtimewire.com/article/devin-cognition-astro-nextjs-migration-recorded-testing">runtimewire.com</a></li><li>MarkTechPost, Vercel Labs agent-desktop, Oct 31, 2026: <a href="https://www.marktechpost.com/2026/10/31/vercel-labs-agent-desktop-computer-use/">marktechpost.com</a></li><li>SecurityWeek, ChatGPT tricked into solving CAPTCHAs: <a href="https://www.securityweek.com/chatgpt-tricked-into-solving-captchas/">securityweek.com</a></li></ul>
