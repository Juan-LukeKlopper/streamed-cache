(function () {
  try {
    var param = new URLSearchParams(window.location.search).get("theme");
    var saved = localStorage.getItem("streamed-cache-theme");
    var theme = (param === "light" || param === "dark")
      ? param
      : (saved === "light" || saved === "dark"
        ? saved
        : (window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark"));
    document.documentElement.setAttribute("data-theme", theme);
  } catch (_) {}
})();
