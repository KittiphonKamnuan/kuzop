+++
title = "npm vs pnpm: Which One Should You Choose?"
date = 2026-02-17T14:24:27Z
slug = "npm-vs-pnpm"

[taxonomies]
tags = ["npm", "pnpm", "cicd", "programmer", "developer"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B9%80%E0%B8%A5%E0%B8%B7%E0%B8%AD%E0%B8%81%E0%B9%83%E0%B8%84%E0%B8%A3%E0%B8%94%E0%B8%B5%E0%B8%A3%E0%B8%B0%E0%B8%AB%E0%B8%A7%E0%B9%88%E0%B8%B2%E0%B8%87-npm-vs-pnpm-ac9ad5998a9e"
post_id = "ac9ad5998a9e"
story_id = "ac9ad5998a9e"
twin_slug = "npm-vs-pnpm"
twin_post_id = "ac9ad5998a9e"
reading_minutes = 2
word_count = 576
images = []
translated = true
translated_from = "th"
translation_source_post_id = "ac9ad5998a9e"
translated_at = 2026-12-21

[[extra.headings]]
id = "1-disk-space-who-comes-out-on-top"
level = 3
text = "1. “Disk space”: who comes out on top? 📦"

[[extra.headings]]
id = "2-speed-who-runs-faster"
level = 3
text = "2. Speed: who runs faster?"

[[extra.headings]]
id = "3-security-the-new-standard-for-2026"
level = 3
text = "3. Security: the new standard for 2026"

[[extra.headings]]
id = "4-monorepo-who-manages-the-team-better"
level = 3
text = "4. Monorepo: who manages the team better?"

[[extra.headings]]
id = "final-verdict-which-one-should-you-choose"
level = 3
text = "Final verdict: which one should you choose?"

[[extra.headings]]
id = "references"
level = 3
text = "References"
+++

<p>If you are a developer who has suffered through a gigantic <code>node_modules</code> folder, or waited so long for packages to install that you made a coffee, came back and it still was not done, this article is your answer! Today we lay it all out: in 2025-2026, which of npm and pnpm is the real deal worth sticking with?</p><h3 id="1-disk-space-who-comes-out-on-top">1. “Disk space”: who comes out on top? 📦</h3><ul><li><strong>npm:</strong> It is like someone who keeps buying the same things over and over. If you have 10 projects that use React, npm copies the React files onto your computer 10 times! The result is that your disk fills up very fast.</li><li><strong>pnpm:</strong> It is the master saver. It keeps package files in one place, a “Global Store” on your computer, and uses a technique called <strong>Hard Links</strong> to link those files into each project.</li></ul><blockquote><strong><em>Summary:</em></strong><em> pnpm can save as much as 50–70% of disk space.</em></blockquote><h3 id="2-speed-who-runs-faster">2. Speed: who runs faster?</h3><p>From the latest tests in 2025–2026:</p><ul><li><strong>Fresh install (Cold Install):</strong> pnpm zooms ahead, up to 3 times faster than npm! (about 9 seconds vs 28 seconds)</li><li><strong>Repeat install (Warm Install):</strong> pnpm finishes almost in the blink of an eye (under 1 second), while npm still needs a little time to get going.</li><li><strong>The CI/CD crowd:</strong> If you run automated builds, switching to pnpm can cut build time almost in half and save a huge amount on compute costs.</li></ul><h3 id="3-security-the-new-standard-for-2026">3. Security: the new standard for 2026</h3><p>In late 2025 there were rumors of the “Shai-Hulud” malware spreading through deceptive packages, which made security a very big deal:</p><ul><li><strong>pnpm (v10+):</strong> It comes with a “Security by Default” policy: it <strong>blocks automatic scripts</strong> (Lifecycle Scripts) up front. Unless we explicitly allow them, malware definitely cannot sneak in and run code when we install.</li><li><strong>npm:</strong> Although it has greatly improved tokens and permission checks, it still lets scripts run automatically by default, which can be a little riskier if we are not careful.</li></ul><h3 id="4-monorepo-who-manages-the-team-better">4. Monorepo: who manages the team better?</h3><p>If you work on a large project that combines several apps/libraries (a Monorepo):</p><ul><li><strong>pnpm:</strong> It is the “king” in this area. Its Filtering feature runs commands precisely where you need them, and its Workspace system ties the projects inside together without any confusion.</li><li><strong>npm:</strong> It can do Workspaces, but it still lacks in-depth management tools, and sometimes you run into “Phantom Dependencies”, where code quietly uses packages that were never actually installed.</li></ul><hr><h3 id="final-verdict-which-one-should-you-choose">Final verdict: which one should you choose?</h3><ul><li><strong>Stay with npm if:</strong> you are just starting to learn programming, work on small projects on your own, or want the certainty that every tool in the world supports it 100% without changing any Config.</li><li><strong>Move to pnpm right away if:</strong> you work professionally, manage a Monorepo, your hard disk is nearly full, or you want the CI/CD Pipeline at your company to run lightning fast.</li></ul><hr><h3 id="references">References</h3><ul><li><a href="https://medium.com/@aiyedogbonabraham/the-case-for-pnpm-faster-smaller-and-stricter-npm-alternative-7878cefd8151"><strong>Case for pnpm (Medium):</strong> Explains how the Global Store and Hard Links save disk space</a></li><li><a href="https://glitchedgoblet.blog/post/pnpm"><strong>2025 Installation Benchmarks:</strong> Cold/Warm Install comparison figures for npm and pnpm</a></li><li><a href="https://dev.to/pockit_tools/pnpm-vs-npm-vs-yarn-vs-bun-the-2026-package-manager-showdown-51dc"><strong>The 2026 Package Manager Showdown:</strong> An analysis of speed and use at the CI/CD level</a></li><li><a href="https://dev.to/usman_awan/the-night-npm-caught-fire-inside-the-2025-javascript-supply-chain-meltdown-52o3"><strong>NPM Supply Chain Meltdown (2025):</strong> Details of the Shai-Hulud attack and how to defend against it</a></li><li><a href="https://pnpm.io/blog/2025/12/29/pnpm-in-2025"><strong>pnpm Security by Default:</strong> Announcement of the Lifecycle Scripts blocking feature in the latest version</a></li><li><a href="https://pnpm.io/filtering"><strong>pnpm Workspace Documentation:</strong> A guide to the Filter and Recursive commands in large projects</a></li><li><a href="https://nx.dev/blog/setup-a-monorepo-with-pnpm-workspaces-and-speed-it-up-with-nx"><strong>Setup Monorepo with pnpm:</strong> How to use pnpm with tools such as Nx to improve performance</a></li></ul>
