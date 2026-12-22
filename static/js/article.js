/* kuzop article tools (DESIGN R3.3): shortcuts, continue reading, share, highlight-to-share, text size.
   Article pages only; progressive enhancement (the page works without this file). */
(function () {
  "use strict";
  var d = document, de = d.documentElement, w = window;
  var art = d.querySelector("article[data-story]"), prose = d.querySelector(".prose");
  if (!art || !prose) return;
  var th = de.lang === "th";
  var L = th ? {
    linkCopied: "คัดลอกลิงก์แล้ว", quoteCopied: "คัดลอกข้อความพร้อมลิงก์แล้ว", cont: "อ่านต่อจาก: ", contAny: "อ่านต่อจากที่ค้างไว้",
    dismiss: "ปิด", saved: "บันทึกไว้อ่านออฟไลน์แล้ว", unsaved: "ลบออกจากเครื่องแล้ว", saveErr: "บันทึกไม่สำเร็จ", keys: "คีย์ลัด", off: "ปิดคีย์ลัดตัวอักษร", quote: "คัดลอกพร้อมลิงก์", share: "แชร์", sel: "แชร์ข้อความที่เลือก",
    k: [["/", "Ctrl K", "ค้นหา"], ["j", "k", "หัวข้อถัดไป / ก่อนหน้า"], ["n", "p", "บทความถัดไป / ก่อนหน้า"], ["t", "", "สารบัญ"], ["a", "", "ขนาดตัวอักษร"],
      ["s", "", "แชร์"], ["l", "", "อีกภาษา"], ["d", "", "สลับธีม"], ["?", "", "คีย์ลัดทั้งหมด"], ["Esc", "", "ปิด"]]
  } : {
    linkCopied: "Link copied", quoteCopied: "Quote copied with link", cont: "Continue: ", contAny: "Continue from where you left off",
    dismiss: "Dismiss", saved: "Saved for offline reading", unsaved: "Removed from this device", saveErr: "Could not save", keys: "Keyboard shortcuts", off: "Turn off single-key shortcuts", quote: "Copy quote", share: "Share", sel: "Share selection",
    k: [["/", "Ctrl K", "Search"], ["j", "k", "Next / previous section"], ["n", "p", "Next / previous story"], ["t", "", "Contents"], ["a", "", "Text size"],
      ["s", "", "Share"], ["l", "", "Other language"], ["d", "", "Switch theme"], ["?", "", "This help"], ["Esc", "", "Close"]]
  };
  var $ = function (s, r) { return (r || d).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || d).querySelectorAll(s)); };
  var get = function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } };
  var put = function (k, v) { try { localStorage.setItem(k, v); } catch (e) {} };
  var mm = function (q) { return w.matchMedia && w.matchMedia(q).matches; };
  var reduce = mm("(prefers-reduced-motion: reduce)");
  var el = function (tag, cls, html) { var e = d.createElement(tag); if (cls) e.className = cls; if (html) e.innerHTML = html; return e; };
  var X_ICON = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>';
  var head = $(".art-head"), url = (head && head.getAttribute("data-canonical")) || location.href.split("#")[0];
  var title = ($("h1.title") || {}).textContent || d.title;
  var sid = art.getAttribute("data-story"), lang = de.lang;
  var chip = null;

  function copyText(t) {
    if (navigator.clipboard && w.isSecureContext) return navigator.clipboard.writeText(t);
    return new Promise(function (ok, fail) {
      var a = d.createElement("textarea");
      a.value = t; a.setAttribute("readonly", ""); a.style.position = "fixed"; a.style.opacity = "0";
      d.body.appendChild(a); a.select();
      try { d.execCommand("copy") ? ok() : fail(); } catch (e) { fail(e); }
      d.body.removeChild(a);
    });
  }
  var toastEl, toastT;
  function toast(m) {
    if (chip) hideChip();
    if (!toastEl) { toastEl = el("div", "toast"); toastEl.setAttribute("role", "status"); d.body.appendChild(toastEl); }
    toastEl.textContent = m; toastEl.hidden = false;
    clearTimeout(toastT); toastT = setTimeout(function () { toastEl.hidden = true; }, 2000);
  }
  $$("[data-pend]").forEach(function (b) { b.removeAttribute("data-pend"); });

  /* popovers (text size, share overflow): one open at a time, Esc / outside click closes */
  var openPop = null;
  function closePop(focus) {
    if (!openPop) return;
    openPop.pop.hidden = true; openPop.btn.setAttribute("aria-expanded", "false");
    if (focus) openPop.btn.focus();
    openPop = null;
  }
  function popover(btn) {
    var pop = d.getElementById(btn.getAttribute("aria-controls"));
    if (!pop) return;
    btn.addEventListener("click", function () {
      var was = openPop && openPop.btn === btn;
      closePop();
      if (was) return;
      pop.hidden = false; btn.setAttribute("aria-expanded", "true"); openPop = { btn: btn, pop: pop };
      var f = $("[aria-checked=true]", pop) || $("button,a", pop); if (f) f.focus();
    });
  }
  d.addEventListener("click", function (e) { if (openPop && !openPop.btn.parentNode.contains(e.target)) closePop(); });
  d.addEventListener("keydown", function (e) { if (e.key === "Escape" && openPop) { e.preventDefault(); closePop(true); } });

  /* F9 text size: html[data-size] -> --fs-body-step; theme.js applies the stored value before paint */
  var fsBtn = $("[data-fs-btn]");
  if (fsBtn) {
    popover(fsBtn);
    var radios = $$("#fs-pop [role=radio]");
    var setSize = function (s, save) {
      if (s === "s" || s === "l") de.setAttribute("data-size", s); else { de.removeAttribute("data-size"); s = "m"; }
      radios.forEach(function (r) { var on = r.getAttribute("data-size") === s; r.setAttribute("aria-checked", on); r.tabIndex = on ? 0 : -1; });
      if (save) put("kz-size", s);
    };
    setSize(de.getAttribute("data-size"));
    radios.forEach(function (r, i) {
      r.addEventListener("click", function () { setSize(r.getAttribute("data-size"), 1); });
      r.addEventListener("keydown", function (e) {
        var n = e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : 0;
        if (!n) return;
        e.preventDefault();
        var t = radios[(i + n + radios.length) % radios.length]; setSize(t.getAttribute("data-size"), 1); t.focus();
      });
    });
  }

  /* share bar: Web Share when available, copy link, plain X / Facebook / LINE links (server-rendered) */
  var canShare = !!navigator.share;
  function share(data) { return navigator.share(data).catch(function () {}); }
  $$(".share").forEach(function (s) { if (canShare) s.classList.add("has-ws"); });
  $$("[data-ws]").forEach(function (b) {
    if (!canShare) return;
    b.hidden = false;
    b.addEventListener("click", function () { share({ title: title, url: url }); });
  });
  $$("[data-cp]").forEach(function (b) {
    b.addEventListener("click", function () { closePop(); copyText(url).then(function () { toast(L.linkCopied); }, function () {}); });
  });
  var more = $("[data-more]"); if (more) popover(more);

  /* Save for offline (kzOffline in site.js, static/sw.js) */
  var sv = $("[data-save]"), off = w.kzOffline;
  if (sv && off) {
    var here = location.pathname, busy = false;
    var setSv = function (on) { sv.setAttribute("aria-pressed", on); };
    off.has(here).then(function (on) { setSv(on); sv.hidden = false; }, function () {});
    sv.addEventListener("click", function () {
      if (busy) return;
      busy = true; sv.setAttribute("aria-busy", "true");
      var on = sv.getAttribute("aria-pressed") === "true";
      (on ? off.remove(here) : off.save(here, lang, title.trim())).then(function () {
        setSv(!on); toast(on ? L.unsaved : L.saved);
      }, function () { toast(L.saveErr); }).then(function () { busy = false; sv.removeAttribute("aria-busy"); });
    });
  }

  /* F8 continue reading: localStorage["kz-progress"] = [{id, lang, p, h, ts, url, title}], newest first */
  var KEY = "kz-progress", MAX = 20, AGE = 30 * 864e5;
  function load() {
    var a; try { a = JSON.parse(get(KEY) || "[]"); } catch (e) { a = []; }
    if (!Array.isArray(a)) a = [];
    var now = Date.now();
    return a.filter(function (x) { return x && x.id && now - x.ts < AGE; });
  }
  function pct() {
    var r = prose.getBoundingClientRect(), vh = w.innerHeight, total = r.height - vh * 0.5;
    return total > 0 ? Math.min(100, Math.max(0, (vh * 0.5 - r.top) / total * 100)) : 0;
  }
  var heads = $$("h3[id],h4[id]", prose);
  function headAt() {
    var line = w.innerHeight * 0.3, h = null;
    for (var i = 0; i < heads.length; i++) { if (heads[i].getBoundingClientRect().top <= line) h = heads[i]; else break; }
    return h;
  }
  var list = load(), mine = null;
  for (var i = 0; i < list.length; i++) if (list[i].id === sid && list[i].lang === lang) mine = list[i];
  function save() {
    var p = Math.round(pct());
    if (p < 5) return;
    var h = headAt(), a = load().filter(function (x) { return !(x.id === sid && x.lang === lang); });
    a.unshift({ id: sid, lang: lang, p: p > 95 ? 100 : p, h: h ? h.id : "", ht: h ? h.textContent.replace(/^#/, "").trim() : "", ts: Date.now(), url: url, title: title });
    put(KEY, JSON.stringify(a.slice(0, MAX)));
  }
  var saveT = 0;
  w.addEventListener("scroll", function () { if (!saveT) saveT = setTimeout(function () { saveT = 0; save(); }, 2000); }, { passive: true });
  w.addEventListener("pagehide", save);
  d.addEventListener("visibilitychange", function () { if (d.visibilityState === "hidden") save(); });
  w.kuzopReading = {
    list: function () { return load().sort(function (a, b) { return b.ts - a.ts; }); },
    remove: function (id, lg) { put(KEY, JSON.stringify(load().filter(function (x) { return !(x.id === id && (!lg || x.lang === lg)); }))); }
  };
  function cut(s, n) {
    if (s.length <= n) return s;
    var out = "";
    if (w.Intl && Intl.Segmenter) {
      var it = new Intl.Segmenter(lang, { granularity: "word" }).segment(s);
      for (var seg of it) { if ((out + seg.segment).length > n) break; out += seg.segment; }
    } else out = s.slice(0, n).replace(/\s+\S*$/, "");
    return (out || s.slice(0, n)).trim() + "…";
  }
  function hideChip() { if (chip) { chip.remove(); chip = null; } }
  if (mine && mine.p >= 5 && mine.p <= 95 && !location.hash && pct() < 5) {
    chip = el("div", "resume-chip", '<button type="button" class="go"></button><button type="button" class="x">' + X_ICON + "</button>");
    chip.setAttribute("role", "status");
    var gb = $(".go", chip), x = $(".x", chip);
    gb.textContent = mine.ht ? L.cont + cut(mine.ht, 32) : L.contAny;
    x.setAttribute("aria-label", L.dismiss);
    gb.addEventListener("click", function () {
      var r = prose.getBoundingClientRect(), vh = w.innerHeight;
      var y = w.scrollY + r.top + mine.p / 100 * (r.height - vh * 0.5) - vh * 0.5;
      hideChip();
      w.scrollTo({ top: Math.max(0, y), behavior: reduce ? "auto" : "smooth" });
    });
    x.addEventListener("click", hideChip);
    d.body.appendChild(chip);
    var y0 = w.scrollY;
    var onS = function () { if (Math.abs(w.scrollY - y0) > 200) { hideChip(); w.removeEventListener("scroll", onS); } };
    w.addEventListener("scroll", onS, { passive: true });
    setTimeout(function () { if (chip && !chip.contains(d.activeElement)) hideChip(); }, 8000);
  }

  /* F10 highlight-to-share (fine pointers only: on touch the native selection menu owns that space) */
  var hl = null, hlT = 0, hlY = 0;
  function enc(s) { return encodeURIComponent(s).replace(/-/g, "%2D"); }
  /* Text fragment: Chrome only matches on word boundaries of the page text, so snap the selection's ends to
     word boundaries computed on the whole text node (Thai has no spaces; segmenting the selection alone can
     split a word), then use textStart,textEnd cut at spaces (always a boundary) or the exact text. */
  function bounds(s) {
    var b = [];
    if (w.Intl && Intl.Segmenter) { for (var seg of new Intl.Segmenter(lang, { granularity: "word" }).segment(s)) b.push(seg.index); }
    else s.replace(/\s+/g, function (m, o) { b.push(o, o + m.length); });
    b.push(0, s.length);
    return b.sort(function (x, y) { return x - y; });
  }
  function snap(rg) {
    var r = rg.cloneRange();
    [0, 1].forEach(function (end) {
      var n = end ? r.endContainer : r.startContainer, o = end ? r.endOffset : r.startOffset;
      if (n.nodeType !== 3) return;
      var b = bounds(n.data), t = o, i;
      if (end) { for (i = b.length - 1; i >= 0; i--) if (b[i] <= o) { t = b[i]; break; } }
      else { for (i = 0; i < b.length; i++) if (b[i] >= o) { t = b[i]; break; } }
      try { end ? r.setEnd(n, t) : r.setStart(n, t); } catch (e) {}
    });
    return r;
  }
  function fragment(q, rg) {
    var t = snap(rg).toString().replace(/\s+/g, " ").trim();
    if (t.length >= 3) q = t;
    var a = q.split(" "), s = "", e = "", i = 0, j = a.length - 1;
    if (q.length > 80) {
      while (i < j && s.length < 24) s += (s ? " " : "") + a[i++];
      while (j >= i && e.length < 24) e = a[j--] + (e ? " " + e : "");
      if (s.length >= 24 && e.length >= 24) return enc(s) + "," + enc(e);
    }
    return enc(q);
  }
  function hideHl() { if (hl) { hl.remove(); hl = null; } }
  function showHl() {
    hideHl();
    var sel = w.getSelection();
    if (!sel || sel.isCollapsed || !sel.rangeCount) return;
    var q = sel.toString().replace(/\s+/g, " ").trim();
    if (q.length < 3 || q.length > 300) return;
    var rg = sel.getRangeAt(0), c = rg.commonAncestorContainer;
    if (c.nodeType !== 1) c = c.parentNode;
    if (!prose.contains(c) || c.closest("pre,.code,button")) return;
    var link = url + "#:~:text=" + fragment(q, rg);
    hl = el("div", "hl-pop", '<button type="button"></button><button type="button"></button>');
    hl.setAttribute("role", "toolbar"); hl.setAttribute("aria-label", L.sel);
    var b = $$("button", hl);
    b[0].textContent = L.quote; b[1].textContent = L.share;
    b[0].addEventListener("click", function () { copyText("“" + q + "”\n" + link).then(function () { toast(L.quoteCopied); }, function () {}); hideHl(); });
    b[1].addEventListener("click", function () {
      if (canShare) { share({ text: "“" + q + "”", url: link }); hideHl(); return; }
      var u = enc(link).replace(/%2D/g, "-");
      b[1].remove();
      [["X", "https://x.com/intent/post?text=" + encodeURIComponent("“" + q + "”") + "&url=" + u],
       ["Facebook", "https://www.facebook.com/sharer/sharer.php?u=" + u],
       ["LINE", "https://social-plugins.line.me/lineit/share?url=" + u]].forEach(function (s, k) {
        var a = el("a"); a.href = s[1]; a.target = "_blank"; a.rel = "noopener noreferrer"; a.textContent = s[0];
        a.addEventListener("click", function () { setTimeout(hideHl, 0); });
        hl.appendChild(a); if (!k) a.focus();
      });
      place(rg);
    });
    hl.addEventListener("mousedown", function (e) { e.preventDefault(); });
    var blk = c.closest(".prose > *") || c;
    if (blk === prose) blk = prose.lastElementChild;
    blk.parentNode.insertBefore(hl, blk.nextSibling);
    place(rg);
    hlY = w.scrollY;
  }
  function place(rg) {
    if (!hl) return;
    var r = rg.getBoundingClientRect(), op = hl.offsetParent || d.body, o = op.getBoundingClientRect();
    var pw = hl.offsetWidth, ph = hl.offsetHeight, below = r.top < 56 + ph;
    var left = Math.max(8, Math.min(w.innerWidth - pw - 8, r.left + r.width / 2 - pw / 2));
    hl.classList.toggle("below", below);
    hl.style.left = left - o.left + "px";
    hl.style.top = (below ? r.bottom + 8 : r.top - ph - 8) - o.top + "px";
  }
  if (!mm("(pointer: coarse)")) {
    var sched = function () { clearTimeout(hlT); hlT = setTimeout(showHl, 150); };
    prose.addEventListener("mouseup", sched);
    prose.addEventListener("keyup", function (e) { if (e.shiftKey || /^Arrow|^Home|^End/.test(e.key)) sched(); });
    d.addEventListener("selectionchange", function () {
      var s = w.getSelection();
      if (hl && (!s || s.isCollapsed) && !hl.contains(d.activeElement)) { clearTimeout(hlT); hlT = setTimeout(function () { var t = w.getSelection(); if (!t || t.isCollapsed) hideHl(); }, 150); }
    });
    d.addEventListener("keyup", function (e) { if (e.shiftKey && /^Arrow|^Home|^End/.test(e.key) && !prose.contains(e.target)) sched(); });
    d.addEventListener("mousedown", function (e) { if (hl && !hl.contains(e.target)) hideHl(); });
    w.addEventListener("scroll", function () { if (hl && Math.abs(w.scrollY - hlY) > 40) hideHl(); }, { passive: true });
    d.addEventListener("keydown", function (e) {
      if (!hl) return;
      if (e.key === "Escape") { hideHl(); return; }
      if (e.key === "Tab" && !e.shiftKey && !hl.contains(d.activeElement)) { e.preventDefault(); $("button,a", hl).focus(); }
    });
  }

  /* F12 keyboard shortcuts + "?" help dialog ("/" and Ctrl K belong to site.js) */
  var help = null, back = null;
  function keysOff() { return get("kz-keys") === "off"; }
  function openHelp() {
    if (!w.HTMLDialogElement) return;
    if (!help) {
      help = el("dialog", "kbd-help");
      help.setAttribute("aria-labelledby", "kbd-help-h");
      var rows = L.k.map(function (r) {
        return "<dt><kbd class=kbd>" + r[0] + "</kbd>" + (r[1] ? "<kbd class=kbd>" + r[1] + "</kbd>" : "") + "</dt><dd>" + r[2] + "</dd>";
      }).join("");
      help.innerHTML = '<h2 id="kbd-help-h" tabindex="-1"></h2><button type="button" class="icon-btn x">' + X_ICON + "</button><dl>" + rows + '</dl><label><input type="checkbox"><span></span></label>';
      $("h2", help).textContent = L.keys;
      $(".x", help).setAttribute("aria-label", L.dismiss);
      $("label span", help).textContent = L.off;
      var cb = $("input", help);
      cb.addEventListener("change", function () { put("kz-keys", cb.checked ? "off" : "on"); });
      $(".x", help).addEventListener("click", function () { help.close(); });
      help.addEventListener("click", function (e) { if (e.target === help) help.close(); });
      help.addEventListener("close", function () { if (back && back.focus) back.focus(); });
      d.body.appendChild(help);
    }
    $("input", help).checked = keysOff();
    back = d.activeElement;
    help.showModal();
    $("h2", help).focus();
  }
  function go(sel) { var a = $(sel); if (a) location.href = a.href; }
  /* j / k: base = last heading at or above its own scroll-margin line (a heading parked at scroll-margin-top is
     current), or the heading just jumped to while a smooth scroll runs or while it is still in the upper half
     (headings near the page end cannot reach the top) */
  var secI = -1, secT = 0;
  function section(dir) {
    if (!heads.length) return;
    var base = -1, at = false, i, top = function (n) { return heads[n].getBoundingClientRect().top; };
    for (i = 0; i < heads.length; i++) {
      if (top(i) <= (parseFloat(getComputedStyle(heads[i]).scrollMarginTop) || 0) + 2) base = i; else break;
    }
    if (secI >= 0 && (Date.now() - secT < 1200 ? true : secI >= base && top(secI) > -2 && top(secI) < w.innerHeight / 2)) { base = secI; at = true; }
    i = dir > 0 ? base + 1 : base < 0 ? -1 : at || top(base) > -2 ? base - 1 : base;
    var t = heads[i];
    if (!t) return;
    secI = i; secT = Date.now();
    t.setAttribute("tabindex", "-1");
    t.scrollIntoView({ behavior: reduce ? "auto" : "smooth" });
    t.focus({ preventScroll: true });
    history.replaceState(null, "", "#" + t.id);
  }
  function toc() {
    var rail = $(".toc-rail");
    if (rail && rail.offsetParent) { var a = $("a[aria-current]", rail) || $("a", rail); if (a) a.focus(); return; }
    var det = $("details.toc");
    if (!det) return;
    det.open = true;
    det.scrollIntoView({ block: "start", behavior: reduce ? "auto" : "smooth" });
    var f = $("a[aria-current]", det) || $("a", det); if (f) f.focus({ preventScroll: true });
  }
  d.addEventListener("keydown", function (e) {
    var t = e.target;
    if (e.defaultPrevented || e.isComposing || e.ctrlKey || e.metaKey || e.altKey) return;
    if (t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName))) return;
    if (d.querySelector("dialog[open]")) return;
    var k = e.key;
    if (k === "?") { e.preventDefault(); openHelp(); return; }
    if (e.shiftKey || keysOff() || k.length !== 1) return;
    var f = {
      n: function () { go('.prevnext a[rel="next"]'); },
      p: function () { go('.prevnext a[rel="prev"]'); },
      j: function () { section(1); }, k: function () { section(-1); },
      t: toc,
      a: function () { if (fsBtn) { fsBtn.scrollIntoView({ block: "nearest" }); fsBtn.click(); } },
      s: function () {
        if (canShare) share({ title: title, url: url });
        else copyText(url).then(function () { toast(L.linkCopied); }, function () {});
      },
      l: function () { go(".actions a.twin"); },
      d: function () { var b = $("[data-theme-btn]"); if (b) b.click(); }
    }[k.toLowerCase()];
    if (f) { e.preventDefault(); f(); }
  });
})();
