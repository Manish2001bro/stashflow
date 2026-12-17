/* PROTECTED UI helpers (window.Kit). Reuse them instead of re-implementing.
   Kit.toast(msg, "ok"|"bad"|"")   Kit.busy(button, promise)   Kit.copy(text)
   Kit.dropzone(el, {accept, multiple, onFiles(files)})   Kit.readB64(file) -> Promise<string>   Kit.readText(file)
   Kit.fmtBytes(n)   Kit.download(name, data, mime)   Kit.tabs(rootEl, onChange)   Kit.$(sel)   Kit.h(tag, attrs, ...kids) */
(function () {
  "use strict";
  var host;
  function toastHost() { if (!host) { host = document.createElement("div"); host.className = "toast-host"; host.setAttribute("aria-live", "polite"); document.body.appendChild(host); } return host; }
  var Kit = {
    $: function (s, r) { return (r || document).querySelector(s); },
    h: function (tag, attrs) {
      var e = document.createElement(tag);
      Object.keys(attrs || {}).forEach(function (k) { var v = attrs[k]; if (k === "class") e.className = v; else if (k.indexOf("on") === 0) e.addEventListener(k.slice(2), v); else if (v !== false && v != null) e.setAttribute(k, v === true ? "" : v); });
      Array.prototype.slice.call(arguments, 2).forEach(function add(c) { if (Array.isArray(c)) return c.forEach(add); if (c == null || c === false) return; e.append(c.nodeType ? c : document.createTextNode(String(c))); });
      return e;
    },
    toast: function (msg, kind) {
      var t = Kit.h("div", { class: "toast " + (kind || ""), role: "status" }, msg);
      toastHost().appendChild(t);
      setTimeout(function () { t.remove(); }, 3500);
    },
    busy: function (btn, promise) {
      btn.setAttribute("aria-busy", "true"); btn.disabled = true;
      return Promise.resolve(promise).finally(function () { btn.removeAttribute("aria-busy"); btn.disabled = false; });
    },
    copy: function (text) {
      return (navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject()).then(function () { Kit.toast("Copied", "ok"); }, function () { Kit.toast("Could not copy", "bad"); });
    },
    fmtBytes: function (n) { var u = ["B", "KB", "MB", "GB"], i = 0; while (n >= 1024 && i < 3) { n /= 1024; i++; } return (i ? n.toFixed(1) : n) + " " + u[i]; },
    readText: function (f) { return f.text(); },
    readB64: function (f) {
      return new Promise(function (res, rej) {
        var r = new FileReader();
        r.onload = function () { res(String(r.result).split(",")[1] || ""); };
        r.onerror = function () { rej(new Error("Could not read file")); };
        r.readAsDataURL(f);
      });
    },
    download: function (name, data, mime) {
      var blob = data instanceof Blob ? data : new Blob([data], { type: mime || "application/octet-stream" });
      var a = document.createElement("a"); a.href = URL.createObjectURL(blob); a.download = name; document.body.appendChild(a); a.click();
      setTimeout(function () { URL.revokeObjectURL(a.href); a.remove(); }, 1000);
    },
    dropzone: function (el, opts) {
      opts = opts || {};
      var input = document.createElement("input"); input.type = "file"; input.hidden = true; if (opts.accept) input.accept = opts.accept; if (opts.multiple) input.multiple = true;
      el.appendChild(input); el.setAttribute("tabindex", "0"); el.setAttribute("role", "button");
      function take(list) { var files = Array.prototype.slice.call(list || []); if (files.length) opts.onFiles(files); }
      el.addEventListener("click", function (e) { if (e.target !== input) input.click(); });
      el.addEventListener("keydown", function (e) { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); input.click(); } });
      input.addEventListener("change", function () { take(input.files); input.value = ""; });
      ["dragenter", "dragover"].forEach(function (n) { el.addEventListener(n, function (e) { e.preventDefault(); el.classList.add("over"); }); });
      ["dragleave", "drop"].forEach(function (n) { el.addEventListener(n, function (e) { e.preventDefault(); el.classList.remove("over"); }); });
      el.addEventListener("drop", function (e) { take(e.dataTransfer && e.dataTransfer.files); });
    },
    tabs: function (root, onChange) {
      var btns = root.querySelectorAll("[role=tab]");
      btns.forEach(function (b) { b.addEventListener("click", function () { btns.forEach(function (x) { x.setAttribute("aria-selected", x === b ? "true" : "false"); }); onChange && onChange(b.dataset.tab); }); });
    }
  };
  window.Kit = Kit;
})();
