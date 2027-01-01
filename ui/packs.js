// The settings' shader packs (shaders.rs): what is there, how heavy each one is for this Mac, and what the launcher does so that it still runs well.
// A pack that is too strong is never switched on without a word: the player reads what may happen, and decides.

const HEAVY = [["light", "high"], ["medium", "medium"], ["heavy", "medium"], ["too strong", "low"]];
let weighing = null;
const lookShaders = async () => { state.shaders = await ask("shaders").catch(() => ({ packs: [], holds: null, room: 0 })); if (state.page === "settings" && (state.find || state.part === "vibrant")) show("settings", true); };
const shaderOf = (folder) => state.shaders?.packs.find((p) => p.folder === folder);

/** the last game with this pack and this version of it (ran.rs). 0 smooth, 1 it stood still often, 2 too few frames */
const packRan = (p) => state.ran?.packs?.[`${p.id}/${p.sub ?? ""}`];
const went = (r) => (r.fps < 45 || r.low < 25 ? 2 : r.stops >= 10 || r.freezes >= 4 ? 1 : 0);

/** the rows below those of vibrant visuals. One line for each pack, and one to add another */
function shaderRows() {
  const s = state.shaders;
  if (!s) { weighing ??= lookShaders().finally(() => (weighing = null)); return ""; }
  // (a game with the pack counts more than what its files look like)
  const word = (p) => { if (p.faults) return `<button class="code low" data-shader="mend" title="pictures are missing in this pack">${p.faults} faults: mend</button>`;
    const r = packRan(p), how = r && went(r); return r ? `<span class="${["high", "medium", "low"][how]}">${["smooth", "stutters", "slow"][how]}, ${r.fps} fps</span>` : `<span class="${HEAVY[p.strong][1]}">${p.strong < 3 ? "looks " : ""}${HEAVY[p.strong][0]}</span>`; };
  const size = (p) => (p.subs.length > 1 ? `<button class="code" data-shader="size" title="how fine its pictures are">${safe(small(p.subs.find((x) => x.id === p.sub)?.name ?? p.sub))}</button>` : "");
  const switch_ = (p) => `<button data-shader="on" aria-pressed="${p.on}" aria-label="${safe(p.name.toLowerCase())}">${flip(p.on)}</button>`;
  const face = (p) => (p.icon ? `<span class="slot pack"><img src="${p.icon}" alt=""></span>` : `<span class="slot pack">${icon("sparkle")}</span>`);
  // (names of packs and of their versions can be long: each has a line of its own, and gives way before anything is covered)
  const one = (p) => { const works = p.kind === "vibrant" && !p.only, name = safe(p.name.toLowerCase()); return `<div class="row set pack-row" data-folder="${safe(p.folder)}" data-help="shaders" data-name="${name}">${face(p)}<span class="what"><span class="name" title="${name}">${name}</span><span class="facts">${works ? word(p) + size(p) : `<span class="soft">${p.only ? "only inside of a world" : p.kind === "old" ? "too old for minecraft now" : "needs a changed minecraft"}</span>`}<button class="code" data-shader="drop">remove</button></span></span><span class="end">${works ? switch_(p) : ""}</span></div>`; };
  // (what keeps vibrant visuals off stands first, like a pack, with the ways out of it)
  const holds = s.holds ? `<div class="row set pack-row" data-folder="${safe(s.holds.folder)}" data-help="holds" data-name="what keeps them off"><span class="slot pack">${icon("haze")}</span><span class="what"><span class="name">${safe(s.holds.name.toLowerCase())}</span><span class="facts"><span class="medium">keeps vibrant visuals off</span>${s.holds.ours ? `<button class="code" data-shader="newone">get the new one</button>` : ""}<button class="code" data-shader="free">switch it off</button></span></span><span class="end"></span></div>` : "";
  return `${holds}${s.packs.map(one).join("")}<button class="row set" data-shader="add" data-help="shaders" data-name="shader packs">${line_("layers", "add a shader", "for vibrant visuals", `<span class="value">pick a file</span>`)}</button>${s.packs.some((p) => p.on) && value(ROWS.graphics) !== 2 ? `<p class="row soft note">you see your shader when vibrant visuals are on.</p>` : ""}${s.packs.length ? `<p class="row soft note">works in your own worlds. a realm or server with its own packs leaves shaders out.</p>` : ""}`;
}
/** a pack this Mac has trouble with: what may happen, and the ways out of it */
function shaderWarning() {
  const { folder, sub } = state.warn, p = shaderOf(folder), now = p?.subs.find((x) => x.id === sub) ?? p;
  if (!p) return "";
  if (state.warn.faults) return empty(":sparkle", "Pictures are missing", `${p.name} does not have ${now.faults} pictures that it needs. Those blocks can look broken in your world. I can mend it: then they look as they do without a shader.`,
    `<div class="ways">${btn("green", "Mend it", 'data-shader="mend"')}${btn("gold", "Switch it on anyway", 'data-shader="sure"')}${btn("blue", "Leave it off", 'data-shader="no"')}</div>`);
  const lighter = p.subs.filter((x) => x.strong < now.strong).sort((a, b) => b.memory - a.memory)[0], far = now.strong === 3, mac = state.start?.mac.memory;
  const why = now.big ? "the pictures of its blocks are so fine that they hardly fit into minecraft." : `its pictures need ${now.memory} mb. a mac with ${mac} gb does well with up to ${state.shaders.room}.`;
  return empty(":sparkle", far ? "Too strong for your Mac" : "Heavy for your Mac", `${p.name}: ${why} ${far ? "The game can get very slow, or close by itself." : "It can stutter now and then. I would draw the picture smaller, so it runs better."}`,
    `<div class="ways">${lighter ? btn("green", `Take ${small(lighter.name)}`, `data-shader="lighter" data-sub="${safe(lighter.id)}"`) : ""}${btn(far ? "red" : "gold", "Switch it on anyway", 'data-shader="sure"')}${btn("blue", "Leave it off", 'data-shader="no"')}</div>`);
}

/** what helps a heavy pack: never more than the player has now (or is about to get), and the heavier it is the smaller the picture. Whether vibrant visuals are on is never changed here */
function lighten(strong, now = null) {
  const have = (k) => now?.[k] ?? value(ROWS[k]), least = { fog: 0, mirror: 0, shadows: 0, lamps: 0, vclouds: 0, vfar: 8 }, all = {};
  const size = now?.vsize ?? (state.ran?.vibrant && state.ran.next ? state.ran.next.vsize : wishes(state.start.plans.find((p) => p.id === "vibrant")).vsize), smaller = ROWS.vsize.list.filter((v) => v && v < size).at(-1) ?? 50;
  if (strong >= 1) Object.assign(all, { preset: 2, vsize: strong >= 2 ? smaller : size });
  if (strong >= 2) Object.assign(all, { vsoft: 1, half: 1 }, least);
  for (const k of ["vsize", ...Object.keys(least)]) if (k in all && have(k)) all[k] = Math.min(all[k], have(k));
  return has(all);
}
/** how strong the pack is that is on: by its files, or by the last game with it */
function shaderOn() {
  const p = state.shaders?.packs.find((x) => x.on), r = p && packRan(p);
  return !p ? 0 : r && went(r) ? Math.max(2, p.strong) : p.strong;
}
async function turnShader(p, on, sub = p.sub, sure = 0) {
  const now = p.subs.find((x) => x.id === sub) ?? p;
  const faults = on && now.faults > 0 && sure < 1;
  if (faults || (on && now.strong >= 2 && sure < 2)) { state.warn = { folder: p.folder, sub, faults }; Object.assign(state, { part: "vibrant", find: "" }); show("settings"); return; }
  state.warn = null;
  const done = await ask("shader_on", { folder: p.folder, on, sub: on ? sub : null }).then(() => true).catch((e) => void tell(String(e)));
  if (done && on) {
    // (a pack and vibrant visuals are two switches: without them it waits, and change("vibrant") makes it lighter then)
    const seen_ = value(ROWS.graphics) === 2;
    if (seen_) {
      const r = packRan({ ...p, sub }), all = lighten(r && went(r) ? Math.max(2, now.strong) : now.strong);
      Object.keys(all).forEach((id) => delete state.draft[id]);
      put(all, true);
    }
    tell(!seen_ ? `${p.name} is on. You see it when vibrant visuals are on too.` : now.strong >= 2 ? `${p.name} is on. Minecraft draws a smaller picture now, so it runs better.` : `${p.name} is on. You see it in your own worlds.`);
  } else if (done) tell(`${p.name} is off.`);
  await lookShaders();
  show(state.page, true);
}
/** a file with a shader pack in it. False: it is something else */
async function bringShader(file) {
  const came = await ask("shader_add", { file });
  if (!came) return false;
  if (!came.length) return true;
  await lookShaders();
  Object.assign(state, { part: "vibrant", find: "" });
  show("settings");
  const p = shaderOf(came[0]);
  if (p) await turnShader(p, true);
  return true;
}
async function onShader(b) {
  const what = b.dataset.shader, p = shaderOf(b.closest("[data-folder]")?.dataset.folder ?? state.warn?.folder), oops = (e) => void tell(String(e));
  if (what === "add") return bringShader(null).then((ours) => ours || tell("There is no shader pack in this file. Drop other packs on this window.")).catch(oops);
  if (what === "free") return ask("pack_off", { id: state.shaders.holds.id }).then(() => lookVanilla()).then(lookShaders).catch(oops);
  if (what === "newone") return getVanilla().then(lookShaders);
  if (what === "no") { state.warn = null; return show("settings", true); }
  if (!p) return;
  if (what === "on") return turnShader(p, !p.on);
  if (what === "sure") return turnShader(p, true, state.warn.sub, state.warn.faults ? 1 : 2);
  if (what === "lighter") return turnShader(p, true, b.dataset.sub, 2);
  if (what === "mend") {
    const sub = state.warn?.sub ?? p.sub, asked = !!state.warn || p.on;
    const n = await ask("shader_mend", { folder: p.folder, sub }).catch(oops);
    if (!n) return;
    state.warn = null;
    await lookShaders();
    tell(`${p.name} is mended. Those ${n} pictures are Minecraft's own again.`);
    const now = shaderOf(p.folder);
    return asked && now ? turnShader(now, true, sub) : show("settings", true);
  }
  if (what === "size") {
    const next = p.subs[(p.subs.findIndex((x) => x.id === p.sub) + 1) % p.subs.length];
    if (p.on) return turnShader(p, true, next.id);
    Object.assign(p, { sub: next.id, memory: next.memory, strong: next.strong, big: next.big, faults: next.faults });
    return show("settings", true);
  }
  if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
  await ask("shader_drop", { folder: p.folder }).then(() => tell(`${p.name} is out of Minecraft. It lies with your replaced packs.`)).catch(oops);
  await lookShaders();
}
