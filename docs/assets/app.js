(function () {
  var root = document.documentElement;
  var toggle = document.getElementById("theme-toggle");
  var label = document.getElementById("theme-label");
  var metaTheme = document.getElementById("meta-theme-color");
  var frames = Array.prototype.slice.call(document.querySelectorAll("iframe[data-diagram]"));

  function themeName() {
    return root.getAttribute("data-theme") === "light" ? "light" : "dark";
  }

  function syncFrames() {
    var theme = themeName();
    frames.forEach(function (frame) {
      var base = frame.getAttribute("data-diagram");
      frame.setAttribute("src", base + "?embed=1&theme=" + theme);
    });
  }

  function updateLabel() {
    var theme = themeName();
    if (label) label.textContent = theme === "light" ? "Light" : "Dark";
    if (metaTheme) metaTheme.setAttribute("content", theme === "light" ? "#f4f5f7" : "#020617");
    if (toggle) {
      toggle.setAttribute("aria-pressed", theme === "dark" ? "true" : "false");
      toggle.setAttribute("aria-label", theme === "dark" ? "Switch to light theme" : "Switch to dark theme");
    }
  }

  function fitFrame(frame) {
    try {
      var doc = frame.contentDocument;
      if (!doc) return;
      var body = doc.body;
      var rootEl = doc.documentElement;
      if (!body || !rootEl) return;
      var height = Math.max(rootEl.scrollHeight || 0, body.scrollHeight || 0);
      if (height > 40) frame.style.height = height + "px";
    } catch (_) {}
  }

  frames.forEach(function (frame) {
    frame.addEventListener("load", function () {
      fitFrame(frame);
      requestAnimationFrame(function () { fitFrame(frame); });
    });
  });

  if ("ResizeObserver" in window) {
    var lastWidth = window.innerWidth;
    var observer = new ResizeObserver(function () {
      if (window.innerWidth === lastWidth) return;
      lastWidth = window.innerWidth;
      frames.forEach(fitFrame);
    });
    frames.forEach(function (frame) { observer.observe(frame); });
  }

  if (toggle) {
    toggle.addEventListener("click", function () {
      var next = themeName() === "light" ? "dark" : "light";
      root.setAttribute("data-theme", next);
      try { localStorage.setItem("streamed-cache-theme", next); } catch (_) {}
      updateLabel();
      syncFrames();
    });
  }

  updateLabel();
  syncFrames();
})();
