// The settings' benchmark part: what a minute of play measured (bench.rs), in words a player understands, and beside it the runs from before.
// Everything here is only shown. The numbers come from the launcher, which writes down what the game's own engine tells each second.

const lookBench = async () => { state.bench = await ask("bench").catch(() => ({ runs: [], starts: [], last: null })); if (state.page === "settings" && state.part === "benchmark" && !state.find) show("settings", true); };
/** what a benchmark remembers about the settings, by the names of their rows */
const NOTED = ["graphics", "distance", "rate", "vsync", "sync", "scale", "sharp", "edges", "vsize", "vfar", "shadows", "fog", "mirror", "lamps", "vclouds", "half", "own", "fex", "draw", "quick"];
const noteDown = () => Object.fromEntries([...NOTED.map((id) => [id, value(ROWS[id])])].filter(([, v]) => v !== undefined && v !== null));

const LOOK = ["simple", "fancy", "vibrant"];
/** what it ran with, in a few words */
function ranWith(w = {}) {
  const far = w.graphics === 2 && w.vfar ? w.vfar : w.distance ? Math.round(w.distance / 16) : null;
  return [LOOK[w.graphics], far && `${far} chunks`, w.graphics === 2 && w.vsize && w.vsize < 100 && `drawn at ${w.vsize}%`, w.scale && w.scale !== "off" && `boost x${w.scale}`, w.rate ? `limit ${w.rate}` : w.vsync === false && "no limit", w.vsync ? "vsync" : w.vsync === false && "no vsync", w.fex && "fex", w.pack && small(w.pack)].filter(Boolean).join(", ");
}
/** what is not the same in two runs, by its name */
const differs = (a = {}, b = {}) => [...NOTED, "pack"].filter((id) => (a[id] ?? null) !== (b[id] ?? null) && !(a[id] === undefined || b[id] === undefined) && !(id === "sync" && a.vsync === false && b.vsync === false)).map((id) => (id === "pack" ? "shader pack" : called(ROWS[id])));
/** as many as the screen or the player's own limit lets through */
const wanted = (r) => Math.min(r.with?.rate || hz(), hz());
/** one word for a run, and its colour */
function verdict(r) {
  const goal = wanted(r);
  return r.fps >= goal * 0.93 && r.low >= goal * 0.8 && r.over100 <= 1 ? ["very smooth", "high"] : r.fps >= goal * 0.93 && r.low >= goal * 0.55 ? ["smooth, with short stops", "high"] : r.fps >= Math.min(40, goal * 0.8) ? ["it is ok", "medium"] : ["it is slow", "low"];
}
/** the one thing that is worth a try next. The first that is true counts */
function advice(r) {
  const w = r.with ?? {}, goal = wanted(r), late = r.fps < goal * 0.93;
  if (r.heat >= 2) return "your mac got hot, and a hot mac slows down. set a limit of frames, or switch on keep my mac cool.";
  if (r.tight) return "the memory got full while you played. close other apps, that helps the most.";
  if (r.saving && late) return "your mac saves power right now. plug it in and run it once more.";
  if (late && r.chip >= 88) return w.graphics === 2 ? (w.pack ? "the graphics chip is full. try it without the shader pack, or with a smaller drawing size." : "the graphics chip is full. try a smaller drawing size.") : w.sharp ? "the graphics chip is full. switch full retina picture off." : "the graphics chip is full. try the speed boost.";
  if (r.over100 >= 4) return "it stopped now and then, mostly to load the world. try fewer chunks of view distance.";
  if (late) return "the graphics chip has time left, so the game's own work takes long. try fewer chunks of view distance.";
  if (w.vsync === false && r.fps > hz() * 1.2) return `your screen shows ${hz()} pictures a second, and it drew ${r.fps}. with vsync it runs just as smooth and stays cooler.`;
  return w.graphics < 2 && state.start?.mac.best === "high" ? "it runs so well that you can try prettier graphics." : "nothing to do. it runs as well as your screen can show it.";
}
/** two runs beside each other. Less than 5 percent is only chance: two runs with the same settings differ as much */
function beside(r, before) {
  if (!before) return "";
  const by = r.fps - before.fps, same = Math.abs(by) < Math.max(3, before.fps * 0.05), what = differs(before.with, r.with);
  const why = what.length === 0 ? "with the same settings" : what.length <= 2 ? `after you changed ${what.join(" and ")}` : `after ${what.length} changes. change only one at a time, then you know which one it was`;
  return same ? `as fast as the run before, ${why}.` : `<b class="${by > 0 ? "high" : "low"}">${Math.abs(by)} fps ${by > 0 ? "more" : "less"}</b> than the run before, ${why}.`;
}
/** the frames of each second, one bar beside the other. The line is what the screen shows */
function bars(r) {
  const all = r.graph ?? [], top = Math.max(...all, hz()) * 1.08, w = 100 / all.length;
  return all.length < 2 ? "" : `<div class="bars" data-bars="${all.join()}"><svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label="frames of each second">${all.map((v, k) => `<rect x="${(k * w).toFixed(3)}" y="${(100 - (100 * v) / top).toFixed(2)}" width="${(w * 0.78).toFixed(3)}" height="${((100 * v) / top).toFixed(2)}"/>`).join("")}</svg><i style="bottom:${((100 * hz()) / top).toFixed(2)}%"><span>${hz()}</span></i></div>`;
}
const when = (r) => ago(r.when * 1000);
const fact = (art, name, note, told) => `<div class="row set">${line_(art, name, note, `<span class="value">${told}</span>`)}</div>`;
const seconds_ = (ms) => (ms >= 1000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.round(ms)} ms`);

/** the part of the settings, over its few rows */
function benchPart() {
  const b = state.bench;
  if (!b) { lookBench(); return looking("Looking for your benchmarks..."); }
  const runs = [...b.runs].reverse(), k = Math.min(state.run, Math.max(0, runs.length - 1)), r = runs[k];
  if (!r) return empty(":chart", "No benchmark yet", `Play, go into a world and press control, option and B. Walk around for ${state.mine.bench < 60 ? "half a minute" : state.mine.bench > 60 ? "two minutes" : "a minute"}. Then you see here how well it ran.`, "", "low") + started(b.starts);
  const [word, good] = verdict(r), big = (n, name, hue = "") => `<span><b class="${hue}">${n}</b>${name}</span>`;
  return `<div class="bench"><div class="nums">${big(r.fps, "fps", good)}${big(r.low, "fps when slow", r.low >= wanted(r) * 0.8 ? "high" : r.low >= 30 ? "medium" : "low")}${big(seconds_(r.worst), "longest stop", r.worst < 100 ? "high" : r.worst < 500 ? "medium" : "low")}</div>
    ${bars(r)}<p><b class="${good}">${word}.</b> <span id="bar-says">${advice(r)}</span></p>${beside(r, runs[k + 1]) ? `<p class="soft">${beside(r, runs[k + 1])}</p>` : ""}<p class="soft">${when(r)}: ${safe(ranWith(r.with))}</p></div>
    ${group("what it measured", [
      fact("glass", "short stops", "over 0.1 seconds", r.over100 || "none"), fact("cold", "freezes", "over half a second", r.over500 || "none"),
      r.mouse || r.keys ? fact("pencil", "mouse and keys", "until they count", [r.mouse && `${r.mouse} ms`, r.keys && `${r.keys} ms`].filter(Boolean).join(", ")) : "",
      r.delay ? fact("screen", "picture", "until the screen shows it", `${r.delay} ms`) : "", r.chip !== null ? fact("chip", "graphics chip", "how busy it was", `${r.chip}%`) : "",
      r.memory ? fact("layers", "game's memory", "usual, and the most", `${r.memory.toFixed(1)}, ${r.most.toFixed(1)} gb`) : "", r.own ? fact("castle", "this launcher", "its own memory", `${Math.max(1, Math.round(r.own * 1024))} mb`) : "",
      fact("sun", "heat", "how warm your mac got", ["cool", "warm", "hot", "too hot"][r.heat] ?? "cool")].join(""))}
    ${runs.length > 1 ? group("your benchmarks", runs.map((x, n) => `<button class="row set" data-run="${n}" ${n === k ? 'aria-current="true"' : ""}>${icon("chart")}<span>${when(x)}</span><span class="soft">${safe(ranWith(x.with))}</span><span class="end"><span class="value">${x.fps} fps</span></span></button>`).join("")) : ""}${started(b.starts)}`;
}
/** how long the last start took, step by step */
const STAGES = [["program", "minecraft opens"], ["picture", "its first picture"], ["menu", "its menu"], ["world", "the world opens"], ["inside", "you are in the world"]];
function started(all = []) {
  const s = all.at(-1), there = s ? STAGES.filter(([id]) => typeof s[id] === "number") : [];
  return there.length ? group("from play to the world", there.map(([id, name]) => fact(id === "inside" ? "person" : id === "world" ? "cube" : id === "menu" ? "list" : id === "picture" ? "film" : "reload", name, "", `${s[id].toFixed(1)} s`)).join("")) : "";
}
/** the runs as a few lines, to paste for somebody who helps */
async function copyBench() {
  const runs = [...(state.bench?.runs ?? [])].reverse(), m = state.start?.mac, r = runs[Math.min(state.run, runs.length - 1)];
  if (!r) return tell("There is no benchmark yet.");
  await navigator.clipboard.writeText([`HaveN Launcher ${state.start.version}, benchmark of ${Math.round(r.seconds)} seconds`, `${m.chip}, ${m.memory} GB, ${hz()} Hz`, `${r.fps} fps, ${r.low} fps when slow, longest stop ${seconds_(r.worst)}, ${r.over100} short stops, ${r.over500} freezes`, ranWith(r.with)].join("\n"));
  tell("Copied! You can paste it into a message.");
}
async function dropBench(b) {
  if (!b.dataset.sure) { b.dataset.sure = 1; return void tell("Press it once more, and all benchmarks are forgotten."); }
  state.bench.runs = await ask("bench_drop", { when: null }).catch(() => state.bench.runs);
  state.run = 0;
  show("settings", true);
}
/** the second under the mouse says its number, in the place of the advice */
document.addEventListener("pointermove", (e) => {
  const box = e.target.closest?.(".bars"), says = $("bar-says");
  if (!says) return;
  says.dataset.was ??= says.innerHTML;
  if (!box) { if (says.innerHTML !== says.dataset.was) says.innerHTML = says.dataset.was; return; }
  const all = box.dataset.bars.split(","), at = box.getBoundingClientRect(), k = Math.max(0, Math.min(all.length - 1, Math.floor(((e.clientX - at.left) / at.width) * all.length)));
  says.textContent = `second ${k + 1}: ${all[k]} fps`;
});
