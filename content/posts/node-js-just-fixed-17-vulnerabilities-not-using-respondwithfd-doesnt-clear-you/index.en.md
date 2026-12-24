+++
title = "Node.js Just Fixed 17 Vulnerabilities. Not Using respondWithFD() Doesn’t Clear You"
description = "Which services are exposed, what to update first, and where to go from Node 20 and 25"
date = 2026-12-22T16:41:53Z
updated = 2026-12-22T16:41:53Z
slug = "node-js-just-fixed-17-vulnerabilities-not-using-respondwithfd-doesnt-clear-you"

[taxonomies]
tags = ["nodejs", "cybersecurity", "vulnerability", "web-development", "software-development"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/node-js-just-fixed-17-vulnerabilities-not-using-respondwithfd-doesnt-clear-you-e6e7cd561240"
post_id = "e6e7cd561240"
story_id = "e6e7cd561240"
twin_slug = "node-js-just-fixed-17-vulnerabilities-not-using-respondwithfd-doesnt-clear-you"
twin_post_id = "eafa5cfd63e9"
reading_minutes = 13
word_count = 3197
cover = "img/1_DjKvTqppUHzeE_E6jz1VGQ.png"
cover_width = 1452
cover_height = 1042
cover_alt = "Drawing of a laptop showing a red cross and sending a request that cracks a three-tier server, with a file left halfway"

[[extra.headings]]
id = "the-short-version"
level = 3
text = "The short version"

[[extra.headings]]
id = "what-cve-2026-143941-actually-does"
level = 3
text = "What CVE-2026–143941 actually does"

[[extra.headings]]
id = "what-about-respondwithfile"
level = 3
text = "What about respondWithFile()?"

[[extra.headings]]
id = "the-three-high-severity-bugs-that-got-less-attention"
level = 3
text = "The three High-severity bugs that got less attention"

[[extra.headings]]
id = "cve-2026-143942-swap-the-certificate-keep-the-access"
level = 3
text = "CVE-2026–143942: swap the certificate, keep the access"

[[extra.headings]]
id = "cve-2026-143943-a-pair-of-brackets-breaks-the-name-check"
level = 3
text = "CVE-2026–143943: a pair of brackets breaks the name check"

[[extra.headings]]
id = "cve-2026-143948-a-tiny-pem-file-that-freezes-the-app"
level = 3
text = "CVE-2026–143948: a tiny PEM file that freezes the app"

[[extra.headings]]
id = "not-using-respondwithfd-doesnt-clear-you"
level = 3
text = "Not using respondWithFD() doesn’t clear you"

[[extra.headings]]
id = "tls-bugs-that-multi-tenant-teams-should-read"
level = 3
text = "TLS bugs that multi-tenant teams should read"

[[extra.headings]]
id = "the-remaining-four"
level = 3
text = "The remaining four"

[[extra.headings]]
id = "i-updated-last-month-why-again"
level = 3
text = "I updated last month. Why again?"

[[extra.headings]]
id = "who-should-go-first"
level = 3
text = "Who should go first"

[[extra.headings]]
id = "does-a-reverse-proxy-or-cdn-protect-you"
level = 3
text = "Does a reverse proxy or CDN protect you?"

[[extra.headings]]
id = "how-to-check-your-own-systems"
level = 3
text = "How to check your own systems"

[[extra.headings]]
id = "if-you-cant-update-today"
level = 3
text = "If you can’t update today"

[[extra.headings]]
id = "docker-and-package-status"
level = 3
text = "Docker and package status"

[[extra.headings]]
id = "node-20-and-25-there-is-no-patch-to-wait-for"
level = 3
text = "Node 20 and 25: there is no patch to wait for"

[[extra.headings]]
id = "where-to-go"
level = 3
text = "Where to go"

[[extra.headings]]
id = "what-tends-to-break"
level = 3
text = "What tends to break"

[[extra.headings]]
id = "is-there-any-risk-in-updating-within-the-same-line"
level = 3
text = "Is there any risk in updating within the same line?"

[[extra.headings]]
id = "how-far-you-can-trust-these-numbers"
level = 3
text = "How far you can trust these numbers"

[[extra.headings]]
id = "what-to-do-today"
level = 3
text = "What to do today"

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
id = "1*DjKvTqppUHzeE_E6jz1VGQ"
file = "1_DjKvTqppUHzeE_E6jz1VGQ.png"
src = "img/1_DjKvTqppUHzeE_E6jz1VGQ.png"
width = 1452
height = 1042
alt = "Drawing of a laptop showing a red cross and sending a request that cracks a three-tier server, with a file left halfway"
original_url = "https://cdn-images-1.medium.com/max/1024/1*DjKvTqppUHzeE_E6jz1VGQ.png"

[[extra.images]]
id = "1*QUdJ5euvEgZdGcEOejR9GA"
file = "1_QUdJ5euvEgZdGcEOejR9GA.png"
src = "img/1_QUdJ5euvEgZdGcEOejR9GA.png"
width = 1024
height = 608
alt = "CVE-2026-143941 in six steps: a client asks for a file over HTTP/2, the server reads it with respondWithFD(), the client cancels, FileHandle is freed too early and a segfault ends the Node process"
original_url = "https://cdn-images-1.medium.com/max/1024/1*QUdJ5euvEgZdGcEOejR9GA.png"

[[extra.images]]
id = "1*A0RaoiFJB0vI2ZjxyjHIsA"
file = "1_A0RaoiFJB0vI2ZjxyjHIsA.png"
src = "img/1_A0RaoiFJB0vI2ZjxyjHIsA.png"
width = 1024
height = 583
alt = "Four High-severity fixes: CVE-2026-143941 CVSS 7.5 (HTTP/2 files), 143942 8.1 (mTLS renegotiation), 143943 7.4 (IPv6 names) and 143948 7.5 (PEM parsing); the last three are Patchstack's own scores"
original_url = "https://cdn-images-1.medium.com/max/1024/1*A0RaoiFJB0vI2ZjxyjHIsA.png"

[[extra.images]]
id = "1*h-ITnfNU5kYM7HidxhUiAQ"
file = "1_h-ITnfNU5kYM7HidxhUiAQ.png"
src = "img/1_h-ITnfNU5kYM7HidxhUiAQ.png"
width = 1024
height = 559
alt = "Diagram of proxies and the HTTP/2 bugs: if the proxy talks HTTP/1.1 to Node the bugs are blocked, but gRPC or HTTP/2 to origin leaves it exposed"
original_url = "https://cdn-images-1.medium.com/max/1024/1*h-ITnfNU5kYM7HidxhUiAQ.png"

[[extra.images]]
id = "1*dMgXb0Uc9qVZtxAPHKzrow"
file = "1_dMgXb0Uc9qVZtxAPHKzrow.png"
src = "img/1_dMgXb0Uc9qVZtxAPHKzrow.png"
width = 1024
height = 574
alt = "Node.js status on December 10, 2026: 26.x, 24.x and 22.x are patched in 26.15.0, 24.24.0 and 22.24.0; 25.x and 20.x are end-of-life with no patch and should move to 26 and 24"
original_url = "https://cdn-images-1.medium.com/max/1024/1*dMgXb0Uc9qVZtxAPHKzrow.png"

[[extra.images]]
id = "1*XD3Cd3E2H_rRzwjosPWc8Q"
file = "1_XD3Cd3E2H_rRzwjosPWc8Q.png"
src = "img/1_XD3Cd3E2H_rRzwjosPWc8Q.png"
width = 1024
height = 588
alt = "Upgrade paths from end-of-life versions: Node 20 to 24 (supported until 2028-04-30), skipping 22, and Node 25 to 26 (until 2029-04-30), each with a list of things to test first"
original_url = "https://cdn-images-1.medium.com/max/1024/1*XD3Cd3E2H_rRzwjosPWc8Q.png"
+++

<p>Picture a client that connects to your HTTP/2 server, asks for a file, and changes its mind halfway through. This happens all day long. Someone closes a tab, a train enters a tunnel, a user hits the back button before the download finishes.</p><p>On a Node.js build from before December 9, 2026, if that cancellation lands while the server is still reading the file, you may lose more than one stream. You can lose the entire Node process. And the client that did it never had to log&nbsp;in.</p><p>That is CVE-2026–143941, the headline bug in the latest Node.js security release. The short version going around says it only affects servers that send files with respondWithFD(), and that matches the official advisory. The trouble is what people conclude from it: "we don't use that, so we can skip this one." The release fixes 17 vulnerabilities. Four are rated High, and some of the others hit HTTP/2 servers that have never called that function.</p><figure><img src="img/1_DjKvTqppUHzeE_E6jz1VGQ.png" alt="Drawing of a laptop showing a red cross and sending a request that cracks a three-tier server, with a file left halfway" width="1452" height="1042"></figure><h3 id="the-short-version">The short&nbsp;version</h3><ul><li>Node.js 26.15.0, 24.24.0 and 22.24.0 shipped on December 9, 2026 with fixes for 17 vulnerabilities: 4 High, 12 Medium and 1 Low, according to the <a href="https://nodejs.org/en/blog/vulnerability/december-2026-security-releases">official advisory</a>.</li><li>CVE-2026–143941 lets a remote, unauthenticated client crash an HTTP/2 server that sends files with respondWithFD().</li><li>The other three High-severity bugs are in TLS and crypto. They have nothing to do with&nbsp;HTTP/2.</li><li>Node 20 and 25 are end-of-life, fall inside the affected range, and will not get a&nbsp;patch.</li><li><strong>Update every service on 22, 24 or 26, then restart every process.</strong> Move Node 20 to 24, and Node 25 to&nbsp;26.</li><li>As of December 9, nobody had reported any of these bugs being exploited.</li></ul><h3 id="what-cve-2026-143941-actually-does">What CVE-2026–143941 actually&nbsp;does</h3><p>An HTTP/2 connection carries many streams at once, and a client can cancel any of them by sending an RST_STREAM frame. That is ordinary protocol behaviour, not an attack in&nbsp;itself.</p><p>On the Node side, stream.respondWithFD() sends a file straight from a file descriptor to the stream. Underneath, an object called FileHandle manages the read. If the client cancels while a read is still pending, that FileHandle can be garbage-collected too early. The memory behind the read request is freed while libuv still expects to use it. When the read completes, the process dies with a segmentation fault.</p><p>This class of bug is called use-after-free, or CWE-416. The <a href="https://app.opencve.io/cve/CVE-2026-143941">CVE record</a> scores it 7.5, and the whole score comes from availability. The impact on confidentiality and integrity is listed as none. In plain terms, this bug takes you down. It does not leak your&nbsp;data.</p><p>Three things make it urgent. Anyone can trigger it without an account. It works over both TLS and cleartext HTTP/2. And it works with default settings, so you don’t need to have misconfigured anything.</p><p>There is also a point every Node developer will appreciate: a segfault is not an exception. No try/catch and no uncaughtException handler will save you. The process disappears along with every request it was serving. A process manager can bring it back, but it can be knocked over again until you&nbsp;patch.</p><figure><img src="img/1_QUdJ5euvEgZdGcEOejR9GA.png" alt="CVE-2026-143941 in six steps: a client asks for a file over HTTP/2, the server reads it with respondWithFD(), the client cancels, FileHandle is freed too early and a segfault ends the Node process" width="1024" height="608"></figure><h3 id="what-about-respondwithfile">What about respondWithFile()?</h3><p>The advisory only names respondWithFD(). It never mentions respondWithFile(), even though that is probably the one more people call, since it takes a path directly.</p><p>Node’s code structure suggests the two are closely tied. respondWithFile() opens the file for you, then hands it to the same internal path as respondWithFD() and uses the same kind of FileHandle. An <a href="https://github.com/nodejs/node/commit/1eb6b01fca">older commit in nodejs/node</a> describes this native file piping in terms of both methods together.</p><p>To be clear, this is <strong>an inference from the code, not a statement from the Node.js team</strong>. The discussion and tests behind the fix live in a private repository. But as a practical decision, I would treat respondWithFile() as exposed. If that turns out to be overcautious, you updated a little sooner than necessary. If it turns out to be right, you avoided an&nbsp;outage.</p><h3 id="the-three-high-severity-bugs-that-got-less-attention">The three High-severity bugs that got less attention</h3><p>Going by score, the headline bug is not the worst of the batch. <a href="https://patchstack.com/articles/nodejs-december-2026-security-release/">Patchstack</a> gives CVE-2026–143942 an 8.1. That number is Patchstack’s own assessment: the Node.js advisory only uses the labels High, Medium and Low, with no scores. Patchstack also rates the vulnerable setup as&nbsp;rare.</p><figure><img src="img/1_A0RaoiFJB0vI2ZjxyjHIsA.png" alt="Four High-severity fixes: CVE-2026-143941 CVSS 7.5 (HTTP/2 files), 143942 8.1 (mTLS renegotiation), 143943 7.4 (IPv6 names) and 143948 7.5 (PEM parsing); the last three are Patchstack's own scores" width="1024" height="583"></figure><h3 id="cve-2026-143942-swap-the-certificate-keep-the-access">CVE-2026–143942: swap the certificate, keep the&nbsp;access</h3><p>This one concerns mTLS, where the client also has to present a certificate. During a TLS 1.2 renegotiation, a client can switch to an untrusted certificate while socket.authorized stays true from the first handshake. The result is impersonation.</p><p>You are exposed if your server sets requestCert, sets rejectUnauthorized: false, and then checks socket.authorized in your own code. That pattern shows up when a team wants to return a friendly error instead of dropping the connection. If you have ever written it, look there&nbsp;first.</p><h3 id="cve-2026-143943-a-pair-of-brackets-breaks-the-name-check">CVE-2026–143943: a pair of brackets breaks the name&nbsp;check</h3><p>When you parse an IPv6 address with new URL(), the hostname comes back wrapped in square brackets, as in [::1]. tls.checkServerIdentity() did not recognise that as an IP address, so it compared it with the DNS names in the certificate instead of the IP entries. Someone holding a certificate with a matching DNS name could pose as the server. The advisory notes that such certificates often come from a private&nbsp;CA.</p><p>This affects Node as a client, not as a server. If your internal services talk to each other over literal IPv6 addresses and trust a company CA, put this one on your&nbsp;list.</p><h3 id="cve-2026-143948-a-tiny-pem-file-that-freezes-the-app">CVE-2026–143948: a tiny PEM file that freezes the&nbsp;app</h3><p>This is the strangest of the set, and the easiest to remember. Suppose your app accepts a public key or certificate from a user and passes it to something like createPublicKey() or verify(). A user can submit a PEM file carrying Proc-Type or DEK-Info headers, which normally signal an encrypted file. OpenSSL then decides it needs a passphrase and waits for someone to type one on stdin or the terminal.</p><p>Nobody is sitting at your server to type it. The event loop stops, and every request in that process stops with it. According to the advisory, one small request is enough. If customers upload keys to your product, for signature verification or SSO setup for example, move this to the&nbsp;top.</p><h3 id="not-using-respondwithfd-doesnt-clear-you">Not using respondWithFD() doesn’t clear&nbsp;you</h3><p>Two of the Medium bugs deserve a closer look, because they affect HTTP/2 servers whether or not they send&nbsp;files.</p><ul><li><strong>CVE-2026–143884:</strong> after a GOAWAY frame announces that a connection is closing, the other side can keep the session and socket open indefinitely. Memory and file descriptors slowly run out. Clients using http2.connect() are affected&nbsp;too.</li><li><strong>CVE-2026–143936:</strong> a client can send large numbers of small DATA frames to get around the maxSessionMemory limit until memory is exhausted.</li></ul><p>Neither causes an instant crash. What you see looks like an ordinary memory leak, which means a team could spend days hunting for a bug in its own code. If memory on an HTTP/2 service has been creeping up lately, check the Node version before anything&nbsp;else.</p><p>The sources disagree slightly on the second one. The advisory says it affects only 26.x and 24.x, yet 22.24.0 ships a fix for the same CVE. Patchstack therefore counts 22.x as affected. If you run 22, assume the&nbsp;same.</p><h3 id="tls-bugs-that-multi-tenant-teams-should-read">TLS bugs that multi-tenant teams should&nbsp;read</h3><p>Seven more Medium bugs involve TLS and identity checks. Most need an unusual configuration, but the consequences are serious when you match, because a security check gets&nbsp;skipped.</p><ul><li>CVE-2026–143938: an SNI context with ca: [], meant to trust nobody, falls back to the default&nbsp;CA.</li><li>CVE-2026–143940: an SNI context that sets only a crl is ignored, so revoked certificates still&nbsp;pass.</li><li>CVE-2026–143947: with an external session cache, a session authenticated for one host can be resumed on another host that doesn’t trust that certificate.</li><li>CVE-2026–143937: a TLS-PSK ticket can be reused across services that share a SecureContext.</li><li>CVE-2026–144276 and CVE-2026–144277: clients skip the server identity check when reusing a socket or session. This matters if you pin certificates.</li><li>CVE-2026–144283: you reject a client by calling socket.destroy() in 'secureConnection', but a request that arrived with the handshake is still processed.</li></ul><h3 id="the-remaining-four">The remaining four</h3><ul><li>CVE-2026–144275: proxy credentials can end up in error messages when the proxy URL is malformed, and from there in your&nbsp;logs.</li><li>CVE-2026–143949: a blockList is lost when a net.Server is transferred to a Worker. This affects 26.x and&nbsp;24.x.</li><li>CVE-2026–143946: the Permission Model can be raced into reading or writing files outside the allowed paths. This affects 26.x&nbsp;only.</li><li>CVE-2026–123873: the only Low. A heap snapshot can be written outside what --allow-fs-write permits.</li></ul><p>The last two make the same point. --permission helps limit damage, but it is not a sandbox. If you have to run code you don't trust, use containers or OS-level isolation as&nbsp;well.</p><h3 id="i-updated-last-month-why-again">I updated last month. Why&nbsp;again?</h3><p>Because part of this release finishes earlier work. <a href="https://hol.org/blog/cve-2026-143941-nodejs-december-2026-security-releases">HOL</a> traced 9 of the 17 entries back to older CVEs. Seven are labelled as incomplete fixes, and two more close gaps left by earlier hardening. Six of the nine go back to the November&nbsp;release.</p><p>I wouldn’t read that as sloppiness. Once a bug is public, people dig through the surrounding code and find the side doors the first patch missed. That is normal for software of this size. The lesson for operators is to stop treating a security release as a one-off event. Bumping a patch version should be routine enough that nobody holds their&nbsp;breath.</p><h3 id="who-should-go-first">Who should go&nbsp;first</h3><p>If you run many services and can’t update them all at once, this is the order I would&nbsp;use.</p><ol><li>Node servers that accept HTTP/2 directly from the internet and send files with respondWithFD() or respondWithFile()</li><li>Every other HTTP/2 server, even if it never sends&nbsp;files</li><li>Anything that accepts public keys or certificates from&nbsp;users</li><li>mTLS, multi-tenant SNI, and clients that pin certificates</li><li>Workloads that rely on the Permission Model</li></ol><p>A plain HTTP/1.1 API behind nginx can wait at the back of the queue, but it is still in the queue. This release also updates llhttp, OpenSSL, undici and zstd, and there is nothing to gain from staying&nbsp;behind.</p><h3 id="does-a-reverse-proxy-or-cdn-protect-you">Does a reverse proxy or CDN protect&nbsp;you?</h3><p>That depends on which protocol the proxy uses to talk to Node, not on whether you have&nbsp;one.</p><p>If nginx, HAProxy or a load balancer terminates HTTP/2 and speaks HTTP/1.1 to Node, none of the three HTTP/2 bugs reach Node. If the proxy speaks HTTP/2 to your origin, as with gRPC or a CDN with HTTP/2 to origin turned on, treat yourself as&nbsp;exposed.</p><p>The TLS bugs are a separate matter. They apply when Node terminates TLS itself or connects out to other services, and a proxy in front does nothing for outbound traffic. The proxy analysis comes from <a href="https://computingforgeeks.com/nodejs-cve-2026-143941/">ComputingForGeeks</a>, not from the advisory.</p><figure><img src="img/1_h-ITnfNU5kYM7HidxhUiAQ.png" alt="Diagram of proxies and the HTTP/2 bugs: if the proxy talks HTTP/1.1 to Node the bugs are blocked, but gRPC or HTTP/2 to origin leaves it exposed" width="1024" height="559"></figure><h3 id="how-to-check-your-own-systems">How to check your own&nbsp;systems</h3><p>Start with the&nbsp;version.</p><pre>node -v<br>node -p process.versions.openssl</pre><p>You want at least 22.24.0, 24.24.0 or 26.15.0, depending on your line. For patched builds from nodejs.org, nvm or the Docker official image, OpenSSL should read 3.5.10. Distro packages use the system’s OpenSSL, so that number doesn’t apply to them. Some distros also backport fixes without changing the version string, so check the package changelog too.</p><p>The next step is easy to miss. Updating the files on disk does nothing for a process that is already running. Restart it, then check what is really&nbsp;running.</p><pre>pidof node<br>readlink /proc/&lt;pid&gt;/exe</pre><p>Run the path you get back with --version. If your process manager was itself started by the old Node binary, it may keep launching children from that binary, so check every process after the&nbsp;restart.</p><p>Then search your code for the risky patterns.</p><pre>grep -rnE "respondWithFD|respondWithFile|http2\.createServer|createSecureServer|requestCert|rejectUnauthorized|addContext|pskCallback|resumeSession" . --exclude-dir=node_modules</pre><p>A match doesn’t prove you are exposed, so read each one in context. No match doesn’t prove you are safe either, because a library may make the call for you. Drop the --exclude-dir flag and run it again over node_modules.</p><p>If you use Fastify, Koa or another framework that can serve HTTP/2, check its configuration as well. With that mode on, Node’s http2 module is doing the work even though you never call it yourself. I have not found an official list of frameworks that call respondWithFD(), so you will need to check&nbsp;yours.</p><h3 id="if-you-cant-update-today">If you can’t update&nbsp;today</h3><p>The Node.js advisory offers no workaround. Its only answer is to upgrade. The measures below come mostly from ComputingForGeeks. They buy time, but they don’t replace the&nbsp;patch.</p><ul><li>Let a proxy terminate HTTP/2 and speak HTTP/1.1 to Node. This is the best value, because it cuts off all three HTTP/2&nbsp;bugs.</li><li>Stop calling respondWithFD() for clients you don't&nbsp;control.</li><li>For mTLS, set minVersion: 'TLSv1.3', which has no renegotiation, or set rejectUnauthorized: true.</li><li>Give every addContext() call its own non-empty ca.</li><li>Reject user-supplied PEM files containing Proc-Type or DEK-Info&nbsp;headers.</li><li>Strip the brackets from IPv6 addresses before calling tls.connect().</li><li>Search your logs for ERR_PROXY_INVALID_CONFIG. If a proxy password shows up, rotate&nbsp;it.</li></ul><h3 id="docker-and-package-status">Docker and package&nbsp;status</h3><p>On December 9, ComputingForGeeks found that the new Docker official image tags could not be pulled yet, and that NodeSource was still serving vulnerable builds. When I checked the <a href="https://hub.docker.com/_/node">Docker Hub page</a> again on December 10, it listed 26.15.0, 24.24.0 and&nbsp;22.24.0.</p><p>Watch out for old images cached on your build machines. Pin the exact version and build with&nbsp;--pull.</p><pre>FROM node:24.24.0</pre><p>After the build, run node -v inside the container before you ship it. I did not recheck NodeSource or the distros on December 10, so look up their current status yourself. If your package hasn't landed, nvm or the tarball from nodejs.org will work. Verify the checksum.</p><h3 id="node-20-and-25-there-is-no-patch-to-wait-for">Node 20 and 25: there is no patch to wait&nbsp;for</h3><p>Node 20 reached end-of-life on April 30, 2026, and Node 25 on June 1, 2026, according to the <a href="https://github.com/nodejs/Release">project’s schedule</a>. The advisory repeats the standing rule that end-of-life versions should always be considered affected, and the version ranges in the CVE-2026–143941 record cover both 20.x and&nbsp;25.x.</p><p>So there will be no free patch from the project. If you truly can’t move in time, the route nodejs.org points to is commercial support from an OpenJS&nbsp;partner.</p><figure><img src="img/1_dMgXb0Uc9qVZtxAPHKzrow.png" alt="Node.js status on December 10, 2026: 26.x, 24.x and 22.x are patched in 26.15.0, 24.24.0 and 22.24.0; 25.x and 20.x are end-of-life with no patch and should move to 26 and 24" width="1024" height="574"></figure><h3 id="where-to-go">Where to&nbsp;go</h3><p>From Node 20, I would go straight to 24. Don’t stop at 22, which reaches end-of-life on April 30, 2027, less than five months away. You would finish one migration just in time to plan the next. Node 24 is supported until April 30,&nbsp;2028.</p><p>From Node 25, 26 is the shortest step, and it is supported until April 30,&nbsp;2029.</p><p>For a new project, 26 is the current Active LTS. Node 27 is still an alpha and does not belong in production. It does bring one welcome change, though: <a href="https://nodejs.org/en/about/previous-releases">starting with 27</a>, the project moves to one major version a year, and every major becomes LTS. We can finally stop remembering whether the even or the odd numbers are the safe&nbsp;ones.</p><h3 id="what-tends-to-break">What tends to&nbsp;break</h3><p>This list is compiled from several third-party migration guides. Compare it with the release notes for each major version before you&nbsp;start.</p><p><strong>From 20 to&nbsp;22</strong></p><ul><li>import&nbsp;... assert { type } becomes&nbsp;with</li><li>crypto.createCipher() and createDecipher() are&nbsp;gone</li></ul><p><strong>From 22 to&nbsp;24</strong></p><ul><li>OpenSSL runs at security level 2, which rejects RSA, DSA and DH keys shorter than 2048 bits. Older mTLS integrations often trip&nbsp;here.</li><li>Native addons need a&nbsp;rebuild</li><li>url.parse() now triggers a runtime deprecation warning</li><li>No prebuilt binaries for 32-bit Windows or&nbsp;armv7</li></ul><p><strong>From 24 or 25 to&nbsp;26</strong></p><ul><li>SlowBuffer and recursive fs.rmdir are&nbsp;gone</li><li>Temporal is on by default, and Undici moves to version&nbsp;8</li></ul><p>I would test outbound TLS to older systems first. Unit tests rarely catch that kind of failure. It tends to surface in production, when you connect to a bank, a partner or an ageing database.</p><figure><img src="img/1_XD3Cd3E2H_rRzwjosPWc8Q.png" alt="Upgrade paths from end-of-life versions: Node 20 to 24 (supported until 2028-04-30), skipping 22, and Node 25 to 26 (until 2029-04-30), each with a list of things to test first" width="1024" height="588"></figure><h3 id="is-there-any-risk-in-updating-within-the-same-line">Is there any risk in updating within the same&nbsp;line?</h3><p>One change deserves a test. The fix for CVE-2026–143947 is marked SEMVER-MINOR in the <a href="https://nodejs.org/en/blog/release/v24.24.0">24.24.0 release notes</a>, because it changes how sessions are bound to SNI. If you use an external TLS session cache, try it on staging&nbsp;first.</p><p>Beyond that, I found no regression reports tied to the new versions. But that is only about a day of evidence, so “none found” doesn’t carry much weight&nbsp;yet.</p><h3 id="how-far-you-can-trust-these-numbers">How far you can trust these&nbsp;numbers</h3><p>Here is where each kind of claim comes&nbsp;from.</p><ul><li><strong>The Node.js project itself:</strong> version numbers, dates, the number of vulnerabilities, severity labels, the conditions for each CVE, and end-of-life dates. These are announced by the people who maintain the software.</li><li><strong>The CVE record:</strong> the 7.5 score for CVE-2026–143941, issued by the OpenJS Foundation.</li><li><strong>A security vendor:</strong> the CVSS scores for the other bugs are Patchstack’s own. Others may score them differently.</li><li><strong>Third-party testing:</strong> Docker and NodeSource status on December 9, the OpenSSL version to expect, and the mitigations come from ComputingForGeeks, which ran its own lab&nbsp;tests.</li><li><strong>Inference:</strong> the respondWithFile() point is still unconfirmed.</li></ul><p>Read the exploitation status with care too. HOL found no reports of exploitation and no public exploit code, and none of these bugs were in CISA’s KEV catalog when it checked. That is a picture of December 9. Once a patch is out, anyone can compare the old code with the new and see what changed. A quiet spell like this is a good time to update, not a reason to&nbsp;wait.</p><h3 id="what-to-do-today">What to do&nbsp;today</h3><ol><li>List every machine and container running Node, with its version. Include CI runners, cron jobs and the internal tools nobody has touched in&nbsp;years.</li><li>Update the services where Node itself accepts HTTP/2 or mTLS first, then restart&nbsp;them.</li><li>Check the version of the running process, not just what node -v says in your&nbsp;shell.</li><li>Rebuild containers with an exact version tag and&nbsp;--pull.</li><li>Still on Node 20 or 25? Open the migration ticket today, with an owner and a date. Update&nbsp;.nvmrc, engines, CI and base images together.</li><li>Join the nodejs-sec mailing list for advance notice. The project announced this release on December 2, a week before it&nbsp;shipped.</li></ol><p>If you only do one of these, do the first. Plenty of unpatched systems stay that way because nobody knew they were still&nbsp;running.</p><p>Which Node version is your production on right now, and what is holding up the next upgrade: native addons, an old library, or simply nobody having the time? Tell me in the comments. If you have already gone from 20 to 24, I’d especially like to hear what broke. Someone about to start will be glad you shared&nbsp;it.</p><h3 id="references">References</h3><h3 id="official-sources">Official sources</h3><ul><li><a href="https://nodejs.org/en/blog/vulnerability/december-2026-security-releases">Node.js: December 2026 Security&nbsp;Releases</a></li><li><a href="https://nodejs.org/en/blog/release/v26.15.0">Node.js 26.15.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/blog/release/v24.24.0">Node.js 24.24.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/blog/release/v22.24.0">Node.js 22.24.0 release&nbsp;notes</a></li><li><a href="https://nodejs.org/en/about/previous-releases">Node.js: Previous&nbsp;Releases</a></li><li><a href="https://github.com/nodejs/Release">nodejs/Release: release&nbsp;schedule</a></li><li><a href="https://www.cve.org/CVERecord?id=CVE-2026-143941">CVE record: CVE-2026–143941</a></li><li><a href="https://github.com/nodejs/node/commit/1eb6b01fca">nodejs/node commit&nbsp;1eb6b01</a></li><li><a href="https://hub.docker.com/_/node">Docker Hub: node official&nbsp;image</a></li></ul><h3 id="analysis">Analysis</h3><ul><li><a href="https://computingforgeeks.com/nodejs-cve-2026-143941/">ComputingForGeeks: CVE-2026–143941</a></li><li><a href="https://patchstack.com/articles/nodejs-december-2026-security-release/">Patchstack: Node.js December 2026 Security&nbsp;Release</a></li><li><a href="https://hol.org/blog/cve-2026-143941-nodejs-december-2026-security-releases">HOL: CVE-2026–143941 and the December 2026&nbsp;releases</a></li><li><a href="https://app.opencve.io/cve/CVE-2026-143941">OpenCVE: CVE-2026–143941</a></li><li><a href="https://versions.dev/modernize/node/node-20-to-node-24">versions.dev: Node 20 to Node&nbsp;24</a></li><li><a href="https://www.osseva.io/blog/nodejs-18-20-to-22-24-upgrade">Osseva: Node.js 18/20 to 22/24&nbsp;upgrade</a></li><li><a href="https://micropyramid.com/blog/node-20-end-of-life-upgrade/">MicroPyramid: Node 20 end of life&nbsp;upgrade</a></li><li><a href="https://butlermindhub.com/blogs/nodejs-26-lts-whats-new-upgrade-guide">ButlerMindHub: Node.js 26 LTS upgrade&nbsp;guide</a></li></ul><h3 id="news">News</h3><ul><li><a href="https://www.linuxcompatible.org/story/nodejs-security-release-dec-2026-17-cves-patched-in-v26150-v24240-and-v22240">Linuxcompatible: 17 CVEs patched in v26.15.0, v24.24.0 and&nbsp;v22.24.0</a></li><li><a href="https://fosswire.org/news/nodejs-26150-lts-security-release-fixes-17-cves-across-tls-h">FOSSwire: Node.js 26.15.0 LTS security&nbsp;release</a></li></ul>
