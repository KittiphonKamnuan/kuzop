+++
title = "Fixed, Then Broken Again: Inside the Exchange Online Failure That Took Down Microsoft 365"
description = "A timeline, the cause as Microsoft has explained it so far, what independent network monitors measured, who got hit, and what to prepare before the next one"
date = 2026-11-17T02:37:11Z
updated = 2026-11-17T02:37:11Z
slug = "fixed-then-broken-again-inside-the-exchange-online-failure-that-took-down-microsoft-365"

[taxonomies]
tags = ["outage", "microsoft-365", "it-infrastructure", "business-continuity", "cloud-computing"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/fixed-then-broken-again-inside-the-exchange-online-failure-that-took-down-microsoft-365-cc98b9f6810b"
post_id = "cc98b9f6810b"
story_id = "cc98b9f6810b"
twin_slug = "fixed-then-broken-again-inside-the-exchange-online-failure-that-took-down-microsoft-365"
twin_post_id = "80adb726e2a4"
reading_minutes = 15
word_count = 3651
cover = "img/1_PuqANGjl6DWfHQJkTaiEng.png"
cover_width = 1600
cover_height = 900
cover_alt = "Illustration of a world map of linked servers, some grey or glowing orange, with red crosses blocking several emails"

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "the-timeline"
level = 3
text = "The timeline"

[[extra.headings]]
id = "what-went-down-and-what-didnt"
level = 3
text = "What went down, and what didn’t"

[[extra.headings]]
id = "hit-hardest"
level = 3
text = "Hit hardest"

[[extra.headings]]
id = "knocked-out-as-a-side-effect"
level = 3
text = "Knocked out as a side effect"

[[extra.headings]]
id = "not-affected"
level = 3
text = "Not affected"

[[extra.headings]]
id = "why-copilot-and-ai-connectors-went-down-with-it"
level = 3
text = "Why Copilot and AI connectors went down with it"

[[extra.headings]]
id = "the-cause-what-microsoft-says-and-what-outsiders-saw"
level = 3
text = "The cause: what Microsoft says, and what outsiders saw"

[[extra.headings]]
id = "microsofts-latest-statement"
level = 3
text = "Microsoft’s latest statement"

[[extra.headings]]
id = "an-explanation-that-kept-shifting"
level = 3
text = "An explanation that kept shifting"

[[extra.headings]]
id = "how-it-failed-health-checks-that-knocked-servers-over-like-dominoes"
level = 3
text = "How it failed: health checks that knocked servers over like dominoes"

[[extra.headings]]
id = "retry-storm-why-recovered-servers-fell-over-again"
level = 3
text = "Retry storm: why recovered servers fell over again"

[[extra.headings]]
id = "the-numbers-from-independent-monitors"
level = 3
text = "The numbers from independent monitors"

[[extra.headings]]
id = "how-big-was-it-globally"
level = 3
text = "How big was it globally?"

[[extra.headings]]
id = "downdetector-numbers-and-what-they-cant-tell-you"
level = 3
text = "Downdetector numbers, and what they can’t tell you"

[[extra.headings]]
id = "finance"
level = 3
text = "Finance"

[[extra.headings]]
id = "airlines-and-logistics"
level = 3
text = "Airlines and logistics"

[[extra.headings]]
id = "governments-in-asia-pacific-and-the-us"
level = 3
text = "Governments in Asia-Pacific and the US"

[[extra.headings]]
id = "economic-cost-an-estimate-not-a-fact"
level = 3
text = "Economic cost: an estimate, not a fact"

[[extra.headings]]
id = "a-closer-look-at-thailand"
level = 3
text = "A closer look at Thailand"

[[extra.headings]]
id = "when-people-felt-it"
level = 3
text = "When people felt it"

[[extra.headings]]
id = "banks-and-insurers"
level = 3
text = "Banks and insurers"

[[extra.headings]]
id = "capital-markets"
level = 3
text = "Capital markets"

[[extra.headings]]
id = "government-and-business"
level = 3
text = "Government and business"

[[extra.headings]]
id = "how-it-compares-with-previous-major-outages"
level = 3
text = "How it compares with previous major outages"

[[extra.headings]]
id = "limits-of-the-information-in-this-article"
level = 3
text = "Limits of the information in this article"

[[extra.headings]]
id = "what-microsoft-reported-itself"
level = 3
text = "What Microsoft reported itself"

[[extra.headings]]
id = "independent-measurements"
level = 3
text = "Independent measurements"

[[extra.headings]]
id = "estimates-and-secondhand-reports"
level = 3
text = "Estimates and secondhand reports"

[[extra.headings]]
id = "time-window"
level = 3
text = "Time window"

[[extra.headings]]
id = "what-to-do-now"
level = 3
text = "What to do now"

[[extra.headings]]
id = "for-everyday-users"
level = 3
text = "For everyday users"

[[extra.headings]]
id = "for-it-teams-and-leadership"
level = 3
text = "For IT teams and leadership"

[[extra.headings]]
id = "closing-thoughts"
level = 3
text = "Closing thoughts"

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
id = "1*PuqANGjl6DWfHQJkTaiEng"
file = "1_PuqANGjl6DWfHQJkTaiEng.png"
src = "img/1_PuqANGjl6DWfHQJkTaiEng.png"
width = 1600
height = 900
alt = "Illustration of a world map of linked servers, some grey or glowing orange, with red crosses blocking several emails"
original_url = "https://cdn-images-1.medium.com/max/1024/1*PuqANGjl6DWfHQJkTaiEng.png"

[[extra.images]]
id = "1*XzChTcOlqMYOtrzT86tBCA"
file = "1_XzChTcOlqMYOtrzT86tBCA.png"
src = "img/1_XzChTcOlqMYOtrzT86tBCA.png"
width = 1024
height = 576
alt = "Outage timeline in 14 steps, Thailand time (UTC+7): starts Nov 12 at 23:17, fixes not working at 05:09, recovered servers fail again ~07:00-08:06, mail queues near normal ~21:00, Microsoft apologizes ~23:57"
original_url = "https://cdn-images-1.medium.com/max/1024/1*XzChTcOlqMYOtrzT86tBCA.png"

[[extra.images]]
id = "1*vbrEdCBJFPzlPdA6lUVJeg"
file = "1_vbrEdCBJFPzlPdA6lUVJeg.png"
src = "img/1_vbrEdCBJFPzlPdA6lUVJeg.png"
width = 1024
height = 576
alt = "Illustration of robot arms lifting a server out of a row while traffic floods the rest, which glow orange and topple"
original_url = "https://cdn-images-1.medium.com/max/1024/1*vbrEdCBJFPzlPdA6lUVJeg.png"

[[extra.images]]
id = "1*8bvdLkibpFxBA09356xANQ"
file = "1_8bvdLkibpFxBA09356xANQ.png"
src = "img/1_8bvdLkibpFxBA09356xANQ.png"
width = 1024
height = 576
alt = "Independent monitoring table: Kentik saw Exchange Online traffic ~85% below expected for 17 h 45 min; Cloudflare saw requests triple, time-to-first-byte go from ~10 ms to 90 ms and about 1 in 3 Entra ID requests fail"
original_url = "https://cdn-images-1.medium.com/max/1024/1*8bvdLkibpFxBA09356xANQ.png"

[[extra.images]]
id = "1*RXn_RCa0nPO5KF0iTD-XJQ"
file = "1_RXn_RCa0nPO5KF0iTD-XJQ.png"
src = "img/1_RXn_RCa0nPO5KF0iTD-XJQ.png"
width = 1024
height = 576
alt = "Illustration of an office where screens are stuck loading and staff use phones, handwritten notes and a fax machine"
original_url = "https://cdn-images-1.medium.com/max/1024/1*RXn_RCa0nPO5KF0iTD-XJQ.png"

[[extra.images]]
id = "1*-7S-LihR-sGjfUb71xZgAg"
file = "1_-7S-LihR-sGjfUb71xZgAg.png"
src = "img/1_-7S-LihR-sGjfUb71xZgAg.png"
width = 1024
height = 576
alt = "Table of five outages: CrowdStrike (Jul 2024) ~8.5 million Windows devices, Azure Front Door ~8.5 hours, Microsoft 365 in Jan 2026 ~10 hours, in Aug-Sep several days, and in Nov 2026 ~18 hours severe across 74 countries"
original_url = "https://cdn-images-1.medium.com/max/1024/1*-7S-LihR-sGjfUb71xZgAg.png"

[[extra.images]]
id = "1*BNoCyvz3vjTz3dJ5dNqRWQ"
file = "1_BNoCyvz3vjTz3dJ5dNqRWQ.png"
src = "img/1_BNoCyvz3vjTz3dJ5dNqRWQ.png"
width = 1024
height = 576
alt = "Illustration of five colleagues around a broken cloud link and its backups: a phone, paper, a desk phone and a second cloud"
original_url = "https://cdn-images-1.medium.com/max/1024/1*BNoCyvz3vjTz3dJ5dNqRWQ.png"
+++

<figure><img src="img/1_PuqANGjl6DWfHQJkTaiEng.png" alt="Illustration of a world map of linked servers, some grey or glowing orange, with red crosses blocking several emails" width="1600" height="900"></figure><p>At 22:09 UTC on Thursday, November 12, 2026, Microsoft posted the kind of status update no on-call engineer wants to write. The steps the team had been taking for hours were “not working as expected,” and a core process on the Exchange Online servers was overloaded.</p><p>Two hours later it got worse. Servers the engineers had managed to bring back fell over again the moment they started taking traffic. The reason was almost mundane: millions of devices around the world had been failing to connect all night, and as soon as capacity reappeared, they all piled in at once.</p><p>In Asia, that was the start of the Friday workday. Office workers opened Outlook and nothing arrived. Major banks in Thailand announced they were suspending email service. Japan’s government confirmed its information systems were affected. Trading desks in Hong Kong and Europe went back to phones, WhatsApp and fax.</p><p>The incident officially began at 16:17 UTC on November 12. The worst of it lasted roughly 18 hours, and it was nearly 25 hours before Microsoft apologized and gave a preliminary cause. This piece pulls together Microsoft’s own statements, data from independent network monitors (ThousandEyes, Kentik and Cloudflare), and international and Thai news coverage. <strong>All information here covers events up to the afternoon of November 13 (UTC).</strong> Anything Microsoft has published since then isn’t included.</p><h3 id="the-short-version">The short&nbsp;version</h3><ul><li><strong>What broke:</strong> Exchange Online, the backend behind Outlook, failed globally. The failure spread to Teams (calendar and meeting scheduling), SharePoint, Copilot, Defender, Intune and other services that depend on mail, calendars or shared identity. Azure itself was not down.</li><li><strong>How long:</strong> Roughly 18 hours of severe disruption (Kentik measured 17 hours 45 minutes). From the start of the incident to Microsoft’s apology was close to 25 hours.</li><li><strong>How big:</strong> Downdetector reports for Outlook peaked around 140,000 worldwide, and reports came from 74 countries and territories within about an hour.</li><li><strong>Why:</strong> Microsoft’s preliminary explanation is an issue introduced during an earlier network capacity upgrade that surfaced after a more recent network change. Not a cyberattack, not AI. The full post-incident report (PIR) hasn’t been published.</li><li><strong>Who felt it:</strong> Banks, trading desks, airlines, shipping companies, and governments across Asia-Pacific and the US. In Thailand, nine major banks suspended email while their apps and branches kept running. Thailand’s stock exchange confirmed trading was unaffected.</li><li><strong>What to do:</strong> Check that important emails from that window actually arrived, watch for phishing that exploits the outage, and if you run IT, set up a backup communication channel that doesn’t depend on Microsoft sign-in.</li></ul><h3 id="the-timeline">The timeline</h3><p>All times are UTC. Add 7 hours for Bangkok, 8 for Singapore or Hong Kong, 9 for Tokyo.</p><ul><li><strong>Nov 12, 14:45–15:53.</strong> A separate Teams incident (TM1550488) hits the Americas. Microsoft attributes it to internal resource contention and resolves it, but doesn’t say whether it’s related to what follows.</li><li><strong>Nov 12, 16:17.</strong> Official start of Exchange Online incident <strong>EX1550543</strong>.</li><li><strong>Nov 12, ~17:30–17:45.</strong> ThousandEyes, Kentik and Cloudflare see a global outage: connection resets, timeouts and HTTP 5xx errors.</li><li><strong>Nov 12, 17:54.</strong> Microsoft’s first post on X. It initially describes the problem as affecting the Americas, then expands it to all regions.</li><li><strong>Nov 12, 18:26.</strong> A broader incident, <strong>MO1550821</strong>, is opened, covering Teams, SharePoint, Copilot, Defender XDR and more.</li><li><strong>Nov 12, evening.</strong> All deployments are halted, servers are restarted, and an alternative health-check method is tested.</li><li><strong>Nov 12, 22:09.</strong> Microsoft says its mitigations are not working as expected and that a core process on the servers is overloaded.</li><li><strong>Nov 13, ~00:00–01:06.</strong> Recovered servers fail again once they take traffic. Microsoft starts reverting its most recent network change.</li><li><strong>Nov 13, 09:00.</strong> Cloudflare data still shows successful requests to Exchange near zero.</li><li><strong>Nov 13, 11:00–11:20.</strong> Asia-Pacific recovers first. Kentik sees traffic returning from 11:20.</li><li><strong>Nov 13, 12:00.</strong> Microsoft extends the email timeout to 48 hours so queued mail isn’t lost.</li><li><strong>Nov 13, ~14:00.</strong> Mail queues are close to normal.</li><li><strong>Nov 13, 14:56.</strong> The status page still shows “Service degradation,” with 20 services affected.</li><li><strong>Nov 13, ~16:57.</strong> Microsoft apologizes, shares a preliminary root cause, and commits to a full post-incident report.</li></ul><figure><img src="img/1_XzChTcOlqMYOtrzT86tBCA.png" alt="Outage timeline in 14 steps, Thailand time (UTC+7): starts Nov 12 at 23:17, fixes not working at 05:09, recovered servers fail again ~07:00-08:06, mail queues near normal ~21:00, Microsoft apologizes ~23:57" width="1024" height="576"></figure><p>Start times vary by source. Al Jazeera put it at around 16:00 GMT, Microsoft’s incident lists 16:17 UTC, and external monitors saw the severe phase from 17:30–17:45 UTC. The most likely reading is that the problem built up for a while before it became bad enough to measure clearly from outside.</p><p>The timing was rough for Asia. The outage began around midnight local time in Southeast Asia, wasn’t fixed overnight, and ran through the entire Friday workday. Asia-Pacific was the first region to recover, but that still meant early evening local time.</p><h3 id="what-went-down-and-what-didnt">What went down, and what&nbsp;didn’t</h3><p>A lot of headlines called this “Microsoft goes down.” Look closer and the thing that actually broke was Exchange Online, the mail system inside Microsoft 365. Everything else that failed did so because it relies on mail, calendars, or the same identity layer.</p><h3 id="hit-hardest">Hit hardest</h3><ul><li>Exchange Online and Outlook on every channel: web, desktop, mobile (EAS) and REST.</li><li>Consumer Outlook.com and Hotmail were affected too, not just business customers.</li></ul><h3 id="knocked-out-as-a-side-effect">Knocked out as a side&nbsp;effect</h3><ul><li><strong>Teams.</strong> Calls, chat and most meetings still worked, but calendars and meeting scheduling didn’t.</li><li><strong>SharePoint Online,</strong> including external file sharing.</li><li><strong>Microsoft 365 Copilot and Copilot Chat.</strong></li><li><strong>Security and management:</strong> Defender XDR, Defender for Office 365, Purview, Intune and the Microsoft 365 admin center.</li><li><strong>Other work tools:</strong> Planner, To Do, Power Apps, Power BI and Microsoft Graph.</li><li><strong>Identity.</strong> Cloudflare saw roughly 1 in 3 requests to Entra ID fail.</li></ul><h3 id="not-affected">Not affected</h3><ul><li>Microsoft’s status page showed Azure as healthy.</li><li>There were no credible reports of Xbox going down.</li></ul><h3 id="why-copilot-and-ai-connectors-went-down-with-it">Why Copilot and AI connectors went down with&nbsp;it</h3><p>This part matters if you build anything with AI on top of Microsoft 365. Copilot works by pulling your mail, calendar and files through Microsoft Graph. With Exchange down, Graph couldn’t answer, and Copilot had nothing to work with. The OpenAI and Anthropic connectors that plug into Microsoft 365 failed as well. Any automated workflow or AI agent that reads email and acts on it simply stopped.</p><p>None of this means AI caused the outage. Microsoft was explicit that it didn’t. But it shows how the more we stack on top of mail and calendars, the wider the blast radius when that foundation fails.</p><h3 id="the-cause-what-microsoft-says-and-what-outsiders-saw">The cause: what Microsoft says, and what outsiders saw</h3><h3 id="microsofts-latest-statement">Microsoft’s latest statement</h3><p>Microsoft described this as a technical issue unrelated to cyberattacks, AI or agents. In its account, the incident was introduced by a problem during an earlier network capacity upgrade, which surfaced after a more recent network change. The company said it had fixed the underlying issue, was restoring service to the remaining customers and regions step by step, and would publish a full post-incident report.</p><p>Charles Lamanna, an executive vice president at Microsoft, separately said there was no indication of malicious activity or a cyberattack. In Australia, Home Affairs Minister Tony Burke, who had been briefed by Jane Livesey, Microsoft’s president for Australia and New Zealand, told reporters in Sydney that Microsoft believed it was dealing with something similar to CrowdStrike in some respects: a faulty update (reported by NBC News and Al Jazeera).</p><h3 id="an-explanation-that-kept-shifting">An explanation that kept&nbsp;shifting</h3><p>If you followed Microsoft’s updates from the start, the story moved several times:</p><ul><li>First, the problem was described as “elevated load.”</li><li>Then Microsoft said the issue wasn’t caused by increased traffic.</li><li>Next, it said it hadn’t found any change that lined up with when the problem began.</li><li>Then it rolled back its most recent network change.</li><li>Finally, it pointed to the network capacity upgrade.</li></ul><p>Explanations changing mid-incident is normal. Teams learn as they go. But it does mean <strong>the current explanation is still preliminary</strong> and could change again when the PIR comes out.</p><h3 id="how-it-failed-health-checks-that-knocked-servers-over-like-dominoes">How it failed: health checks that knocked servers over like&nbsp;dominoes</h3><p>During the incident, Microsoft described the failure mechanism in some detail. In plain terms:</p><ul><li>An automated health check decides whether each server is fit to serve. Servers that fail are pulled out of rotation.</li><li>A large number of servers failed the health check at the same time and were pulled out together.</li><li>All the traffic landed on the servers that were left.</li><li>On those servers, the process responsible for establishing secure connections got overloaded and stopped processing.</li><li>Those servers then failed the health check too, got pulled out, and the load shifted onto an even smaller pool.</li></ul><p>That loop is a cascading failure. A mechanism designed to keep bad servers from taking work ended up accelerating the collapse of the whole fleet.</p><figure><img src="img/1_vbrEdCBJFPzlPdA6lUVJeg.png" alt="Illustration of robot arms lifting a server out of a row while traffic floods the rest, which glow orange and topple" width="1024" height="576"></figure><h3 id="retry-storm-why-recovered-servers-fell-over-again">Retry storm: why recovered servers fell over&nbsp;again</h3><p>This explains the scene at the top of this article, where servers came back and immediately died.</p><p>When an app like Outlook can’t reach its server, it doesn’t give up. It keeps retrying. Picture millions of devices worldwide that have been retrying for hours. The moment a batch of servers comes back online, they all rush in at once, and the freshly recovered machines are overwhelmed before they’ve had a chance to stabilize.</p><p>External data shows this clearly. Kentik found devices opening 70% more connections than normal while getting back only about 27% of the usual responses. Cloudflare saw requests to Exchange triple between 19:15 and 20:30 UTC, which it attributed to clients and apps retrying.</p><p>Put the two together and you get a consistent picture. The problem didn’t start with an organic surge in traffic, which matches what Microsoft said. But once things began to break, client retries piled on and knocked newly recovered servers back down. Whether the network change was the real root cause or just the trigger that exposed a hidden problem is a question for the PIR.</p><h3 id="the-numbers-from-independent-monitors">The numbers from independent monitors</h3><p>These figures come from companies that measure networks from the outside, not from Microsoft. That makes them a useful check on Microsoft’s account.</p><ul><li><strong>ThousandEyes (Cisco):</strong> Started seeing problems around 17:30 UTC, including connection resets, refused connections, timeouts, HTTP 5xx errors, and significant traffic loss inside Microsoft’s network.</li><li><strong>Kentik:</strong> Doug Madory, director of internet analysis, said Exchange Online traffic ran about 85% below expected levels for roughly 18 hours. Kentik’s graph shows 17 hours 45 minutes, starting around 17:35 UTC, before recovery began at 11:20 UTC.</li><li><strong>Kentik (continued):</strong> Devices opened 70% more connections than normal but received only about 27% of normal responses. After recovery, traffic ran 19% above expected as backlogged mail flowed in all at once.</li><li><strong>Cloudflare Radar:</strong> Requests to Exchange tripled between 19:15 and 20:30 UTC. Median time-to-first-byte for Exchange rose from about 10 ms to 90 ms, and for Entra ID from 155 ms to over 200 ms. Around 1 in 3 requests to Entra ID failed.</li></ul><figure><img src="img/1_8bvdLkibpFxBA09356xANQ.png" alt="Independent monitoring table: Kentik saw Exchange Online traffic ~85% below expected for 17 h 45 min; Cloudflare saw requests triple, time-to-first-byte go from ~10 ms to 90 ms and about 1 in 3 Entra ID requests fail" width="1024" height="576"></figure><h3 id="how-big-was-it-globally">How big was it globally?</h3><p>CNBC called it one of the biggest server issues Microsoft has ever had, and it’s the largest Microsoft incident of 2026.</p><h3 id="downdetector-numbers-and-what-they-cant-tell-you">Downdetector numbers, and what they can’t tell&nbsp;you</h3><ul><li>In the US, Outlook problem reports peaked above 130,000 (Reuters).</li><li>Worldwide, reports peaked around 140,000 on Thursday night, more than 2,000 times the normal level (Proactive).</li><li>Downdetector posted on X that reports spread to 74 countries and territories within about an hour.</li><li>Between 17:00 and 18:55 UTC, nearly 3 in 10 reports came from outside the US (CNN).</li></ul><p>Read these with care. Downdetector counts people who go to the site and file a report, not people who couldn’t work. Most affected users never report anything, so the real number is far higher. Outlets also quote different figures, from 130,000 to nearly 140,000 to 138,000, because they’re counting different regions and time windows.</p><h3 id="finance">Finance</h3><ul><li>Trading desks fell back on phones, WhatsApp and fax.</li><li>Deutsche Bank’s email worked intermittently. Euronext and Nasdaq reported email problems.</li><li>Goldman Sachs and Morgan Stanley bankers in Hong Kong couldn’t get into email or Teams.</li><li>Richemont postponed its earnings release.</li></ul><h3 id="airlines-and-logistics">Airlines and logistics</h3><ul><li>Alaska Airlines, IndiGo and Akasa Air said their email customer-service channels were affected.</li><li>Air India had to reroute email.</li><li>Maersk warned customers that email updates could be delayed.</li></ul><h3 id="governments-in-asia-pacific-and-the-us">Governments in Asia-Pacific and the&nbsp;US</h3><ul><li>Singapore government email went down.</li><li>Japan’s government confirmed its information systems were affected, and some agencies went back to paper.</li><li>The Supreme Court of the Philippines was affected.</li><li>In Australia, ASIO and the Australian Federal Police were affected, some schools cancelled online classes, and New South Wales online courts were disrupted.</li><li>In the US, the House of Representatives was affected.</li></ul><figure><img src="img/1_RXn_RCa0nPO5KF0iTD-XJQ.png" alt="Illustration of an office where screens are stuck loading and staff use phones, handwritten notes and a fax machine" width="1024" height="576"></figure><h3 id="economic-cost-an-estimate-not-a-fact">Economic cost: an estimate, not a&nbsp;fact</h3><p>Patrick Anderson, CEO of Anderson Economic Group, told CNN that as many as 26 million users on Thursday and 51 million on Friday may have been affected badly enough to cause economic losses. Including refund claims, he said total damage could exceed $7 billion.</p><p><strong>That figure is a think-tank estimate, not a confirmed number.</strong> If you see it in a headline presented as fact, treat it with some caution.</p><h3 id="a-closer-look-at-thailand">A closer look at&nbsp;Thailand</h3><p>Thailand is a useful case study because the impact was well documented and shows clearly which systems were tied to Microsoft email and which weren’t.</p><h3 id="when-people-felt-it">When people felt&nbsp;it</h3><p>Thai broadcaster PPTV reported that Downdetector Thailand began logging Microsoft 365 reports at 00:44 local time on November 13 (17:44 UTC on November 12), rising to 213 reports by 08:59 local time. Of those:</p><ul><li>More than 50% couldn’t get into the app.</li><li>27% couldn’t log in.</li><li>15% had problems on the web.</li></ul><p>213 doesn’t sound like much, but it’s a single point in time and only counts people who filed reports. Announcements from banks and other institutions give a clearer picture of the real impact.</p><h3 id="banks-and-insurers">Banks and&nbsp;insurers</h3><p>Krungthai, Bangkok Bank, Kasikornbank, SCB, ttb, Krungsri, BAAC, TISCO and the Government Savings Bank all announced that their email systems were down or that email service was temporarily suspended. Customers were directed to call centers, LINE or branches instead. <strong>Banking apps and branch services kept working normally.</strong> Insurer Generali said claim documents sent by email might be delayed.</p><h3 id="capital-markets">Capital markets</h3><p>Tiraphan Sanphakit, deputy managing director of the Stock Exchange of Thailand, confirmed that trading, clearing and settlement, the depository, and the listed-company disclosure system were all running normally. Only incoming email was affected. Thailand’s Securities and Exchange Commission said it was monitoring the situation.</p><p>The exchange is a good example of getting it right. Its core systems were separated from email, so when email failed, the work that mattered kept going.</p><h3 id="government-and-business">Government and&nbsp;business</h3><p>Thailand’s prime minister said the incident likely wasn’t related to a cyberattack but that he wanted the details checked first. The Federation of Thai Industries urged businesses to prepare their responses.</p><h3 id="how-it-compares-with-previous-major-outages">How it compares with previous major&nbsp;outages</h3><p>To put this one in context, here are the major Microsoft-related incidents of the past two years:</p><ul><li><strong>CrowdStrike (July 19, 2024):</strong> A faulty update from third-party security vendor CrowdStrike crashed about 8.5 million Windows devices. Airports, hospitals and banks worldwide were disrupted, and fully restoring machines took several days.</li><li><strong>Azure Front Door (October 29–30, 2025):</strong> An inadvertent configuration change in AFD caused about 8.5 hours of disruption (15:41–00:05 UTC), hitting Azure, Microsoft 365, Xbox, Minecraft and many customer websites, including airlines.</li><li><strong>Microsoft 365 (January 22–23, 2026):</strong> Part of the North American infrastructure couldn’t process traffic due to high load during maintenance. About 10 hours, mostly in North America.</li><li><strong>Microsoft 365 (August 31–September 3, 2026):</strong> A core authentication configuration problem caused a multi-day global outage, with the incident closed on September 3.</li><li><strong>Microsoft 365 (November 12–13, 2026):</strong> A network capacity upgrade issue that triggered cascading health-check failures (preliminary cause). Roughly 18 hours severe and about 25 hours to broad recovery, across 74 countries, mainly hitting email and email-dependent services.</li></ul><figure><img src="img/1_-7S-LihR-sGjfUb71xZgAg.png" alt="Table of five outages: CrowdStrike (Jul 2024) ~8.5 million Windows devices, Azure Front Door ~8.5 hours, Microsoft 365 in Jan 2026 ~10 hours, in Aug-Sep several days, and in Nov 2026 ~18 hours severe across 74 countries" width="1024" height="576"></figure><p>This one didn’t leave computers unable to boot the way CrowdStrike did. But it lasted about twice as long as the Azure Front Door outage, and it hit the main communication channel of governments and financial institutions directly.</p><p>The other thing not to overlook: <strong>this is the second major Microsoft 365 incident in less than three months,</strong> following the late August to early September outage. Across 2025 and 2026 a pattern repeats. A configuration error or internal change spreads across services through shared layers such as the edge, identity and the mail backend. Organizations should plan on the assumption that this will happen again, not treat it as a once-in-a-decade event.</p><h3 id="limits-of-the-information-in-this-article">Limits of the information in this&nbsp;article</h3><p>Not all of the information here carries the same weight, so here’s where each part comes from.</p><h3 id="what-microsoft-reported-itself">What Microsoft reported&nbsp;itself</h3><ul><li>The cause, the incident timeline, incident IDs EX1550543 and MO1550821, the count of 20 affected services, and the statement that this wasn’t a cyberattack all come from Microsoft’s status page and posts.</li><li>Microsoft’s explanation changed several times, and the full PIR hasn’t been published, so technical details could still change.</li></ul><h3 id="independent-measurements">Independent measurements</h3><ul><li>Traffic, latency and failure-rate figures come from ThousandEyes, Kentik and Cloudflare. They measure from outside and can see the network side, not what happened inside Microsoft’s systems.</li><li>Downdetector figures are counts of user reports, not counts of affected users, and different sources report different numbers.</li></ul><h3 id="estimates-and-secondhand-reports">Estimates and secondhand reports</h3><ul><li>The 26 million and 51 million user figures and the $7 billion damage estimate come from Anderson Economic Group.</li><li>Some details on financial-market impact, such as Richemont and the trading desks, come from outlets citing Bloomberg and Reuters secondhand.</li></ul><h3 id="time-window">Time window</h3><ul><li>The information covers events up to the afternoon of November 13 (UTC). At that point there was no official notice closing the incidents and no preliminary PIR. If you’re reading this later, check Microsoft’s latest status directly.</li></ul><h3 id="what-to-do-now">What to do&nbsp;now</h3><h3 id="for-everyday-users">For everyday&nbsp;users</h3><ul><li><strong>Check important emails from November 12–13.</strong> Both sent and expected. If you’re not sure something arrived, resend it or call to confirm. Queued mail may keep trickling in within the 48-hour window Microsoft extended.</li><li><strong>Watch for phishing and scam calls</strong> claiming to be IT or Microsoft and asking you to reset your password. Scammers love the aftermath of an outage.</li><li><strong>If you still have issues,</strong> close and reopen the app, or use desktop Outlook, which can still show mail it already downloaded. Don’t delete your profile or reinstall. The problem was on the server side.</li><li><strong>Bank customers</strong> can use the call center, app or branch. Financial transactions weren’t affected.</li></ul><h3 id="for-it-teams-and-leadership">For IT teams and leadership</h3><ul><li><strong>Track incidents EX1550543 and MO1550821</strong> in the Microsoft 365 admin center, or at status.cloud.microsoft if you can’t get in. Read the PIR when it’s out and compare the failure mechanism with your own systems, especially health checks and retry behavior.</li><li><strong>Calculate your SLA and claim service credits.</strong> Exchange Online guarantees 99.9% monthly uptime. If users were fully affected for about 18 hours, November uptime drops to roughly 97.5%, which falls in the range eligible for credits. The actual calculation is done in user-minutes per tenant, so your number may differ.</li><li><strong>Set up a backup communication channel that doesn’t use Microsoft identity.</strong> A LINE or Signal group for leadership, an offline phone list, or a backup email domain. Drill it every quarter. If your backup channel signs in through Entra ID, it can go down with everything else.</li><li><strong>Define a minimum viable service.</strong> Separate the systems that can’t stop, such as payments, trading and customer notifications, from email, the way the Thai stock exchange did.</li><li><strong>Review automations and AI agents</strong> that depend on Microsoft Graph or Copilot and give them a fallback. The OpenAI and Anthropic connectors went down this time too. If an important workflow runs through that path, know who picks up the work when it stops.</li><li><strong>Think at the policy level.</strong> Financial regulators should look at the concentration risk of relying on a single cloud provider in the business continuity plans of financial institutions.</li></ul><figure><img src="img/1_BNoCyvz3vjTz3dJ5dNqRWQ.png" alt="Illustration of five colleagues around a broken cloud link and its backups: a phone, paper, a desk phone and a second cloud" width="1024" height="576"></figure><h3 id="closing-thoughts">Closing thoughts</h3><p>If there’s one lesson from this outage, it’s that the system we think of as “just email” is actually the foundation for a lot of things we don’t think about: calendars, meeting scheduling, file sharing, security tooling, and the AI we’ve only recently plugged in. When the foundation goes down once, everything attached to it stops too.</p><p>What your organization controls isn’t whether Microsoft goes down again. It’s how your team talks to each other when it does, and which work has to keep moving no matter what.</p><p>What happened at your workplace between Thursday night and Friday? What did you use instead, and did your backup plan actually hold up? Tell me in the comments. I’d like to hear how different teams handled it.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://x.com/MSFT365Status/status/2120962673911181437">Microsoft 365 Status on X: incident update</a></li><li><a href="https://x.com/MSFT365Status/status/2121002505911857577">Microsoft 365 Status on X: incident update</a></li><li><a href="https://x.com/MSFT365Status/status/2121031935010951521">Microsoft 365 Status on X: incident update</a></li><li><a href="https://x.com/MSFT365Status/status/2121147053484937596">Microsoft 365 Status on X: incident update</a></li><li><a href="https://twitter.com/MSFT365Status/status/2121172248241348867">Microsoft 365 Status on X: incident update</a></li><li><a href="https://x.com/MSFT365Status/status/2121199246959378803">Microsoft 365 Status on X: incident update</a></li><li><a href="https://x.com/MSFT365Status/status/2121234739562450970">Microsoft 365 Status on X: incident update</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://x.com/thousandeyes/status/2121006955791618238">ThousandEyes on X: network measurements during the outage</a></li><li><a href="https://ppc.land/microsofts-outlook-is-back-and-it-brought-18-hours-of-mail-with-it/">PPC Land: Microsoft’s Outlook is back, and it brought 18 hours of mail with it</a></li><li><a href="https://windowsforum.com/news/exchange-online-outage-failed-health-checks-and-how-to-track-ex1550543.452127/">WindowsForum: Exchange Online outage, failed health checks, and tracking EX1550543</a></li><li><a href="https://windowsforum.com/news/microsoft-365-outage-server-health-checks-network-rollback-and-an-unconfirmed-root-cause.452150/">WindowsForum: Health checks, network rollback and an unconfirmed root cause</a></li><li><a href="https://windowsforum.com/news/microsoft-365-outage-investigation-secure-connection-overload-and-network-rollback.452133/">WindowsForum: Secure connection overload and network rollback</a></li><li><a href="https://windowsforum.com/news/exchange-online-ex1550543-delayed-mail-hybrid-impact-and-recovery-guidance.452155/">WindowsForum: Delayed mail, hybrid impact and recovery guidance</a></li><li><a href="https://windowsforum.com/news/microsoft-365-and-azure-outages-what-five-incidents-reveal-about-causes-and-recovery.452116/">WindowsForum: What five Microsoft 365 and Azure incidents reveal</a></li><li><a href="https://windowsforum.com/threads/azure-front-door-outage-2025-how-a-config-change-disrupted-azure-and-microsoft-services.387105/">WindowsForum: Azure Front Door outage 2025</a></li><li><a href="https://statusstack.com/blog/microsoft-365-exchange-online-outage-november-12-2026">StatusStack: Microsoft 365 Exchange Online outage, November 12, 2026</a></li><li><a href="https://statusstack.com/blog/microsoft-365-august-2026-outage">StatusStack: Microsoft 365 August 2026 outage</a></li><li><a href="https://lazyadmin.nl/office-365/microsoft-365-outage-november-2026/">LazyAdmin: Microsoft 365 outage November 2026</a></li><li><a href="https://convergedigest.com/microsoft-365-outage-second-day-authentication-routing-2026/">Converge Digest: Day two of the outage, authentication and routing</a></li><li><a href="https://petri.com/microsoft-deploys-patch-stabilize-microsoft-365-outage/">Petri: Microsoft deploys patch to stabilize Microsoft 365</a></li><li><a href="https://cxtoday.com/microsoft-outage-cut-agents-off-from-the-contact-center">CX Today: Microsoft outage cut agents off from the contact center</a></li><li><a href="https://en.wikipedia.org/wiki/2024_CrowdStrike-related_IT_outages">Wikipedia: 2024 CrowdStrike-related IT outages</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://www.cnn.com/2026/11/12/business/live-news/microsoft-global-outage-intl-hnk">CNN: Microsoft global outage live news</a></li><li><a href="https://www.cnbc.com/2026/11/12/microsoft-outage-outlook-aws-google.html">CNBC: Microsoft outage</a></li><li><a href="https://www.nbcnews.com/tech/tech-news/live-blog/microsoft-outage-outlook-teams-updates-fix-rcna609118">NBC News: Microsoft outage live blog</a></li><li><a href="https://www.aljazeera.com/news/2026/11/13/microsoft-hit-by-global-outages-what-happened-and-why">Al Jazeera: Microsoft hit by global outages, what happened and why</a></li><li><a href="https://www.theregister.com/saas/2026/11/13/microsofts-massive-m365-outage-stretches-past-20-hours-as-its-fixes-keep-failing/5309609">The Register: Microsoft’s massive M365 outage stretches past 20 hours</a></li><li><a href="https://www.theregister.com/2026/01/23/microsoft_365_outage/">The Register: Microsoft 365 outage, January 2026</a></li><li><a href="https://www.windowscentral.com/microsoft/we-are-deeply-sorry-microsoft-apologizes-for-major-outage-that-knocked-outlook-teams-and-microsoft-365-offline-for-24-hours-insists-it-wasnt-ai-that-caused-it">Windows Central: Microsoft apologizes for 24-hour outage</a></li><li><a href="https://www.bleepingcomputer.com/news/microsoft/massive-microsoft-365-outage-disrupts-outlook-teams-copilot-worldwide/">BleepingComputer: Massive Microsoft 365 outage disrupts Outlook, Teams, Copilot</a></li><li><a href="https://techcrunch.com/2026/11/12/microsofts-outlook-email-hit-by-new-outage/">TechCrunch: Microsoft’s Outlook email hit by new outage</a></li><li><a href="https://www.geekwire.com/2026/a-huge-pain-in-the-ass-microsoft-365-starts-to-recover-after-a-daylong-global-email-blackout/">GeekWire: Microsoft 365 starts to recover after a daylong email blackout</a></li><li><a href="https://asia.nikkei.com/business/technology/microsoft-outage-spills-into-asia-pacific-despite-partial-recovery">Nikkei Asia: Microsoft outage spills into Asia-Pacific</a></li><li><a href="https://www.techradar.com/news/live/outlook-outage-nov-2026">TechRadar: Outlook outage live</a></li><li><a href="https://www.pptvhd36.com/news/%E0%B9%84%E0%B8%AD%E0%B8%97%E0%B8%B5/287047">PPTV (Thai): Microsoft 365 outage in Thailand</a></li><li><a href="https://www.thaipbs.or.th/news/content/572662">Thai PBS (Thai)</a></li><li><a href="https://thestandard.co/microsoft-365-global-outage-impacts/">THE STANDARD (Thai): Impact of the Microsoft 365 global outage</a></li><li><a href="https://mgronline.com/onlinesection/detail/9690000108609">Manager Online (Thai)</a></li><li><a href="https://www.prachachat.net/finance/news-2096175">Prachachat Business (Thai)</a></li><li><a href="https://www.thansettakij.com/finance/673713">Thansettakij, finance (Thai)</a></li><li><a href="https://www.thansettakij.com/technology/673719">Thansettakij, technology (Thai)</a></li><li><a href="https://www.posttoday.com/business/stockholder/751937">Post Today (Thai)</a></li><li><a href="https://www.kaohoon.com/news/local/880859">Kaohoon (Thai)</a></li><li><a href="https://www.infoquest.co.th/2026/679248">InfoQuest (Thai)</a></li><li><a href="https://www.dailynews.co.th/news/6357119/">Daily News (Thai)</a></li><li><a href="https://www.naewna.com/n/top-stories/164509/">Naewna (Thai)</a></li><li><a href="https://www.matichon.co.th/foreign/news_5973473">Matichon (Thai)</a></li><li><a href="https://siamrath.co.th/economy/335324">Siam Rath (Thai)</a></li></ul>
