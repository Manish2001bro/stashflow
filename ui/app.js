/* Product UI logic. Talk to Rust: const r = await invoke("run_feature", { cmd: "name", args: { ... } }). Use Kit.* helpers for UX. */
(function () {
  "use strict";
  var invoke = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core.invoke : null;
  var $ = function (id) { return document.getElementById(id); };
  var Kit = window.Kit || {};

  var rules = [];
  var fileInput = $("file-input");

  $("ai-setup").addEventListener("click", function () { window.Byok.open(); });

  // Add a rule
  function addRule() {
    const ext = $("rule-ext").value.trim();
    const max = $("rule-max").value.trim();
    const target = $("rule-target").value.trim();
    if (!ext) { Kit.toast("Enter an extension", "warn"); return; }
    rules.push({ extension: ext, max_size: parseInt(max, 10) || 0, target_dir: target });
    renderRules();
    $("rule-ext").value = "";
    $("rule-max").value = "";
    $("rule-target").value = "";
  }

  function renderRules() {
    const list = $("#rules-list");
    if (rules.length === 0) {
      list.innerHTML = '<div class="empty">No sorting rules added yet.<br>Add a rule to organize files by extension, size, or folder destination.</div>';
      return;
    }
    list.innerHTML = rules.map(function (r, i) {
      return '<div class="list-item">' +
        '<span>.' + r.extension + ' ≤ ' + Kit.fmtBytes(r.max_size) + ' → ' + r.target_dir + '</span>' +
        '<button class="btn btn-danger btn-small" data-index="' + i + '">Remove</button>' +
        '</div>';
    }).join('');

    list.querySelectorAll('[data-index]').forEach(function (btn) {
      btn.addEventListener("click", function () {
        const idx = parseInt(this.dataset.index, 10);
        rules.splice(idx, 1);
        renderRules();
      });
    });
  }

  // Select a file via drag-and-drop or file picker, then sort it
  function chooseFileAndSort() {
    if (!invoke) { Kit.toast("Tauri not available", "bad"); return; }
    if (fileInput) { fileInput.click(); }
  }

  // Handle file input selection
  $("file-input").addEventListener("change", function () {
    if (!fileInput.files || fileInput.files.length === 0) { Kit.toast("Select a file first", "warn"); return; }
    const filePath = fileInput.files[0].path || fileInput.files[0].name;
    if (!filePath) return;
    doSort(filePath, $("sort-selected"));
  });

  // Perform sort with given file path
  function doSort(filePath, btn) {
    if (!filePath) return;
    const rulesJson = JSON.stringify(rules);
    Kit.busy(btn || $("go"), invoke("run_feature", { cmd: "evaluate_and_sort", args: { file_path: filePath, rules_json: rules_json } })
      .then(function (r) {
        Kit.toast(r, "ok");
        // Add to recent logs
        const logsStr = $("logs-output").textContent || "[]";
        let logs = JSON.parse(logsStr);
        logs.push({ action: "sort", file: filePath, rules_count: rules.length, result: r });
        $("logs-output").textContent = JSON.stringify(logs);
      })
      .catch(function (e) { Kit.toast(String(e), "bad"); }));
  }

  // Handle drag-and-drop zone
  $("#dropzone").addEventListener("click", function () {
    if (fileInput) { fileInput.click(); }
  });

  $("#dropzone").addEventListener("drop", function (e) {
    e.preventDefault();
    $("#dropzone").classList.remove("over");
    if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      const filePath = e.dataTransfer.files[0].path || e.dataTransfer.files[0].name;
      doSort(filePath, $("sort-selected"));
    }
  });

  // Scan directory for duplicates
  async function scanDuplicates() {
    if (!invoke) { Kit.toast("Tauri not available", "bad"); return; }
    const dirPath = $("dup-dir").value || "";
    if (!dirPath) { Kit.toast("Enter a directory path", "warn"); return; }
    Kit.busy($("scan-dups"), invoke("run_feature", { cmd: "scan_duplicates", args: { dir_path } })
      .then(function (r) {
        const groups = JSON.parse(r || "[]");
        const list = $("#dups-list");
        if (groups.length === 0) {
          list.innerHTML = '<div class="empty">No duplicate files found.<br>Scan a directory to identify and remove duplicates.</div>';
        } else {
          list.innerHTML = groups.map(function (g) {
            return '<div class="list-item">' +
              '<div><strong>Group of ' + g.count + '</strong> (hash: ' + g.hash + '</div>' +
              '<ul>' + g.files.slice(0, 5).map(function (f) { return '<li>' + f + '</li>'; }).join('') +
              '</ul>' +
              '<button class="btn btn-danger btn-small">Select for deletion</button>' +
              '</div>';
          }).join('');
        }
        Kit.toast("Scan complete (" + groups.length + " groups)", "ok");
      })
      .catch(function (e) { Kit.toast(String(e), "bad"); }));
  }

  // Load recent logs from the core
  function loadLogs() {
    if (!invoke) return;
    invoke("run_feature", { cmd: "get_recent_logs", args: {} })
      .then(function (r) {
        $("logs-output").textContent = r;
      })
      .catch(function (e) { $("logs-output").textContent = String(e); });
  }

  // Event listeners
  $("#add-rule").addEventListener("click", addRule);

  // Sort file with current rules (prompt for file path)
  $("sort-selected").addEventListener("click", chooseFileAndSort);

  $("#scan-dups").addEventListener("click", scanDuplicates);

  // Initialize UI
  renderRules();
  loadLogs();
})();