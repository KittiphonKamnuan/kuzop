/* kuzop search UI on the Pagefind JS API. Loaded on demand (modal) or by /search/ pages. */
(function () {
  "use strict";
  var d = document, w = window, th = d.documentElement.lang === "th";
  var L = th
    ? { ph: "ค้นหาบทความ", label: "ค้นหา", none: "ไม่พบผลลัพธ์สำหรับ", other: "ค้นในฉบับภาษาอังกฤษ", err: "ค้นหาไม่ได้ในขณะนี้", found: function (n) { return "พบ " + n + " บทความ"; }, more: "แสดงเพิ่ม", close: "ปิด", latest: "บทความล่าสุด" }
    : { ph: "Search stories", label: "Search", none: "No results for", other: "Search the Thai edition", err: "Search is unavailable right now", found: function (n) { return n + (n === 1 ? " story found" : " stories found"); }, more: "Show more", close: "Close", latest: "Latest stories" };
  var pf = null, idx = "", ver = "";
  /* Pagefind keeps quiet about a part of the index it could not load and just finds nothing. It searches
     in a worker; only when that finds nothing, a second instance on this thread, whose requests can be
     counted here, looks again. */
  var chk = null, lost = 0, real = w.fetch;
  w.fetch = function (u) {
    var p = real.apply(w, arguments);
    if (String((u && u.url) || u).indexOf("/pagefind/") >= 0) p.then(function (r) { if (!r.ok) lost++; }, function () { lost++; });
    return p;
  };
  /* A fresh instance for the next search. */
  function drop() { pf = chk = null; ver = "?r=" + Date.now(); }
  /* Thai and Latin written together ("ใช้Docker") are two words to Pagefind only with a space between them. */
  var SEAM = /[\u0E01-\u0E3A\u0E40-\u0E4E](?=[A-Za-z])|[A-Za-z](?=[\u0E01-\u0E3A\u0E40-\u0E4E])/g;
  function entry() { return fetch("/pagefind/pagefind-entry.json", { cache: "no-store" }).then(function (r) { return r.ok ? r.text() : ""; }).catch(function () { return ""; }); }
  /* A tab that stays open over a new release holds an index whose files are gone. True when it was replaced: search again. */
  function renew() {
    return entry().then(function (t) {
      if (!t || !idx || t === idx) return false;
      drop();
      return true;
    });
  }
  function load(v, opt) {
    return import("/pagefind/pagefind.js" + v).then(function (m) {
      return Promise.resolve(m.options ? m.options(opt) : 0).then(function () { m.init && m.init(); return m; });
    });
  }
  /* Really nothing? Gives the results of the second look, or null when a file did not come. */
  function recheck(text) {
    var before = lost;
    if (!chk) chk = load((ver || "?") + "&c", { excerptLength: 24, noWorker: true });
    return chk.then(function (m) { return m.search(text); }).then(function (s) {
      if (s.results.length || lost === before) return s;
      return null;
    }, function () { return null; });
  }
  function getPf() {
    if (!pf) {
      entry().then(function (t) { if (t) idx = t; });
      pf = load(ver, { excerptLength: 24 });
      pf.catch(drop);
    }
    return pf;
  }
  w.kzSearchPreload = function () { getPf().catch(function () {}); };

  var esc = function (s) { return String(s).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); };
  var safeExcerpt = function (s) { return esc(s || "").replace(/&lt;mark&gt;/g, "<mark>").replace(/&lt;\/mark&gt;/g, "</mark>"); };
  var uid = 0;

  w.kzSearch = function (host, opts) {
    opts = opts || {};
    var n = ++uid;
    var box = d.createElement("div");
    box.className = "srch";
    box.innerHTML =
      '<div class="srch-row"><svg class="i" aria-hidden="true"><use href="#i-search"/></svg>' +
      '<input type="search" role="combobox" aria-expanded="false" aria-autocomplete="list" autocomplete="off" spellcheck="false" enterkeyhint="search">' +
      (opts.modal ? '<button type="button" class="srch-close"></button>' : "") + "</div>" +
      '<div class="srch-out"><ul class="srch-list" role="listbox"></ul><div class="srch-note"></div><p class="sr-only" role="status" aria-live="polite"></p></div>';
    host.appendChild(box);
    var input = box.querySelector("input"), list = box.querySelector(".srch-list"), note = box.querySelector(".srch-note"),
      live = box.querySelector('[role="status"]'), closeBtn = box.querySelector(".srch-close");
    input.placeholder = L.ph;
    input.setAttribute("aria-label", L.label);
    list.id = "srch-list-" + n;
    input.setAttribute("aria-controls", list.id);
    if (closeBtn) {
      closeBtn.innerHTML = '<svg class="i" aria-hidden="true"><use href="#i-x"/></svg>';
      closeBtn.title = L.close + (w.matchMedia("(min-width: 728px)").matches ? " (Esc)" : "");
      closeBtn.setAttribute("aria-label", L.close);
      closeBtn.addEventListener("click", function () { host.close && host.close(); });
    }
    var results = [], shown = 0, active = -1, seq = 0, q = "";

    function setActive(i) {
      var opts2 = list.querySelectorAll(".srch-res");
      if (active >= 0 && opts2[active]) opts2[active].setAttribute("aria-selected", "false");
      active = i;
      if (i >= 0 && opts2[i]) {
        opts2[i].setAttribute("aria-selected", "true");
        input.setAttribute("aria-activedescendant", opts2[i].id);
        opts2[i].scrollIntoView({ block: "nearest" });
      } else input.removeAttribute("aria-activedescendant");
    }

    function renderItems(items, from) {
      items.forEach(function (r, k) {
        var li = d.createElement("li");
        li.setAttribute("role", "presentation");
        var meta = r.meta || {};
        var date = meta.date ? new Date(meta.date + "T00:00:00Z").toLocaleDateString(th ? "th-TH-u-ca-gregory" : "en-US", { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" }) : "";
        var html = '<a class="srch-res" role="option" aria-selected="false" id="srch-' + n + "-" + (from + k) + '" href="' + esc(r.url) + '"><b>' + esc(meta.title || r.url) + "</b>" +
          (date ? '<span class="m">' + esc(date) + "</span>" : "") + '<span class="x">' + safeExcerpt(r.excerpt) + "</span></a>";
        var subs = (r.sub_results || []).filter(function (s) { return s.url !== r.url && s.url.indexOf("#") > 0; }).slice(0, 2);
        subs.forEach(function (s) { html += '<a class="srch-sub" href="' + esc(s.url) + '">' + esc(s.title) + "</a>"; });
        li.innerHTML = html;
        list.appendChild(li);
      });
    }

    function more() {
      var my = seq, batch = results.slice(shown, shown + 8);
      var from = shown;
      shown += batch.length;
      return Promise.all(batch.map(function (r) { return r.data(); })).then(function (items) {
        if (my !== seq) return;
        renderItems(items, from);
        note.innerHTML = "";
        if (shown < results.length) {
          var b = d.createElement("button");
          b.type = "button"; b.className = "btn-ghost srch-more"; b.textContent = L.more;
          b.addEventListener("click", function () { b.disabled = true; more().catch(fail); });
          note.appendChild(b);
        }
      });
    }

    function noResults() {
      var other = opts.other || (th ? "/en/search/" : "/search/");
      note.innerHTML = esc(L.none) + " “" + esc(q) + "”. <a href=\"" + esc(other) + "?q=" + encodeURIComponent(q) + '" hreflang="' + (th ? "en" : "th") + '">' + esc(L.other) + "</a>";
    }

    function fail() { list.innerHTML = ""; note.textContent = L.err; live.textContent = L.err; input.setAttribute("aria-expanded", "false"); }

    function run(again) {
      q = input.value.trim();
      var my = ++seq;
      if (opts.page) {
        var u = new URL(location.href);
        if (q) u.searchParams.set("q", q); else u.searchParams.delete("q");
        history.replaceState(null, "", u);
      }
      if (q.length < 2) {
        list.innerHTML = ""; note.textContent = ""; results = []; shown = 0; active = -1;
        input.setAttribute("aria-expanded", "false");
        return;
      }
      var text = q.replace(SEAM, "$& ");
      getPf().then(function (m) {
        return m.debouncedSearch(text, {}, 150).then(function (s) {
          if (s === null || my !== seq) return;
          if (s.results.length) return show(s);
          /* Nothing found, or a file did not come? */
          var none = function () {
            return recheck(text).then(function (c) {
              if (!c || c.results.length) drop();
              if (my !== seq) return;
              return c ? show(c) : fail();
            });
          };
          if (again === true) return none();
          return renew().then(function (y) { if (my !== seq) return; if (y) run(true); else none(); });
        });
        function show(s) {
          results = s.results; shown = 0; active = -1;
          list.innerHTML = "";
          input.setAttribute("aria-expanded", results.length ? "true" : "false");
          live.textContent = L.found(results.length);
          if (!results.length) { noResults(); return; }
          return more();
        }
      }).catch(function () {
        if (my !== seq) return;
        if (again === true) return fail();
        return renew().then(function (y) { if (my !== seq) return; if (y) run(true); else fail(); });
      });
    }

    input.addEventListener("input", run);
    input.addEventListener("keydown", function (e) {
      var items = list.querySelectorAll(".srch-res");
      if (e.key === "Escape" && opts.modal && host.close) { e.preventDefault(); host.close(); }
      else if (e.key === "ArrowDown") { e.preventDefault(); if (items.length) setActive(Math.min(items.length - 1, active + 1)); }
      else if (e.key === "ArrowUp") { e.preventDefault(); if (items.length) setActive(Math.max(0, active - 1)); }
      else if (e.key === "Enter") {
        var t = items[active >= 0 ? active : 0];
        if (t) { e.preventDefault(); location.href = t.href; }
      }
    });
    if (opts.q) { input.value = opts.q; run(); }
    return input;
  };

  var page = d.querySelector("[data-search-page]");
  if (page) {
    var form = page.querySelector("form");
    var q0 = new URLSearchParams(location.search).get("q") || "";
    if (form) form.hidden = true;
    var inp = w.kzSearch(page, { page: true, q: q0, other: page.getAttribute("data-other") });
    inp.focus();
  }
})();
