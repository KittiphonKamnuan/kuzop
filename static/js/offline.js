/* Offline page: lists the stories saved with the button and those the service worker kept after reading. */
(function () {
  "use strict";
  var d = document, root = d.querySelector("[data-offline]");
  if (!root) return;
  var none = root.querySelector("[data-off-none]");
  var saved; try { saved = JSON.parse(localStorage.getItem("kz-saved") || "[]"); } catch (e) { saved = []; }
  if (!Array.isArray(saved)) saved = [];
  function add(box, path, lang, title, onRemove) {
    var li = d.createElement("li"), a = d.createElement("a");
    a.href = path; a.textContent = title; a.lang = lang; li.appendChild(a);
    if (onRemove) {
      var b = d.createElement("button");
      b.type = "button"; b.className = "off-x"; b.textContent = root.getAttribute("data-remove");
      b.setAttribute("aria-label", root.getAttribute("data-remove") + ": " + title);
      b.addEventListener("click", function () { b.disabled = true; onRemove().then(function () { li.remove(); check(); }, function () { b.disabled = false; }); });
      li.appendChild(b);
    }
    box.querySelector("ul").appendChild(li);
  }
  function check() {
    var any = false;
    root.querySelectorAll("section").forEach(function (s) { s.hidden = !s.querySelector("li"); any = any || !s.hidden; });
    none.hidden = any;
  }
  if (!("caches" in window)) { check(); return; }
  var sBox = root.querySelector("[data-off-saved]"), rBox = root.querySelector("[data-off-read]"), seen = {};
  Promise.all(saved.map(function (s) {
    return caches.match(s.path, { cacheName: "kz-saved", ignoreVary: true }).then(function (r) {
      if (!r) return;
      seen[s.path] = 1;
      add(sBox, s.path, s.lang, s.title, function () { return window.kzOffline.remove(s.path); });
    });
  })).then(function () { return caches.open("kz-pages"); }).then(function (c) {
    return c.keys().then(function (ks) {
      ks = ks.filter(function (k) { var p = new URL(k.url).pathname; return /^\/(en\/)?posts\/[^/]+\/$/.test(p) && !seen[p]; }).reverse();
      return Promise.all(ks.map(function (k) { return c.match(k, { ignoreVary: true }).then(function (r) { return r.text(); }); })).then(function (pages) {
        pages.forEach(function (html, i) {
          var doc = new DOMParser().parseFromString(html, "text/html"), h = doc.querySelector("h1.title");
          if (h) add(rBox, new URL(ks[i].url).pathname, doc.documentElement.lang, h.textContent);
        });
      });
    });
  }).then(check, check);
})();
