/* Recommendations (API: backend/src/recommend.rs). Home page "For you" tab, and the related stories
   under an article. Reading history: localStorage["kz-hist"] = [[story id, interest, unix seconds]],
   newest first. It is sent with each request; the server stores it only for signed-in readers.
   localStorage["kz-rec"] = "off" stops both recording and recommending in this browser; "kz-rec-by" = "acct"
   when the account asked for that. */
(function () {
  "use strict";
  var d = document, w = window, api = d.body.getAttribute("data-api"), lang = d.documentElement.lang;
  if (!api) return;
  var KEY = "kz-hist", MAX = 80, BYTES = 3400, NEED = 10;
  var L = lang === "th" ? {
    min: function (n) { return "อ่าน " + n + " นาที"; },
    local: "เลือกจากบทความที่คุณอ่านในเบราว์เซอร์นี้ เราไม่เก็บประวัตินี้ไว้ในระบบ", acct: "เลือกจากบทความที่คุณอ่าน ประวัติเก็บไว้กับบัญชีของคุณ",
    none: "ตอนนี้แสดงเรื่องล่าสุด อ่านบทความสักเรื่อง แล้วรายการนี้จะเปลี่ยนตามเรื่องที่คุณสนใจ", off: "ปิดการแนะนำอยู่ จึงแสดงเรื่องล่าสุด เราไม่เก็บประวัติการอ่านของคุณ",
    clear: "ล้างประวัติการอ่าน", stop: "ปิดการแนะนำ", start: "เปิดการแนะนำ", fail: "โหลดไม่สำเร็จ กรุณาลองใหม่อีกครั้ง", retry: "ลองใหม่",
    held: "ตอนนี้แสดงเรื่องล่าสุด รายการที่เลือกให้คุณพร้อมแล้ว", show: "แสดงรายการของคุณ"
  } : {
    min: function (n) { return n + " min read"; },
    local: "Based on what you read in this browser. We do not store this history.", acct: "Based on what you read. The history is kept with your account.",
    none: "These are the latest stories. Read one, and this list will follow your interests.", off: "Recommendations are off, so these are the latest stories. We do not keep your reading history.",
    clear: "Clear reading history", stop: "Turn off", start: "Turn on", fail: "Could not load. Please try again.", retry: "Try again",
    held: "These are the latest stories. Your own list is ready.", show: "Show my list"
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
  /* What a list or a reading measurement is built from: another tab can change any of it (sign-out, clearing, turning off). "kz-at": see kzUser.mark in site.js. */
  function who() { return signedIn() + " " + get("kz-at") + "\n"; }
  function mode() { return who() + get("kz-rec") + "\n"; }
  function state() { return mode() + get(KEY); }
  function setOff(acct) { put("kz-rec", "off"); put("kz-rec-by", acct ? "acct" : null); put(KEY, null); }
  function setOn() { put("kz-rec", null); put("kz-rec-by", null); }
  function call(method, path, body) {
    var was = who();
    /* The session ended somewhere else. Not when the account changed since the request left: an old answer must not sign out a newer login. */
    function ended() { if (signedIn() && who() === was && w.kzUser) w.kzUser.clear(); }
    return fetch(api + path, { method: method, credentials: "same-origin", keepalive: true, headers: { "Content-Type": "application/json" }, body: body ? JSON.stringify(body) : undefined }).then(function (r) {
      if (!r.ok) { if (r.status === 401) ended(); var e = new Error(r.status); e.status = r.status; throw e; }
      return r.status === 204 ? null : r.json().then(function (j) { if (j.signed_in === false) ended(); return j; });
    });
  }
  /* Off because the account said so: it may say otherwise by now. */
  function askAccount(on) {
    if (!off() || !signedIn() || get("kz-rec-by") !== "acct") return;
    call("POST", "/recommend", { lang: lang, reads: [] }).then(function (j) {
      if (j.signed_in && j.on && get("kz-rec-by") === "acct") { setOn(); on(); }
    }).catch(function () {});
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
  /* ---- article: record reading, then personalize the related stories ---- */
  var art = d.querySelector("article.art[data-story]"), prose = d.querySelector(".prose");
  if (art && prose) {
    var sid = art.getAttribute("data-story");
    /* Scrolling to the end in seconds is not reading: depth counts only as fast as a quarter of the reading time. */
    var full = Math.max(NEED, (+art.getAttribute("data-min") || 1) * 60 * 0.25);
    var secs = 0, depth = 0, active = Date.now(), sent = 0, was = mode();
    var measure = function () {
      var r = prose.getBoundingClientRect(), total = r.height - w.innerHeight * 0.5;
      depth = Math.max(depth, total > 0 ? Math.min(1, Math.max(0, (w.innerHeight * 0.5 - r.top) / total)) : 1);
    };
    /* After a sign-out, a clearing, another account or turning it off, what was measured before is dropped. */
    var fresh = function () {
      if (mode() === was) return;
      was = mode(); secs = depth = sent = 0; measure();
    };
    var look = function () { active = Date.now(); fresh(); measure(); };
    var record = function () {
      fresh();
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
      fresh();
      secs++;
      if (secs % 10 === 0) record();
    }, 1000);
    w.addEventListener("scroll", look, { passive: true });
    ["pointerdown", "keydown"].forEach(function (t) { w.addEventListener(t, function () { active = Date.now(); }, { passive: true }); });
    w.addEventListener("pagehide", leave);
    d.addEventListener("visibilitychange", function () { if (d.visibilityState === "hidden") leave(); });
    look();
    askAccount(function () {});

    var rel = d.querySelector("[data-related]");
    if (rel && "IntersectionObserver" in w) {
      var built = null;
      /* Back from the back/forward cache: a list picked for the former reader goes. */
      w.addEventListener("pageshow", function (e) {
        if (!e.persisted || !built || built.mode === mode()) return;
        rel.querySelector("ul").replaceWith(built.list);
        rel.querySelector("h2").textContent = built.head;
        built = null;
      });
      var io = new IntersectionObserver(function (es) {
        if (!es.some(function (e) { return e.isIntersecting; })) return;
        io.disconnect();
        record();
        var asked = mode();
        ask({ current: sid, limit: 6 }).then(function (j) {
          /* Keep the built-in list when there is less to offer, when it is already on screen, or when the reader changed meanwhile. */
          if (j.items.length < 6 || rel.getBoundingClientRect().top < w.innerHeight || mode() !== asked) return;
          built = { mode: asked, list: rel.querySelector("ul"), head: rel.querySelector("h2").textContent };
          rel.querySelector("ul").replaceWith(cards(j.items, "h3", " tiles"));
          var others = j.signed_in || toSend().some(function (x) { return x[0] !== sid; });
          if (j.on && !off() && others) rel.querySelector("h2").textContent = rel.getAttribute("data-related");
        }).catch(function () {});
      }, { rootMargin: "0px 0px 1500px 0px" });
      io.observe(rel);
    }
  }

  /* ---- home: "For you" tab ----
     The page comes with the latest stories in #front and #feed. A reader with a history gets the same
     layout with their own stories. The class "fy-wait" (theme.js) hides the latest ones until then,
     so nothing changes in front of the reader. An answer that comes after they are shown again is held
     until the reader asks for it. */
  var tab = d.querySelector('[data-sort="foryou"]'), box = d.getElementById("foryou"), front = d.getElementById("front"), feed = d.getElementById("feed");
  if (!tab || !box || !front || !feed || !w.kzTab) return;
  var built = [[].slice.call(front.children), [].slice.call(feed.children)], SHOW = 14, turn = 0, tm, held, from, say, busy;
  /* Outside the tab panel, so it stays in the page: says the new note after a button in the panel. */
  var live = el("p", "sr-only");
  live.setAttribute("role", "status"); box.parentNode.appendChild(live);
  function fill(a, b) { front.replaceChildren.apply(front, a); feed.replaceChildren.apply(feed, b); }
  function ready() { clearTimeout(tm); d.documentElement.classList.remove("fy-wait"); }
  function own(on) {
    w.kzOwn = on;
    if (tab.getAttribute("aria-selected") === "true") w.kzTab("foryou");
  }
  function latest() { fill(built[0], built[1]); boxes({}); own(false); ready(); }
  /* Stories in the reader's own list are left out of the boxes built from the latest ones. */
  function boxes(listed) {
    [].forEach.call(d.querySelectorAll(".fc-cluster, .home-side .side-box"), function (sec) {
      var all = sec.querySelectorAll("li[data-story]"), left = 0;
      if (!all.length) return;
      [].forEach.call(all, function (li) { li.hidden = !!listed[li.getAttribute("data-story")]; if (!li.hidden) left++; });
      sec.hidden = !left;
    });
  }
  /* Same markup as the "feedcard" component in templates/components.html. */
  function feedcard(s, kind) {
    var big = kind === "lead" || kind === "medium", pic = big ? s.cover : s.thumb.slice(0, 2);
    if (kind === "medium" && !pic.length) { kind = "row"; big = false; }
    var c = el("article", "fc fc-" + kind + (pic.length ? "" : " no-thumb")), body = el("div", "fc-body");
    c.setAttribute("data-story", s.id);
    if (pic.length) {
      var a = link(s.url, ""), i = el("img");
      a.className = big ? "fc-img" : "thumb"; a.tabIndex = -1; a.setAttribute("aria-hidden", "true");
      i.alt = ""; i.decoding = "async"; i.width = big ? 720 : 160; i.height = big ? 405 : 107;
      if (kind === "lead") i.setAttribute("fetchpriority", "high"); else i.loading = "lazy";
      i.sizes = kind === "lead" ? "(min-width: 1080px) 660px, 100vw" : big ? "(min-width: 1080px) 380px, (min-width: 728px) 50vw, 100vw" : "(min-width: 552px) 160px, 112px";
      i.srcset = pic.map(function (u, n) { return u + " " + (big ? [720, 1080] : [160, 320])[n] + "w"; }).join(", "); i.src = pic[big ? 0 : 1];
      a.appendChild(i); c.appendChild(a);
    }
    if (s.topic) { var t = link(s.topic.url, s.topic.name); t.className = "label"; body.appendChild(t); }
    var h = el("h2", "fc-t"); h.appendChild(link(s.url, s.title)); body.appendChild(h);
    if (s.desc && kind !== "side") body.appendChild(el("p", "fc-d", s.desc));
    var meta = el("p", "meta"), time = el("time", "", when(s.date)), mi = el("span", "mi"), st = el("span", "stat");
    time.dateTime = new Date(s.date * 1000).toISOString().slice(0, 10);
    meta.appendChild(time);
    if (s.minutes) {
      mi.appendChild(w.kzIcon("clock", "i-s")); mi.appendChild(d.createTextNode(L.min(s.minutes)));
      meta.appendChild(d.createTextNode(" \u00b7 ")); meta.appendChild(mi);
    }
    st.setAttribute("data-stat", ""); st.hidden = true; meta.appendChild(st);
    body.appendChild(meta); c.appendChild(body);
    return c;
  }
  /* The picks, then the latest stories until the page has as many as it was built with. */
  function mine(picks, all) {
    var by = {}, out = [];
    all.forEach(function (s) {
      if (s.url[lang] && s.title[lang]) by[s.id] = { id: s.id, url: s.url[lang], title: s.title[lang], desc: s.desc[lang], topic: s.topic && s.topic[lang], date: s.date, minutes: s.minutes, thumb: s.thumb, cover: s.cover || [] };
    });
    picks.forEach(function (p) { if (by[p.id]) { out.push(by[p.id]); delete by[p.id]; } });
    var read = {};
    hist().forEach(function (x) { read[x[0]] = 1; });
    Object.keys(by).map(function (k) { return by[k]; }).sort(function (a, b) { return !!read[a.id] - !!read[b.id] || b.date - a.date; })
      .forEach(function (s) { if (out.length < SHOW) out.push(s); });
    return out;
  }
  function personal(items) {
    var side = el("div", "front-side"), rest = [];
    items.slice(1, 4).forEach(function (s) { side.appendChild(feedcard(s, "side")); });
    items.slice(4).forEach(function (s, i) {
      rest.push(feedcard(s, i < 2 || i === 6 || i === 7 ? "medium" : "row"));
      if (i === 5) built[1].forEach(function (n) { if (n.classList.contains("fc-cluster")) rest.push(n); });
    });
    fill([feedcard(items[0], "lead"), side], rest);
    var listed = {};
    items.forEach(function (s) { listed[s.id] = 1; });
    boxes(listed);
    own(true); ready();
    if (w.kzStats) w.kzStats([].slice.call(d.querySelectorAll("#front [data-story], #feed .fc[data-story]")));
  }
  function note(text) { return el("p", "note", text); }
  function button(text, fn) {
    var b = el("button", "btn-ghost", text);
    b.type = "button";
    b.addEventListener("click", function (e) {
      say = true; live.textContent = "";
      /* Keyboard: now, because disabling the button drops the focus in Chromium. WebKit does not scroll to it by itself. */
      if (e.detail === 0) { tab.focus(); tab.scrollIntoView({ block: "nearest" }); }
      if (from.indexOf(who()) !== 0) return tab.click();  /* another account by now: this button was for the old one */
      b.disabled = true; fn();
    });
    return b;
  }
  function foot(text, buttons) {
    var had = box.contains(d.activeElement);
    box.textContent = "";
    /* a list held back is offered at the bottom of the screen, wherever the reader is */
    box.classList.toggle("held", !!held);
    box.appendChild(note(text));
    if (buttons.length) { var c = el("div", "ctl"); buttons.forEach(function (b) { c.appendChild(b); }); box.appendChild(c); }
    if (had) tab.focus();
    if (say && !box.hidden) live.textContent = text;
    say = false;
  }
  function failed(again) { return function () { ready(); foot(L.fail, [button(L.retry, again)]); }; }
  /* Applies a change on the server first (signed in), so a failure never looks like success.
     401 means the session is gone and only this browser is left to change. */
  function change(method, path, body, done) {
    var retry = function () { change(method, path, body, done); };
    if (!signedIn()) return done();
    call(method, path, body).then(done, function (e) { if (e.status === 401) done(); else failed(retry)(); });
  }
  function visible() { return tab.getAttribute("aria-selected") === "true" && !front.hidden && getComputedStyle(front).visibility === "visible"; }
  function showHeld() { var f = held; held = null; f(); }
  function showOff() {
    turn++; held = null; busy = false; from = state(); latest();
    foot(L.off, [button(L.start, function () { change("PATCH", "/me", { personalize: true }, function () { setOn(); w.kzUser.mark(); reload(); }); })]);
  }
  /* A load the reader started: hide the list again for a moment, as on the first one (theme.js). */
  function wait() {
    d.documentElement.classList.add("fy-wait");
    clearTimeout(tm); tm = setTimeout(ready, 2500);
  }
  function reload() { wait(); load(); }
  function load() {
    held = null; busy = false; from = state(); box.classList.remove("held");
    if (off()) { showOff(); return askAccount(load); }
    if (!hist().length && !signedIn()) { turn++; latest(); return foot(L.none, []); }
    var me = ++turn, asked = mode();
    busy = true;
    Promise.all([ask({ limit: 12 }), fetch("/stories.json").then(function (r) { if (!r.ok) throw new Error(r.status); return r.json(); })]).then(function (a) {
      if (me !== turn) return;
      busy = false;
      var j = a[0];
      /* Signed out, switched or turned off since the request left (also by this answer itself): start over. */
      if (mode() !== asked) return load();
      if (!j.on) { setOff(true); return showOff(); }
      var stop = button(L.stop, function () { change("PATCH", "/me", { personalize: false }, function () { setOff(signedIn()); w.kzUser.mark(); showOff(); }); });
      if (!j.items.length) { latest(); return foot(L.none, [stop]); }
      var apply = function () {
        personal(mine(j.items, a[1].stories));
        foot(j.signed_in ? L.acct : L.local, [
          button(L.clear, function () { change("DELETE", "/me/reads", null, function () { put(KEY, null); put("kz-progress", null); w.kzUser.mark(); latest(); box.textContent = ""; reload(); }); }), stop]);
      };
      if (!visible()) return apply();
      /* The reader can already see the latest stories: nothing moves until they ask. */
      held = apply; ready(); say = true;
      foot(L.held, [button(L.show, function () { showHeld(); tab.scrollIntoView(); })]);
    }).catch(function () { if (me === turn) { busy = false; failed(reload)(); } });
  }
  tab.addEventListener("click", function () {
    var seen = visible();
    w.kzTab("foryou");
    if (state() !== from) { latest(); box.textContent = ""; reload(); }
    else if (held) showHeld();
    else if (busy) { if (!seen && !d.documentElement.classList.contains("fy-wait")) wait(); }  /* the answer is on its way */
    else if (!w.kzOwn) reload();
  });
  /* Back from the back/forward cache: the list may belong to someone who has signed out since. */
  w.addEventListener("pageshow", function (e) {
    if (!e.persisted || from.indexOf(mode()) === 0) return;
    latest(); box.textContent = ""; reload();
  });
  /* Keyboard: nothing focused stays under the bar (WebKit ignores scroll-padding here). */
  d.addEventListener("focusin", function (e) {
    var t = e.target;
    if (box.hidden || !box.classList.contains("held") || box.contains(t)) return;
    setTimeout(function () {
      var over = t.getBoundingClientRect().bottom - box.getBoundingClientRect().top;
      if (over > 0 && d.activeElement === t && box.classList.contains("held")) w.scrollBy(0, over + 8);
    }, 0);
  });
  tm = setTimeout(ready, 2500);
  load();
})();
