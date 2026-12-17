/* PROTECTED FILE. "Bring your own key" AI setup dialog + helper.
   API: Byok.open()            show the setup dialog
        Byok.ready()           -> Promise<boolean> is AI configured?
        Byok.ensure()          -> Promise<boolean> opens setup if needed
        Byok.complete(sys,msg) -> Promise<string>   (rejects with a friendly message) */
(function () {
  "use strict";
  var T = window.__TAURI__;
  var invoke = T && T.core && T.core.invoke ? T.core.invoke : null;
  var status = null, dlg = null;

  function el(tag, attrs, text) {
    var e = document.createElement(tag);
    Object.keys(attrs || {}).forEach(function (k) { e.setAttribute(k, attrs[k]); });
    if (text) e.textContent = text;
    return e;
  }
  function refresh() {
    if (!invoke) return Promise.resolve({ configured: false, presets: [] });
    return invoke("ai_status").then(function (s) { status = s; return s; });
  }
  function openUrl(u) {
    if (T && T.opener && T.opener.openUrl) T.opener.openUrl(u);
    else window.open(u, "_blank");
  }

  function build(s) {
    dlg = el("dialog", { class: "byok" });
    var h = el("h2", {}, "AI setup (free, 1 minute)");
    var intro = el("p", { class: "muted" }, "This app uses YOUR OWN free AI key. It stays on this device and is only sent to the AI provider you choose. No account with us, nothing to pay.");
    var sel = el("select", { id: "byok-preset" });
    s.presets.forEach(function (p) { var o = el("option", { value: p.id }, p.label); sel.appendChild(o); });
    var steps = el("p", { class: "steps" });
    var link = el("button", { type: "button", class: "linkbtn" }, "1. Get your free key");
    var key = el("input", { id: "byok-key", type: "password", placeholder: "2. Paste your key here", autocomplete: "off", spellcheck: "false" });
    var base = el("input", { id: "byok-base", type: "url", placeholder: "Base URL (advanced)" });
    var model = el("input", { id: "byok-model", list: "byok-models", placeholder: "Model" });
    var list = el("datalist", { id: "byok-models" });
    var load = el("button", { type: "button" }, "Load model list");
    var msg = el("p", { class: "msg", role: "status" });
    var save = el("button", { type: "button", class: "primary" }, "3. Save & test");
    var close = el("button", { type: "button" }, "Close");
    var clear = el("button", { type: "button", class: "danger" }, "Remove key");
    [h, intro, sel, steps, link, key, base, model, list, load, msg, save, clear, close].forEach(function (n) { dlg.appendChild(n); });
    document.body.appendChild(dlg);

    function cur() { return s.presets.filter(function (p) { return p.id === sel.value; })[0]; }
    function apply() {
      var p = cur();
      steps.textContent = p.steps;
      link.hidden = !p.key_url; base.hidden = p.id !== "custom";
      if (!model.value || model.dataset.auto === "1") { model.value = p.default_model; model.dataset.auto = "1"; }
    }
    model.addEventListener("input", function () { model.dataset.auto = "0"; });
    sel.addEventListener("change", function () { model.dataset.auto = "1"; apply(); });
    link.onclick = function () { openUrl(cur().key_url); };
    load.onclick = function () {
      msg.textContent = "Loading…";
      invoke("ai_models", { preset: sel.value, apiKey: key.value, baseUrl: base.value }).then(function (ids) {
        list.textContent = ""; ids.forEach(function (i) { list.appendChild(el("option", { value: i })); });
        msg.textContent = ids.length + " models found. Pick one in the Model box.";
      }).catch(function (e) { msg.textContent = String(e); });
    };
    save.onclick = function () {
      msg.textContent = "Testing…";
      invoke("ai_save", { preset: sel.value, apiKey: key.value, model: model.value, baseUrl: base.value })
        .then(function () { return invoke("ai_test"); })
        .then(function () { key.value = ""; msg.textContent = "✓ Connected. You're all set."; return refresh(); })
        .catch(function (e) { msg.textContent = String(e); });
    };
    clear.onclick = function () { invoke("ai_clear").then(function () { msg.textContent = "Key removed."; return refresh(); }); };
    close.onclick = function () { dlg.close(); };
    if (s.preset) sel.value = s.preset;
    if (s.model) { model.value = s.model; model.dataset.auto = "0"; }
    if (s.base_url) base.value = s.base_url;
    apply();
  }

  window.Byok = {
    open: function () {
      if (!invoke) { alert("AI setup is available in the installed app."); return Promise.resolve(); }
      return refresh().then(function (s) { if (!dlg) build(s); dlg.showModal(); });
    },
    ready: function () { return refresh().then(function (s) { return !!s.configured; }); },
    ensure: function () {
      return window.Byok.ready().then(function (ok) { if (ok) return true; return window.Byok.open().then(function () { return false; }); });
    },
    complete: function (system, prompt) {
      if (!invoke) return Promise.reject("Open the installed app to use AI.");
      return invoke("ai_complete", { system: system, prompt: prompt });
    }
  };
})();
