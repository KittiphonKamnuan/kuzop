/* kuzop service worker: offline reading. Registered by js/site.js when config.extra.pwa_enabled is true.
   kz-shell   offline pages and what they need
   kz-pages   pages read recently (automatic, newest MAX_PAGES)
   kz-static  hashed css/js and fonts
   kz-images  images seen (newest MAX_IMAGES)
   kz-saved   stories the reader saved with the button (js/article.js); never trimmed here
   The API, search and newsletter pages are never cached. */
"use strict";
var SHELL = "kz-shell", PAGES = "kz-pages", STATIC = "kz-static", IMAGES = "kz-images", SAVED = "kz-saved";
var OFFLINE = ["/offline/", "/en/offline/"];
var MAX_PAGES = 30, MAX_STATIC = 40, MAX_IMAGES = 150, SLOW_MS = 4000, SHELL_AGE = 864e5;
var ANY = { ignoreVary: true };

function fill() {
  return caches.open(SHELL).then(function (c) {
    return Promise.all(OFFLINE.map(function (u) {
      return fetch(u, { cache: "no-cache" }).then(function (r) {
        if (!r.ok || r.redirected) throw new Error(u + " " + r.status);
        return r.clone().text().then(function (html) {
          var refs = (html.match(/\/(?:fonts|js)\/[^"')>\s]+/g) || []).filter(function (x, i, a) { return a.indexOf(x) === i; });
          return c.addAll(refs).then(function () { return c.put(u, r); });
        });
      });
    })).then(function () { return c.put("/__filled__", new Response(String(Date.now()))); });
  });
}
function refreshShell() {
  return caches.open(SHELL).then(function (c) {
    return c.match("/__filled__").then(function (r) { return r ? r.text() : "0"; }).then(function (t) {
      if (Date.now() - t > SHELL_AGE) return fill();
    });
  }).catch(function () {});
}

self.addEventListener("install", function (e) { e.waitUntil(fill().then(function () { return self.skipWaiting(); })); });
/* No navigationPreload: when the preload request fails, Firefox shows its error page instead of our cached response. */
self.addEventListener("activate", function (e) { e.waitUntil(self.clients.claim()); });

function keep(name, key, res, max) {
  return caches.open(name).then(function (c) {
    return c.delete(key, ANY).then(function () { return c.put(key, res); }).then(function () { return c.keys(); }).then(function (ks) {
      return Promise.all(ks.slice(0, Math.max(0, ks.length - max)).map(function (k) { return c.delete(k, ANY); }));
    });
  }).catch(function () {}); // quota errors must never break a page
}
/* A saved story keeps one size of each image; its other srcset URLs are empty entries pointing to that one. */
function find(key) {
  return caches.match(key, ANY).then(function (r) {
    var to = r && r.headers.get("x-kz-alias");
    return to ? caches.match(to, ANY) : r;
  });
}

function page(e, url) {
  var key = url.origin + url.pathname;
  var cacheable = !/^\/(en\/)?(search|newsletter|offline)\//.test(url.pathname);
  var net = fetch(e.request).then(function (r) {
    if (cacheable && r.ok && !r.redirected && /text\/html/.test(r.headers.get("content-type") || "")) {
      e.waitUntil(keep(PAGES, key, r.clone(), MAX_PAGES));
      e.waitUntil(refreshShell());
    }
    return r;
  });
  var old = cacheable ? find(key) : Promise.resolve();
  var slow = new Promise(function (ok) { setTimeout(ok, SLOW_MS); }).then(function () { return old; }).then(function (r) { return r || net; });
  return Promise.race([net, slow]).then(function (r) {
    return r.status >= 500 ? old.then(function (o) { return o || r; }) : r;
  }).catch(function () {
    return old.then(function (o) {
      return o || find(url.origin + (/^\/en(\/|$)/.test(url.pathname) ? OFFLINE[1] : OFFLINE[0]));
    }).then(function (o) { return o || Response.error(); });
  });
}
function cacheFirst(e, name, max) {
  return find(e.request).then(function (hit) {
    return hit || fetch(e.request).then(function (r) {
      if (r.status === 200) e.waitUntil(keep(name, e.request, r.clone(), max));
      return r;
    });
  });
}
function networkFirst(e, name, max) {
  return fetch(e.request).then(function (r) {
    if (r.status === 200) e.waitUntil(keep(name, e.request, r.clone(), max));
    return r;
  }, function (err) { return find(e.request).then(function (hit) { if (hit) return hit; throw err; }); });
}

self.addEventListener("fetch", function (e) {
  var q = e.request, url = new URL(q.url);
  if (q.method !== "GET" || url.origin !== self.location.origin || q.headers.has("range")) return;
  if (/^\/(api|pagefind|cdn-cgi)\//.test(url.pathname)) return;
  if (q.mode === "navigate") { e.respondWith(page(e, url)); return; }
  if (/^\/fonts\//.test(url.pathname) || (/\.(js|css)$/.test(url.pathname) && /[?&][hv]=/.test(url.search))) e.respondWith(cacheFirst(e, STATIC, MAX_STATIC));
  else if (/^\/processed_images\//.test(url.pathname)) e.respondWith(cacheFirst(e, IMAGES, MAX_IMAGES));
  else if (q.destination === "image") e.respondWith(networkFirst(e, IMAGES, MAX_IMAGES));
});
