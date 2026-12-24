+++
title = "AI Found Weaknesses in the Cryptography That Protects the Internet."
description = "Two stories that got mixed up, the gap hybrid key exchange can’t close, and what to check in your TLS, SSH, JWT and libraries"
date = 2026-12-09T10:05:17Z
updated = 2026-12-09T10:05:17Z
slug = "ai-found-weaknesses-in-the-cryptography-that-protects-the-internet"

[taxonomies]
tags = ["software-development", "cryptography", "post-quantum-cryptography", "artificial-intelligence", "cybersecurity"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/ai-found-weaknesses-in-the-cryptography-that-protects-the-internet-64402f763380"
post_id = "64402f763380"
story_id = "64402f763380"
twin_slug = "ai-found-weaknesses-in-the-cryptography-that-protects-the-internet"
twin_post_id = "1acbc59a2046"
reading_minutes = 19
word_count = 4578
cover = "img/1_4o-FFmSPy-JnJaf-mymQUA.png"
cover_width = 1464
cover_height = 824
cover_alt = "Abstract drawing of an orange arc with small cracks beneath it, above a teal lattice dotted with points"
headline = "AI Found Weaknesses in the Cryptography That Protects the Internet. Nobody Will Say Which. Here’s What Developers Should Do Now"

[[extra.headings]]
id = "tl-dr"
level = 3
text = "TL;DR"

[[extra.headings]]
id = "timeline-a-lot-happened-at-once"
level = 3
text = "Timeline: a lot happened at once"

[[extra.headings]]
id = "story-one-anthropics-lattice-papers"
level = 3
text = "Story one: Anthropic’s lattice papers"

[[extra.headings]]
id = "what-the-papers-claim"
level = 3
text = "What the papers claim"

[[extra.headings]]
id = "why-ml-kem-isnt-broken"
level = 3
text = "Why ML-KEM isn’t broken"

[[extra.headings]]
id = "open-questions"
level = 3
text = "Open questions"

[[extra.headings]]
id = "story-two-the-weaknesses-nobody-will-name"
level = 3
text = "Story two: the weaknesses nobody will name"

[[extra.headings]]
id = "what-the-joint-statement-actually-says"
level = 3
text = "What the joint statement actually says"

[[extra.headings]]
id = "clues-from-the-nsa-advisory"
level = 3
text = "Clues from the NSA advisory"

[[extra.headings]]
id = "the-dissenting-view"
level = 3
text = "The dissenting view"

[[extra.headings]]
id = "the-report-that-openai-told-staff-to-stay-away-from-crypto-math"
level = 3
text = "The report that OpenAI told staff to stay away from crypto math"

[[extra.headings]]
id = "what-the-experts-are-saying"
level = 3
text = "What the experts are saying"

[[extra.headings]]
id = "withholding-the-methods-responsible-or-a-transparency-problem"
level = 3
text = "Withholding the methods: responsible, or a transparency problem?"

[[extra.headings]]
id = "the-case-for-responsible-disclosure"
level = 3
text = "The case for responsible disclosure"

[[extra.headings]]
id = "the-case-that-its-a-transparency-problem"
level = 3
text = "The case that it’s a transparency problem"

[[extra.headings]]
id = "ai-is-finding-real-bugs-edk-ii-and-other-cases"
level = 3
text = "AI is finding real bugs: EDK II and other cases"

[[extra.headings]]
id = "cve-2026-97631-a-bug-that-runs-before-secure-boot"
level = 3
text = "CVE-2026–97631: a bug that runs before Secure Boot"

[[extra.headings]]
id = "other-notable-cases"
level = 3
text = "Other notable cases"

[[extra.headings]]
id = "what-this-means-for-security-work"
level = 3
text = "What this means for security work"

[[extra.headings]]
id = "what-developers-should-do-now"
level = 3
text = "What developers should do now"

[[extra.headings]]
id = "first-understand-what-hybrid-does-and-doesnt-cover"
level = 3
text = "First, understand what hybrid does and doesn’t cover"

[[extra.headings]]
id = "tls"
level = 3
text = "TLS"

[[extra.headings]]
id = "ssh"
level = 3
text = "SSH"

[[extra.headings]]
id = "jwt"
level = 3
text = "JWT"

[[extra.headings]]
id = "libraries-by-language"
level = 3
text = "Libraries by language"

[[extra.headings]]
id = "firmware-and-servers"
level = 3
text = "Firmware and servers"

[[extra.headings]]
id = "a-plan-by-time-frame"
level = 3
text = "A plan by time frame"

[[extra.headings]]
id = "limitations-of-the-information-in-this-article"
level = 3
text = "Limitations of the information in this article"

[[extra.headings]]
id = "wrapping-up"
level = 3
text = "Wrapping up"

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
id = "1*4o-FFmSPy-JnJaf-mymQUA"
file = "1_4o-FFmSPy-JnJaf-mymQUA.png"
src = "img/1_4o-FFmSPy-JnJaf-mymQUA.png"
width = 1464
height = 824
alt = "Abstract drawing of an orange arc with small cracks beneath it, above a teal lattice dotted with points"
original_url = "https://cdn-images-1.medium.com/max/1024/1*4o-FFmSPy-JnJaf-mymQUA.png"

[[extra.images]]
id = "1*xSLcplp_4gbmoIMFKbFm4A"
file = "1_xSLcplp_4gbmoIMFKbFm4A.png"
src = "img/1_xSLcplp_4gbmoIMFKbFm4A.png"
width = 1024
height = 578
alt = "Timeline from October to December 2026: Oct 22 CVE-2026-97631 advisory, Nov 12 OpenAI memo, Nov 30 Anthropic's 4 lattice papers, Dec 1 to 3 responses from Cloudflare, Trail of Bits, NSA and NIST, Dec 5 joint statement"
original_url = "https://cdn-images-1.medium.com/max/1024/1*xSLcplp_4gbmoIMFKbFm4A.png"

[[extra.images]]
id = "1*7rVHuvPP4T7icv6xjdBmKA"
file = "1_7rVHuvPP4T7icv6xjdBmKA.png"
src = "img/1_7rVHuvPP4T7icv6xjdBmKA.png"
width = 1024
height = 574
alt = "Two unrelated stories side by side: the Nov 30 lattice papers are public and leave ML-KEM and ML-DSA unbroken; the Dec 5 weaknesses have no published methods or named algorithms"
original_url = "https://cdn-images-1.medium.com/max/1024/1*7rVHuvPP4T7icv6xjdBmKA.png"

[[extra.images]]
id = "1*VFFUjvpObf52HE6XHHnLyQ"
file = "1_VFFUjvpObf52HE6XHHnLyQ.png"
src = "img/1_VFFUjvpObf52HE6XHHnLyQ.png"
width = 1024
height = 577
alt = "Drawing of an orange beam passing through five teal lattice squares and fading until it is almost gone in the last one"
original_url = "https://cdn-images-1.medium.com/max/1024/1*VFFUjvpObf52HE6XHHnLyQ.png"

[[extra.images]]
id = "1*IiKrAVPfyX7mp9MoF24VVQ"
file = "1_IiKrAVPfyX7mp9MoF24VVQ.png"
src = "img/1_IiKrAVPfyX7mp9MoF24VVQ.png"
width = 1024
height = 577
alt = "Table of AI bug hunting: CVE-2026-97631 with CVSS 9.5, AWS Project C2 claiming 800+ bugs in 22 projects, DARPA AIxCC finding 54 of 63, OpenAI Aardvark with 92% recall and 10 CVEs, Anthropic x Mozilla with 22 Firefox flaws"
original_url = "https://cdn-images-1.medium.com/max/1024/1*IiKrAVPfyX7mp9MoF24VVQ.png"

[[extra.images]]
id = "1*xX5UKxK_seyurmGuSFB3gA"
file = "1_xX5UKxK_seyurmGuSFB3gA.png"
src = "img/1_xX5UKxK_seyurmGuSFB3gA.png"
width = 1024
height = 576
alt = "Comparison: hybrid key exchange keeps session keys safe if either X25519 or ML-KEM holds, while TLS certificates, JWTs, SSH keys and code signing still rely on ECDSA or EdDSA"
original_url = "https://cdn-images-1.medium.com/max/1024/1*xX5UKxK_seyurmGuSFB3gA.png"

[[extra.images]]
id = "1*E5ZZn3RObtqZRALauLnG_A"
file = "1_E5ZZn3RObtqZRALauLnG_A.png"
src = "img/1_E5ZZn3RObtqZRALauLnG_A.png"
width = 1024
height = 571
alt = "Table of post-quantum support: on by default in OpenSSL 3.5.0, Go 1.24, OpenSSH 10.0 and nginx with OpenSSL 3.5+; opt-in in Node.js 24.7.0, Python cryptography 48.0.0 and .NET 10; offered first in JDK 27 TLS"
original_url = "https://cdn-images-1.medium.com/max/1024/1*E5ZZn3RObtqZRALauLnG_A.png"
+++

<figure><img src="img/1_4o-FFmSPy-JnJaf-mymQUA.png" alt="Abstract drawing of an orange arc with small cracks beneath it, above a teal lattice dotted with points" width="1464" height="824"></figure><p>On December 5, 2026, Anthropic and OpenAI, two direct competitors, put out a joint statement. Unreleased models at each company had separately found mathematical weaknesses in some of the cryptography that protects the internet today. Both had already reported the findings to the US government, and both said plainly that they are “not publishing our methods or exact discovery timelines.”</p><p>What the statement left out: <strong>which algorithms are affected.</strong></p><p>A few days earlier, the NSA had advised moving to post-quantum cryptography (PQC) “immediately.” Anthropic had also just released papers describing a quantum attack on lattices, the math behind NIST’s PQC standards ML-KEM and ML-DSA. With all of this landing in the same week, the stories got blended together. Some people concluded AI had broken RSA. Others said PQC was broken. Based on the evidence available right now, neither is true.</p><p>This article tries to separate what’s confirmed by primary sources, what’s only been reported in the press, and what’s still guesswork. Then it ends with what developers can actually do with TLS, SSH, JWT and the libraries in each language.</p><h3 id="tl-dr">TL;DR</h3><ul><li><strong>These are two unrelated stories.</strong> Anthropic’s lattice papers (Nov 30) are fully public. The undisclosed weaknesses (Dec 5 statement) are a separate matter, and the joint statement itself says the two are unrelated.</li><li><strong>ML-KEM and ML-DSA are not broken.</strong> CIRG, NIST, Cloudflare and Trail of Bits all assessed the attack in the papers as needing far more resources than could ever be used in practice. The advice is to keep migrating to PQC, not to stop.</li><li><strong>No official source has named the affected algorithms.</strong> The Financial Times reported that RSA-2048 is not affected. Some experts read the NSA advisory as pointing at 256-bit elliptic curves such as P-256, X25519 and Ed25519, but that’s still inference.</li><li><strong>AI is finding real bugs.</strong> The latest example is CVE-2026–97631, an RCE in the EDK II PXE driver that runs before Secure Boot has checked anything. An Anthropic model and a Google team found it independently.</li><li><strong>What you can do now:</strong> check whether your TLS and SSH already use hybrid key exchange (often the default now), inventory your crypto usage with special attention to ECDSA/EdDSA signatures, which hybrid key exchange doesn’t protect, and design so you can swap algorithms.</li></ul><p>I use three labels throughout this article:</p><ul><li><strong>Confirmed</strong>: appears in a primary source, such as a company statement, a NIST or CIRG document, or a security advisory</li><li><strong>Reported</strong>: comes from the press or a secondary source and hasn’t been confirmed at the origin</li><li><strong>Speculation</strong>: an expert’s interpretation, or my own opinion</li></ul><h3 id="timeline-a-lot-happened-at-once">Timeline: a lot happened at&nbsp;once</h3><figure><img src="img/1_xSLcplp_4gbmoIMFKbFm4A.png" alt="Timeline from October to December 2026: Oct 22 CVE-2026-97631 advisory, Nov 12 OpenAI memo, Nov 30 Anthropic's 4 lattice papers, Dec 1 to 3 responses from Cloudflare, Trail of Bits, NSA and NIST, Dec 5 joint statement" width="1024" height="578"></figure><ul><li><strong>Early Sep:</strong> An internal Anthropic research model finds a bug in EDK II’s networking code (Reported, citing Anthropic’s post)</li><li><strong>Oct 22:</strong> TianoCore publishes advisory GHSA-99cj-7hg9-mp4m for CVE-2026–97631 (Confirmed)</li><li><strong>Nov 12:</strong> Mark Chen sends an internal OpenAI message telling staff to stop using AI on the math problems used to break encryption (Reported by The Information, published Nov 30)</li><li><strong>Nov 16:</strong> Anthropic shares its lattice results with some CIRG members in advance (Confirmed, per CIRG’s statement)</li><li><strong>Nov 28–29:</strong> A rumor that “AI can break RSA-2048” spreads widely (Reported)</li><li><strong>Nov 30:</strong> Anthropic releases four lattice papers with Lean 4 proofs, CIRG publishes its Initial Assessment the same day, and AWS announces Project C2 at re:Invent (Confirmed for the papers and CIRG)</li><li><strong>Dec 1:</strong> Cloudflare publishes “Post-quantum cryptography is still safe” and Trail of Bits publishes an FAQ (Confirmed)</li><li><strong>Dec 2:</strong> The NSA advises an immediate transition to PQC with an accompanying advisory, CISA/ONCD/NSA issue a joint statement, several tech companies issue a joint statement, and the UK NCSC issues a parallel statement (Confirmed)</li><li><strong>Dec 3:</strong> NIST says it remains confident in its PQC standards (Confirmed). The FT reports RSA-2048 is not affected, and the New York Times reports the NSA asked labs to stop crypto research (Reported)</li><li><strong>Dec 4:</strong> Shafi Goldwasser writes in Fortune that slowing research won’t stop adversaries</li><li><strong>Dec 5:</strong> Anthropic and OpenAI publish their joint statement (Confirmed)</li></ul><p>The list of companies that signed the Dec 2 statement doesn’t match across sources. Anthropic’s page lists nine: Amazon, Anthropic, Apple, Cloudflare, Google, Meta, Microsoft, OpenAI and Oracle. The text Bruce Schneier quoted lists eight, without Meta. Meta may have been added later, but I can’t confirm that.</p><figure><img src="img/1_7rVHuvPP4T7icv6xjdBmKA.png" alt="Two unrelated stories side by side: the Nov 30 lattice papers are public and leave ML-KEM and ML-DSA unbroken; the Dec 5 weaknesses have no published methods or named algorithms" width="1024" height="574"></figure><h3 id="story-one-anthropics-lattice-papers">Story one: Anthropic’s lattice&nbsp;papers</h3><h3 id="what-the-papers-claim">What the papers&nbsp;claim</h3><p>The main paper is <em>“Galactic quasi-polynomial quantum algorithms for integral and module lattices.”</em> It runs 283 pages and lives in the GitHub repo <code>anthropics/formal-math</code>. The other three papers add up to 258 pages (Confirmed).</p><p>The core result is a quantum algorithm that runs in quasi-polynomial time for certain module lattice problems: search Module-LWE with random small secrets and errors, and Module-SIS over power-of-two cyclotomic rings, with partial results for NTRU lattices too (Confirmed).</p><p>If you’re not a cryptographer, here’s a rough mental model. Problem difficulty splits into polynomial, which counts as “solvable,” and exponential, which counts as “hopeless.” Quasi-polynomial sits in between, far faster than exponential. In theory that’s a big result. But the word “galactic” in the title already tells you how enormous the real numbers are.</p><p>Anthropic also shipped formal proofs in Lean 4. Coverage reports 132 main theorems and 190 intermediate statements (Reported). Coverage also noted there was no accompanying post on anthropic.com when the papers came out (Reported).</p><figure><img src="img/1_VFFUjvpObf52HE6XHHnLyQ.png" alt="Drawing of an orange beam passing through five teal lattice squares and fading until it is almost gone in the last one" width="1024" height="577"></figure><h3 id="why-ml-kem-isnt-broken">Why ML-KEM isn’t&nbsp;broken</h3><p>CIRG (Cryptography Incident Review Group) summarized the attack’s complexity as npoly(k)·log(n), where k is the module rank and n is the ring degree.</p><p>In developer terms: ML-KEM fixes the ring degree at n = 256 and raises security by adding more “pieces,” that is, by increasing k. But this attack’s advantage grows with n, not with k, and it shrinks exponentially as k goes up. So the standards in use today aren’t broken. If future standards try to scale by increasing n, though, quantum security will grow more slowly than people assumed. I read this as good news in the short term and a warning for the long term.</p><p>On the resources required:</p><ul><li><strong>CIRG</strong> estimates that even 21000 quantum operations would be far below the real cost for the smallest parameter sets, ML-KEM-512 and ML-DSA-44, even under assumptions that favor the attacker. CIRG used AI to help with this estimate (Confirmed).</li><li><strong>Cloudflare</strong> says the attack would need a quantum computer with at least billions of logical qubits, and running it on real parameters would take “more resources than are available in our galaxy.” Today’s machines are in the thousands (Confirmed).</li><li>Gokul Sivasubramanian pointed out on the NIST pqc-forum that Section 9.6 of the paper itself says some Gaussian-sampling steps for ML-KEM-512 operate on lattices with rank above 210400 (Reported).</li></ul><p>What the papers <strong>don’t</strong> claim matters just as much. There’s no improvement to classical attacks on mainstream lattice schemes, no quantum speedup for unstructured lattices such as FrodoKEM, and the other three papers actually strengthen confidence in unstructured lattices (Confirmed).</p><h3 id="open-questions">Open questions</h3><ul><li>What the NTRU results mean for FN-DSA (Falcon). Trail of Bits says FN-DSA could be affected at the level of its security analysis, but there’s no actual attack (Speculation).</li><li>sntrup761, which OpenSSH uses, is built on a different kind of ring. Nobody has yet analyzed whether this method applies (Speculation).</li><li>CIRG itself wrote that it’s “reasonable to expect that the attack will be improved in the near future,” so these numbers may come down.</li><li>A CIRG footnote also mentions a separate line of work: classical attacks on structured lattices that are slightly faster than exponential, built on OpenAI’s refutation of the Exponential Time Hypothesis. I haven’t checked the details of that work.</li></ul><h3 id="story-two-the-weaknesses-nobody-will-name">Story two: the weaknesses nobody will&nbsp;name</h3><h3 id="what-the-joint-statement-actually-says">What the joint statement actually&nbsp;says</h3><p>What the statement itself confirms (Confirmed):</p><ul><li>The weaknesses are in the underlying mathematics of some of the cryptography that protects the internet, and they have always existed. They aren’t bugs in code.</li><li>NIST’s PQC standards rely on different mathematical principles, so they don’t share the same weaknesses.</li><li>The findings went to the US government, and the methods and discovery timeline won’t be published.</li><li>This is unrelated to Anthropic’s lattice papers.</li><li>Both companies will finish migrating their own systems to PQC in the first half of 2027, with critical systems done earlier.</li></ul><p>The statement does not name a single algorithm.</p><h3 id="clues-from-the-nsa-advisory">Clues from the NSA&nbsp;advisory</h3><p>The NSA advisory tells agencies to inventory algorithms that aren’t in CNSA 2.0/1.0. Its examples are DSA, elliptic curves other than P-384 or P-521 for ECDH and ECDSA, EdDSA, deprecated Diffie-Hellman groups, and pairing-based cryptography. Hybrid use is permitted under RFC 10024 (Confirmed).</p><p>The CISA/ONCD/NSA joint statement says the findings don’t present an immediate and widespread threat, yet still pushes for faster migration (Confirmed).</p><p>After that, it’s all reading between the lines:</p><ul><li><strong>The FT</strong> cited two sources saying RSA-2048 is not affected, and quoted UK NCSC CTO Ollie Whitehouse saying the discovery is real, new and valid (Reported).</li><li><strong>Bruce Schneier</strong> read the NSA list as implying a break of elliptic curve systems, but almost certainly not one that exposes systems in operation. He later wrote that a reliable source told him P-256 was broken, while stressing that cryptographers use “broken” to mean “weaker than expected,” not “decryptable today” (Speculation).</li><li><strong>Filippo Valsorda</strong> read the list as implicating X25519, Curve25519, Ed25519 and P-256, and noted it doesn’t call out RSA (Speculation).</li></ul><h3 id="the-dissenting-view">The dissenting view</h3><ul><li>Rob Joyce, former director of the NSA’s Cybersecurity Directorate, said ECC is still solid and called this a strategic call to arms, not a tactical emergency (Reported).</li><li>Adam Back said the NSA isn’t implying anything new about 256-bit EC, and some point out the list mirrors NSA policy dating back to 2016 (Reported).</li><li>As for symmetric crypto like AES or SHA, none of the sources I found say it’s affected.</li></ul><p><strong>My take (Speculation):</strong> the circumstantial evidence points at 256-bit ECC, and the result is more likely a reduction in security margin than the ability to decrypt anything today. That’s still inference, not fact. I think it’s the right assumption to plan around because X25519, P-256, Ed25519 and ECDSA are what developers use most. Preparing for that case covers most of the risk.</p><h3 id="the-report-that-openai-told-staff-to-stay-away-from-crypto-math">The report that OpenAI told staff to stay away from crypto&nbsp;math</h3><p>The Information (Stephanie Palazzolo and Amir Efrati) reported on Nov 30 that Mark Chen sent an internal message on Nov 12 telling staff to stop using AI on the math problems used to break encryption, covering integer factorization, discrete log, lattices and SAT (Reported). As of when this information was gathered, OpenAI had not publicly confirmed it.</p><p>The New York Times also reported that the NSA asked labs to halt research in this area (Reported). But the Anthropic–OpenAI joint statement cites Goldwasser’s argument that slowing legitimate research won’t stop adversaries. One reading is that both companies chose to keep researching while restricting access to the results.</p><h3 id="what-the-experts-are-saying">What the experts are&nbsp;saying</h3><ul><li><strong>CIRG</strong> recommends continuing the PQC migration, choosing the highest security level each application can support, using hybrids that combine different kinds of math, designing for agility, and urging NIST to prioritize standardizing public-key schemes based on more diverse designs. It also asks AI labs to share what they tried, which systems held up, and how much effort they put in (Confirmed).</li><li><strong>NIST</strong> says it has assessed Anthropic’s results, remains confident in its PQC standards, and will soon release a revised, more aggressive deprecation timeline (Confirmed).</li><li><strong>Cloudflare</strong> says 73% of human traffic reaching Cloudflare is already post-quantum encrypted, and that quantum computers will break RSA/ECC before lattices (Confirmed). It has reportedly moved its full-PQ target up to 2027 from 2029 (Reported).</li><li><strong>Trail of Bits</strong> recommends no immediate action for anyone deploying ML-KEM, ML-DSA or FN-DSA (Confirmed).</li><li><strong>Bruce Schneier</strong> raises the concern that PQ algorithms are relatively new and much less studied, so they may be more exposed to AI-driven cryptanalysis. Still, he concludes this looks real and important, writing that “The NSA does not make these sorts of statements lightly.”</li></ul><p>There’s plenty of criticism too (all Reported):</p><ul><li>Ciaran Martin, former CEO of the NCSC, called Cloudflare CEO Matthew Prince’s first post, which told people to assume anything using RSA or elliptic curves is unsafe, grossly irresponsible.</li><li>Vitalik Buterin criticized the “vagueposting” and asked the labs to publish their results openly.</li><li>Nadim Kobeissi sees the lattice papers as real work that got used to stir up unnecessary panic.</li><li>Another camp sees the whole thing as hype to boost AI company valuations. That’s an opinion with no evidence behind it.</li></ul><p>It’s also worth knowing where CIRG comes from. Its 21 members serve “in a personal capacity,” and Anthropic’s Steve Weis has said CIRG is not an Anthropic group. Scott Aaronson, however, has described it as a group Anthropic assembled (Reported). Keep that in mind when weighing its conclusions.</p><h3 id="withholding-the-methods-responsible-or-a-transparency-problem">Withholding the methods: responsible, or a transparency problem?</h3><h3 id="the-case-for-responsible-disclosure">The case for responsible disclosure</h3><ul><li>It follows coordinated disclosure: tell the people who can fix it first, in this case the government that oversees the standards, and give everyone time to migrate before publishing.</li><li>A weakness in the math is different from a software bug because you can’t patch it. The only fix is switching algorithms, which takes years. Publishing the method now would be like handing an exploit to anyone who has stored encrypted traffic to decrypt later (harvest now, decrypt later).</li><li>Continuing research with restricted access beats stopping research altogether, because US labs aren’t the only labs in the world. The joint statement itself concedes that “American labs are not the only research labs.”</li></ul><h3 id="the-case-that-its-a-transparency-problem">The case that it’s a transparency problem</h3><ul><li><strong>No reproducibility.</strong> Trust in cryptography comes from public scrutiny. Kerckhoffs’s principle says security must not depend on keeping the method secret. One commenter on Schneier’s blog suggested the labs could at least show broken keys as proof without revealing how.</li><li><strong>NOBUS (“Nobody But Us”) concerns.</strong> Reporting only to the US government means the NSA learns about the weakness before anyone else, and the Dual_EC_DRBG history leaves part of the community distrustful. Meanwhile, other countries and open-source maintainers outside the US have to make decisions without the information.</li><li><strong>Information asymmetry breeds panic.</strong> When nobody says anything, people fill the gap themselves. The RSA rumor, which turned out to be false, is the obvious example.</li><li><strong>Secrecy won’t hold for long.</strong> Schneier wrote that ordering a research halt helps for a few months at most, until open-source models catch up.</li></ul><p><strong>My view:</strong> withholding the <em>method</em> while everyone migrates is understandable. But not naming even the affected algorithms leaves developers unable to prioritize and forces them to read tea leaves in an NSA advisory, which is exactly what’s happening. CIRG’s proposal, that labs share what they tried and which systems held up on a clear timeline, is a middle ground worth pushing for.</p><h3 id="ai-is-finding-real-bugs-edk-ii-and-other-cases">AI is finding real bugs: EDK II and other&nbsp;cases</h3><h3 id="cve-2026-97631-a-bug-that-runs-before-secure-boot">CVE-2026–97631: a bug that runs before Secure&nbsp;Boot</h3><p>The bug lives in the PXE driver of EDK II, widely used UEFI firmware code. While a machine is network booting (PXE boot), an oversized ICMP error can overwrite a 504-byte buffer (<code>Mode.IcmpError</code>) over both IPv4 and IPv6. The result is that an attacker can run code before Secure Boot or measured boot has verified any part of the OS (Confirmed).</p><p>The limitation is that the attacker has to be on the network, and the attack only works while the machine is PXE booting.</p><ul><li>TianoCore’s advisory <strong>GHSA-99cj-7hg9-mp4m</strong> rates it 9.5 (Critical) under CVSS 4.0. Red Hat rates it 8.8 under CVSS 3.1.</li><li>An Anthropic model and a Google team found the same bug independently (Confirmed).</li><li>Coverage says Claude also wrote the patch, unit tests and detection rules, and that NetworkPkg hasn’t had a dedicated maintainer since mid-2023 (Reported).</li><li>On the bug’s age, Anthropic and Google say 18 years, with code dating back to April 2008. The Hacker News traced the project history and reported that the faulty copy loop was added in a November 2010 commit, which makes it about 16 years old (Reported). So the “18-year-old” figure in headlines isn’t settled.</li></ul><p>The fix timeline is interesting too. AMI opened a public PR on Sep 28 with the CVE ID in its title, forcing an accelerated disclosure (Reported). The fix was merged to master on Oct 15, the advisory went out Oct 22, and edk2-stable202611 with the fix shipped Nov 23 (Reported, while the advisory itself still says it isn’t patched).</p><p>The real problem is the next step. CSA, citing Anthropic’s post, says past UEFI cases suggest a critical fix can take six to twelve months or longer to reach deployed machines (Reported). Rescana reports that HPE, Supermicro and RHEL edk2 have shipped fixes (Reported).</p><figure><img src="img/1_IiKrAVPfyX7mp9MoF24VVQ.png" alt="Table of AI bug hunting: CVE-2026-97631 with CVSS 9.5, AWS Project C2 claiming 800+ bugs in 22 projects, DARPA AIxCC finding 54 of 63, OpenAI Aardvark with 92% recall and 10 CVEs, Anthropic x Mozilla with 22 Firefox flaws" width="1024" height="577"></figure><h3 id="other-notable-cases">Other notable&nbsp;cases</h3><ul><li><strong>AWS Project C2</strong>, announced at re:Invent on Nov 30, 2026, combines LLMs with automated reasoning, including Lean, and focuses on concurrency and TOCTOU bugs. AWS claims it found more than 800 bugs across 22 open-source projects. It’s in gated preview (Reported; the numbers come from AWS and haven’t been independently audited).</li><li><strong>DARPA AIxCC</strong> (Aug 2025): competing systems found 54 of 63 synthetic vulnerabilities, patched 43, and found 18 real vulnerabilities (Confirmed).</li><li><strong>OpenAI Aardvark</strong>, later renamed Codex Security (Mar 2026), claims 92% recall on its test repos and 10 CVEs (Reported).</li><li><strong>Anthropic and Mozilla</strong> (Mar 2026): Claude Opus 4.6 found 22 vulnerabilities in Firefox within two weeks (Confirmed, from Anthropic’s security page).</li><li><strong>On the attacker side</strong>, Google Threat Intelligence Group reported on May 12, 2026 that it had seen, for the first time, a zero-day exploit it believes was developed with AI being used in the wild (Reported).</li></ul><h3 id="what-this-means-for-security-work">What this means for security&nbsp;work</h3><ul><li><strong>Others can find it too.</strong> The EDK II bug that Anthropic and Google found in parallel, and the crypto weaknesses two labs found separately, mean you should assume adversaries can find the same things.</li><li><strong>The bottleneck has moved</strong> from finding bugs to getting patches onto users’ machines, especially for firmware, which updates very slowly.</li><li><strong>Most numbers still come from vendors.</strong> We don’t have independently verified false-positive rates. Before trusting a figure like “found 800 bugs,” ask how many of them are real.</li></ul><h3 id="what-developers-should-do-now">What developers should do&nbsp;now</h3><h3 id="first-understand-what-hybrid-does-and-doesnt-cover">First, understand what hybrid does and doesn’t&nbsp;cover</h3><figure><img src="img/1_xX5UKxK_seyurmGuSFB3gA.png" alt="Comparison: hybrid key exchange keeps session keys safe if either X25519 or ML-KEM holds, while TLS certificates, JWTs, SSH keys and code signing still rely on ECDSA or EdDSA" width="1024" height="576"></figure><p>Hybrid key exchange such as <code>X25519MLKEM768</code> combines X25519 with ML-KEM-768. The key property is that the session key stays safe as long as either one holds. If X25519 really is weakened, ML-KEM still protects you (Confirmed; it's a property of hybrid design). The NSA now permits this under RFC 10024.</p><p>But hybrid key exchange does nothing for <strong>signatures</strong>. Certificates, JWTs, SSH host keys and code signing that use ECDSA or EdDSA are all still classical. That’s the gap a lot of people miss.</p><p>Principles that apply to every stack:</p><ul><li><strong>Turn on hybrid key exchange first.</strong> It’s already the default in many tools. You just need to make sure old config isn’t turning it off.</li><li><strong>Build an inventory.</strong> The first step in the NSA’s guidance is finding out where you use cryptography. Record key exchange, signatures and certificates separately for each system (or produce a CBOM).</li><li><strong>Pick the highest security level you can afford</strong>, such as ML-KEM-1024 or ML-DSA-87, for long-lived data, as CIRG recommends.</li><li><strong>Design for crypto-agility.</strong> Don’t hardcode algorithms all over your codebase.</li></ul><h3 id="tls">TLS</h3><p>Check whether your server supports hybrid yet (requires OpenSSL 3.5 or later):</p><pre>openssl s_client -connect example.com:443 -groups X25519MLKEM768</pre><p>If the handshake succeeds, your server supports it.</p><ul><li><strong>nginx</strong> linked against OpenSSL 3.5+ uses X25519MLKEM768 by default if <code>ssl_ecdh_curve</code> isn't set. But if you once pinned your own curve list without a hybrid group, you've silently turned PQ off. The nginx blog recommends:</li></ul><pre>ssl_ecdh_curve ?X25519MLKEM768/X25519:secp384r1:prime256v1;</pre><ul><li><strong>Go</strong> 1.24 and later default to X25519MLKEM768 when <code>CurvePreferences</code> is nil. Watch out: if the <code>go</code> line in go.mod is below 1.24, you get the old defaults. And if you set <code>CurvePreferences</code> yourself, include <code>tls.X25519MLKEM768</code> (you can disable it with <code>GODEBUG=tlsmlkem=0</code> if you hit compatibility problems).</li><li><strong>Behind Cloudflare?</strong> The browser-to-edge leg is usually PQ already, but you need to check the edge-to-origin leg yourself.</li></ul><h3 id="ssh">SSH</h3><p>OpenSSH 9.9 added <code>mlkem768x25519-sha256</code> and 10.0 (Apr 2025) made it the default. <code>sntrup761x25519-sha512</code> has been the default since 9.0, and 10.1 warns when a connection isn't using PQ key exchange.</p><pre># List the kex algorithms your client supports<br>ssh -Q kex</pre><pre># See which kex is actually negotiated<br>ssh -v user@host</pre><pre># Set the order in ssh_config / sshd_config<br>KexAlgorithms mlkem768x25519-sha256,sntrup761x25519-sha512</pre><p>Remember that Ed25519 or ECDSA host keys and user keys are still classical signatures. Upgrading kex doesn’t change that.</p><h3 id="jwt">JWT</h3><ul><li>Inventory which systems use <code>ES256</code> or <code>EdDSA</code>.</li><li>Have the server enforce an allowlist of accepted <code>alg</code> values. Don't trust the token header, and never accept <code>none</code>.</li><li>Rotate keys through JWKS so you can change algorithms without redeploying.</li><li>Use short-lived tokens.</li><li>Prepare for ML-DSA under <strong>RFC 9964</strong> (published May 2026), which defines ML-DSA-44/65/87 for JWS and COSE along with a new key type, <code>AKP</code>.</li></ul><p><strong>My take (Speculation):</strong> temporarily moving from ES256 to RS256 or PS256 has some justification, since the FT reported RSA-2048 isn’t affected. But RSA is still vulnerable to quantum computers, so treat it as a bridge, not a destination.</p><h3 id="libraries-by-language">Libraries by&nbsp;language</h3><figure><img src="img/1_E5ZZn3RObtqZRALauLnG_A.png" alt="Table of post-quantum support: on by default in OpenSSL 3.5.0, Go 1.24, OpenSSH 10.0 and nginx with OpenSSL 3.5+; opt-in in Node.js 24.7.0, Python cryptography 48.0.0 and .NET 10; offered first in JDK 27 TLS" width="1024" height="571"></figure><ul><li><strong>OpenSSL 3.5.0</strong> (Apr 2025, LTS) supports ML-KEM, ML-DSA, SLH-DSA and hybrid TLS groups. Clients send an X25519MLKEM768 keyshare alongside X25519 by default.</li><li><strong>Go 1.24</strong> (Feb 2025) ships <code>crypto/mlkem</code> and makes X25519MLKEM768 the default in crypto/tls.</li><li><strong>Node.js</strong> v24.6.0 added ML-DSA, and v24.7.0 (Aug 2025) added ML-KEM via <code>crypto.encapsulate()</code> / <code>decapsulate()</code> and Web Crypto. SLH-DSA arrived in v24.8.0. These are all APIs you call yourself. TLS depends on the bundled OpenSSL (I couldn't confirm which 24.x release moved to OpenSSL 3.5).</li><li><strong>Python (pyca/cryptography)</strong> 48.0.0 (May 2026) provides <code>mlkem</code> and <code>mldsa</code> modules in wheels built on OpenSSL 3.5+, and 50.0.0 adds ML-DSA in X.509. The stdlib <code>ssl</code> module gets hybrid TLS if it's linked against OpenSSL 3.5+ (not confirmed in python.org documentation).</li><li><strong>.NET 10</strong> (Nov 2025, LTS) includes <code>MLKem</code>, <code>MLDsa</code>, <code>SlhDsa</code> and <code>CompositeMLDsa</code>, but <code>MLDsa</code>, <code>SlhDsa</code> and <code>CompositeMLDsa</code> are still marked <code>[Experimental]</code> (SYSLIB5006). Keep them behind an abstraction layer in case the API changes.</li><li><strong>Java</strong>: JDK 24 has APIs for ML-KEM and ML-DSA, and JDK 27 (Sep 2026) adds hybrid TLS 1.3 and offers X25519MLKEM768 first by default.</li><li><strong>BoringSSL</strong> supports X25519MLKEM768, ML-KEM and ML-DSA, and Chrome has enabled it by default since Chrome 131. For the date the library itself made it the default, I only have secondary sources.</li></ul><h3 id="firmware-and-servers">Firmware and&nbsp;servers</h3><ul><li>Disable PXE on machines that don’t need it.</li><li>Isolate your provisioning network from other networks.</li><li>Track BIOS/firmware updates for CVE-2026–97631 from each hardware vendor.</li></ul><h3 id="a-plan-by-time-frame">A plan by time&nbsp;frame</h3><ul><li><strong>This week:</strong> confirm that your TLS and SSH actually negotiate X25519MLKEM768 and mlkem768x25519-sha256, and fix any config that pins curves.</li><li><strong>This quarter:</strong> build an inventory or CBOM, then prioritize systems holding long-lived data (harvest now, decrypt later risk) and systems that use ECC signatures, such as JWT, mTLS and firmware/code signing.</li><li><strong>First half of 2027:</strong> use the same window Anthropic and OpenAI announced for their own systems. Plan ML-DSA adoption wherever your libraries are ready, and watch for NIST’s new deprecation timeline.</li><li><strong>Don’t retreat to classical-only crypto</strong> out of fear of the lattice papers. CIRG warns that delaying the transition keeps you dependent on existing systems that can be broken with far fewer quantum resources.</li></ul><h3 id="limitations-of-the-information-in-this-article">Limitations of the information in this&nbsp;article</h3><ul><li>OpenAI’s Nov 12 internal message comes from The Information alone.</li><li>Which algorithms are affected, both “P-256 is broken” and “RSA isn’t affected,” comes from anonymous sources or interpretation. No official source confirms either.</li><li>The NSA asking labs to halt research comes from the New York Times.</li><li>The NVD page for CVE-2026–97631 couldn’t be retrieved while I was gathering information, so the details come from the tianocore/edk2 GitHub advisory and the copy posted to oss-security.</li><li>Data that still conflicts: the EDK II bug’s age (18 or 16 years), its CVSS score (9.5 under CVSS 4.0 or 8.8 under CVSS 3.1), and how many companies signed the statement (8 or 9).</li><li>The AWS Project C2 and OpenAI Codex Security numbers are company claims without independent verification. The DARPA AIxCC numbers come from DARPA, which ran the competition.</li><li>Some library details, such as when BoringSSL made hybrid the default and which OpenSSL version Node.js bundles, aren’t confirmed against official docs. Check the release notes for your exact version before relying on them.</li></ul><h3 id="wrapping-up">Wrapping up</h3><p>If I had to boil it down to one sentence: <strong>the worrying part of this week isn’t PQC, it’s the RSA and ECC we use every day.</strong> And whichever algorithm the undisclosed weakness turns out to hit, the work is the same: turn on hybrid key exchange, know where your systems use crypto, and make algorithms swappable without tearing everything down.</p><p>Something you can do today: run <code>ssh -Q kex</code> and <code>openssl s_client</code> against your own servers. It takes a few minutes, and you'll know right away where you stand.</p><p>I’d like to hear how yours looks. Did you find hybrid kex already enabled? Has your team started a crypto inventory? And what do you think of Anthropic and OpenAI choosing not to disclose their methods? Let me know in the comments.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li>Anthropic and OpenAI, Joint statement on recent advances in cryptography (Dec 5, 2026): <a href="https://www.anthropic.com/news/joint-statement-cryptography">anthropic.com/news/joint-statement-cryptography</a></li><li>Anthropic, Joint statement on post-quantum cryptography (Dec 2, 2026): <a href="https://www.anthropic.com/news/joint-statement-post-quantum-cryptography">anthropic.com/news/joint-statement-post-quantum-cryptography</a></li><li>NIST, Statement on Implications of Recent Research on Cryptographic Security (Dec 3, 2026): <a href="https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security">nist.gov</a></li><li>CIRG, Initial Assessment of Anthropic’s findings on lattice cryptography (Nov 30, 2026): <a href="https://cirg.org/statements/1/">cirg.org/statements/1</a></li><li>oss-security, CVE-2026–97631 announcement (Oct 28, 2026): <a href="https://www.openwall.com/lists/oss-security/2026/10/28/4">openwall.com</a></li><li>RFC 9964, ML-DSA for JOSE and COSE (May 2026): <a href="https://www.rfc-editor.org/rfc/rfc9964.html">rfc-editor.org/rfc/rfc9964</a></li><li>RFC 10024, Hybrid key exchange in TLS (Aug 2026): <a href="https://www.rfc-editor.org/info/rfc10024/">rfc-editor.org/info/rfc10024</a></li><li>OpenSSL 3.5 release notes (Apr 2025): <a href="https://openssl-library.org/news/openssl-3.5-notes/">openssl-library.org</a></li><li>nginx blog, Post-quantum cryptography in nginx: <a href="https://blog.nginx.org/blog/pqc-nginx">blog.nginx.org</a></li><li>Go, GODEBUG documentation: <a href="https://go.dev/doc/godebug">go.dev/doc/godebug</a></li><li>Node.js v24 crypto documentation: <a href="https://nodejs.org/docs/latest-v24.x/api/crypto.html">nodejs.org</a></li><li>Node.js v24.7.0 release (Aug 2025): <a href="https://github.com/nodejs/node/releases/tag/v24.7.0">github.com/nodejs/node</a></li><li>pyca/cryptography changelog: <a href="https://cryptography.io/en/stable/changelog/">cryptography.io</a></li><li>Microsoft, What’s new in&nbsp;.NET 10 libraries (Nov 2025): <a href="https://learn.microsoft.com/en-us/dotnet/core/whats-new/dotnet-10/libraries">learn.microsoft.com</a></li><li>DARPA, AIxCC results (Aug 2025): <a href="https://www.darpa.mil/news/2025/aixcc-results">darpa.mil</a></li><li>Anthropic, Security: <a href="https://www.anthropic.com/news/security">anthropic.com/news/security</a></li></ul><h3 id="analysis">Analysis</h3><ul><li>Trail of Bits, Answering your questions about Anthropic’s lattice cryptography results (Dec 1, 2026): <a href="https://blog.trailofbits.com/2026/12/01/answering-your-questions-about-anthropics-lattice-cryptography-results/">blog.trailofbits.com</a></li><li>Bruce Schneier, NSA urging transition to post-quantum cryptography (Dec 2026): <a href="https://www.schneier.com/blog/archives/2026/12/nsa-urging-transition-to-post-quantum-cryptography.html">schneier.com</a></li><li>Cloud Security Alliance, Research note: EDK2 PXE CVE-2026–97631 firmware patch gap (Dec 4, 2026): <a href="https://labs.cloudsecurityalliance.org/research/csa-research-note-edk2-pxe-cve-2026-97631-firmware-patch-gap/">labs.cloudsecurityalliance.org</a></li><li>Cloud Security Alliance, Research note: Structured lattice monoculture (Dec 2026): <a href="https://labs.cloudsecurityalliance.org/research/csa-research-note-structured-lattice-monoculture-pqc-2026120/">labs.cloudsecurityalliance.org</a></li><li>Data Gravity, AI learned to attack encryption (Dec 2026): <a href="https://www.datagravity.dev/p/ai-learned-to-attack-encryption">datagravity.dev</a></li></ul><h3 id="news">News</h3><ul><li>Forbes, Post-quantum cryptography gets an AI deadline from NSA and Big Tech (Dec 6, 2026): <a href="https://forbes.com/sites/gabrielalinzainescu/2026/12/06/post-quantum-cryptography-gets-an-ai-deadline-from-nsa-and-big-tech">forbes.com</a></li><li>The Japan Times, Anthropic and OpenAI on cryptography weakness (Dec 6, 2026): <a href="https://www.japantimes.co.jp/business/2026/12/06/tech/anthropic-openai-cryptography-weakness/">japantimes.co.jp</a></li><li>Security Boulevard, Anthropic, OpenAI say their AI models found weaknesses in encryption (Dec 2026): <a href="https://securityboulevard.com/2026/12/anthropic-openai-say-their-ai-models-found-weaknesses-in-encryption/">securityboulevard.com</a></li><li>Decrypt, Your coins are fine: OpenAI, Anthropic haven’t broken encryption (Dec 2026): <a href="https://decrypt.co/384540/your-coins-are-fine-openai-anthropic-havent-broken-encryption">decrypt.co</a></li><li>The Next Web, on Mark Chen’s internal message at OpenAI (citing The Information): <a href="https://thenextweb.com/news/openai-mark-chen-cryptography-ai-melt-the-internet">thenextweb.com</a></li><li>Security Magazine, NSA urges immediate transition to post-quantum cryptography (Dec 2026): <a href="https://www.securitymagazine.com/articles/102759-nsa-urges-immediate-transition-to-post-quantum-cryptography">securitymagazine.com</a></li><li>AI TL;DR, summary of Cloudflare’s “Post-quantum cryptography is still safe” (Dec 2026): <a href="https://ai-tldr.dev/releases/cloudflare-post-quantum-still-safe/">ai-tldr.dev</a></li><li>Aviatrix Threat Research, Critical 16-year-old UEFI flaw CVE-2026–97631: <a href="https://aviatrix.ai/threat-research-center/critical-16-year-old-uefi-flaw-cve-2026-97631-network-boot-servers/">aviatrix.ai</a></li><li>Rescana, EDK2 PXE pre-boot RCE CVE-2026–97631 fixes now shipping (HPE, Supermicro, Red Hat): <a href="https://www.rescana.com/post/edk2-pxe-preboot-rce-cve-2026-97631-fixes-now-shipping-hpe-supermicro-red-hat">rescana.com</a></li><li>eWeek, AWS Project C2 bug finder (Dec 2026): <a href="https://www.eweek.com/news/aws-project-c2-bug-finder/">eweek.com</a></li><li>Neowin, OpenAI launches Codex Security (Mar 2026): <a href="https://www.neowin.net/news/openai-launches-codex-security-an-ai-agent-to-fix-code-vulnerabilities/">neowin.net</a></li><li>SecurityOnline, Google Threat Intel: AI-generated zero-day exploit (May 2026): <a href="https://securityonline.info/google-threat-intel-ai-generated-zero-day-exploit-big-sleep/">securityonline.info</a></li><li>KuCoin Blog, Nadim Kobeissi says Anthropic’s cryptography research fueled unnecessary panic (Dec 2026): <a href="https://www.kucoin.com/blog/en-nadim-kobeissi-says-anthropic-s-cryptography-research-fueled-unnecessary-panic">kucoin.com</a></li></ul>
