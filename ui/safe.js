// What keeps the page whole, and it comes before everything else. A page that breaks says so and the others go on; what the launcher remembers is looked at before it is
// used; and should the whole page not come up, there is still a button that starts Minecraft.
const broke = new Set();
/** one thing that went wrong, for the problem report (safe.rs). Each only once */
function oops(what) {
  const text = `${what?.stack ?? what?.message ?? what}`.replace(/\s+/g, " ").slice(0, 500);
  if (!text || broke.has(text) || broke.size > 20) return;
  broke.add(text);
  console.error(what);
  window.__TAURI__?.core.invoke("oops", { what: text }).catch(() => {});
}
addEventListener("error", (e) => { if (e.error || e.message) oops(e.error ?? `${e.message} ${e.filename}:${e.lineno}`); });
addEventListener("unhandledrejection", (e) => oops(e.reason));

/** what the page remembers under a name: only what can be read, and only if it is of the right kind */
function kept(name, or) {
  try {
    const it = JSON.parse(localStorage[name] ?? "null");
    return it !== null && typeof it === typeof or && Array.isArray(it) === Array.isArray(or) ? it : or;
  } catch { delete localStorage[name]; return or; }
}
/** is it there, and can it be read? Else the second copy counts, in a file of the launcher */
const whole_ = (name) => { try { const it = JSON.parse(localStorage[name]); return !!it && typeof it === "object" && !Array.isArray(it); } catch { return false; } };
/** the player's own switches over those of the start: one of a wrong kind stays as it was at the start, and the others count */
const fitting = (now, or) => ({ ...or, ...Object.fromEntries(Object.entries(now).filter(([k, v]) => or[k] === undefined || or[k] === null || (typeof v === typeof or[k] && Array.isArray(v) === Array.isArray(or[k])))) });
/** remembers a few things under their names. A page that may not remember anything still works, until it is closed */
function keepAll(all) {
  try { for (const [k, v] of Object.entries(all)) localStorage[k] = JSON.stringify(v); } catch (e) { oops(e); }
}
/** into the clipboard, and says so. macOS only lets a page copy right after a click: should it refuse, that is told too */
const copied = (text, says, how = (t) => tell(t)) => navigator.clipboard.writeText(text).then(() => how(says), (e) => { oops(e); how("That did not copy. Please press it once more."); });
/** the whole page did not come up: the one thing everybody came for still works */
function lifeboat() {
  const main = document.getElementById("main");
  if (!main || document.querySelector(".deck,.win,.on-way")) return;
  oops("the page did not come up");
  main.innerHTML = `<section class="win"><header><h1>something went wrong</h1></header><div class="panel hurt"><div class="empty"><h2>the launcher could not open its pages</h2><p>You can still play.</p><p class="soft" id="boat-says"></p></div></div>
    <div class="foot"><button class="btn green" data-boat="play">play</button><button class="btn blue" data-boat="again">try again</button><button class="btn gold" data-boat="report">problem report</button></div></section>`;
  const says = (t) => (document.getElementById("boat-says").textContent = t), rust = (what, args) => window.__TAURI__?.core.invoke(what, args) ?? Promise.reject("");
  main.onclick = async (e) => {
    const what = e.target.closest("[data-boat]")?.dataset.boat;
    if (what === "again") return location.reload();
    if (what === "play") { says("Starting Minecraft..."); rust("play", { extras: {} }).then(() => says("")).catch((w) => says(String(w))); }
    if (what === "report") rust("report", { about: { broke: [...broke] } }).then((n) => says(`${n} is in your Downloads folder.`)).catch((w) => says(String(w)));
  };
}
setTimeout(lifeboat, 12000);
