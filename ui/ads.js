/* PROTECTED FILE. Renders ad slots from ads.config.json. Ads are OFF unless the owner enables them.
   API: window.Ads.action() -> call after each meaningful user action (drives the interstitial). */
(function () {
  "use strict";
  var cfg = null, actions = 0;

  function esc(el, text) { el.textContent = text; return el; }

  function render(el, slot, provider) {
    el.textContent = "";
    var p = (cfg.providers || {})[provider] || {};
    if (provider === "house") {
      if (!p.text) return false;
      var a = document.createElement("a");
      a.className = "ad-house"; a.href = p.url || "#"; a.rel = "noopener sponsored"; a.target = "_blank";
      esc(a, p.text); el.appendChild(a); return true;
    }
    if (provider === "custom_html") {
      if (!p.snippet) return false;
      var f = document.createElement("iframe");
      f.setAttribute("sandbox", "allow-scripts allow-popups allow-popups-to-escape-sandbox");
      f.setAttribute("loading", "lazy"); f.title = "Advertisement"; f.className = "ad-frame";
      f.srcdoc = p.snippet; el.appendChild(f); return true;
    }
    if (provider === "adsense") {
      if (!p.client_id || !slot.unit_id) return false;
      var s = document.createElement("script");
      s.async = true; s.crossOrigin = "anonymous";
      s.src = "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=" + encodeURIComponent(p.client_id);
      document.head.appendChild(s);
      var ins = document.createElement("ins");
      ins.className = "adsbygoogle"; ins.style.display = "block";
      ins.setAttribute("data-ad-client", p.client_id); ins.setAttribute("data-ad-slot", slot.unit_id);
      ins.setAttribute("data-ad-format", "auto"); ins.setAttribute("data-full-width-responsive", "true");
      el.appendChild(ins);
      try { (window.adsbygoogle = window.adsbygoogle || []).push({}); } catch (e) {}
      return true;
    }
    return false;
  }

  function showInterstitial(slot) {
    var provider = slot.provider || cfg.provider;
    var o = document.createElement("div"); o.className = "ad-overlay";
    var box = document.createElement("div"); box.className = "ad-box";
    var body = document.createElement("div");
    if (!render(body, slot, provider)) return;
    var close = document.createElement("button"); close.textContent = "Close"; close.disabled = true;
    var n = 3; close.textContent = "Close (" + n + ")";
    var t = setInterval(function () {
      n--; if (n <= 0) { clearInterval(t); close.disabled = false; close.textContent = "Close"; }
      else close.textContent = "Close (" + n + ")";
    }, 1000);
    close.onclick = function () { o.remove(); };
    box.appendChild(body); box.appendChild(close); o.appendChild(box); document.body.appendChild(o);
  }

  window.Ads = {
    action: function () {
      if (!cfg || !cfg.enabled) return;
      var s = (cfg.slots || {}).interstitial;
      if (!s || !s.enabled) return;
      actions++;
      if (actions % Math.max(1, s.every_n_actions || 6) === 0) showInterstitial(s);
    }
  };

  function init() {
    fetch("ads.config.json").then(function (r) { return r.json(); }).then(function (c) {
      cfg = c;
      document.querySelectorAll("[data-ad-slot]").forEach(function (el) {
        var slot = (c.slots || {})[el.getAttribute("data-ad-slot")];
        var ok = c.enabled && slot && slot.enabled && render(el, slot, slot.provider || c.provider);
        if (!ok) el.hidden = true;
      });
    }).catch(function () {
      document.querySelectorAll("[data-ad-slot]").forEach(function (el) { el.hidden = true; });
    });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
