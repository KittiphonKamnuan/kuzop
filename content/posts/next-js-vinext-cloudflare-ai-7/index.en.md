+++
title = "Goodbye Next.js? A Deep Dive into Vinext, the New Cloudflare Framework Built with AI in 7 Days!"
date = 2026-03-01T17:55:41Z
slug = "next-js-vinext-cloudflare-ai-7"

[taxonomies]
tags = ["vinext", "cloudflare", "nextjs", "vibe-coding", "web-development"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/%E0%B8%A5%E0%B8%B2%E0%B8%81%E0%B9%88%E0%B8%AD%E0%B8%99-next-js-%E0%B9%80%E0%B8%88%E0%B8%B2%E0%B8%B0%E0%B8%A5%E0%B8%B6%E0%B8%81-vinext-%E0%B9%80%E0%B8%9F%E0%B8%A3%E0%B8%A1%E0%B9%80%E0%B8%A7%E0%B8%B4%E0%B8%A3%E0%B9%8C%E0%B8%81%E0%B9%83%E0%B8%AB%E0%B8%A1%E0%B9%88%E0%B8%88%E0%B8%B2%E0%B8%81-cloudflare-%E0%B8%97%E0%B8%B5%E0%B9%88%E0%B9%83%E0%B8%8A%E0%B9%89-ai-%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87%E0%B9%80%E0%B8%AA%E0%B8%A3%E0%B9%87%E0%B8%88%E0%B9%83%E0%B8%99-7-%E0%B8%A7%E0%B8%B1%E0%B8%99-77b700404397"
post_id = "77b700404397"
story_id = "77b700404397"
twin_slug = "next-js-vinext-cloudflare-ai-7"
twin_post_id = "77b700404397"
reading_minutes = 3
word_count = 751
cover = "img/0_NTDzyoRoNTdXzxcA.png"
cover_width = 1200
cover_height = 600
cover_alt = "GitHub card for cloudflare/vinext, a Vite plugin that reimplements the Next.js API surface, with 29 contributors and 5k stars"
translated = true
translated_from = "th"
translation_source_post_id = "77b700404397"
translated_at = 2026-12-21

[[extra.headings]]
id = "born-out-of-frustration-when-next-js-started-getting-too-heavy"
level = 3
text = "Born out of frustration: when Next.js started getting too “heavy”"

[[extra.headings]]
id = "7-days-1-engineer-and-ai-behind-the-vibe-coding"
level = 3
text = "7 days, 1 engineer and AI: behind the “Vibe Coding”"

[[extra.headings]]
id = "performance-comparison-vinext-vs-next-js"
level = 3
text = "Performance comparison: Vinext vs Next.js"

[[extra.headings]]
id = "the-killer-feature-traffic-aware-pre-rendering-tpr"
level = 3
text = "The killer feature: Traffic-aware Pre-Rendering (TPR)"

[[extra.headings]]
id = "what-thai-devs-should-watch-out-for-dont-confuse-it-with-the-finext-brand"
level = 3
text = "What Thai Devs should watch out for: don’t confuse it with the “Finext” brand"

[[extra.headings]]
id = "summary-is-vinext-ready-to-use-yet"
level = 3
text = "Summary: is Vinext ready to use yet?"

[[extra.images]]
id = "0*NTDzyoRoNTdXzxcA"
file = "0_NTDzyoRoNTdXzxcA.png"
src = "img/0_NTDzyoRoNTdXzxcA.png"
width = 1200
height = 600
alt = "GitHub card for cloudflare/vinext, a Vite plugin that reimplements the Next.js API surface, with 29 contributors and 5k stars"
original_url = "https://cdn-images-1.medium.com/max/1024/0*NTDzyoRoNTdXzxcA"

[[extra.images]]
id = "1*m8V7yGp0DI87qzuE5qvS7g"
file = "1_m8V7yGp0DI87qzuE5qvS7g.png"
src = "img/1_m8V7yGp0DI87qzuE5qvS7g.png"
width = 960
height = 1086
alt = "Next.js 16.1.6 vs vinext: a production build takes 7.38s vs 1.67s with Vite 8/Rolldown (4.4x faster), and the gzipped client bundle is 168.9 KB vs 72.9 KB (57% smaller)"
original_url = "https://cdn-images-1.medium.com/max/1024/1*m8V7yGp0DI87qzuE5qvS7g.png"
+++

<figure><img src="img/0_NTDzyoRoNTdXzxcA.png" alt="GitHub card for cloudflare/vinext, a Vite plugin that reimplements the Next.js API surface, with 29 contributors and 5k stars" width="1200" height="600"></figure><p>In the past few weeks, the Web Development world has been shaken up once again, as the giant <strong>Cloudflare</strong> launched a wild experimental project called <strong>“Vinext”</strong> (pronounced “vee-next”), a framework that claims to be a “Drop-in Replacement” for Next.js, but with Builds as much as $4.4\times$ faster and bundles less than half the size!</p><p>What is interesting is not only the performance numbers but “how it was built”, because this framework was created by just <strong>1 engineer</strong> working with <strong>AI</strong> in only <strong>1 week</strong>! Today we will dig into what Vinext is, whether it can really beat Next.js, and why Devs need to keep an eye on it.</p><hr><h3 id="born-out-of-frustration-when-next-js-started-getting-too-heavy">Born out of frustration: when Next.js started getting too&nbsp;“heavy”</h3><p>React developers know well that Next.js is one of the most powerful frameworks around, but what many people grumble about is its “complexity” and its “Lock-in” to Vercel, especially the Build system, Turbopack. It may be fast, but deploying to other Platforms such as Cloudflare Workers or AWS Lambda is fragile and requires an extra Tool such as OpenNext.</p><p>So Cloudflare asked a provocative question: <strong>“Instead of trying to Adapt Next.js output to run on Workers… why don’t we just rewrite the Next.js API on top of Vite?”</strong> And that was the starting point of Vinext.</p><hr><h3 id="7-days-1-engineer-and-ai-behind-the-vibe-coding">7 days, 1 engineer and AI: behind the “Vibe&nbsp;Coding”</h3><p>Vinext was built between 13 and 20 February 2026 by a Cloudflare engineer using the <strong>Claude (Anthropic)</strong> model as a coding partner.</p><ul><li><strong>Time taken:</strong> 7 days (Day 1 the App Router ran, Day 2 10 of 11 Routes in the Playground ran, Day 3 it was successfully Deployed to Workers)</li>&#10;<li><strong>AI cost:</strong> about 1,100 US dollars (around 40,000 baht) in API Tokens</li>&#10;<li><strong>Result:</strong> Supports more than 94% of the Next.js 16 API, passing more than 1,700 Unit Tests and nearly 400 more E2E Tests</li>&#10;</ul><p>This is an example of a concept the Tech world is buzzing about called <strong>“Vibe Coding”</strong>: a human acts as the architect steering the direction, while the AI does the hands-on, repetitive code writing until a complex system emerges in a short time.</p><hr><h3 id="performance-comparison-vinext-vs-next-js">Performance comparison: Vinext vs&nbsp;Next.js</h3><p>Why is Vinext being called the “Next.js Killer”? The preliminary Benchmark numbers (tested with a 33-Route app) say it all:</p><figure><img src="img/1_m8V7yGp0DI87qzuE5qvS7g.png" alt="Next.js 16.1.6 vs vinext: a production build takes 7.38s vs 1.67s with Vite 8/Rolldown (4.4x faster), and the gzipped client bundle is 168.9 KB vs 72.9 KB (57% smaller)" width="960" height="1086"></figure><p>This power comes from Vinext choosing <strong>Vite</strong> and <strong>Rolldown</strong> instead of Turbopack. Vite has a broad Ecosystem and is much more agile on the ESM standard.</p><hr><h3 id="the-killer-feature-traffic-aware-pre-rendering-tpr">The killer feature: Traffic-aware Pre-Rendering (TPR)</h3><p>One of the problems of large websites (for example, with 100,000 pages) is that a Static Build takes an enormous amount of time. So Vinext introduced an experimental feature called <strong>TPR</strong>.</p><p>This system pulls data from Cloudflare Analytics to see “which pages people actually visit”. For example, out of 100,000 pages, perhaps only 200 pages account for 90% of the site’s Traffic. Vinext Pre-renders only those pages at Build time, cutting Build time from several hours to just a few seconds, while the remaining pages use On-demand SSR and are Cached with ISR instead.</p><hr><h3 id="what-thai-devs-should-watch-out-for-dont-confuse-it-with-the-finext-brand">What Thai Devs should watch out for: don’t confuse it with the “Finext” brand</h3><p>If you search for Vinext in Thailand, you may come across products such as evaporative air coolers, kettles or front doors. That is the <strong>“Finext” (Thai: “ไวเน็กซ์”)</strong> brand, a House Brand of <strong>DoHome</strong>. That brand focuses on good, cheap products in the building materials market and has nothing to do with Cloudflare’s framework, even though the names sound exactly alike.</p><hr><h3 id="summary-is-vinext-ready-to-use-yet">Summary: is Vinext ready to use yet?</h3><p>Vinext is currently still <strong>Experimental</strong>.</p><ul><li><strong>Pros:</strong> Very fast, very small, Deploys to Cloudflare Workers with a single command, and supports access to KV, D1 and R2 right away even on your own machine (Local Dev)</li>&#10;<li><strong>Cons:</strong> Not yet Battle-tested in large-scale production, and there may still be API Edge Cases that have not all been covered</li>&#10;</ul><p>For anyone who wants to try it, Cloudflare provides a project migration Tool (Migration Skill) that is easy to use: just run <code>npx skills add cloudflare/vinext</code> and let the AI convert the code for you.</p><p>Vinext is not just a new framework; it is proof that in the AI era, building infrastructure that once required a team of hundreds of engineers may come down to the speed and imagination of a single person!</p><hr><p><strong>References:</strong></p><ul><li>Cloudflare Blog: <a href="https://blog.cloudflare.com/vinext/">How we rebuilt Next.js with AI in one week (Feb 2026).</a></li>&#10;<li>GitHub: <a href="https://github.com/cloudflare/vinext">cloudflare/vinext — Experimental Vite-based framework.</a></li>&#10;<li>NXCode: <a href="https://www.nxcode.io/resources/news/cloudflare-vinext-nextjs-vite-replacement-opennext-complete-guide-2026">Complete Guide to Vinext vs Next.js 2026.</a></li>&#10;<li>Cloudflare Blog: Introducing vinext — A clean reimplementation on Vite.</li>&#10;</ul>
