/* Sign-in (/login/) and profile settings (/settings/). API: backend/src/account.rs.
   The session lives in an HttpOnly cookie; window.kzUser (site.js) only keeps the header avatar hint. */
(function () {
  "use strict";
  var d = document, api = d.body.getAttribute("data-api");
  var th = d.documentElement.lang === "th";
  var L = th ? {
    email: "กรุณากรอกอีเมลให้ถูกต้อง", code: "รหัสไม่ถูกต้องหรือหมดอายุแล้ว ลองอีกครั้งหรือขอรหัสใหม่", digits: "กรุณากรอกรหัสให้ครบ 6 หลัก",
    limit: "ทำรายการบ่อยเกินไป กรุณารอสักครู่แล้วลองใหม่", mail: "ส่งอีเมลไม่สำเร็จ กรุณาลองใหม่อีกครั้ง", fail: "เชื่อมต่อไม่สำเร็จ กรุณาลองใหม่อีกครั้ง",
    name: "ชื่อนี้ใช้ไม่ได้ กรุณาใช้ไม่เกิน 50 ตัวอักษร", saved: "บันทึกแล้ว", cleared: "ล้างประวัติแล้ว", mismatch: "อีเมลไม่ตรงกับบัญชีนี้", stale: "การรับบทความทางอีเมลถูกเปลี่ยนจากที่อื่นแล้ว กรุณาตรวจสอบแล้วบันทึกอีกครั้ง", other: "ตอนนี้เข้าสู่ระบบด้วยบัญชีอื่น หน้านี้แสดงบัญชีปัจจุบันแล้ว ยังไม่มีอะไรถูกเปลี่ยน",
    resend: "ส่งรหัสอีกครั้ง", wait: function (s) { return "ส่งรหัสอีกครั้งได้ใน " + s + " วินาที"; }
  } : {
    email: "Enter a valid email address.", code: "That code is wrong or has expired. Try again or request a new one.", digits: "Enter all 6 digits.",
    limit: "Too many attempts. Wait a while and try again.", mail: "We could not send the email. Please try again.", fail: "Could not connect. Please try again.",
    name: "This name cannot be used. Keep it to 50 characters or fewer.", saved: "Saved", cleared: "History cleared", mismatch: "That is not this account's email.", stale: "Your email setting was changed somewhere else. Check it and save again.", other: "Another account is signed in now. This page shows it; nothing was changed.",
    resend: "Send a new code", wait: function (s) { return "Send a new code in " + s + "s"; }
  };
  var errs = { invalid_email: L.email, invalid_code: L.code, rate_limited: L.limit, email_unavailable: L.mail, invalid_name: L.name, email_mismatch: L.mismatch, newsletter_changed: L.stale };

  function call(method, path, body) {
    var opt = { method: method, credentials: "same-origin", cache: "no-store" };
    if (body) { opt.headers = { "Content-Type": "application/json" }; opt.body = JSON.stringify(body); }
    return fetch(api + path, opt).then(function (r) {
      return r.json().catch(function () { return {}; }).then(function (j) {
        if (r.ok) return j;
        var e = new Error(j.error || r.status); e.status = r.status; e.text = errs[j.error] || L.fail; throw e;
      });
    });
  }
  function fault(input, text) {
    d.getElementById(input.getAttribute("aria-describedby")).textContent = text || "";
    if (text) { input.setAttribute("aria-invalid", "true"); input.focus(); } else input.removeAttribute("aria-invalid");
  }
  /* Disables the form's buttons while a request runs, so a double click cannot send twice. */
  function busy(form, on) { form.querySelectorAll("button:not([data-resend])").forEach(function (b) { b.disabled = on; }); }

  function login(root) {
    var f1 = root.querySelector("[data-step=email]"), f2 = root.querySelector("[data-step=code]");
    /* the language switch keeps the page to return to */
    if (location.search) d.querySelectorAll(".lang a[hreflang]").forEach(function (a) { a.href = a.getAttribute("href") + location.search; });
    var re = root.querySelector("[data-resend]"), email = "", timer, sending = false;

    function dest() {
      var n = new URLSearchParams(location.search).get("next");
      if (n) try { var u = new URL(n, location.origin); if (u.protocol === location.protocol && u.origin === location.origin) return u.origin + u.pathname.replace(/^\/+/, "/") + u.search + u.hash; } catch (e) {}
      return root.getAttribute("data-settings");
    }
    function cooldown(s) {
      var until = Date.now() + s * 1000;
      clearInterval(timer);
      function tick() {
        var left = Math.ceil((until - Date.now()) / 1000);
        re.disabled = left > 0; re.textContent = left > 0 ? L.wait(left) : L.resend;
        if (left <= 0) clearInterval(timer);
      }
      timer = setInterval(tick, 1000); tick();
    }
    function send() { return call("POST", "/auth/code", { email: email, lang: root.getAttribute("data-lang") }).then(function (j) { cooldown(j.retry_after); }); }

    call("GET", "/me").then(function (j) { if (j.user) { kzUser.set(j.user); location.replace(dest()); } else kzUser.clear(); }, function () {});

    f1.addEventListener("submit", function (e) {
      e.preventDefault();
      email = f1.email.value.trim();
      fault(f1.email);
      if (!email || !f1.email.checkValidity()) return fault(f1.email, L.email);
      busy(f1, true);
      send().then(function () {
        root.querySelector("[data-sent-to]").textContent = email;
        f1.hidden = true; f2.hidden = false; f2.code.value = ""; fault(f2.code); f2.code.focus();
      }).catch(function (x) { fault(f1.email, x.text || L.fail); }).then(function () { busy(f1, false); });
    });
    f2.addEventListener("submit", function (e) {
      e.preventDefault();
      if (sending) return;
      var code = f2.code.value.replace(/\D/g, "");
      fault(f2.code);
      if (code.length !== 6) return fault(f2.code, L.digits);
      sending = true; busy(f2, true);
      call("POST", "/auth/verify", { email: email, code: code }).then(function (j) {
        kzUser.set(j.user); kzUser.mark(); location.replace(dest());
      }).catch(function (x) { sending = false; busy(f2, false); f2.code.value = ""; fault(f2.code, x.text || L.fail); });
    });
    f2.code.addEventListener("input", function () {
      var v = f2.code.value.replace(/\D/g, ""); if (v !== f2.code.value) f2.code.value = v;
      if (v.length === 6) f2.requestSubmit();
    });
    /* maxlength would cut a pasted "123 456" short, so take the digits ourselves. */
    f2.code.addEventListener("paste", function (e) {
      var v = (e.clipboardData.getData("text") || "").replace(/\D/g, "").slice(0, 6);
      if (v) { e.preventDefault(); f2.code.value = v; if (v.length === 6) f2.requestSubmit(); }
    });
    re.addEventListener("click", function () {
      re.disabled = true; f2.code.value = ""; fault(f2.code);
      send().then(function () { f2.code.focus(); }, function (x) { re.disabled = false; fault(f2.code, x.text || L.fail); });
    });
    root.querySelector("[data-back]").addEventListener("click", function () { f2.hidden = true; f1.hidden = false; f1.email.focus(); });
  }

  function settings(root) {
    var $ = function (s) { return root.querySelector(s); };
    var f = $("[data-profile]"), del = $("[data-delete]"), saved = $("[data-saved]"), user, shown;
    function gone() { kzUser.clear(); location.replace(root.getAttribute("data-login-url") + "?next=" + encodeURIComponent(location.pathname)); }
    function head(name, color) { kzUser.paint($("[data-avatar]"), { display_name: name, email: user.email, avatar_color: color }); $("[data-name]").textContent = name || user.email.split("@")[0]; }
    function show(u) {
      user = u; kzUser.set(u);
      head(u.display_name, u.avatar_color);
      $("[data-email]").textContent = u.email;
      f.display_name.value = u.display_name || ""; f.avatar_color.value = u.avatar_color; f.newsletter.value = u.newsletter; $("[data-owner]").hidden = !u.owner;
      /* ticked: on for the account and not turned off in this browser */
      var rec; try { rec = localStorage.getItem("kz-rec"); } catch (e) {}
      f.personalize.checked = u.personalize && rec !== "off";
      shown = { display_name: f.display_name.value, avatar_color: f.avatar_color.value, personalize: f.personalize.checked };
    }
    /* Says which account this page shows, so a change is not written to another one signed in meanwhile. */
    function mine(path) { return user.ref ? path + (path.indexOf("?") < 0 ? "?" : "&") + "for=" + user.ref : path; }
    function other(out) {
      return call("GET", "/me").then(function (j) { if (!j.user) return gone(); show(j.user); out.textContent = L.other; }, function (x) { out.textContent = x.text || L.fail; });
    }
    call("GET", "/me").then(function (j) {
      if (!j.user) return gone();
      show(j.user); $("[data-loading]").hidden = true; $("[data-ready]").hidden = false;
    }).catch(function (x) { $("[data-loading]").textContent = x.text || L.fail; });

    f.addEventListener("input", function () { saved.textContent = ""; head(f.display_name.value.trim(), f.avatar_color.value); });
    f.addEventListener("submit", function (e) {
      e.preventDefault();
      fault(f.display_name); saved.textContent = ""; busy(f, true);
      /* Only what was changed here, so a page left open cannot undo a change made elsewhere. The newsletter
         with what this page showed: it may have changed since, by a link in an email. */
      var body = {}, path = "/me";
      if (f.display_name.value !== shown.display_name) body.display_name = f.display_name.value;
      if (f.avatar_color.value !== shown.avatar_color) body.avatar_color = f.avatar_color.value;
      if (f.personalize.checked !== shown.personalize) body.personalize = f.personalize.checked;
      if (f.newsletter.value !== user.newsletter) { body.newsletter = f.newsletter.value; path += "?newsletter_was=" + user.newsletter; }
      call("PATCH", mine(path), body).then(function (j) {
        if (body.personalize !== undefined || j.user.personalize !== user.personalize) kzUser.mark();
        if (body.personalize === true) try { localStorage.removeItem("kz-rec"); localStorage.removeItem("kz-rec-by"); } catch (e) {}
        show(j.user); saved.textContent = L.saved;
      }).catch(function (x) {
        if (x.status === 401) return gone();
        if (x.message === "account_changed") return other(saved);
        if (x.message === "newsletter_changed") call("GET", "/me").then(function (j) { if (!j.user) return gone(); if (j.user.ref !== user.ref) { show(j.user); saved.textContent = L.other; return; } user = j.user; f.newsletter.value = user.newsletter; }, function () {});
        if (x.message === "invalid_name") fault(f.display_name, x.text); else saved.textContent = x.text || L.fail;
      }).then(function () { busy(f, false); });
    });
    $("[data-clear-reads]").addEventListener("click", function () {
      var b = this, m = $("[data-cleared]");
      b.disabled = true; m.textContent = "";
      call("DELETE", mine("/me/reads")).then(function () {
        try { localStorage.removeItem("kz-hist"); localStorage.removeItem("kz-progress"); } catch (e) {}
        kzUser.mark();
        m.textContent = L.cleared;
      }).catch(function (x) { if (x.status === 401) return gone(); if (x.message === "account_changed") return other(m); m.textContent = x.text || L.fail; }).then(function () { b.disabled = false; });
    });
    root.querySelectorAll("[data-logout]").forEach(function (b) {
      b.addEventListener("click", function () {
        var all = b.getAttribute("data-logout") === "all", err = $("[data-logout-err]");
        b.disabled = true; err.textContent = "";
        call("POST", all ? mine("/auth/logout") : "/auth/logout", { all: all }).then(function () {
          kzUser.clear(); location.replace(root.getAttribute("data-home"));
        }, function (x) { b.disabled = false; if (x.message === "account_changed") return other(err); err.textContent = x.text || L.fail; });
      });
    });
    /* Back from the back/forward cache: the reader may have signed out since, so hide and ask again. */
    function hide() { $("[data-ready]").hidden = true; $("[data-loading]").hidden = false; }
    window.addEventListener("pagehide", hide);
    window.addEventListener("pageshow", function (e) { if (e.persisted) { hide(); location.reload(); } });
    del.addEventListener("submit", function (e) {
      e.preventDefault();
      fault(del.email); busy(del, true);
      call("DELETE", "/me", { email: del.email.value.trim() }).then(function () {
        kzUser.clear(); location.replace(root.getAttribute("data-home"));
      }).catch(function (x) { if (x.status === 401) return gone(); busy(del, false); fault(del.email, x.text || L.fail); });
    });
  }

  var a = d.querySelector("[data-login]"), b = d.querySelector("[data-account]");
  if (a) login(a);
  if (b) settings(b);
})();
