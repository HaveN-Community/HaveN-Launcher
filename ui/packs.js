// The settings' shader packs (shaders.rs): what is there, how heavy each one is for this Mac, and what the launcher does so that it still runs well.
// A pack that is too strong is never switched on without a word: the player reads what may happen, and decides.

const HEAVY = [["light", "high"], ["medium", "medium"], ["heavy", "medium"], ["too strong", "low"]];
let weighing = null;
const lookShaders = async () => { state.shaders = await ask("shaders").catch(() => ({ packs: [], holds: null, room: 0 })); if (state.page === "settings" && (state.find || state.part === "vibrant")) show("settings", true); };
const shaderOf = (folder) => state.shaders?.packs.find((p) => p.folder === folder);

/** the rows below those of vibrant visuals. One line for each pack, and one to add another */
function shaderRows() {
  const s = state.shaders;
  if (!s) { weighing ??= lookShaders().finally(() => (weighing = null)); return ""; }
  const word = (p) => `<span class="${HEAVY[p.strong][1]}">${HEAVY[p.strong][0]}</span>`;
  const size = (p) => (p.subs.length > 1 ? `<button class="code" data-shader="size" title="how fine its pictures are">${safe(small(p.subs.find((x) => x.id === p.sub)?.name ?? p.sub))}</button>` : "");
  const one = (p) => { const works = p.kind === "vibrant" && !p.only; return `<div class="row set pack-row" data-folder="${safe(p.folder)}" data-help="shaders" data-name="${safe(p.name.toLowerCase())}">${line_("sparkle", safe(p.name.toLowerCase()), works ? `${p.memory} mb of pictures` : p.only ? "only inside of a world" : p.kind === "old" ? "too old for minecraft now" : "needs a changed minecraft", `${works ? word(p) + size(p) : ""}<button class="code" data-shader="drop">remove</button>${works ? `<button data-shader="on" aria-pressed="${p.on}" aria-label="${safe(p.name.toLowerCase())}">${flip(p.on)}</button>` : ""}`)}</div>`; };
  const holds = s.holds ? `<div class="row set" data-folder="${safe(s.holds.folder)}" data-help="holds" data-name="what keeps them off">${line_("haze", "blocked by", "", `<span class="soft name">${safe(s.holds.name.toLowerCase())}</span> <button class="code" data-shader="free">switch it off</button>`)}</div>` : "";
  return `${holds}${s.packs.map(one).join("")}<button class="row set" data-shader="add" data-help="shaders" data-name="shader packs">${line_("layers", "add a shader", "for vibrant visuals", `<span class="value">pick a file</span>`)}</button>${s.packs.length ? `<p class="row soft note">works in your own worlds. a realm or server with its own packs leaves shaders out.</p>` : ""}`;
}
/** a pack this Mac has trouble with: what may happen, and the ways out of it */
function shaderWarning() {
  const { folder, sub } = state.warn, p = shaderOf(folder), now = p?.subs.find((x) => x.id === sub) ?? p;
  if (!p) return "";
  const lighter = p.subs.filter((x) => x.strong < now.strong).sort((a, b) => b.memory - a.memory)[0], far = now.strong === 3, mac = state.start?.mac.memory;
  const why = now.big ? "the pictures of its blocks are so fine that they hardly fit into minecraft." : `its pictures need ${now.memory} mb. a mac with ${mac} gb does well with up to ${state.shaders.room}.`;
  return empty(":sparkle", far ? "Too strong for your Mac" : "Heavy for your Mac", `${p.name}: ${why} ${far ? "The game can get very slow, or close by itself." : "It can stutter now and then. I would draw the picture smaller, so it runs better."}`,
    `<div class="ways">${lighter ? btn("green", `Take ${small(lighter.name)}`, `data-shader="lighter" data-sub="${safe(lighter.id)}"`) : ""}${btn(far ? "red" : "gold", "Switch it on anyway", 'data-shader="sure"')}${btn("blue", "Leave it off", 'data-shader="no"')}</div>`);
}

/** what helps a heavy pack: never more than the player has now, and the heavier it is the smaller the picture */
function lighten(strong) {
  const plan = wishes(state.start.plans.find((p) => p.id === "vibrant")), off = value(ROWS.graphics) !== 2, least = { fog: 0, mirror: 0, shadows: 0, lamps: 0, vclouds: 0, vfar: 8 };
  const size = state.ran?.vibrant && state.ran.next ? state.ran.next.vsize : plan.vsize, smaller = ROWS.vsize.list.filter((v) => v && v < size).at(-1) ?? 50;
  const all = off ? { ...plan, ...FAST(), sync: "balanced", vsize: size } : { graphics: 2 };
  if (strong >= 1) Object.assign(all, { preset: 2, vsize: strong >= 2 ? smaller : size });
  if (strong >= 2) Object.assign(all, { vsoft: 1, half: 1 }, least);
  if (!off) for (const k of ["vsize", ...Object.keys(least)]) if (k in all && value(ROWS[k])) all[k] = Math.min(all[k], value(ROWS[k]));
  return has(all);
}
async function turnShader(p, on, sub = p.sub, sure = false) {
  const now = p.subs.find((x) => x.id === sub) ?? p;
  if (on && now.strong >= 2 && !sure) { state.warn = { folder: p.folder, sub }; Object.assign(state, { part: "vibrant", find: "" }); show("settings"); return; }
  state.warn = null;
  const went = await ask("shader_on", { folder: p.folder, on, sub: on ? sub : null }).then(() => true).catch((e) => void tell(String(e)));
  if (went && on) {
    const all = lighten(now.strong);
    Object.keys(all).forEach((id) => delete state.draft[id]);
    put(all, true);
    tell(now.strong >= 2 ? `${p.name} is on. Minecraft draws a smaller picture now, so it runs better.` : `${p.name} is on. You see it in your own worlds.`);
  } else if (went) tell(`${p.name} is off.`);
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
  if (what === "free") return ask("shader_on", { folder: state.shaders.holds.folder, on: false, sub: null }).then(lookShaders).catch(oops);
  if (what === "no") { state.warn = null; return show("settings", true); }
  if (!p) return;
  if (what === "on") return turnShader(p, !p.on);
  if (what === "sure") return turnShader(p, true, state.warn.sub, true);
  if (what === "lighter") return turnShader(p, true, b.dataset.sub, true);
  if (what === "size") {
    const next = p.subs[(p.subs.findIndex((x) => x.id === p.sub) + 1) % p.subs.length];
    if (p.on) return turnShader(p, true, next.id);
    Object.assign(p, { sub: next.id, memory: next.memory, strong: next.strong, big: next.big });
    return show("settings", true);
  }
  if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
  await ask("shader_drop", { folder: p.folder }).then(() => tell(`${p.name} is out of Minecraft. It lies with your replaced packs.`)).catch(oops);
  await lookShaders();
}
