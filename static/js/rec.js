/* Recommendations (API: backend/src/recommend.rs). Home page "For you" tab, and the related stories
   under an article. Reading history: localStorage["kz-hist"] = [[story id, interest, unix seconds]],
   newest first. It is sent with each request; the server stores it only for signed-in readers.
   localStorage["kz-rec"] = "off" stops both recording and recommending in this browser. */
(function () {
  "use strict";
  var d = document, w = window, api = d.body.getAttribute("data-api"), lang = d.documentElement.lang;
  if (!api) return;
  var KEY = "kz-hist", MAX = 80, BYTES = 3400, NEED = 10;
  var L = lang === "th" ? {
    because: "เพราะคุณอ่าน ", more: "เรื่องอื่นที่น่าสนใจ", min: function (n) { return "อ่าน " + n + " นาที"; }, loading: "กำลังเลือกบทความ",
    local: "เลือกจากบทความที่คุณอ่านในเบราว์เซอร์นี้ เราไม่เก็บประวัตินี้ไว้ในระบบ", acct: "เลือกจากบทความที่คุณอ่าน ประวัติเก็บไว้กับบัญชีของคุณ",
    none: "ยังไม่มีบทความแนะนำ อ่านบทความสักเรื่องแล้วกลับมาดูอีกครั้ง", off: "ปิดการแนะนำอยู่ เราไม่เก็บประวัติการอ่านของคุณ",
    clear: "ล้างประวัติการอ่าน", stop: "ปิดการแนะนำ", start: "เปิดการแนะนำ", fail: "โหลดไม่สำเร็จ กรุณาลองใหม่อีกครั้ง", retry: "ลองใหม่"
  } : {
    because: "Because you read ", more: "More for you", min: function (n) { return n + " min read"; }, loading: "Choosing stories",
    local: "Based on what you read in this browser. We do not store this history.", acct: "Based on what you read. The history is kept with your account.",
    none: "No recommendations yet. Read a story, then come back.", off: "Recommendations are off. We do not keep your reading history.",
    clear: "Clear reading history", stop: "Turn off", start: "Turn on", fail: "Could not load. Please try again.", retry: "Try again"
  };
  function get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }
  function put(k, v) { try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch (e) {} }
  function off() { return get("kz-rec") === "off"; }
  function signedIn() { return !!get("kz-user"); }
  function hist() {
    var a; try { a = JSON.parse(get(KEY)); } catch (e) {}
    return Array.isArray(a) ? a.filter(function (x) { return Array.isArray(x) && x.length === 3; }) : [];
  }
  /* Sent as seconds ago, not as a time: this device's clock may be wrong. */
  function age(x) { return [x[0], x[1], Math.max(0, Math.floor(Date.now() / 1000) - x[2])]; }
  /* The API takes 4 KB, so the oldest entries are left out when the list is long. */
  function toSend() {
    var a = off() ? [] : hist(), n = 0;
    return a.map(age).filter(function (x) { n += JSON.stringify(x).length + 1; return n < BYTES; });
  }
  function call(method, path, body) {
    return fetch(api + path, { method: method, credentials: "same-origin", keepalive: true, headers: { "Content-Type": "application/json" }, body: body ? JSON.stringify(body) : undefined }).then(function (r) {
      if (!r.ok) { var e = new Error(r.status); e.status = r.status; throw e; }
      return r.status === 204 ? null : r.json();
    });
  }
  function ask(extra) {
    var b = { lang: lang, reads: toSend() };
    for (var k in extra) b[k] = extra[k];
    return call("POST", "/recommend", b);
  }
  function el(tag, cls, text) { var e = d.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; }
  function link(href, text) { var a = el("a", "", text); a.href = href; return a; }
  function when(s) {
    var o = { timeZone: "Asia/Bangkok", year: "numeric", month: "short", day: "numeric" };
    return new Date(s * 1000).toLocaleDateString(lang === "th" ? "th-TH-u-ca-gregory" : "en-US", o);
  }
  /* Same markup as the "card" component in templates/components.html (icons from site.js: w.kzIcon). */
  function card(s, h) {
    var li = el("li", "card" + (s.thumb.length ? "" : " no-thumb")), box = el("div"), t = el(h);
    t.appendChild(link(s.url, s.title)); box.appendChild(t);
    if (s.desc) box.appendChild(el("p", "deck", s.desc));
    var meta = el("p", "meta", s.date ? when(s.date) : "");
    if (s.minutes) {
      var mi = el("span", "mi");
      mi.appendChild(w.kzIcon("clock", "i-s")); mi.appendChild(d.createTextNode(L.min(s.minutes)));
      if (s.date) meta.appendChild(d.createTextNode(" \u00b7 "));
      meta.appendChild(mi);
    }
    box.appendChild(meta);
    li.appendChild(box);
    if (s.thumb.length) {
      var a = link(s.url, ""), i = el("img");
      a.className = "thumb"; a.tabIndex = -1; a.setAttribute("aria-hidden", "true");
      i.alt = ""; i.width = 160; i.height = 107; i.loading = "lazy"; i.decoding = "async";
      i.sizes = h === "h3" && art ? "(min-width: 728px) 330px, 112px" : "(min-width: 552px) 160px, 112px";
      i.srcset = s.thumb.map(function (u, n) { return u + " " + [160, 320, 640][n] + "w"; }).join(", "); i.src = s.thumb[1];
      a.appendChild(i); li.appendChild(a);
    }
    return li;
  }
  function cards(items, h, cls) {
    var ul = el("ul", "cards" + (cls || ""));
    items.forEach(function (s) { if (s.url && s.title) ul.appendChild(card(s, h)); });
    return ul;
  }
  /* One heading per reason, instead of repeating the same reason on every story. */
  function groups(items) {
    var out = [], by = {};
    items.forEach(function (s) {
      var k = s.because ? s.because.url : "";
      if (!by[k]) out.push(by[k] = { why: s.because, items: [] });
      by[k].items.push(s);
    });
    out.sort(function (a, b) { return !a.why - !b.why; });
    return out.map(function (g) {
      var sec = el("section", "why"), h = el("h2", "because", g.why ? L.because : L.more);
      if (g.why) h.appendChild(link(g.why.url, g.why.title));
      sec.appendChild(h); sec.appendChild(cards(g.items, "h3"));
      return sec;
    });
  }

  /* ---- article: record reading, then personalize the related stories ---- */
  var art = d.querySelector("article.art[data-story]"), prose = d.querySelector(".prose");
  if (art && prose) {
    var sid = art.getAttribute("data-story");
    /* Scrolling to the end in seconds is not reading: depth counts only as fast as a quarter of the reading time. */
    var full = Math.max(NEED, (+art.getAttribute("data-min") || 1) * 60 * 0.25);
    var secs = 0, depth = 0, active = Date.now(), sent = 0;
    var look = function () {
      active = Date.now();
      var r = prose.getBoundingClientRect(), total = r.height - w.innerHeight * 0.5;
      depth = Math.max(depth, total > 0 ? Math.min(1, Math.max(0, (w.innerHeight * 0.5 - r.top) / total)) : 1);
    };
    var record = function () {
      if (off() || secs < NEED) return;
      var v = Math.min(depth, secs / full);
      if (+get("kz-c-" + sid) > 0) v += 0.5;
      var a = hist(), old = a.filter(function (x) { return x[0] === sid; })[0];
      v = Math.round(Math.max(v, old ? old[1] : 0) * 100) / 100;
      if (v < 0.05) return;
      a = a.filter(function (x) { return x[0] !== sid; });
      a.unshift([sid, v, Math.floor(Date.now() / 1000)]);
      put(KEY, JSON.stringify(a.slice(0, MAX)));
      return v;
    };
    var leave = function () {
      var v = record();
      if (v > sent && signedIn()) { sent = v; call("POST", "/me/reads", { reads: [age(hist()[0])] }).catch(function () {}); }
    };
    setInterval(function () {
      if (d.visibilityState !== "visible" || Date.now() - active > 60000) return;
      secs++;
      if (secs % 10 === 0) record();
    }, 1000);
    w.addEventListener("scroll", look, { passive: true });
    ["pointerdown", "keydown"].forEach(function (t) { w.addEventListener(t, function () { active = Date.now(); }, { passive: true }); });
    w.addEventListener("pagehide", leave);
    d.addEventListener("visibilitychange", function () { if (d.visibilityState === "hidden") leave(); });
    look();

    var rel = d.querySelector("[data-related]");
    if (rel && "IntersectionObserver" in w) {
      var io = new IntersectionObserver(function (es) {
        if (!es.some(function (e) { return e.isIntersecting; })) return;
        io.disconnect();
        record();
        ask({ current: sid, limit: 6 }).then(function (j) {
          /* Keep the built-in list when there is less to offer, or when it is already on screen. */
          if (j.items.length < 6 || rel.getBoundingClientRect().top < w.innerHeight) return;
          rel.querySelector("ul").replaceWith(cards(j.items, "h3", " tiles"));
          var others = j.signed_in || toSend().some(function (x) { return x[0] !== sid; });
          if (j.on && !off() && others) rel.querySelector("h2").textContent = rel.getAttribute("data-related");
        }).catch(function () {});
      }, { rootMargin: "0px 0px 1500px 0px" });
      io.observe(rel);
    }
  }

  /* ---- home: "For you" tab ---- */
  var tab = d.querySelector('[data-sort="foryou"]'), box = d.getElementById("foryou");
  if (!tab || !w.kzTab) return;
  function note(text) { return el("p", "note", text); }
  function button(text, fn) {
    var b = el("button", "btn-ghost", text);
    b.type = "button";
    b.addEventListener("click", function () { b.disabled = true; fn(); });
    return b;
  }
  function paint(nodes, buttons) {
    var had = box.contains(d.activeElement);
    box.textContent = "";
    nodes.forEach(function (n) { box.appendChild(n); });
    if (buttons.length) { var c = el("div", "ctl"); buttons.forEach(function (b) { c.appendChild(b); }); box.appendChild(c); }
    if (had) tab.focus();
  }
  function failed(again) { return function () { paint([note(L.fail)], [button(L.retry, again)]); }; }
  /* Applies a change on the server first (signed in), so a failure never looks like success.
     401 means the session is gone and only this browser is left to change. */
  function change(method, path, body, done) {
    var retry = function () { change(method, path, body, done); };
    if (!signedIn()) return done();
    call(method, path, body).then(done, function (e) { if (e.status === 401) done(); else failed(retry)(); });
  }
  function showOff() {
    paint([note(L.off)], [button(L.start, function () { change("PATCH", "/me", { personalize: true }, function () { put("kz-rec", null); load(); }); })]);
  }
  function load() {
    if (off()) return showOff();
    if (!box.firstChild) paint([note(L.loading)], []);
    ask({ limit: 8 }).then(function (j) {
      if (!j.on) { put("kz-rec", "off"); put(KEY, null); return showOff(); }
      var stop = button(L.stop, function () { change("PATCH", "/me", { personalize: false }, function () { put("kz-rec", "off"); put(KEY, null); showOff(); }); });
      if (!j.items.length) return paint([note(L.none)], [stop]);
      paint(groups(j.items).concat(note(j.signed_in ? L.acct : L.local)), [
        button(L.clear, function () { change("DELETE", "/me/reads", null, function () { put(KEY, null); load(); }); }), stop]);
    }).catch(failed(load));
  }
  tab.hidden = !(hist().length || signedIn() || off());
  tab.addEventListener("click", function () { w.kzTab("foryou"); load(); });
})();
