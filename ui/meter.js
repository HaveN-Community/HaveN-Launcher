// The debug display: a small window over the game. Once a second the Rust side (meter.rs) sends what it saw.
const TOP = 50, GOOD = 17.5, FAIR = 34; // ms on the graph; a frame for 60 and for 30 fps, with a little air
const gb = (bytes) => (bytes / 2 ** 30).toFixed(1);
const cores = (percent) => `${(percent / 100).toFixed(1)} cores`;
const HEAT = ["cool", "warm", "hot", "too hot"];

/** one word for how it runs, by the time between frames */
const word = (m) => (m.fps === undefined ? null : m.mean <= GOOD ? ["good", "smooth"] : m.mean <= FAIR ? ["fair", "ok"] : ["bad", "slow"]);
/** what holds the game back, in plain words. The first that is true counts */
function why(m) {
  if (!m.running) return "press play to see how minecraft runs.";
  if (m.calm) return "you are in another app, so minecraft runs slower to make room.";
  if (m.fps === undefined) return "frames show here after the next time you press play here.";
  if (m.heat >= 2) return "your mac is hot and slows down. fewer frames a second help.";
  if (m.pressure >= 4 || (m.pressure >= 2 && m.swap > m.ram * 0.35)) return "the memory is full. close other apps, that helps the most.";
  if (m.gpu >= 90) return "the graphics chip is full. try a smaller drawing size.";
  if (m.mean > GOOD && m.cpu >= 95) return "the game waits for its own work. see fewer chunks.";
  if (m.mean > GOOD && m.held >= m.mean * 0.7) return "it waits for your frame limit or your screen. nothing is wrong.";
  if (m.worst > 60) return "it stops for a moment now and then. that is often loading.";
  return m.mean > GOOD ? "nothing is full. it may be the game itself." : "all good.";
}
const rows = (m, slowest) => [
  ["slowest", "slowest frame", slowest ? `${Math.round(slowest)} ms` : "-"],
  ["picture", "picture", m.size ? `${m.size[0]} x ${m.size[1]}` : "-"],
  ["chip", "graphics chip", m.gpu === null || m.gpu === undefined ? "-" : `${m.gpu}%`],
  ["work", "game's work", m.running ? cores(m.cpu) : "-"],
  ["helper", "wine helper", m.server === null || m.server === undefined ? "-" : cores(m.server)],
  ["memory", "game's memory", m.running ? `${gb(m.memory)} of ${Math.round(m.ram / 2 ** 30)} gb` : "-"],
  ["disk", "on the disk", `${gb(m.swap)} gb`],
  ["heat", "heat", `${HEAT[m.heat] ?? "-"}${m.saving ? ", saving power" : ""}`],
];
const MUCH = ["fps", "graph", "all"];
/** a gradient letter by letter: each one is a plain colour, so nothing can swallow it in a window that is never in front */
const letters = (text, inks) => [...text].map((c, k, all) => {
  const at = (k / Math.max(1, all.length - 1)) * (inks.length - 1), n = Math.min(inks.length - 2, Math.floor(at)), rgb = (h) => [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16));
  const [a, b] = [rgb(inks[n]), rgb(inks[n + 1])];
  return `<span style="color:rgb(${a.map((v, i) => Math.round(v + (b[i] - v) * (at - n))).join(",")})">${safe(c)}</span>`;
}).join("");

if (typeof module !== "undefined") module.exports = { why, word, rows };
else {
  const $ = (id) => document.getElementById(id), past = [];
  let look = { much: "all", big: 100, solid: 100, out: [] }, last = null, fits = "";
  const draw = () => {
    if (look.much === "fps") return;
    const c = $("graph").getContext("2d"), H = 102, y = (ms) => Math.round(H - 3 - (Math.min(ms, TOP) / TOP) * (H - 6));
    c.fillStyle = "#121317"; c.fillRect(0, 0, 306, H);
    past.forEach((f, i) => {
      const x = 306 - (past.length - i) * 6;
      if (!f) return;
      c.fillStyle = "#4a9fe0"; c.fillRect(x, y(f.mean), 4, H - 3 - y(f.mean));
      c.fillStyle = "#c98500"; c.fillRect(x, y(f.worst), 4, 3);
    });
    c.font = "16px HaveN"; c.textBaseline = "bottom";
    for (const [ms, name] of [[16.7, "60 fps"], [33.3, "30 fps"]]) {
      c.fillStyle = "rgba(255,255,255,.35)"; for (let x = 0; x < 306; x += 9) c.fillRect(x, y(ms), 5, 1);
      c.fillStyle = "#0b0c0f"; c.fillText(name, 4, y(ms) + 1); c.fillStyle = "#d5d8e0"; c.fillText(name, 2, y(ms) - 1);
    }
  };
  const show = () => {
    const m = last ?? {}, w = word(m), out = new Set(look.out), all = rows(m, Math.max(0, ...past.filter(Boolean).map((f) => f.worst))).filter(([id]) => !out.has(id));
    $("all").dataset.much = look.much;
    $("fps").textContent = m.fps ?? "-";
    $("fps").className = look.much === "fps" && w ? w[0] : "";
    $("word").innerHTML = w ? `<span class="${w[0]}">${w[1]}</span><br><span class="soft">${m.mean} ms</span>` : "";
    if (last) $("rows").innerHTML = all.map(([, a, b]) => `<dt class="soft">${a}</dt><dd>${safe(b)}</dd>`).join("");
    $("why").textContent = last ? why(m) : "";
    $("why").hidden = out.has("tip");
    $("less").disabled = look.much === MUCH[0];
    $("more").disabled = look.much === MUCH.at(-1);
    draw();
    // (the window is as big as what is in it)
    const r = $("all"), now = [r.offsetWidth, r.offsetHeight];
    if (last && String(now) !== fits) { fits = String(now); ask("meter_fits", { wide: now[0], high: now[1] }); }
  };
  const take = (m) => {
    last = m;
    past.push(m.fps === undefined ? null : { mean: m.mean, worst: m.worst });
    if (past.length > 51) past.shift();
    show();
  };
  const other = (by) => ask("meter_look", { change: { much: MUCH[MUCH.indexOf(look.much) + by] } }).then((l) => { look = l; show(); });
  (async () => {
    Object.assign(LOOKS, await (await fetch("content/colours.json")).json());
    $("mark").innerHTML = letters("HaveN clash", LOOKS.brand);
    $("less").innerHTML = sign("up");
    $("more").innerHTML = sign("down");
    await document.fonts.load("16px HaveN");
    look = await ask("meter_look", { change: null });
    hear("look", (l) => { look = l; show(); });
    hear("meter", take);
    $("off").onclick = () => ask("meter_off");
    $("less").onclick = () => other(-1);
    $("more").onclick = () => other(1);
    document.body.onmousedown = (e) => { if (inApp && e.button === 0 && !e.target.closest("button")) window.__TAURI__.window.getCurrentWindow().startDragging(); };
    // (in a browser: made-up seconds, to look at it)
    if (!inApp) { let n = 0; const one = () => { const slow = n++ % 17 > 13; take({ running: true, fps: slow ? 41 : 59, mean: slow ? 24.4 : 16.9, worst: slow ? 48.2 : 19 + (n * 7) % 13, wait: 0.2, held: 3, cpu: 86, server: 44, gpu: slow ? 93 : 71, memory: 3.4 * 2 ** 30, ram: 8 * 2 ** 30, swap: 1.2 * 2 ** 30, pressure: 1, size: [1637, 874], heat: 0, saving: false }); }; for (let i = 0; i < 50; i++) one(); setInterval(one, 1000); }
  })();
}
