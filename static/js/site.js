/* kuzop reader features (progressive enhancement; the page works without this file).
   Sections: toast, clipboard (secure context only), theme, progress, TOC spy, code copy, zoom, share,
   search modal, engagement API (views, stats, Popular tab, claps, newsletter), YouTube, giscus. */
(function () {
  "use strict";
  var d = document, de = d.documentElement, w = window;
  var th = de.lang === "th";
  var L = th
    ? { copy: "คัดลอก", copied: "คัดลอกแล้ว", zoom: "ขยายภาพ", close: "ปิด", vp: "อ่าน ", vs: function () { return " ครั้ง"; }, claps: function (n) { return "ปรบมือ " + n; } }
    : { copy: "Copy", copied: "Copied", zoom: "Enlarge image", close: "Close", vp: "", vs: function (c) { return c === 1 ? " view" : " views"; }, claps: function (n, c) { return n + (c === 1 ? " clap" : " claps"); } };
  L.views = function (n, c) { return L.vp + n + L.vs(c); };
  var $ = function (s, r) { return (r || d).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || d).querySelectorAll(s)); };
  /* Icons: <symbol>s in templates/partials/icons.html (Lucide). ic("check", "i-s") -> <svg class="i i-s"><use href="#i-check"/></svg> */
  var SVG = "http://www.w3.org/2000/svg";
  var ic = w.kzIcon = function (n, c) {
    var s = d.createElementNS(SVG, "svg"), u = d.createElementNS(SVG, "use");
    s.setAttribute("class", "i" + (c ? " " + c : "")); s.setAttribute("aria-hidden", "true");
    u.setAttribute("href", "#i-" + n); s.appendChild(u);
    return s;
  };
  var reduce = w.matchMedia && w.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var store = {
    get: function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
    set: function (k, v) { try { localStorage.setItem(k, v); } catch (e) {} }
  };

  var toastEl, toastT;
  function toast(msg) {
    if (!toastEl) {
      toastEl = d.createElement("div");
      toastEl.className = "toast";
      toastEl.setAttribute("role", "status");
      d.body.appendChild(toastEl);
    }
    toastEl.textContent = msg;
    toastEl.hidden = false;
    clearTimeout(toastT);
    toastT = setTimeout(function () { toastEl.hidden = true; }, 2000);
  }

  function copyText(text) {
    return navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject();
  }

  var tb = $("[data-theme-btn]");
  function applyTheme(m) {
    if (de.getAttribute("data-theme-mode") !== m) {
      if (m === "light" || m === "dark") de.setAttribute("data-theme", m); else de.removeAttribute("data-theme");
      de.setAttribute("data-theme-mode", m);
    }
    if (tb) tb.title = tb.getAttribute("data-l-" + m) || "";
    var dark = m === "dark" || (m === "auto" && w.matchMedia("(prefers-color-scheme: dark)").matches);
    $$('meta[name="theme-color"]').forEach(function (x) {
      if (m === "auto") x.content = /dark/.test(x.media) ? "#141312" : "#FFFFFF";
      else x.content = dark ? "#141312" : "#FFFFFF";
    });
  }
  if (tb) {
    var cur = store.get("kz-theme");
    applyTheme(cur === "light" || cur === "dark" ? cur : "auto");
    tb.addEventListener("click", function () {
      var m = de.getAttribute("data-theme-mode");
      var next = m === "auto" ? "light" : m === "light" ? "dark" : "auto";
      store.set("kz-theme", next);
      applyTheme(next);
    });
  }

  var prose = $(".prose");

  var bar = $(".progress");
  if (bar && prose) {
    var ticking = false;
    var upd = function () {
      ticking = false;
      var r = prose.getBoundingClientRect(), vh = w.innerHeight;
      var total = r.height - vh * 0.5;
      var p = total > 0 ? Math.min(1, Math.max(0, (vh * 0.5 - r.top) / total)) : 0;
      bar.style.transform = "scaleX(" + p + ")";
    };
    w.addEventListener("scroll", function () { if (!ticking) { ticking = true; requestAnimationFrame(upd); } }, { passive: true });
    w.addEventListener("resize", upd, { passive: true });
    upd();
  }

  var tocLinks = $$(".toc a, .toc-rail a");
  if (tocLinks.length && "IntersectionObserver" in w) {
    var heads = [], seen = {};
    tocLinks.forEach(function (a) {
      var id = decodeURIComponent(a.getAttribute("href").slice(1));
      if (!seen[id]) { var h = d.getElementById(id); if (h) { seen[id] = 1; heads.push(h); } }
    });
    var rail = $(".toc-rail");
    var active = null;
    var setActive = function (id) {
      if (id === active) return;
      active = id;
      tocLinks.forEach(function (a) {
        var on = decodeURIComponent(a.getAttribute("href").slice(1)) === id;
        if (on) {
          a.setAttribute("aria-current", "location");
          if (rail && rail.contains(a) && rail.offsetParent) {
            var ar = a.getBoundingClientRect(), rr = rail.getBoundingClientRect();
            if (ar.top < rr.top || ar.bottom > rr.bottom) rail.scrollTop += ar.top - rr.top - rr.height / 2;
          }
        } else a.removeAttribute("aria-current");
      });
    };
    var pick = function () {
      var line = w.innerHeight * 0.3, id = null;
      for (var i = 0; i < heads.length; i++) {
        if (heads[i].getBoundingClientRect().top <= line) id = heads[i].id; else break;
      }
      setActive(id);
    };
    var io = new IntersectionObserver(pick, { rootMargin: "0px 0px -70% 0px" });
    heads.forEach(function (h) { io.observe(h); });
    w.addEventListener("scroll", function () { if (!pick.t) { pick.t = setTimeout(function () { pick.t = 0; pick(); }, 120); } }, { passive: true });
    pick();
    var det = $("details.toc");
    if (det) det.addEventListener("click", function (e) { if (e.target.closest("a")) det.open = false; });
  }

  $$(".code").forEach(function (box) {
    var btn = $(".copy", box), pre = $("pre", box);
    if (!btn || !pre) return;
    btn.hidden = false;
    var ico = ic("copy", "i-s"), lab = d.createElement("span");
    var scrolls = function () { if (pre.scrollWidth > pre.clientWidth) pre.tabIndex = 0; else pre.removeAttribute("tabindex"); };
    scrolls();
    if (w.ResizeObserver) new ResizeObserver(scrolls).observe(pre);
    /* a late font makes the text wider, not the box */
    if (d.fonts && d.fonts.ready) d.fonts.ready.then(scrolls);
    lab.textContent = btn.textContent; btn.textContent = ""; btn.appendChild(ico); btn.appendChild(lab);
    var use = $("use", ico), back;
    btn.addEventListener("click", function () {
      copyText(pre.innerText.replace(/\n$/, "")).then(function () {
        lab.textContent = L.copied; use.setAttribute("href", "#i-check");
        clearTimeout(back);
        back = setTimeout(function () { lab.textContent = L.copy; use.setAttribute("href", "#i-copy"); }, 2000);
      }, function () {});
    });
  });

  if (prose && w.HTMLDialogElement) {
    var dlg, big, cap;
    $$("figure img", prose).forEach(function (img) {
      /* the button lies over the picture, not around it: reader modes drop buttons with their content.
         It is for the keyboard; the pointer reaches the picture, so its own menu (save, copy) works. */
      var b = d.createElement("button"), box = d.createElement("div");
      b.type = "button"; b.className = "zoom"; b.setAttribute("aria-label", L.zoom);
      box.className = "zoom-box";
      img.parentNode.insertBefore(box, img);
      box.appendChild(img); box.appendChild(b);
      img.addEventListener("click", function () { b.focus({ preventScroll: true }); b.click(); });
      b.addEventListener("click", function () {
        if (!dlg) {
          dlg = d.createElement("dialog");
          dlg.className = "lightbox";
          dlg.innerHTML = '<button class="x" type="button"></button><div><img alt=""><p class="cap"></p></div>';
          var xb = $(".x", dlg);
          xb.setAttribute("aria-label", L.close); xb.title = L.close; xb.appendChild(ic("x", "i-l"));
          big = $("img", dlg); cap = $(".cap", dlg);
          dlg.addEventListener("click", function () { dlg.close(); });
          d.body.appendChild(dlg);
        }
        big.src = img.currentSrc || img.src;
        big.alt = img.alt;
        var fc = img.closest("figure").querySelector("figcaption");
        cap.textContent = fc ? fc.textContent : "";
        cap.hidden = !fc;
        dlg.showModal();
      });
    });
  }

  $$("[data-share]").forEach(function (b) {
    b.hidden = false;
    b.addEventListener("click", function () {
      var url = b.getAttribute("data-url"), title = d.title;
      var coarse = w.matchMedia("(pointer: coarse)").matches;
      if (navigator.share && coarse) { navigator.share({ title: title, url: url }).catch(function () {}); return; }
      copyText(url).then(function () { toast(b.getAttribute("data-done")); }, function () {});
    });
  });

  var sBtn = $("[data-search]"), sDlg, sLoad;
  function loadSearch() {
    if (!sLoad) {
      sLoad = new Promise(function (ok, fail) {
        if (w.kzSearch) return ok();
        var s = d.createElement("script");
        var src = (d.querySelector('script[src*="/js/site.js"]') || {}).src || "/js/site.js";
        s.src = src.replace("/js/site.js", "/js/search.js").replace(/\?.*$/, "") + "?v=" + (src.split("h=")[1] || "");
        s.onload = function () { ok(); }; s.onerror = fail;
        d.head.appendChild(s);
      });
    }
    return sLoad;
  }
  function openSearch() {
    if (!w.HTMLDialogElement) { location.href = sBtn.href; return; }
    loadSearch().then(function () {
      if (!sDlg) {
        sDlg = d.createElement("dialog");
        sDlg.className = "sdlg";
        sDlg.setAttribute("aria-label", sBtn.getAttribute("aria-label"));
        d.body.appendChild(sDlg);
        w.kzSearch(sDlg, { modal: true, other: th ? "/en/search/" : "/search/" });
        sDlg.addEventListener("click", function (e) { if (e.target === sDlg) sDlg.close(); });
      }
      sDlg.showModal();
      var i = $("input", sDlg); if (i) { i.focus(); i.select(); }
    }, function () { location.href = sBtn.href; });
  }
  if (sBtn && !$("[data-search-page]")) {
    sBtn.addEventListener("click", function (e) {
      if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return;
      e.preventDefault(); openSearch();
    });
    var warm = function () { loadSearch().then(function () { w.kzSearchPreload && w.kzSearchPreload(); }, function () {}); };
    sBtn.addEventListener("pointerenter", warm, { once: true });
    sBtn.addEventListener("focus", warm, { once: true });
    d.addEventListener("keydown", function (e) {
      var t = e.target, typing = t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName));
      if ((e.key === "k" || e.key === "K") && (e.ctrlKey || e.metaKey)) { e.preventDefault(); openSearch(); }
      else if (e.key === "/" && !typing && !e.ctrlKey && !e.metaKey && !e.altKey) { e.preventDefault(); openSearch(); }
    });
  }
  if (sBtn && /Mac|iPhone|iPad/.test(navigator.platform || "")) { var k = $(".kbd", sBtn); if (k) k.textContent = "⌘K"; }

  /* Header account button. "kz-user" is only a display hint (initial and color), so normal page views
     need no API call; the real session is an HttpOnly cookie that account.js checks via /api/me. */
  var acct = $("[data-acct]");
  w.kzUser = {
    initial: function (u) { var n = u.display_name || u.email; return (n.match(/[\u0E01-\u0E2Ea-z0-9]/i) || Array.from(n))[0].toUpperCase(); },
    paint: function (el, u) { el.textContent = this.initial(u); el.setAttribute("data-c", u.avatar_color); },
    set: function (u) {
      store.set("kz-user", JSON.stringify({ i: this.initial(u), c: u.avatar_color }));
      /* "kz-rec-by" tells an "off" that came from the account from one chosen for this browser: only the first goes when the account turns it on again. */
      if (u.personalize === false) {
        if (store.get("kz-rec") !== "off") { store.set("kz-rec", "off"); store.set("kz-rec-by", "acct"); }
        try { localStorage.removeItem("kz-hist"); } catch (e) {}
      } else if (u.personalize && store.get("kz-rec-by") === "acct") try { localStorage.removeItem("kz-rec"); localStorage.removeItem("kz-rec-by"); } catch (e) {}
      header();
    },
    /* The account or its history changed, which "kz-user" and "kz-hist" may not show: rec.js in another tab looks at this. */
    mark: function () { store.set("kz-at", String(Date.now())); },
    /* Signing out also forgets this browser's reading history, so the next account here does not inherit it. */
    clear: function () {
      if (store.get("kz-user")) { try { localStorage.removeItem("kz-hist"); localStorage.removeItem("kz-progress"); localStorage.removeItem("kz-user"); } catch (e) {} this.mark(); }
      header();
    }
  };
  function header() {
    if (!acct) return;
    var u = null, on = $(".u-av", acct);
    try { u = JSON.parse(store.get("kz-user")); } catch (e) {}
    $("svg", acct).style.display = u ? "none" : "";
    on.hidden = !u;
    if (u) { on.textContent = u.i; on.setAttribute("data-c", u.c); }
    acct.href = u ? acct.getAttribute("data-settings") : acct.getAttribute("data-login-url") + (/^\/(en\/)?(login|settings)\//.test(location.pathname) ? "" : "?next=" + encodeURIComponent(location.pathname));
    acct.setAttribute("aria-label", acct.getAttribute(u ? "data-l-in" : "data-l-out"));
    acct.title = acct.getAttribute("aria-label");
  }
  header();
  /* Signed in or out in another tab, or while this page sat in the back/forward cache. */
  w.addEventListener("storage", function (e) { if (!e.key || e.key === "kz-user") header(); });
  w.addEventListener("pageshow", function (e) { if (e.persisted) header(); });

  var api = d.body.getAttribute("data-api");
  var art = $("article.art[data-story]");
  var sid = art && art.getAttribute("data-story");
  if (api) {
    var nf = w.Intl && Intl.NumberFormat ? new Intl.NumberFormat(de.lang, { notation: "compact", maximumFractionDigits: 1 }) : null;
    var fmt = function (n) { return nf ? nf.format(n) : String(n); };
    var req = function (path, opt) {
      return fetch(api + path, opt).then(function (r) {
        if (!r.ok) throw new Error(r.status);
        var ct = r.headers.get("content-type") || "";
        return ct.indexOf("json") >= 0 ? r.json() : null;
      });
    };
    var post = function (path, body) {
      return req(path, body ? { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body), keepalive: true, credentials: "same-origin" } : { method: "POST", keepalive: true, credentials: "same-origin" });
    };

    /* Anonymous visit count (backend/src/traffic.rs): page and where the visit came from, no cookie. */
    var from = "";
    try { from = new URLSearchParams(location.search).get("utm_source") || (d.referrer ? new URL(d.referrer).hostname : ""); } catch (e) {}
    if (!$("[data-stats]")) post("/hit", { path: location.pathname, source: from === location.hostname ? "" : from.slice(0, 200) }).catch(function () {});

    if (sid) {
      var vk = "kz-v-" + sid;
      var seenV = false;
      try { seenV = sessionStorage.getItem(vk); sessionStorage.setItem(vk, "1"); } catch (e) {}
      if (!seenV) post("/views/" + encodeURIComponent(sid)).then(function (j) { totals(j, 1); }, function () {});
    }

    var ids = [];
    $$("[data-story]").forEach(function (el) { var i = el.getAttribute("data-story"); if (i && ids.indexOf(i) < 0) ids.push(i); });

    var norm = function (j) {
      var m = {};
      if (!j) return m;
      var src = j.stats || j.data || j;
      if (Array.isArray(src)) src.forEach(function (x) { var i = x.story_id || x.id; if (i) m[i] = x; });
      else Object.keys(src).forEach(function (k) { if (src[k] && typeof src[k] === "object") m[k] = src[k]; });
      return m;
    };

    var stats = function (ids, cards) {
      return req("/stats?ids=" + ids.map(encodeURIComponent).join(","), { credentials: "same-origin" }).then(function (j) {
        var m = norm(j);
        cards.forEach(function (c) {
          var s = m[c.getAttribute("data-story")], el = $("[data-stat]", c);
          if (!s || !el) return;
          if (s.views > 0) {
            /* cards are narrow: eye + number, the words are for screen readers */
            var sr = function (t) { var e = d.createElement("span"); e.className = "sr-only"; e.textContent = t; return e; };
            el.textContent = " \u00b7 "; el.appendChild(ic("eye", "i-s")); el.appendChild(sr(L.vp));
            el.appendChild(d.createTextNode(fmt(s.views))); el.appendChild(sr(L.vs(+s.views))); el.hidden = false;
          }
        });
        return m;
      });
    };
    /* View counts for cards that rec.js adds later. */
    w.kzStats = function (cards) { stats(cards.map(function (c) { return c.getAttribute("data-story"); }), cards).catch(function () {}); };
    if (ids.length) {
      stats(ids, $$("[data-story]")).then(function (m) {
        if (sid) totals(m[sid] || { views: 0, claps: 0 });
        $$("[data-nl]").forEach(function (n) { n.hidden = false; });
      }).catch(function () {});
    }

    var clapT, fresh = 0;
    function totals(j, isPost) {
      if (!sid || !j || (fresh && !isPost)) return;
      if (isPost) fresh = 1;
      if (clapT) clapT(+j.claps, +j.views); else setupClaps(+j.claps || 0, +j.views || 0);
    }

    var popTab = $('[data-sort="popular"]');
    if (popTab) {
      var latTab = $('[data-sort="latest"]'), pop = $("#pop"), lang = de.lang, top, built = 0;
      var show = w.kzTab = function (name) {
        $$(".tabs [data-sort]").forEach(function (b) {
          var on = b.getAttribute("data-sort") === name;
          b.setAttribute("aria-selected", on);
          b.getAttribute("aria-controls").split(" ").forEach(function (id) { d.getElementById(id).hidden = !on; });
        });
        /* The pages go on from the latest stories, so not under the reader's own list. */
        $$(".pager").forEach(function (x) { x.hidden = name === "popular" || (name === "foryou" && !!w.kzOwn); });
      };
      req("/stats/popular?lang=" + lang + "&window=30d&limit=20").then(function (j) {
        if (Array.isArray(j) && j.length >= 3) { top = j; popTab.hidden = false; }
      }).catch(function () {});
      latTab.addEventListener("click", function () { show("latest"); });
      if (location.hash === "#latest" && $("#newest")) show("latest");
      popTab.addEventListener("click", function () {
        show("popular");
        if (built) return;
        built = 1;
        fetch("/stories.json").then(function (r) { return r.json(); }).then(function (sj) {
          var by = {}, ol = d.createElement("ol");
          sj.stories.forEach(function (s) { by[s.id] = s; });
          top.forEach(function (k) {
            var s = by[k.storyId];
            if (!s || !s.url || !s.url[lang]) return;
            var li = d.createElement("li"), a = d.createElement("a"), m2 = d.createElement("span");
            a.href = s.url[lang]; a.textContent = (s.title && s.title[lang]) || s.id;
            m2.className = "meta";
            if (k.views > 0) { var v1 = d.createElement("span"); v1.className = "mi"; v1.appendChild(ic("eye", "i-s")); v1.appendChild(d.createTextNode(L.views(fmt(k.views), +k.views))); m2.appendChild(v1); }
            if (k.claps > 0) { var c1 = d.createElement("span"); c1.className = "mi"; c1.appendChild(ic("clap", "i-s")); c1.appendChild(d.createTextNode(L.claps(fmt(k.claps), +k.claps))); if (k.views > 0) m2.appendChild(d.createTextNode(" \u00b7 ")); m2.appendChild(c1); }
            li.appendChild(a); li.appendChild(m2);
            if (s.thumb && s.thumb.length) {
              var im = d.createElement("img");
              im.className = "pop-th"; im.alt = ""; im.width = 96; im.height = 64; im.loading = "lazy"; im.src = s.thumb[1];
              li.appendChild(im);
            }
            ol.appendChild(li);
          });
          pop.textContent = ""; pop.appendChild(ol);
        }).catch(function () { built = 0; show($("#tab-foryou") ? "foryou" : "latest"); popTab.hidden = true; });
      });
    }

    function setupClaps(total, views) {
      var v = $("[data-views]");
      var setV = function (n) { if (v && n > 0) { $("[data-vt]", v).textContent = L.views(fmt(n), n); v.removeAttribute("data-hold"); } };
      setV(views);
      var cap = +d.body.getAttribute("data-cap") || 50;
      var ck = "kz-c-" + sid;
      /* hint = remembered from an earlier visit and only shown; sure = what the server last said (-1 = not
         asked yet). Only sure and the claps on their way count towards the cap, never the hint. */
      var hint = Math.min(cap, +store.get(ck) || 0), sure = -1, sent = 0, pending = 0, timer = 0, fails = 0;
      var base = function () { return sure < 0 ? hint : sure; };
      var mine = function () { return Math.min(cap, base() + sent + pending); };
      var room = function () { return Math.max(0, cap - Math.max(sure, 0) - sent); };
      var btns = $$("[data-clap]");
      var render = function () {
        var m = mine(), t = total + m - base();
        btns.forEach(function (b) {
          var c = $("[data-clap-count]", b);
          c.textContent = t > 0 ? fmt(t) : "";
          $("[data-clap-label]", b).textContent = b.getAttribute(m > 0 ? "data-l-on" : "data-l-off");
          b.classList.toggle("mine", m > 0);
          b.setAttribute("aria-pressed", m > 0 ? "true" : "false");
        });
      };
      /* The API takes at most 10 claps per request. */
      var send = function () {
        var n = Math.min(10, pending);
        pending -= n; sent += n;
        post("/claps/" + encodeURIComponent(sid), { count: n }).then(function (j) {
          sent -= n; fails = 0; fresh = 1;
          if (j && typeof j.mine === "number") sure = Math.max(sure, j.mine);
          pending = Math.min(pending, room());
          store.set(ck, String(mine()));
          clapT(j && j.claps, j && j.views);
          flush();
        }, function (e) {
          /* Refused: try twice more if waiting can help, else take these claps back. */
          var s = +e.message;
          sent -= n;
          if ((s >= 400 && s < 500 && s !== 429) || ++fails > 2) { pending = 0; fails = 0; }
          else { pending += n; clearTimeout(timer); timer = setTimeout(flush, s === 429 ? 60000 : 5000); }
          store.set(ck, String(base()));
          render();
        });
      };
      var flush = function () { clearTimeout(timer); timer = 0; if (pending && !sent) send(); };
      w.addEventListener("pagehide", function () { while (pending) send(); });
      btns.forEach(function (b) {
        b.removeAttribute("data-hold");
        b.addEventListener("click", function () {
          var burst = $(".burst", b);
          if (pending < room()) {
            pending++;
            if (!fails) { store.set(ck, String(mine())); clearTimeout(timer); timer = setTimeout(flush, 500); }
            render();
          }
          burst.textContent = "+" + mine();
          if (!reduce) { burst.classList.remove("go"); b.classList.remove("pop"); void burst.offsetWidth; burst.classList.add("go"); b.classList.add("pop"); }
        });
      });
      var end = $("[data-clap-end]"); if (end) end.removeAttribute("data-hold");
      clapT = function (c, vw) { if (c === +c) total = c; setV(vw); render(); };
      render();
    }

    $$("[data-nl-form]").forEach(function (f) {
      var msg = f.parentNode.querySelector(".msg");
      f.addEventListener("submit", function (e) {
        e.preventDefault();
        var email = f.email.value.trim();
        if (!email) return;
        var btn = $("button", f); btn.disabled = true;
        post("/newsletter/subscribe", { email: email, lang: f.getAttribute("data-lang") }).then(function () {
          msg.textContent = f.getAttribute("data-ok"); f.hidden = true;
        }, function () {
          msg.textContent = f.getAttribute("data-err"); btn.disabled = false;
        });
      });
    });
  }

  if (d.body.hasAttribute("data-yt-embed")) {
    $$("a.yt[data-yt]").forEach(function (a) {
      a.addEventListener("click", function (e) {
        if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return;
        e.preventDefault();
        var f = d.createElement("iframe");
        f.className = "yt-frame";
        f.src = "https://www.youtube-nocookie.com/embed/" + encodeURIComponent(a.getAttribute("data-yt")) + "?autoplay=1";
        f.title = a.textContent;
        f.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
        f.allowFullscreen = true;
        a.parentNode.replaceChild(f, a);
      });
    });
  }

  $$("[data-giscus]").forEach(function (b) {
    b.addEventListener("click", function () {
      var s = d.createElement("script");
      s.src = "https://giscus.app/client.js";
      s.async = true; s.crossOrigin = "anonymous";
      var map = { repo: "repo", "repo-id": "repoId", category: "category", "category-id": "categoryId", mapping: "mapping", "reactions-enabled": "reactions", theme: "theme", lang: "lang" };
      Object.keys(map).forEach(function (k) { s.setAttribute("data-" + k, b.dataset[map[k]] || ""); });
      s.setAttribute("data-input-position", "top");
      s.setAttribute("data-loading", "lazy");
      b.parentNode.querySelector(".giscus").appendChild(s);
      b.hidden = true;
    });
  });
})();
