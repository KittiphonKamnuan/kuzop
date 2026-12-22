/* kuzop reader features (progressive enhancement; the page works without this file).
   Sections: toast, clipboard (secure context only), theme, progress, TOC spy, code copy, zoom, share,
   search modal, engagement API (views, stats, Popular tab, claps, newsletter), YouTube, giscus. */
(function () {
  "use strict";
  var d = document, de = d.documentElement, w = window;
  var th = de.lang === "th";
  var L = th
    ? { copy: "คัดลอก", copied: "คัดลอกแล้ว", zoom: "ขยายภาพ", close: "ปิด", views: function (n) { return "อ่าน " + n + " ครั้ง"; }, claps: function (n) { return "ปรบมือ " + n; } }
    : { copy: "Copy", copied: "Copied", zoom: "Enlarge image", close: "Close", views: function (n, c) { return n + (c === 1 ? " view" : " views"); }, claps: function (n, c) { return n + (c === 1 ? " clap" : " claps"); } };
  var $ = function (s, r) { return (r || d).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || d).querySelectorAll(s)); };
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
    btn.addEventListener("click", function () {
      copyText(pre.innerText.replace(/\n$/, "")).then(function () {
        btn.textContent = L.copied;
        setTimeout(function () { btn.textContent = L.copy; }, 2000);
      }, function () {});
    });
  });

  if (prose && w.HTMLDialogElement) {
    var dlg, big, cap;
    $$("figure img", prose).forEach(function (img) {
      var b = d.createElement("button");
      b.type = "button"; b.className = "zoom"; b.setAttribute("aria-label", L.zoom);
      img.parentNode.insertBefore(b, img);
      b.appendChild(img);
      b.addEventListener("click", function () {
        if (!dlg) {
          dlg = d.createElement("dialog");
          dlg.className = "lightbox";
          dlg.innerHTML = '<button class="x" type="button"></button><div><img alt=""><p class="cap"></p></div>';
          $(".x", dlg).textContent = L.close;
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

    if (ids.length) {
      req("/stats?ids=" + ids.map(encodeURIComponent).join(","), { credentials: "same-origin" }).then(function (j) {
        var m = norm(j);
        $$("[data-story]").forEach(function (c) {
          var s = m[c.getAttribute("data-story")], el = $("[data-stat]", c);
          if (!s || !el) return;
          var parts = [];
          if (s.views > 0) parts.push(L.views(fmt(s.views), +s.views));
          if (s.claps > 0) parts.push(L.claps(fmt(s.claps), +s.claps));
          if (parts.length) { el.textContent = " · " + parts.join(" · "); el.hidden = false; }
        });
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
      var latTab = $('[data-sort="latest"]'), feed = $("#feed"), pop = $("#pop"), lang = de.lang, top, built = 0;
      var show = function (p) {
        latTab.setAttribute("aria-selected", !p); popTab.setAttribute("aria-selected", p);
        feed.hidden = p; pop.hidden = !p;
        $$(".pager").forEach(function (x) { x.hidden = p; });
      };
      req("/stats/popular?lang=" + lang + "&window=30d&limit=20").then(function (j) {
        if (Array.isArray(j) && j.length >= 3) { top = j; popTab.hidden = false; }
      }).catch(function () {});
      latTab.addEventListener("click", function () { show(false); });
      popTab.addEventListener("click", function () {
        show(true);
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
            m2.textContent = [k.views > 0 ? L.views(fmt(k.views), +k.views) : "", k.claps > 0 ? L.claps(fmt(k.claps), +k.claps) : ""].filter(Boolean).join(" \u00b7 ");
            li.appendChild(a); li.appendChild(m2); ol.appendChild(li);
          });
          pop.textContent = ""; pop.appendChild(ol);
        }).catch(function () { built = 0; show(false); popTab.hidden = true; });
      });
    }

    function setupClaps(total, views) {
      var v = $("[data-views]");
      var setV = function (n) { if (v && n > 0) { v.textContent = L.views(fmt(n), n); v.hidden = false; } };
      setV(views);
      var cap = +d.body.getAttribute("data-cap") || 50;
      var ck = "kz-c-" + sid;
      var mine = +store.get(ck) || 0, pending = 0, timer = 0;
      var btns = $$("[data-clap]");
      var render = function () {
        btns.forEach(function (b) {
          var c = $("[data-clap-count]", b);
          c.textContent = total > 0 ? fmt(total) : "";
          b.classList.toggle("mine", mine > 0);
          b.setAttribute("aria-pressed", mine > 0 ? "true" : "false");
        });
      };
      var flush = function () {
        timer = 0;
        var n = Math.min(10, pending);
        if (n < 1) return;
        pending -= n;
        post("/claps/" + encodeURIComponent(sid), { count: n }).then(function (j) {
          fresh = 1;
          if (j && typeof j.mine === "number") { mine = Math.max(j.mine + pending, 0); store.set(ck, String(mine)); }
          clapT(j && j.claps, j && j.views);
          if (pending > 0) flush();
        }, function () {});
      };
      w.addEventListener("pagehide", function () { if (pending) flush(); });
      btns.forEach(function (b) {
        b.hidden = false;
        b.addEventListener("click", function () {
          var burst = $(".burst", b);
          if (mine >= cap) { burst.textContent = "+" + cap; }
          else {
            mine++; pending++; total++;
            store.set(ck, String(mine));
            burst.textContent = "+" + mine;
            clearTimeout(timer); timer = setTimeout(flush, 500);
            render();
          }
          if (!reduce) { burst.classList.remove("go"); void burst.offsetWidth; burst.classList.add("go"); }
        });
      });
      var end = $("[data-clap-end]"); if (end) end.hidden = false;
      clapT = function (c, vw) { if (c === +c) total = c + pending; setV(vw); render(); };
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

  /* Offline reading (static/sw.js). Saved stories: cache "kz-saved" + localStorage["kz-saved"] = [{path, lang, title, assets}]. */
  if ("serviceWorker" in navigator && w.caches) {
    if (d.body.hasAttribute("data-sw")) {
      w.addEventListener("load", function () { navigator.serviceWorker.register("/sw.js").catch(function () {}); });
      w.addEventListener("offline", function () { toast(th ? "ออฟไลน์อยู่ ยังอ่านบทความที่เก็บไว้ได้" : "You are offline. Stories kept on this device still open."); });
      var sList = function () { try { var a = JSON.parse(store.get("kz-saved") || "[]"); return Array.isArray(a) ? a : []; } catch (e) { return []; } };
      w.kzOffline = {
        has: function (path) { return caches.match(path, { cacheName: "kz-saved", ignoreVary: true }).then(function (r) { return !!r; }); },
        remove: function (path) {
          var all = sList(), gone = all.filter(function (x) { return x.path === path; })[0];
          var rest = all.filter(function (x) { return x.path !== path; }), used = {};
          rest.forEach(function (x) { x.assets.forEach(function (u) { used[u] = 1; }); });
          return caches.open("kz-saved").then(function (c) {
            return Promise.all([path].concat(gone ? gone.assets : []).filter(function (u) { return !used[u]; }).map(function (u) { return c.delete(u, { ignoreVary: true }); }));
          }).then(function () { store.set("kz-saved", JSON.stringify(rest)); });
        },
        save: function (path, lang, title) {
          return caches.open("kz-saved").then(function (c) {
            return fetch(path).then(function (r) {
              if (!r.ok || r.redirected) throw new Error(r.status);
              return r.clone().text().then(function (html) {
                var doc = new DOMParser().parseFromString(html, "text/html"), get = [], alias = {};
                $$("script[src]", doc).forEach(function (s) { get.push(s.getAttribute("src")); });
                (html.match(/\/fonts\/[^"')>\s]+/g) || []).forEach(function (u) { get.push(u); });
                var want = Math.min(680, w.innerWidth) * (w.devicePixelRatio || 1);
                $$(".prose img", doc).forEach(function (im) {
                  var own = new URL(im.getAttribute("src"), location.origin + path).pathname, set = [];
                  (im.getAttribute("srcset") || "").split(",").forEach(function (x) { var p = x.trim().split(/\s+/); if (p[0]) set.push([p[0], parseInt(p[1], 10)]); });
                  set.sort(function (a, b) { return a[1] - b[1]; });
                  var best = (set.filter(function (x) { return x[1] >= want; })[0] || set[set.length - 1] || [own])[0];
                  get.push(best);
                  set.concat([[own]]).forEach(function (x) { if (x[0] !== best) alias[x[0]] = best; });
                });
                get = get.filter(function (u, i) { return u.charAt(0) === "/" && u.charAt(1) !== "/" && get.indexOf(u) === i; });
                return c.addAll(get).then(function () {
                  return Promise.all(Object.keys(alias).map(function (u) { return c.put(u, new Response("", { headers: { "x-kz-alias": alias[u] } })); }));
                }).then(function () { return c.put(path, r); }).then(function () {
                  var rest = sList().filter(function (x) { return x.path !== path; });
                  rest.unshift({ path: path, lang: lang, title: title, assets: get.concat(Object.keys(alias)) });
                  localStorage.setItem("kz-saved", JSON.stringify(rest));
                });
              });
            });
          });
        }
      };
    } else {
      navigator.serviceWorker.getRegistrations().then(function (rs) { rs.forEach(function (r) { r.unregister(); }); }).catch(function () {});
      caches.keys().then(function (ks) { ks.forEach(function (k) { if (k.indexOf("kz-") === 0) caches.delete(k); }); }).catch(function () {});
    }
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
