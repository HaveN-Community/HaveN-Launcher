// What a launcher is needed for besides playing: copies of one's worlds, the pictures one took, room on the disk, its own new version, and help when
// something went wrong. The pages are drawn as all others (app.js, which puts these beside its own).

// ------------------------------------------------------------------ a world's own page, beside the list of worlds: its copies, a file, its folder
const theWorld = () => state.worlds?.find((w) => w.id === state.open);
async function openWorld(id) {
  state.open = state.open === id ? null : id;
  state.world = null;
  show("worlds", true);
  if (!state.open) return;
  const told = await ask("world", { id }).catch((e) => ({ id, copies: [], failed: String(e) }));
  if (state.open === id) { state.world = told; show("worlds", true); }
}
const inMB = (n) => (n >= 1e10 ? `${Math.round(n / 1e9)} GB` : n >= 1e9 ? `${(n / 1e9).toFixed(1)} GB` : `${Math.max(1, Math.round(n / 1e6))} MB`);
const day = (at) => new Date(at * 1000).toLocaleDateString("en", { day: "numeric", month: "short" });
function aboutWorld(w) {
  const t = state.world, copies = t?.copies ?? [];
  const copy = (c) => `<div class="row"><span class="what"><span>${ago(c.at * 1000)}</span><span class="soft">${c.hand ? "by you" : "by itself"}</span></span><span class="end acts">${btn("blue", "Bring back", `data-world-do="back" data-copy="${safe(c.id)}"`)}<button class="btn small" data-world-do="drop" data-copy="${safe(c.id)}" aria-label="throw this copy away">${sign("no")}</button></span></div>`;
  if (w.other) return `<section class="panel one"><h2 class="name">${safe(w.name.toLowerCase())}</h2><p class="soft">another account on this mac made this world. it shows up in the game only for that one.</p><p class="soft">bring it over, and you have a copy of it in your own worlds. the first one stays where it is.</p><div class="fill list"></div>
    <div class="foot">${btn("green", "Bring it over", 'data-world-do="over"')}</div><div class="foot">${btn("blue", "Show its folder", 'data-world-do="show"')}${btn("", "Close", `data-world="${safe(w.id)}"`)}</div></section>`;
  const list = !t ? `<div class="row soft">looking for its copies...</div>` : t.failed ? `<div class="row">${words(t.failed)}</div>` : copies.map(copy).join("") || `<div class="row soft">no copies yet.</div>`;
  return `<section class="panel one"><h2 class="name">${safe(w.name.toLowerCase())}</h2><p class="soft">${w.gone ? "you threw this world away in minecraft. its copies are still here." : `${["survival", "creative", "adventure"][w.mode] ?? "survival"}${t?.size ? `, ${inMB(t.size)}` : ""}. ${state.mine.copies ? "it is copied each time you close minecraft." : "copies are switched off in the settings."}`}</p>
    <div class="row top"><span>copies</span><span class="end">${t ? copies.length : ""}</span></div><div class="fill list">${list}</div>
    <p class="soft low-line">a copy comes back as a new world. nothing is written over.</p>
    <div class="foot">${w.gone ? "" : btn("green", "Copy it now", 'data-world-do="copy"') + btn("gold", "Save as a file", 'data-world-do="file"')}</div><div class="foot">${btn("blue", "Show its folder", 'data-world-do="show"')}${btn("", "Close", `data-world="${safe(w.id)}"`)}</div></section>`;
}
async function worldDo(b) {
  const w = theWorld(), what = b.dataset.worldDo, copy = b.dataset.copy ?? null;
  if (!w) return;
  if (what === "drop" && !b.dataset.sure) { b.dataset.sure = 1; b.classList.add("red"); return tell("Press it again to put this copy into the Trash."); }
  if (what === "file") tell("Writing the file...");
  const c = state.world?.copies?.find((x) => x.id === copy), name = await ask("world_do", { id: w.id, what, copy, day: c ? day(c.at) : null }).catch((e) => void tell(String(e)));
  if (name === undefined || name === null) return;
  const says = { copy: name ? "A copy is made. It stays until you throw it away." : "Nothing changed since the last copy, so that one is still good.", back: `${name} is in your worlds now.`, over: `${name} is in your worlds now.`, file: `${name} is in your Downloads.`, drop: "The copy is in your Trash." }[what];
  if (says) tell(says);
  if (what === "show") return;
  await look_up();
  state.world = await ask("world", { id: w.id }).catch(() => state.world);
  if (state.open && !theWorld()) state.open = null;
  show("worlds", true);
}
/** a world or a pack from a file: dropped on the window, or picked. Makers get packs into the folder they work in */
const isPicture = (file) => /\.(png|jpe?g)$/i.test(file);
async function bring(file) {
  // (Minecraft writes its list of packs when it closes: what came in meanwhile would be lost)
  if (state.game && !(state.mine.dev && file)) return void tell("Close Minecraft first. Then I take your pack.");
  if (state.brings) return void tell("One moment, I am still busy with the other one.");
  file ??= await ask("pack_pick").catch((e) => void tell(String(e)));
  if (!file) return;
  if (isPicture(file)) return bringPicture(file, null).catch((e) => void tell(String(e)));
  const makers = state.mine.dev && state.page === "dev";
  state.brings = { name: fileName(file), percent: null };
  if (!makers) show("packs", state.page === "packs");
  try { await bringOne(file); } finally {
    state.brings = null;
    if (!makers) { state.shaders = null; await lookPacks(); if (state.page === "packs") show("packs", true); }
  }
}
async function bringOne(file) {
  // (our own pack for Minecraft's menus goes straight in, and is on)
  if (file && /\.(mcpack|mcaddon|zip)$/i.test(file) && (await ask("vanilla_file", { file }).catch((e) => void tell(String(e))))) {
    tell("The HaveN Resource Pack is in and on. You see it from your next start.");
    return lookVanilla();
  }
  const oops = (e) => void tell(String(e));
  // (a texture pack of Minecraft Java is made over, whoever brings it)
  if (!/\.(mcworld|mctemplate|mcaddon|json|png|jpe?g)$/i.test(file)) { const java = await bringJava(file).catch((e) => { oops(e); return true; }); if (java) return; }
  // (a shader pack is told apart, weighed, and switched on. Makers get every pack into the folder they work in)
  if (file && !state.mine.dev && /\.(mcpack|mcaddon|zip)$/i.test(file)) { const ours = await bringShader(file).catch((e) => { oops(e); return true; }); if (ours) return; }
  const names = await ask("bring_in", { file, dev: state.mine.dev }).catch((e) => void tell(String(e)));
  if (!names?.length) return;
  tell(`${names.join(" and ")} ${names.length > 1 ? "are" : "is"} in Minecraft now.`);
  if (state.page === "wardrobe") return lookWardrobe();
  await (state.mine.dev && state.page === "dev" ? look() : look_up());
}

// ------------------------------------------------------------------ the pictures the player took in the game
const shots = new Map();
async function lookPhotos() {
  state.photos = await ask("photos").catch(() => []);
  if (state.page !== "photos") return;
  show("photos", true);
}
/** the small ones come one after the other, from where one looks on: macOS makes each of them once, and that takes a moment */
let filling = false;
async function fillPhotos() {
  if (filling) return;
  filling = true;
  const seen = (img) => { const r = img.getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight * 1.5; };
  for (let next; state.page === "photos" && (next = [...document.querySelectorAll("img[data-shot]:not([src])")].find(seen)); ) {
    const id = next.dataset.shot, src = shots.get(id) ?? (await ask("photo", { id, big: false }).catch(() => "art/lock.png"));
    shots.set(id, src);
    next.src = src;
  }
  filling = false;
}
async function openPhoto(id) {
  Object.assign(state, { photo: id, big: null });
  show("photos", true);
  if (!id) return;
  const src = await ask("photo", { id, big: true }).catch((e) => (tell(String(e)), null));
  if (state.photo === id) { state.big = src; show("photos", true); }
}
async function photoDo(b) {
  const what = b.dataset.photoDo, id = state.photo;
  if (what === "trash" && !b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
  if (what === "send") {
    if (!b.dataset.sure) { b.dataset.sure = 1; b.textContent = "send it?"; return tell("Everybody in our Discord can see it then."); }
    b.disabled = true;
    b.textContent = "sending...";
    const said = await ask("photo_send", { id }).catch((e) => ({ wrong: String(e) }));
    if (state.photo === id) show("photos", true);
    tell(said.ok ? `It is in #${said.where} in our Discord.` : said.wrong ?? "That did not work.");
    if (said.join && !state.mine.talk) onAct("talk");
    return;
  }
  const went = await ask("photo_do", { id, what }).then(() => true).catch((e) => void tell(String(e)));
  if (!went || what === "show") return;
  tell(what === "copy" ? "Copied! You can paste it into a message." : "It is in your Trash.");
  if (what === "trash") { state.photos = state.photos.filter((p) => p.id !== id); shots.delete(id); await openPhoto(null); }
}

// ------------------------------------------------------------------ room on the disk
const PARTS_OF = { game: ["minecraft", "86d858"], old: ["older minecraft", "f7c24e"], worlds: ["worlds and packs", "8cc8f0"], copies: ["copies of worlds", "a384ca"], engine: ["the engine", "a8acb8"] };
async function lookDisk() {
  if (state.disk === "looking") return;
  state.disk = "looking";
  state.disk = await ask("disk").catch(() => null);
  if (state.page === "settings" && (state.part === "my mac" || state.find)) show("settings", true);
}
/** the open apps that take the most memory: a Mac with little of it moves it to its disk while one plays, and then the game stands still */
async function lookApps() {
  state.apps = state.apps ?? "looking";
  state.apps = await ask("apps").catch(() => null);
  if (state.page === "settings" && (state.part === "my mac" || state.find)) show("settings", true);
}
function appRows() {
  const a = state.apps;
  if (!a || a === "looking") return `<div class="row soft">${a ? "counting..." : "it could not be counted."}</div>`;
  const row = ({ name, size }) => `<div class="row set">${icon("windows")}<span>${safe(name)}</span><span class="end">${btn("blue", "Close", `data-act="closeapp" data-app="${safe(name)}"`)}<span class="value sized">${inMB(size)}</span></span></div>`;
  return `<div class="row set">${icon("chip")}<span>free memory</span><span class="soft">minecraft needs 3.5 GB</span><span class="end"><span class="${a.spare < 3.5 * 2 ** 30 ? "low" : "high"}">${inMB(a.spare)}</span></span></div>${a.apps.map(row).join("")}`;
}
function diskRows() {
  const d = state.disk;
  if (!d || d === "looking") return `<div class="row soft">${d ? "counting..." : "it could not be counted."}</div>`;
  const all = d.parts.reduce((n, p) => n + p.size, 0) || 1;
  const row = (p) => { const [name, ink] = PARTS_OF[p.id], old = p.id === "old"; return `<div class="row set"><i class="dot-in" style="background:#${ink}"></i><span>${name}</span><span class="soft">${old ? "not used" : p.versions[0] ? safe(p.versions[0]) : ""}</span><span class="end">${old ? btn("gold", "Clear", 'data-act="clear"') : ""}<span class="value sized">${inMB(p.size)}</span></span></div>`; };
  return `<div class="disk" aria-hidden="true">${d.parts.map((p) => `<i style="flex:${Math.max(p.size / all, 0.012)};background:#${PARTS_OF[p.id][1]}"></i>`).join("")}</div>${d.parts.map(row).join("")}<div class="row set">${icon("page")}<span>free on your mac</span><span class="soft">of ${inMB(d.all)}</span><span class="end"><span class="value sized">${inMB(d.free)}</span></span></div>`;
}

// ------------------------------------------------------------------ a new version of the launcher: it comes by itself, and opens when the player presses it
async function askUpdate(now = false) {
  if (!now && !state.mine.updates) return;
  const told = await ask("update_look", { now }).catch(() => null);
  state.update = { ...told, load: null, stuck: state.update?.stuck };
  told_();
  if (told?.version && !told.ready && !state.game && !state.busy) await getUpdate();
}
const told_ = () => { rail(); if (state.page === "settings") show("settings", true); };
async function getUpdate() {
  const u = state.update;
  if (u.load !== null) return;
  u.load = 0;
  told_();
  const wrong = await ask("update_get").then(() => null).catch(String);
  Object.assign(u, { load: null, ready: !wrong, stuck: !!wrong });
  if (wrong && (state.page === "settings" || u.asked)) tell(wrong);
  told_();
}
async function useUpdate(back = false) {
  if (state.game || state.busy) return tell("Close Minecraft first.");
  await (unsaved() ? null : flush());
  tell(back ? "One moment. The version from before opens by itself." : "One moment. The new launcher opens by itself.");
  await ask("update_change", { back }).catch((e) => { state.update.stuck = true; told_(); tell(String(e)); });
}

// ------------------------------------------------------------------ help when something went wrong: what happened in plain words, and one button that may cure it
const HELP = [
  [/files are broken|did not start/, "repair minecraft", "mend"],
  [/^Too many devices/, "show the list", "devices"],
  [/^Your disk/, "see what takes room", "room"],
  [/saved sign-in/, "sign in again", "signin"],
  [/closed by itself|closed with an error|no memory left/, "use safe settings", "safe"],
];
/** the settings that count for how Minecraft runs, as they are saved now */
const nowSet = () => Object.fromEntries(Object.values(ROWS).filter((r) => ["me", "inside"].includes(r.at) || ["quick", "sync"].includes(r.id)).map((r) => [r.id, saved(r)]).filter(([, v]) => v !== undefined && v !== null));
/** a game that ran for two minutes and ended well: these settings are known to work */
const remember = () => { if (state.ran?.long >= 120 && !state.ran.wrong && state.me?.inside) localStorage.good = JSON.stringify(nowSet()); };
function changedSince() {
  let good = null;
  try { good = JSON.parse(localStorage.good ?? "null"); } catch { /* (nothing remembered) */ }
  const now = nowSet();
  return Object.fromEntries(Object.entries(good ?? {}).filter(([id, v]) => id in now && String(now[id]) !== String(v)));
}
function helps() {
  if (!state.note) return "";
  const [, name, act] = HELP.find(([says]) => says.test(state.note)) ?? [];
  // (the third time in a few hours is no chance any more: then everything is looked at)
  if (act === "safe" && state.ran?.fell >= 3) return `<p class="heed">It closed by itself ${state.ran.fell} times. <button data-act="checkup">check everything</button></p>`;
  if (act === "safe" && Object.keys(changedSince()).length) return `<p class="heed">You changed settings since it last ran well. <button data-act="good">take them back</button></p>`;
  return act ? `<p class="heed">Try this: <button data-act="${act}">${name}</button></p>` : `<p class="heed">It happens again and again? <button data-act="checkup">check everything</button></p>`;
}
/** what is slow, new or known to cause trouble, all at its calm side */
const SAFE = () => has({ graphics: Math.min(1, value(ROWS.graphics) ?? 1), distance: Math.min(128, value(ROWS.distance) ?? 128), vsync: true, rate: 0, sync: "steady", sharp: false, scale: "off", fresh: true, quick: false });
async function mend() {
  show("home");
  if (await long("mend")) tell(state.told ? "Minecraft is whole again. Your worlds are as they were." : "All of Minecraft's files are fine.");
}

// ------------------------------------------------------------------ what is new, once after each change of the launcher
const fresh = () => state.text.new?.[`${PC ? "pc " : ""}${state.start?.version}`];
const freshLine = () => (state.fresh && fresh() ? `<p class="heed calm">HaveN Launcher ${safe(state.start.version)} is here. <button data-act="fresh">see what is new</button></p>` : "");

const MORE = {
  /** all pictures, or one of them with what one can do with it */
  photos() {
    const all = state.photos, one = all?.find((p) => p.id === state.photo), at = one && all.indexOf(one);
    if (one) return window_("Pictures", `<div class="photo panel">${state.big ? `<img src="${state.big}" alt="">` : squares()}</div>
      <div class="foot">${btn("", "Back", 'data-photo=""')}${btn("blue", "Older", `data-photo="${safe(all[at + 1]?.id ?? "")}" ${all[at + 1] ? "" : "disabled"}`)}${btn("blue", "Newer", `data-photo="${safe(all[at - 1]?.id ?? "")}" ${at ? "" : "disabled"}`)}${btn("green", "Copy", 'data-photo-do="copy"')}${btn("darkblue", "To Discord", 'data-photo-do="send"')}${btn("gold", "Show the file", 'data-photo-do="show"')}${btn("red", "Trash", 'data-photo-do="trash"')}</div>
      <p class="under">you took it ${ago(one.at)}.</p>`);
    const shot = (p) => `<button data-photo="${safe(p.id)}" aria-label="picture, ${ago(p.at)}"><img data-shot="${safe(p.id)}" ${shots.has(p.id) ? `src="${shots.get(p.id)}"` : ""} alt=""></button>`;
    return window_("Pictures", !all ? panel(looking("Looking for your pictures...")) : all.length ? panel(all.map(shot).join(""), "photos") : panel(empty(":film", "No pictures yet", "Press F2 while you play, and the picture is here. On most Macs you hold fn for it.", btn("green", "Play", 'data-to="home"'))));
  },
  fresh() {
    const line = ([art, name, text]) => `<div class="row tall">${icon(art)}<span class="what"><b>${words(name)}</b><span class="soft">${words(text)}</span></span></div>`;
    return window_(`New in ${state.start?.version ?? "this version"}`, `${panel((fresh() ?? []).map(line).join(""), "list")}<div class="foot">${btn("green", "Play", 'data-to="home"')}${btn("blue", "Go to the settings", 'data-to="settings"')}</div>`);
  },
};
