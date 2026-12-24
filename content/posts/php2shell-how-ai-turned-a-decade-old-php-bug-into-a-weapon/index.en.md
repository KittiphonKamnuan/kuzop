+++
title = "PHP2Shell: How AI Turned a Decade-Old PHP Bug into a Weapon"
date = 2026-10-22T08:45:26Z
slug = "php2shell-how-ai-turned-a-decade-old-php-bug-into-a-weapon"

[taxonomies]
tags = ["cybersecurity", "php", "artificial-intelligence", "web-development", "vulnerability"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/php2shell-how-ai-turned-a-decade-old-php-bug-into-a-weapon-9cde63adfa37"
post_id = "9cde63adfa37"
story_id = "9cde63adfa37"
twin_slug = "php2shell-how-ai-turned-a-decade-old-php-bug-into-a-weapon"
twin_post_id = "4ca06c822043"
reading_minutes = 16
word_count = 3718
cover = "img/1_sPSWwixZ8wWlElCLLximXw.png"
cover_width = 1024
cover_height = 572
cover_alt = "Illustration of a server tower split from top to bottom by a glowing orange crack, with teal strands winding around it"

[[extra.headings]]
id = "a-cvss-9-2-flaw-in-phps-core-that-maintainers-first-glimpsed-in-2024-but-only-fixed-once-ai-proved-it-could-actually-be-exploited"
level = 4
text = "A CVSS 9.2 flaw in PHP’s core that maintainers first glimpsed in 2024, but only fixed once AI proved it could actually be exploited"

[[extra.headings]]
id = "tl-dr"
level = 3
text = "TL;DR"

[[extra.headings]]
id = "what-php2shell-is-and-why-the-blast-radius-is-so-large"
level = 3
text = "What PHP2Shell is, and why the blast radius is so large"

[[extra.headings]]
id = "two-flaws-in-the-engine-itself"
level = 4
text = "Two flaws in the engine itself"

[[extra.headings]]
id = "who-is-affected"
level = 4
text = "Who is affected"

[[extra.headings]]
id = "a-bug-that-has-been-sitting-there-since-2012"
level = 3
text = "A bug that has been sitting there since 2012"

[[extra.headings]]
id = "how-the-bug-works-without-reading-any-c"
level = 4
text = "How the bug works, without reading any C"

[[extra.headings]]
id = "the-php-team-saw-early-signs-in-2024"
level = 4
text = "The PHP team saw early signs in 2024"

[[extra.headings]]
id = "what-did-ai-actually-do"
level = 3
text = "What did AI actually do?"

[[extra.headings]]
id = "three-teams-independent-discoveries"
level = 4
text = "Three teams, independent discoveries"

[[extra.headings]]
id = "where-ai-helped-most"
level = 4
text = "Where AI helped most"

[[extra.headings]]
id = "the-other-side-calif-says-dont-get-carried-away"
level = 4
text = "The other side: Calif says don’t get carried away"

[[extra.headings]]
id = "timeline-from-a-2012-bug-to-a-2026-patch"
level = 3
text = "Timeline: from a 2012 bug to a 2026 patch"

[[extra.headings]]
id = "an-early-leak-and-a-shrinking-patch-window"
level = 3
text = "An early leak, and a shrinking patch window"

[[extra.headings]]
id = "four-days-before-disclosure"
level = 4
text = "Four days before disclosure"

[[extra.headings]]
id = "so-is-it-being-exploited-or-not"
level = 4
text = "So is it being exploited or not?"

[[extra.headings]]
id = "php2shell-isnt-the-first-case-and-wont-be-the-last"
level = 3
text = "PHP2Shell isn’t the first case, and won’t be the last"

[[extra.headings]]
id = "a-double-edged-sword"
level = 4
text = "A double-edged sword"

[[extra.headings]]
id = "limitations-of-the-information-in-this-article"
level = 3
text = "Limitations of the information in this article"

[[extra.headings]]
id = "a-view-from-thailand"
level = 3
text = "A view from Thailand"

[[extra.headings]]
id = "a-checklist-you-can-work-through-today"
level = 3
text = "A checklist you can work through today"

[[extra.headings]]
id = "step-1-know-where-php-lives"
level = 4
text = "Step 1: Know where PHP lives"

[[extra.headings]]
id = "step-2-patch-then-restart"
level = 4
text = "Step 2: Patch, then restart"

[[extra.headings]]
id = "step-3-if-you-cant-patch-immediately"
level = 4
text = "Step 3: If you can’t patch immediately"

[[extra.headings]]
id = "step-4-if-youre-on-php-8-1-or-older"
level = 4
text = "Step 4: If you’re on PHP 8.1 or older"

[[extra.headings]]
id = "step-5-hunt-for-signs-of-compromise"
level = 4
text = "Step 5: Hunt for signs of compromise"

[[extra.headings]]
id = "closing-the-shield-called-complexity-is-wearing-thin"
level = 3
text = "Closing: the shield called “complexity” is wearing thin"

[[extra.headings]]
id = "references"
level = 3
text = "References"

[[extra.headings]]
id = "official-sources"
level = 4
text = "Official sources"

[[extra.headings]]
id = "analysis"
level = 4
text = "Analysis"

[[extra.headings]]
id = "news"
level = 4
text = "News"

[[extra.images]]
id = "1*sPSWwixZ8wWlElCLLximXw"
file = "1_sPSWwixZ8wWlElCLLximXw.png"
src = "img/1_sPSWwixZ8wWlElCLLximXw.png"
width = 1024
height = 572
alt = "Illustration of a server tower split from top to bottom by a glowing orange crack, with teal strands winding around it"
original_url = "https://cdn-images-1.medium.com/max/1024/1*sPSWwixZ8wWlElCLLximXw.png"

[[extra.images]]
id = "1*x8k47gzXV8OXWrkBsnbGRg"
file = "1_x8k47gzXV8OXWrkBsnbGRg.png"
src = "img/1_x8k47gzXV8OXWrkBsnbGRg.png"
width = 1024
height = 572
alt = "PHP2Shell at a glance: CVE-2026-109618 (out-of-memory handling) and CVE-2026-109619 (use-after-free), both CVSS 9.2, fixed in PHP 8.5.12, 8.4.27, 8.3.36 and 8.2.35, affecting versions back to 5.4.0"
original_url = "https://cdn-images-1.medium.com/max/1024/1*x8k47gzXV8OXWrkBsnbGRg.png"

[[extra.images]]
id = "1*AgIHH9DMwTfmCx3IURnmYQ"
file = "1_AgIHH9DMwTfmCx3IURnmYQ.png"
src = "img/1_AgIHH9DMwTfmCx3IURnmYQ.png"
width = 1024
height = 572
alt = "Illustration of glowing data cubes on a conveyor, one shattering before the machine, while a shadowy hand reaches in"
original_url = "https://cdn-images-1.medium.com/max/1024/1*AgIHH9DMwTfmCx3IURnmYQ.png"

[[extra.images]]
id = "1*l7FRbNHgH6BQWtqynNJk9Q"
file = "1_l7FRbNHgH6BQWtqynNJk9Q.png"
src = "img/1_l7FRbNHgH6BQWtqynNJk9Q.png"
width = 1024
height = 572
alt = "PHP2Shell timeline: bug introduced in PHP 5.4.0 in 2012, Calif starts its audit Jul 30, 2026, Amazon sees a first exploitation attempt Oct 17, details leak Oct 20, patch and disclosure Oct 21 at 14:00 UTC"
original_url = "https://cdn-images-1.medium.com/max/1024/1*l7FRbNHgH6BQWtqynNJk9Q.png"

[[extra.images]]
id = "1*YMeY8wIS0MxfT3tonF2WMg"
file = "1_YMeY8wIS0MxfT3tonF2WMg.png"
src = "img/1_YMeY8wIS0MxfT3tonF2WMg.png"
width = 1024
height = 572
alt = "Table of who sees PHP2Shell exploited: Amazon, Cloudflare, Patchstack, Aikido and Hadrian report attacks, watchTowr only attempts without success, CISA and Huntress none so far"
original_url = "https://cdn-images-1.medium.com/max/1024/1*YMeY8wIS0MxfT3tonF2WMg.png"

[[extra.images]]
id = "1*etRAtzdgOdDiKl2tKkQF5Q"
file = "1_etRAtzdgOdDiKl2tKkQF5Q.png"
src = "img/1_etRAtzdgOdDiKl2tKkQF5Q.png"
width = 1024
height = 572
alt = "Illustration of one chip whose circuits grow into a teal shield protecting servers on the left and an orange sword on the right"
original_url = "https://cdn-images-1.medium.com/max/1024/1*etRAtzdgOdDiKl2tKkQF5Q.png"
+++

<h4 id="a-cvss-9-2-flaw-in-phps-core-that-maintainers-first-glimpsed-in-2024-but-only-fixed-once-ai-proved-it-could-actually-be-exploited">A CVSS 9.2 flaw in PHP’s core that maintainers first glimpsed in 2024, but only fixed once AI proved it could actually be exploited</h4><figure><img src="img/1_sPSWwixZ8wWlElCLLximXw.png" alt="Illustration of a server tower split from top to bottom by a glowing orange crack, with teal strands winding around it" width="1024" height="572"></figure><p>On October 17, 2026, Amazon’s MadPot honeypot network logged an attempt to exploit a PHP vulnerability from an anonymized IP address. Honeypots get probed all day, so on its own that is unremarkable. The problem was that on that day, this vulnerability <strong>had not been publicly disclosed</strong>. There was no patch, and every detail was still under embargo for another four days.</p><p>The flaw is what the industry now calls <strong>PHP2Shell</strong>. What makes it more interesting than a routine patch story is not only its severity. The underlying bugs have been in PHP’s code since 2012. The PHP team itself saw early signs in 2024. Yet nobody had built a working exploit, until this year, when researchers put frontier AI models to work on it.</p><p>This piece covers what happened, how much AI actually contributed (and where it didn’t), which parts of the story are still disputed, and what to do right now if you run PHP.</p><h3 id="tl-dr">TL;DR</h3><ul><li><strong>What:</strong> Two vulnerabilities in PHP’s core engine, CVE-2026–109618 and CVE-2026–109619, together called PHP2Shell. Each is rated 9.2 on CVSS v4.0. Attackers can run code on a server without logging in.</li><li><strong>Who’s affected:</strong> Every PHP installation serving web requests, going back to PHP 5.4.0 from 2012. How well your app is written doesn’t matter, because the bug lives in PHP itself.</li><li><strong>Where AI fits:</strong> The teams that found it (Wiz, Calif and OpenAI) used frontier AI models to find and exploit the bugs. Wiz says one researcher finished in a week what used to take a world-class team months. Calif cautions that human expertise was still in the driver’s seat.</li><li><strong>Current status:</strong> Details leaked early, public PoCs exist, and several vendors report exploitation attempts. CISA, however, said it had not observed exploitation at the time of its alert.</li><li><strong>What to do:</strong> Update to <strong>PHP 8.5.12, 8.4.27, 8.3.36 or 8.2.35</strong>, then <strong>restart every PHP worker</strong>, then review logs back to October 17.</li></ul><h3 id="what-php2shell-is-and-why-the-blast-radius-is-so-large">What PHP2Shell is, and why the blast radius is so&nbsp;large</h3><p>PHP rarely gets the spotlight in tech conversations, but it runs almost everywhere. According to W3Techs as of October 2026, <strong>PHP is used by 69.3% of websites whose server-side language is known</strong>. WordPress alone holds about 58.7% of the CMS market, or roughly 40.2% of all websites.</p><p>So when PHP’s core has a hole, the impact doesn’t stop at a handful of companies. It reaches WordPress, Drupal, Joomla, Magento, MediaWiki (the software behind Wikipedia), government sites, and a long tail of small online shops.</p><h4 id="two-flaws-in-the-engine-itself">Two flaws in the engine&nbsp;itself</h4><p>On October 21, 2026 at 14:00 UTC, the PHP security team shipped emergency patches for two vulnerabilities:</p><ul><li><strong>CVE-2026–109618</strong> is a flaw in how PHP handles out-of-memory (OOM) conditions. It enables remote code execution and also Heartbleed-style memory disclosure. CVSS v4.0: 9.2.</li><li><strong>CVE-2026–109619</strong> involves internal state that survives across requests (stale global state), leading to a use-after-free. It enables remote code execution. CVSS v4.0: 9.2.</li></ul><figure><img src="img/1_x8k47gzXV8OXWrkBsnbGRg.png" alt="PHP2Shell at a glance: CVE-2026-109618 (out-of-memory handling) and CVE-2026-109619 (use-after-free), both CVSS 9.2, fixed in PHP 8.5.12, 8.4.27, 8.3.36 and 8.2.35, affecting versions back to 5.4.0" width="1024" height="572"></figure><p>What makes PHP2Shell scarier than a typical vulnerability is that <strong>the bug is in the engine, not in application code</strong>. Wiz notes that even a plain Hello World app running on a vulnerable PHP version can be attacked, and the attacker needs no authentication at all.</p><h4 id="who-is-affected">Who is&nbsp;affected</h4><p>Per PHP’s advisory, every installation serving web requests is at risk: PHP-FPM, Apache with mod_php, php-cgi, FrankenPHP and LiteSpeed.</p><p>The fixed versions are PHP 8.5.12, 8.4.27, 8.3.36 and 8.2.35. If you’re on PHP 8.1 or anything older down to 5.x, it’s harder, because those versions are end-of-life. The PHP team only released limited source backports for 7.4, 8.0 and 8.1, which you have to compile yourself.</p><h3 id="a-bug-that-has-been-sitting-there-since-2012">A bug that has been sitting there since&nbsp;2012</h3><p>The obvious question is how a bug this serious went unnoticed for over a decade. The answer has two layers: one technical, one about people and organizations. I’d argue the second is the more interesting one.</p><h4 id="how-the-bug-works-without-reading-any-c">How the bug works, without reading any&nbsp;C</h4><p>Both flaws are memory safety issues rooted in how PHP handles a fatal error in the middle of processing a request, especially when it runs out of memory. Think of it in three beats:</p><ul><li><strong>Bailing out without cleaning up:</strong> When a memory allocation fails, PHP uses <code>longjmp()</code> to jump out immediately. Some code paths leave internal state half-built, with data marked as ready even though its memory was never fully allocated.</li><li><strong>Pointing at something already thrown away:</strong> When PHP tears down that request’s heap, some global pointers still point at memory that has already been freed.</li><li><strong>The next request picks up the leftovers:</strong> The same worker handles the next request and may treat that freed memory, which the attacker has quietly reclaimed, as trusted internal data. From there an attacker can pivot to memory corruption or data leakage.</li></ul><figure><img src="img/1_AgIHH9DMwTfmCx3IURnmYQ.png" alt="Illustration of glowing data cubes on a conveyor, one shattering before the machine, while a shadowy hand reaches in" width="1024" height="572"></figure><p>CVE-2026–109618 has another worrying angle. The session upload-progress handler can return freed worker memory to the attacker inside the <code>PHPSESSID</code> cookie in the response. That means an attacker could read passwords, API tokens or certificates from other users' requests <strong>without needing RCE at all</strong>.</p><p>The technical reason the bug survived so long is that proving it exploitable required chaining several bugs and controlling memory layout with extreme precision. Wiz describes this as sitting at the edge of what human researchers can practically achieve. Nobody had managed to build a working exploit, so the bug lived in a “real but unusable” state for years.</p><h4 id="the-php-team-saw-early-signs-in-2024">The PHP team saw early signs in&nbsp;2024</h4><p>This detail is what sets PHP2Shell apart from ordinary vulnerability news.</p><p>In 2024, PHP’s core source code received an external security audit, <strong>the first in more than a decade</strong>. It was organized through OSTIF, funded by the Sovereign Tech Agency, and carried out by Quarkslab. The audit found 27 issues in total, 17 of them security-related: 3 rated High and 5 rated Medium.</p><p>While working through those audit findings, a core developer employed by the PHP Foundation found the first signs of the OOM problem behind CVE-2026–109618. But at the time, nobody could show it was actually exploitable.</p><p>The security team drafted several possible fixes but couldn’t agree, because each came with a cost. Some risked breaking backward compatibility, some opened up new denial-of-service vectors, and some would have forced third-party extensions to change. With a small team and a consensus-driven decision process, the issue sat for months.</p><p>The PHP Foundation has openly called the delay a <strong>structural failure</strong>, caused by both the security team’s decision process and its lack of resources.</p><p>Seen this way, AI didn’t “discover” some unknown danger. It <strong>forced a decision that had been stalled for two years</strong>. Once a working exploit was on the table, the debate over which fix to choose had to end.</p><h3 id="what-did-ai-actually-do">What did AI actually&nbsp;do?</h3><p>This is the heart of the story, and the part to read most carefully, because much of the information comes from companies with a stake in how capable AI looks.</p><h4 id="three-teams-independent-discoveries">Three teams, independent discoveries</h4><p>Around August 2026, three parties found the vulnerability separately, and all of them used AI:</p><ul><li><strong>Calif</strong>, a small offensive research firm invited by OpenAI into a program called Patch the Planet. Researcher Ryan Austin used OpenAI’s GPT-5.6 Sol model to find the first RCE path. Calif began its audit on July 30 and reported an RCE sharing a root cause with the 2024 OOM issue on August 11.</li><li><strong>OpenAI</strong>, whose internal team followed up and found more complete components in September.</li><li><strong>Wiz</strong>, a Google company, found the vulnerabilities independently using Wiz Atlas together with Google Gemini 4 Argon and GPT-5.6 Sol. Wiz says Gemini 4 Argon played a particularly important role in finding the bugs, developing exploits, detecting attacks and validating the patches.</li></ul><h4 id="where-ai-helped-most">Where AI helped&nbsp;most</h4><p>Wiz’s clearest point is that AI’s value wasn’t just “finding the bug.” It changed the economics of <strong>building the exploit</strong>.</p><p>Anyone who has done exploit development knows memory corruption bugs are hard to weaponize. The exploit has to fit each target’s memory layout, PHP version, configuration and application behavior. An exploit that works on one machine can break immediately on the next. Before AI, this took highly skilled specialists a lot of effort and barely scaled.</p><p>Wiz says LLMs helped adapt exploits to different versions, configurations and memory layouts, and when paired with testing and debugging tools, the models could analyze why an exploit failed and iterate on their own. Wiz’s conclusion: <strong>with frontier AI models and the right tools, a single researcher completed in a week what previously would have taken a world-class team months</strong>. Wiz calls this an AI inflection point.</p><p>Google DeepMind weighed in too. Raluca Ada Popa, who leads Gemini Security, said Wiz’s work shows frontier AI can change the game for cyber defense.</p><h4 id="the-other-side-calif-says-dont-get-carried-away">The other side: Calif says don’t get carried&nbsp;away</h4><p>This is the part I think should always be read alongside the headlines.</p><p>Ryan Austin of Calif said that for the initial discovery he <strong>did not use a special harness or have access to models unavailable to the public</strong>. He chose to target PHP because he already had the background, knew PHP’s vulnerability history well, and went in with a hypothesis that certain bug classes were hiding there.</p><p>In other words, <strong>human knowledge of the target’s history mattered more than the model</strong>. Calif notes that current models can’t reliably start from a 20-year-old attack primitive on their own, and that no model can be given a simple prompt and dig out every bug.</p><p>Putting both sides together: in this case AI was a <strong>very powerful accelerator</strong> for writing and adapting complex exploits, but it was guided by people with deep expertise. It was not an AI that independently found and exploited everything, as some headlines imply.</p><h3 id="timeline-from-a-2012-bug-to-a-2026-patch">Timeline: from a 2012 bug to a 2026&nbsp;patch</h3><figure><img src="img/1_l7FRbNHgH6BQWtqynNJk9Q.png" alt="PHP2Shell timeline: bug introduced in PHP 5.4.0 in 2012, Calif starts its audit Jul 30, 2026, Amazon sees a first exploitation attempt Oct 17, details leak Oct 20, patch and disclosure Oct 21 at 14:00 UTC" width="1024" height="572"></figure><ul><li><strong>2012:</strong> PHP 5.4.0 ships. The bugs behind PHP2Shell exist from this version on.</li><li><strong>2024:</strong> While fixing issues from the Quarkslab audit, a core developer finds the first signs of the OOM problem, but no proven exploit path.</li><li><strong>July 30, 2026:</strong> Calif begins its audit under Patch the Planet.</li><li><strong>Aug 11:</strong> Ryan Austin of Calif reports an RCE sharing a root cause with the 2024 OOM issue.</li><li><strong>Aug 19:</strong> Wiz finds its first vulnerability using Wiz Atlas, Gemini 4 Argon and GPT-5.6 Sol.</li><li><strong>Aug 20:</strong> Wiz confirms unauthenticated RCE on Drupal.</li><li><strong>Aug 21:</strong> Wiz confirms RCE on WordPress.</li><li><strong>Aug 24:</strong> Wiz reports to the PHP security team.</li><li><strong>Sep 21:</strong> PHP acknowledges the reports and begins a coordinated fix.</li><li><strong>Oct 17:</strong> Amazon sees the first exploitation attempt on its MadPot honeypot.</li><li><strong>Oct 20:</strong> Details leak ahead of schedule.</li><li><strong>Oct 21, around 02:00 UTC:</strong> The first PoCs appear, about 12 hours before the embargo lifts.</li><li><strong>Oct 21, 14:00 UTC:</strong> PHP releases patches and discloses publicly, one day earlier than the original October 22 plan.</li></ul><p>From the Calif and Wiz reports to the release took roughly two months. Compared with an issue that had stalled since 2024, that’s much faster, once a real exploit applied the pressure.</p><h3 id="an-early-leak-and-a-shrinking-patch-window">An early leak, and a shrinking patch&nbsp;window</h3><h4 id="four-days-before-disclosure">Four days before disclosure</h4><p>The original plan was to disclose on October 22, but details leaked on October 20, so the PHP team moved the release up to October 21. The PHP Foundation says the leak came from several places, including Calif accidentally publishing a video of a working exploit and Chainguard releasing patched images more than six hours early.</p><p>More worrying is the Amazon Threat Intelligence finding from the opening. The October 17 attempt came from an anonymized IP (geolocated to Australia) while the vulnerability was still under embargo. Amazon assessed it as a malicious actor who obtained exploit details early, and recommends that <strong>investigations start from October 17, not from the disclosure date</strong>.</p><p>After the patch landed, Amazon says more PoCs appeared within hours and were fired at its sensors almost immediately. CJ Moses, Amazon’s security chief, warned that with AI, more malicious actors can move within hours, or even minutes, of vulnerability details going public.</p><p>Sansec went further, predicting mass exploitation within 15 minutes of the patch going public. To be clear, <strong>that is a prediction, not a confirmed event</strong>.</p><h4 id="so-is-it-being-exploited-or-not">So is it being exploited or&nbsp;not?</h4><p>The honest answer is that sources don’t agree yet.</p><figure><img src="img/1_YMeY8wIS0MxfT3tonF2WMg.png" alt="Table of who sees PHP2Shell exploited: Amazon, Cloudflare, Patchstack, Aikido and Hadrian report attacks, watchTowr only attempts without success, CISA and Huntress none so far" width="1024" height="572"></figure><ul><li><strong>Amazon:</strong> Saw an exploitation attempt on Oct 17 and concludes PHP2Shell is now being broadly exploited.</li><li><strong>watchTowr:</strong> Sees exploitation attempts on both CVEs via its honeypots, but SecurityWeek reports watchTowr had not observed successful attempts.</li><li><strong>Cloudflare:</strong> Observed early attacks.</li><li><strong>Patchstack:</strong> Confirmed multiple real exploitation incidents.</li><li><strong>Aikido and Hadrian:</strong> Report exploitation.</li><li><strong>CISA:</strong> Had not observed exploitation at the time of its alert; neither CVE is in the KEV catalog.</li><li><strong>Huntress:</strong> No exploitation on partner systems as of 20:30 UTC on Oct 21.</li></ul><p>The overall picture: there is definitely a lot of scanning and attempted exploitation, with signs of real attacks from some sources. But at disclosure time, there was no clear public evidence of large-scale compromise of customer systems. The situation is still developing. In practice, <strong>treat it as actively exploited</strong>.</p><h3 id="php2shell-isnt-the-first-case-and-wont-be-the-last">PHP2Shell isn’t the first case, and won’t be the&nbsp;last</h3><p>Looking back over the past two years, this is the latest point on a trend that has been building steadily:</p><ul><li><strong>Google Big Sleep:</strong> A project from Google Project Zero and DeepMind. In November 2024 it found a stack buffer underflow in SQLite’s <code>seriesBestIndex</code> function in a development branch. The team said it was likely the first public example of an AI agent finding a previously unknown, exploitable memory safety issue in widely used real-world software. In July 2025, Big Sleep found and helped stop exploitation of an SQLite flaw (CVE-2025-6965), which Google claims was the first time an AI agent directly foiled a real-world exploitation effort.</li><li><strong>DARPA AI Cyber Challenge (AIxCC):</strong> Results were announced at DEF CON 33 in August 2025. Competing teams’ autonomous AI systems found 54 synthetic vulnerabilities and patched 43, across 54 million lines of code, and also found 18 real, unplanted vulnerabilities. Team Atlanta won the $4 million top prize. Reported figures put the average cost at about $152 per patch and about 45 minutes per patch.</li><li><strong>React2Shell (CVE-2025–55182):</strong> A CVSS 10.0 RCE in React Server Components and Next.js in December 2025, and a case study in shrinking timelines. Amazon and Cloudflare saw attacks within hours of disclosure, China-linked groups were involved, a public PoC appeared within 30 hours of the patch, and attackers were reported to deploy implants within 36 seconds of a successful compromise.</li></ul><h4 id="a-double-edged-sword">A double-edged sword</h4><figure><img src="img/1_etRAtzdgOdDiKl2tKkQF5Q.png" alt="Illustration of one chip whose circuits grow into a teal shield protecting servers on the left and an orange sword on the right" width="1024" height="572"></figure><p><strong>Defenders</strong> gain tools that can find and fix vulnerabilities that went unnoticed for years. OpenAI promotes the idea of a “Defender’s Window”: if AI finds a flaw before attackers do, defenders get time to prepare.</p><p><strong>Attackers</strong> benefit too. AI sharply cuts the cost and time of building complex exploits. Bugs that used to be “too hard to be worth it” become practical targets.</p><p><strong>Open-source maintainers</strong> may be under the most pressure. The PHP case shows that software underpinning much of the web is maintained by small, underfunded teams. The PHP Foundation responded by creating an Ecosystem Security Team in May, hiring more engineers, switching from consensus to majority-vote decisions, and calling on companies that depend on PHP to help fund security work.</p><p>The clearest lesson concerns <strong>patch timelines</strong>. The era when a bug’s complexity served as a natural shield is ending. Organizations should no longer count on days or weeks between disclosure and a working exploit.</p><h3 id="limitations-of-the-information-in-this-article">Limitations of the information in this&nbsp;article</h3><p>Before getting to what to do, here is a straight account of which data is solid and which deserves some skepticism.</p><ul><li><strong>Vendor claims:</strong> “One researcher, a week, instead of a team for months” comes from Wiz, a Google company using Google’s own Gemini. There is no independent measurement. The “70% of the internet” framing is also Wiz’s.</li><li><strong>Independent measurement:</strong> The 69.3% PHP share and the WordPress figures come from W3Techs, which only counts sites whose server-side language or CMS it can identify, not every site in the world.</li><li><strong>CVSS scores:</strong> Assigned by the PHP team.</li><li><strong>Exploitation status:</strong> Each security vendor reports from its own honeypots and customers, so their views differ. “Exploitation attempts observed” is not the same as “successful compromise,” and government agencies like CISA had not confirmed exploitation.</li><li><strong>AIxCC figures:</strong> The $152 and 45-minute per-patch numbers are reported from a competition, a controlled environment, not testing on real enterprise systems.</li><li><strong>Predictions and estimates:</strong> Sansec’s 15-minute figure is a prediction. Talos’s estimate that roughly half of internet-facing PHP runs on branches with no official updates is based on open-source data.</li><li><strong>The story isn’t over:</strong> This was written on October 22, 2026, one day after the patch. Details may change in the coming days.</li></ul><h3 id="a-view-from-thailand">A view from&nbsp;Thailand</h3><p>Thailand relies heavily on PHP: government sites, SME sites, online shops and countless WordPress installs. The risk is close to home.</p><p>Thai security outlets TechTalkThai and i-secure covered the news and patching guidance from October 22, while several mainstream outlets reported on websites worldwide going temporarily offline.</p><p>On the policy side, Prof. Dr. Yodchanan Wongsawat, Deputy Prime Minister and Minister of Higher Education, Science, Research and Innovation, posted a warning and directed agencies under the ministry, especially universities and medical school hospitals, to act in three steps:</p><ul><li><strong>Prepare:</strong> Have IT teams inventory all websites and systems running PHP, starting with patient data systems and student databases.</li><li><strong>Contain the risk:</strong> Enable additional protections at the network or cloud layer while waiting to upgrade, and monitor for unusual access.</li><li><strong>Fix:</strong> Test and upgrade to a patched PHP version as soon as possible.</li></ul><p>He stressed that there is no need to panic yet, but that this is a very important moment.</p><p>Thailand’s Personal Data Protection Committee office (PDPC) issued four recommendations: inventory systems and sites using PHP, update to a patched version, review logs for abnormal behavior, and follow data breach response procedures if anything abnormal is found.</p><p>Notably, at the time of writing <strong>no Thai-language advisory specific to PHP2Shell had been found from Thailand’s National Cyber Security Agency (NCSA) or ThaiCERT</strong>, only a mention in NCSA’s daily threat news roundup citing foreign coverage. In the meantime, organizations should rely on PHP’s official advisory and foreign agencies such as CISA and the UK NCSC.</p><h3 id="a-checklist-you-can-work-through-today">A checklist you can work through&nbsp;today</h3><figure><img src="img/1_etRAtzdgOdDiKl2tKkQF5Q.png" alt="Illustration of one chip whose circuits grow into a teal shield protecting servers on the left and an orange sword on the right" width="1024" height="572"></figure><h4 id="step-1-know-where-php-lives">Step 1: Know where PHP&nbsp;lives</h4><ul><li>Inventory every PHP instance in your infrastructure, starting with internet-facing systems. The UK NCSC advises not to limit the search to old versions, since every version may be affected.</li><li>Useful commands: <code>php -v</code>, <code>php-fpm -v</code>, <code>dpkg -l | grep -i php</code> or <code>rpm -qa | grep -i php</code></li><li>Don’t forget software that embeds PHP, such as network devices, appliances and SaaS products that bundle it.</li></ul><h4 id="step-2-patch-then-restart">Step 2: Patch, then&nbsp;restart</h4><ul><li>Update to PHP 8.5.12, 8.4.27, 8.3.36 or 8.2.35, or install patched packages from your distro or vendor (Linux distributions and LTS vendors received patches in advance).</li><li><strong>Restart all PHP workers</strong> after updating. This is the step people forget most. If old workers are still running, you are effectively unpatched.</li></ul><h4 id="step-3-if-you-cant-patch-immediately">Step 3: If you can’t patch immediately</h4><p>These measures only reduce risk. They are not a complete fix.</p><ul><li>Set <code>memory_limit=-1</code> at an admin level that applications cannot override</li><li>Lower <code>post_max_size</code></li><li>Disable <code>session.upload_progress.enabled=Off</code></li><li>On PHP 8.5, set <code>fatal_error_backtraces=0</code></li><li>Limit request size and field count at the WAF or reverse proxy</li><li>The PHP team warns that per-request&nbsp;<code>.ini</code> changes may not be effective</li></ul><h4 id="step-4-if-youre-on-php-8-1-or-older">Step 4: If you’re on PHP 8.1 or&nbsp;older</h4><ul><li>There is no full official patch. CISA recommends considering taking systems offline until you can move to a supported version.</li><li>If you build from source, limited source backports exist for 7.4, 8.0 and 8.1.</li></ul><h4 id="step-5-hunt-for-signs-of-compromise">Step 5: Hunt for signs of compromise</h4><ul><li>Look back to at least October 17, per Amazon’s guidance.</li><li>Look for PHP workers (php-fpm, php-cgi, httpd, apache2) spawning shells or download tools.</li><li>Find new or modified&nbsp;<code>.php</code> files in upload directories, e.g. <code>find /var/www -name "*.php" -type f -newermt 2026-10-17</code></li><li>Specific signals Wiz highlights: unusual multipart requests followed by memory-limit errors or repeated HTTP 500s, abnormally large or malformed <code>PHPSESSID</code> cookies, and PHP workers crashing and respawning without explanation.</li></ul><h3 id="closing-the-shield-called-complexity-is-wearing-thin">Closing: the shield called “complexity” is wearing&nbsp;thin</h3><p>For decades, security has leaned on a quiet assumption: a bug that is hard enough to exploit is safe enough. PHP2Shell is a clear sign that assumption is breaking down. The flawed code sat there for over ten years, and the PHP team saw signs in 2024. What changed this year was the ability to turn a weakness into a working exploit, and the speed of doing so.</p><p>Still, it’s worth keeping perspective. In this case AI needed deeply knowledgeable humans to guide it, as Calif points out, and defenders used the very same tools to find and fix the bugs first.</p><p>For anyone running systems, the lessons you can apply right away are few:</p><ul><li><strong>Know your full inventory</strong>, because a flaw in foundational software hits every site you’ve forgotten about too.</li><li><strong>Shrink the gap between patch release and deployment</strong>, because that window may now be measured in hours.</li><li><strong>Start investigations from the first observed attack</strong>, not the disclosure date.</li><li><strong>Plan your way off end-of-life versions</strong> before the next vulnerability forces the move.</li></ul><p>And if you haven’t yet, the single most important task today is to <strong>update PHP and restart your workers</strong>.</p><p>How is your organization handling PHP2Shell? Did you patch in time, what got in the way, or do you have legacy systems you still can’t move? And in the long run, do you think AI will help defenders or attackers more? Share your take in the comments.</p><h3 id="references">References</h3><h4 id="official-sources">Official sources</h4><ul><li><a href="https://www.cisa.gov/news-events/alerts/2026/10/21/critical-vulnerabilities-php-require-immediate-patching">CISA: Critical Vulnerabilities in PHP Require Immediate Patching</a></li><li><a href="https://www.ncsc.gov.uk/news/critical-security-issue-affecting-php">UK NCSC: Critical security issue affecting PHP</a></li><li><a href="https://aws.amazon.com/blogs/security/amazon-threat-intelligence-identifies-php2shell-exploitation-prior-to-public-disclosure-in-madpot/">Amazon Threat Intelligence: PHP2Shell exploitation prior to public disclosure in MadPot</a></li><li><a href="https://sec.cloudapps.cisco.com/security/center/content/CiscoSecurityAdvisory/cisco-sa-php-october26-Jj384Daq">Cisco Security Advisory: Vulnerabilities in PHP Affecting Cisco Products</a></li><li><a href="https://ubuntu.com/blog/php2shell-vulnerability-fixes-available">Ubuntu: PHP2Shell vulnerability fixes available</a></li><li><a href="https://www.darpa.mil/news/2025/aixcc-results">DARPA: AIxCC results</a></li><li><a href="https://w3techs.com/technologies/details/pl-php">W3Techs: Usage statistics of PHP</a></li></ul><h4 id="analysis">Analysis</h4><ul><li><a href="https://www.wiz.io/blog/php2shell-php-rce">Wiz Research: PHP2Shell</a></li><li><a href="https://www.tenable.com/blog/php2shell-cve-2026-109618-cve-2026-109619-frequently-asked-questions-about-critical-php-remote">Tenable: PHP2Shell FAQ</a></li><li><a href="https://www.rapid7.com/blog/post/etr-cve-2026-109618-and-cve-2026-109619-critical-unauthenticated-remote-code-execution-in-php/">Rapid7: CVE-2026–109618 and CVE-2026–109619</a></li><li><a href="https://www.huntress.com/blog/php2shell-leaked-critical-php-vulnerabilities">Huntress: Rapid Response php2shell</a></li><li><a href="https://watchtowr.com/intelligence/php-remote-code-execution-php2shell/">watchTowr: PHP2Shell</a></li><li><a href="https://watchtowr.com/intelligence/php-cve-2026-109618-faq/">watchTowr: PHP2Shell FAQ</a></li><li><a href="https://sansec.io/research/php2shell">Sansec: PHP2Shell</a></li><li><a href="https://socradar.io/blog/php2shell-cve-2026-109618-cve-2026-109619/">SOCRadar: PHP2Shell</a></li><li><a href="https://brandefense.io/blog/php2shell-php-rce-cve-2026-109618-109619/">Brandefense: PHP2Shell</a></li><li><a href="https://www.imperva.com/blog/php2shell-vulnerability-updates/">Imperva: PHP2Shell vulnerability updates</a></li><li><a href="https://www.sentinelone.com/blog/stopping-php2shell-how-sentinelone-protects-customers-from-this-attack-technique/">SentinelOne: Stopping PHP2Shell</a></li><li><a href="https://blog.qualys.com/vulnerabilities-threat-research/2026/10/20/php-announces-critical-security-release-for-two-vulnerabilities">Qualys: PHP security release for two vulnerabilities</a></li><li><a href="https://safeguard.sh/resources/blog/patch-the-planet-ai-agents-vulnerability-coordination">Safeguard: Patch the Planet and AI agents</a></li><li><a href="https://safeguard.sh/resources/blog/php2shell-how-hard-to-exploit-php-foundation-changes">Safeguard: How hard is PHP2Shell to exploit</a></li><li><a href="https://deadneurons.substack.com/p/php2shell-explained-php2shell-was">Dead Neurons: PHP2Shell explained</a></li><li><a href="https://taoisthacker.substack.com/p/php2shell-the-bug-was-a-decision">Taoist Hacker: The bug was a decision</a></li><li><a href="https://www.darktrace.com/blog/react2shell-how-opportunist-attackers-exploited-cve-2025-55182-within-hours">Darktrace: React2Shell</a></li></ul><h4 id="news">News</h4><ul><li><a href="https://fortune.com/2026/10/21/ai-tools-discovered-the-php-vulnerability-that-could-take-down-70-of-the-internet-now-the-race-is-on-to-patch-it-before-ai-powered-hackers-attack/">Fortune: AI tools discovered the PHP vulnerability</a></li><li><a href="https://www.helpnetsecurity.com/2026/10/21/php2shell-php-vulnerabilities-patched-cve-2026-109618-cve-2026-109619/">Help Net Security: PHP2Shell patched</a></li><li><a href="https://thehackernews.com/2026/10/php-issues-emergency-patches-for-two.html">The Hacker News: PHP issues emergency patches</a></li><li><a href="https://thehackernews.com/2026/10/someone-tried-to-exploit-php2shell-4.html">The Hacker News: Exploitation attempt four days before disclosure</a></li><li><a href="https://www.securityweek.com/php2shell-patches-land-as-first-exploitation-attempts-hit-sensors/">SecurityWeek: Patches land as first exploitation attempts hit sensors</a></li><li><a href="https://www.securityweek.com/php2shell-mass-exploitation-looms-for-leaked-critical-php-flaws/">SecurityWeek: Mass exploitation looms</a></li><li><a href="https://decrypt.co/381567/who-found-php-bug-governments-unplug-websites-chatgpt">Decrypt: Who found the PHP bug</a></li><li><a href="https://gigazine.net/gsc_news/en/20261022-php2shell-wiz-openai-calif/">GIGAZINE: PHP2Shell, Wiz, OpenAI and Calif</a></li><li><a href="https://daily.dev/posts/php-knew-about-one-of-the-flaws-in-2024-but-could-not-agree-a-fix-7laxopvqv">daily.dev: PHP knew about one of the flaws in 2024</a></li><li><a href="https://gbhackers.com/googles-ai-big-sleep-detects-critical-sqlite-0-day/">GBHackers: Google Big Sleep detects SQLite 0-day</a></li><li><a href="https://www.bleepingcomputer.com/news/security/react2shell-critical-flaw-actively-exploited-in-china-linked-attacks/">BleepingComputer: React2Shell actively exploited</a></li><li><a href="https://www.techtalkthai.com/php-emergency-patches-critical-php2shell-remote-code-execution-flaws/">TechTalkThai (Thai): PHP emergency patches for PHP2Shell</a></li><li><a href="https://www.i-secure.co.th/2026/10/php-%E0%B8%AD%E0%B8%AD%E0%B8%81%E0%B9%81%E0%B8%9E%E0%B8%95%E0%B8%8A%E0%B9%8C%E0%B8%89%E0%B8%B8%E0%B8%81%E0%B9%80%E0%B8%89%E0%B8%B4%E0%B8%99%E0%B9%81%E0%B8%A5%E0%B9%89%E0%B8%A7-%E0%B9%80%E0%B8%9E/">i-secure (Thai): PHP releases emergency patch</a></li><li><a href="https://www.thaipost.net/x-cite-news/1093186/">Thai Post (Thai)</a></li><li><a href="https://www.thansettakij.com/economy/671989">Thansettakij (Thai)</a></li></ul>
