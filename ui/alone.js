// the loading screen as a window of its own (cover.html)
const it = loading(document.getElementById("cover"));
it.start();
hear("cover", it.told);
hear("lift", it.full);
document.getElementById("cover-off").addEventListener("click", () => ask("cover_off"));
ask("cover_now").then(it.told);
