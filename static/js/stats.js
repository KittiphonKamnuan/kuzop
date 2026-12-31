/* Owner statistics page. Data: GET /api/owner/stats (backend/src/traffic.rs). */
(function () {
  "use strict";
  var d = document, root = d.querySelector("[data-stats]"), api = d.body.getAttribute("data-api"), lang = d.documentElement.lang, th = lang === "th";
  if (!root || !api) return;
  var L = th ? {
    fail: "โหลดไม่สำเร็จ กรุณาลองใหม่อีกครั้ง", denied: "หน้านี้เปิดได้เฉพาะเจ้าของเว็บ", none: "ยังไม่มีข้อมูลในช่วงนี้", visitors: "ผู้เข้าชม", views: "ดูหน้า", accounts: "สมาชิก", subs: "ผู้รับอีเมล", claps: "ปรบมือ (ทั้งหมด)", home: "หน้าแรก",
    prev: function (p) { return (p > 0 ? "+" : "") + p + "% จากช่วงก่อน"; }, all: "ทั้งหมดถึงวันนี้",
    since: function (s) { return "เริ่มเก็บข้อมูลวันที่ " + s + " นับคนละหนึ่งครั้งต่อวัน คนเดิมที่กลับมาวันอื่นจะนับใหม่ เพราะเราไม่ติดตามข้ามวัน ไม่นับบอทและไม่นับการเข้าของเจ้าของเว็บขณะเข้าสู่ระบบ"; },
    direct: "เข้าตรงหรือไม่ทราบที่มา", other: "อื่นๆ", unknown: "ไม่ทราบ", mobile: "มือถือ", tablet: "แท็บเล็ต", desktop: "คอมพิวเตอร์", search: "จากการค้นหา", ai: "จาก AI", social: "จากโซเชียล"
  } : {
    fail: "Could not load. Please try again.", denied: "Only the site owner can open this page.", none: "No data in this period yet.", visitors: "Visitors", views: "Page views", accounts: "Accounts", subs: "Email subscribers", claps: "Claps (all time)", home: "Home",
    prev: function (p) { return (p > 0 ? "+" : "") + p + "% vs previous period"; }, all: "All time",
    since: function (s) { return "Counting since " + s + ". Each person counts once per day; someone who returns another day counts again, because nobody is followed across days. Bots and the signed-in owner are left out."; },
    direct: "Direct or unknown", other: "Other", unknown: "Unknown", mobile: "Phone", tablet: "Tablet", desktop: "Computer", search: "From search", ai: "From AI", social: "From social"
  };
  var $ = function (s) { return root.querySelector(s); };
  var nf = new Intl.NumberFormat(lang), msg = $("[data-msg]"), body = $("[data-body]"), seq = 0;
  function el(t, c, x) { var e = d.createElement(t); if (c) e.className = c; if (x !== undefined) e.textContent = x; return e; }
  function day(s) { return new Date(s + "T00:00:00Z").toLocaleDateString(th ? "th-TH-u-ca-gregory" : "en-US", { timeZone: "UTC", day: "numeric", month: "short" }); }
  function tile(name, n, note) {
    var b = el("div"), v = el("dd", "", nf.format(n));
    b.appendChild(el("dt", "", name)); if (note) v.appendChild(el("span", "d", note)); b.appendChild(v); return b;
  }
  /* Only when the whole previous period was measured; a half-empty one would show fake growth. */
  function change(j, now, was) {
    var full = j.since && Date.parse(j.since) <= Date.parse(j.daily[0].day) - j.days * 864e5;
    return full && was > 0 ? L.prev(Math.round((now - was) / was * 100)) : "";
  }
  function chart(rows) {
    var c = $("[data-chart]"), max = Math.max.apply(null, rows.map(function (r) { return r.visitors; })), bars = el("div", "st-bars"), tip = el("div", "st-tip");
    c.textContent = ""; tip.hidden = true;
    c.appendChild(el("div", "st-max", max ? nf.format(max) : ""));
    rows.forEach(function (r) {
      var b = el("div", "st-bar"), i = el("i");
      i.style.height = max && r.visitors ? Math.max(2, r.visitors / max * 100) + "%" : "0";
      b.appendChild(i);
      b.addEventListener("pointerenter", function () {
        tip.textContent = day(r.day) + ": " + nf.format(r.visitors) + " " + L.visitors + ", " + nf.format(r.views) + " " + L.views;
        tip.hidden = false;
        var w = tip.offsetWidth / 2, x = b.offsetLeft + b.offsetWidth / 2;
        tip.style.left = Math.min(Math.max(x, w), c.clientWidth - w) + "px";
      });
      bars.appendChild(b);
    });
    bars.addEventListener("pointerleave", function () { tip.hidden = true; });
    c.appendChild(bars);
    var a = el("span", "st-x", day(rows[0].day)), z = el("span", "st-x", day(rows[rows.length - 1].day));
    a.style.left = 0; z.style.right = 0; c.appendChild(a); c.appendChild(z); c.appendChild(tip);
    var tb = $("[data-days-table]"); tb.textContent = "";
    rows.slice().reverse().forEach(function (r) {
      var tr = el("tr"); [day(r.day), nf.format(r.visitors), nf.format(r.views)].forEach(function (x) { tr.appendChild(el("td", "", x)); }); tb.appendChild(tr);
    });
  }
  var regions; try { regions = new Intl.DisplayNames([lang], { type: "region" }); } catch (e) {}
  function name(kind, k) {
    if (kind === "countries") return k === "unknown" || !regions ? L[k] || k : regions.of(k);
    return L[k] || k.replace(/^(ai|search|social):/, "");
  }
  function list(kind, rows) {
    var ol = $('[data-list="' + kind + '"]'), max = rows.length ? rows[0].visitors || 1 : 1;
    ol.textContent = "";
    if (!rows.length) ol.appendChild(el("li", "", L.none));
    rows.forEach(function (r) {
      var li = el("li"), s = el("span");
      li.style.setProperty("--w", r.visitors / max * 100 + "%");
      if (kind === "pages") {
        var a = el("a", "", r.title || (/^\/(en\/)?$/.test(r.key) ? L.home : r.key)); a.href = r.key; s.appendChild(a);
        if (/^\/en\//.test(r.key)) s.appendChild(el("small", "", "EN"));
      } else s.textContent = name(kind, r.key);
      li.appendChild(s); li.appendChild(el("b", "", nf.format(r.visitors))); ol.appendChild(li);
    });
  }
  function show(j) {
    var t = $("[data-tiles]"); t.textContent = "";
    t.appendChild(tile(L.visitors, j.visitors, change(j, j.visitors, j.prev_visitors)));
    t.appendChild(tile(L.views, j.views, change(j, j.views, j.prev_views)));
    t.appendChild(tile(L.accounts, j.accounts, L.all)); t.appendChild(tile(L.subs, j.subscribers, L.all)); t.appendChild(tile(L.claps, j.claps));
    chart(j.daily);
    var g = $("[data-groups]"), box = el("div", "st-groups"); g.textContent = "";
    ["search", "ai", "social"].forEach(function (k) {
      /* "groups" counts every source; an older API sends only the listed rows */
      var n = j.groups ? j.groups[k] : j.sources.reduce(function (a, s) { return a + (s.key.indexOf(k + ":") === 0 ? s.visitors : 0); }, 0), s = el("span", "", L[k] + " ");
      s.appendChild(el("b", "", nf.format(n))); box.appendChild(s);
    });
    g.appendChild(box);
    ["pages", "sources", "countries", "devices"].forEach(function (k) { list(k, j[k]); });
    $("[data-since]").textContent = j.since ? L.since(day(j.since)) : "";
    msg.hidden = true; body.hidden = false;
  }
  function load(days) {
    var my = ++seq;
    root.querySelectorAll("[data-days]").forEach(function (b) { b.setAttribute("aria-pressed", b.getAttribute("data-days") === String(days)); });
    fetch(api + "/owner/stats?days=" + days, { credentials: "same-origin", cache: "no-store" }).then(function (r) {
      if (r.status === 401) { location.replace(root.getAttribute("data-login-url") + "?next=" + encodeURIComponent(location.pathname)); return; }
      if (!r.ok) throw new Error(r.status === 404 ? L.denied : L.fail);
      return r.json().then(function (j) { if (my === seq) show(j); });
    }).catch(function (e) { if (my !== seq) return; msg.hidden = false; body.hidden = true; msg.textContent = e.message === L.denied ? L.denied : L.fail; });
  }
  root.querySelectorAll("[data-days]").forEach(function (b) { b.addEventListener("click", function () { load(+b.getAttribute("data-days")); }); });
  /* Back from the back/forward cache: the reader may have signed out since, so ask again. */
  window.addEventListener("pagehide", function () { body.hidden = true; });
  window.addEventListener("pageshow", function (e) { if (e.persisted) { body.hidden = true; location.reload(); } });
  load(30);
})();
