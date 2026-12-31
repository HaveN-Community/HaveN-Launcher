// The pages. What they say is in content/*.json, so new chapters, features or the realm's code need no change here. How they look: the realm's windows (style.css).
const $ = (id) => document.getElementById(id);
const content = (name) => fetch(`content/${name}.json`).then((r) => r.json());
const PAGES = [["home", "Home", "sky_ship"], ["realm", "The realm", "portal"], ["friends", "Friends", "chat"], ["photos", "Pictures", "pictures"], ["story", "Season 1", "skerry"], ["book", "The book", "book"], ["learn", "How to play", "generator"], ["settings", "Settings", "gear"]];
const DEV = ["dev", "Developer", "hal"]; // (only with Developer mode switched on)
/** the bar at the side: playing, then reading, then making, with only some room between them. The settings stand at its foot, as in the realm's own rail */
const SIDE = () => [["play", ["home", "realm", "friends", "photos"]], ["read", ["story", "book", "learn"]], ...(state.mine.dev ? [["make", ["dev"]]] : [])];
const pageOf = (id) => (id === "dev" ? DEV : PAGES.find((p) => p[0] === id));
const VIEWS = ["friends", "island", "dock", "market", "farm", "chests", "auction", "evening"];
/** these fill the whole window, as a menu of the game does: no bar at the side */
const WHOLE = ["worlds", "going"];
const BEHIND = { friends: "friends", story: "dock", book: "evening", learn: "farm", realm: "island", settings: "auction", dev: "market", photos: "chests", fresh: "island" };
const state = { page: "home", ran: null, start: null, me: null, friends: null, busy: false, game: false, says: "", note: "", wants: false, load: null, chapter: 0, topic: "", leaf: 0, text: {}, worlds: null, to: null, view: 0, missed: false, tip: 0, tab: "all", realms: { list: null, one: null, wrong: null, at: 0, packs: null }, news: { link: null, title: "", text: "", channel: true, dms: false, said: "" }, dev: null, line: {}, hopes: {}, draft: {}, part: "speed", mine: { cool: true, room: true, rest: true, discord: true, say: "", saygame: "", pic: "logo", meter: false, corner: "top right", apple: false, sync: "balanced", dev: false, auto: true, realm: null, realms: false, packs: null, menu: true, cover: true, game: "minecraft", newest: true, quick: false, direct: false, side: "auto", size: "auto", still: false, copies: true, updates: true }, ready: [], newer: null, coming: null, stopped: false, got: "", left: "", discord: "off", update: null, open: null, world: null, photos: null, photo: null, big: null, disk: null, find: "", fresh: false, told: null };
/** the launcher's own switches are remembered here; what the player wished for inside Minecraft waits until the game is closed.
 *  draft: what was changed in the settings and is not saved yet. It is still there after the launcher was closed */
const keep = () => { for (const k of ["mine", "hopes", "draft"]) localStorage[k] = JSON.stringify(state[k]); };

/** how much of a download is there, and how long the rest will take at the speed it had in the last half minute */
const far = () => [state.got, state.left].filter(Boolean).join(", ");
const pace = [];
function left(done, all, now = performance.now()) {
  if (pace.length && done < pace.at(-1)[1]) pace.length = 0;
  pace.push([now, done]);
  while (pace.length > 2 && now - pace[0][0] > 30000) pace.shift();
  const [t, d] = pace[0], minutes = ((all - done) * (now - t)) / (done - d || NaN) / 60000;
  return now - t < 5000 || !(minutes >= 0) ? "" : minutes < 1 ? "less than a minute" : minutes < 90 ? `about ${Math.round(minutes)} minute${Math.round(minutes) === 1 ? "" : "s"}` : `about ${Math.round(minutes / 60)} hours`;
}
/** Cinnabar's own launcher is only for trying things out: players never get it (the plan is its game part inside this launcher) */
/** switched off for now (the user, 30 December 2026): the row in the settings is gray, and Play is always Minecraft */
const CINNABAR = false;
const way = () => (CINNABAR && state.mine.dev ? state.mine.game : "minecraft");

// ------------------------------------------------------------------ what the big button does now (green goes, blue opens something, as in the realm)
function step() {
  const { start, me } = state;
  // (a note is what went wrong last time: it stands in the place of the line that is there else)
  const told = (name, line, more) => ({ name: state.note ? "That did not work" : name, line: state.note || line, ...more });
  // (what it is doing stands big when it is short, and else as a line under "one moment")
  const says = state.says || "Working on it...", brief = says.length < 34;
  if (state.game) return { word: "Playing", name: "Minecraft is open", line: state.missed && state.to ? `It opened its menu. Press Play there: ${small(state.to)} is in the list.` : "Have fun!", off: true };
  if (state.busy) return state.coming ? { word: "Not now", name: state.stopped ? "Stopping it..." : `Getting Minecraft ${state.coming}`, line: state.stopped ? "" : far() || state.says, hue: "blue", off: state.stopped, turns: true, go: notNow } : { word: "Wait", name: brief ? says : "One moment", line: far() || (brief ? "" : says), off: true, turns: true, step: start?.engine.found === false ? 1 : me?.game === null ? 3 : 0 };
  if (way() === "cinnabar" && start) return start.cinnabar ? told("Cinnabar is ready", "The first time, you sign in inside it.", { word: "Play", hue: "green", go: () => ask("play_cinnabar").then(() => tell("Cinnabar opens now.")).catch((e) => tell(String(e))) })
    : told("Get Cinnabar", "About 100 MB. It is free.", { word: "Get it", hue: "blue", go: () => long("get_cinnabar") });
  if (!start) return { word: "Loading", name: "Getting ready...", off: true, turns: true };
  if (!start.engine.found) return told("Welcome!", "First I get the part that runs Minecraft on your Mac. It is free, and 914 MB big.", { word: "Set up", hue: "blue", go: () => long("get_engine").then(fill), step: 1 });
  if (!start.engine.supported) return told("A new engine", "The part that runs Minecraft is too old. The new one is 914 MB big.", { word: "Update", hue: "blue", go: () => long("get_engine").then(fill) });
  if (!me) return { word: "Loading", name: "Looking for your account...", off: true, turns: true };
  if (me.failed) return { word: "Try again", name: "That did not work", line: me.failed, hue: "blue", go: refresh };
  if (!me.signedIn || !me.store) return told(me.signedIn ? "Sign in once more" : "Sign in", me.signedIn ? "The Microsoft Store has to know that you own Minecraft." : "With the Microsoft account that owns Minecraft.", { word: "Sign in", hue: "blue", go: signIn, step: 2 });
  if (!me.game) return told("Get Minecraft", "Your own, from the Microsoft Store. 2.3 GB.", { word: "Get game", hue: "blue", go: () => getGame(null), step: 3 });
  return told("Ready to play", "", { word: "Play", hue: "green", go: open_, ready: true });
}
/** the way to somebody's first game, so that they know how far it is */
const steps = (now) => `<ol class="steps">${["engine", "sign in", "minecraft"].map((name, k) => `<li class="${k + 1 < now ? "done" : k + 1 === now ? "now" : ""}"><i>${k + 1 < now ? sign("yes", "#86d858") : k + 1}</i>${name}</li>`).join("")}</ol>`;
/** right on in: HaveN Clash when it is open, the world played last, a friend's open world. Two of them, one click each */
function into() {
  const haven = (state.realms.list?.realms ?? []).find(isHaven), one = state.realms.one, there = haven?.open && !haven.over ? haven : one?.open && isHaven(one) ? one : null, code = state.text.realm.code;
  const line = (attrs, pic, name, note) => `<button ${attrs}><span class="shot-in">${pic ? `<img src="${safe(pic)}" alt="" decoding="async">` : `<img class="none" src="art/sky_ship.png" alt="">`}</span><span class="what"><span class="name">${name}</span><span class="soft name">${note}</span></span>${sign("right")}</button>`;
  const world = (w, k) => w && line(`data-go="${k}"`, w.face, safe(w.name.toLowerCase()), w.played ? `you played it ${ago(w.played)}` : "a new world");
  const friend = (state.friends?.friends ?? []).find((f) => f.world && !f.world.closed && !f.world.full && fits(f.world.version));
  const all = [there ? line(`data-into="${safe(there.id)}"`, "art/view_island.jpg", tinted("HaveN clash", "brand"), there.count ? `${there.count} playing now` : "the realm is open") : code && !haven ? line('id="join"', "art/view_island.jpg", tinted("HaveN clash", "brand"), "join the realm") : "",
    world(state.worlds?.[0], 0), friend ? line(`data-join="${safe(friend.world.key)}"`, "", safe(friend.world.name.toLowerCase()), `${safe(friend.name.toLowerCase())}'s world`) : "", world(state.worlds?.[1], 1)].filter(Boolean).slice(0, 2);
  return all.length ? `<div class="into">${all.join("")}</div>` : "";
}
/** one line under it all: what would make the game slow, or a newer one. It stands there only when there is something to do */
function heed() {
  const { ready, newer, ran } = state;
  if (newer) return `<p class="heed">Minecraft ${safe(newer)} is new, and realms need it. <button id="newer">get it</button></p>`;
  if (ready.length) return `<p class="heed">${words(ready[0].text)}${ready[0].fix ? ` <button data-open="${ready[0].fix}">open settings</button>` : ""}</p>`;
  return slowly() ? `<p class="heed">Vibrant visuals ran at ${ran.vibrant.fps} fps last time. <button data-set="vibrant">make them faster</button></p>` : freshLine();
}

// ------------------------------------------------------------------ the pieces
const btn = (hue, text, attrs = "") => `<button class="btn ${hue}" ${attrs}>${words(text)}</button>`;
const plate = () => (state.me?.signedIn ? `<span class="plate">${safe(String(state.me.name ?? "signed in").toLowerCase())}</span>` : "");
/** the player's own Xbox picture; until it is there, the first letter of their name */
const me_ = () => (state.me?.signedIn ? `<span class="face">${state.me.face ? `<img src="${safe(state.me.face)}" alt="">` : safe(String(state.me.name ?? "?")[0].toLowerCase())}</span>` : "");
const lamp = (yes) => `<i class="lamp ${yes ? "on" : ""}"></i>`;
const online = (yes) => tinted(yes ? "online" : "offline", yes ? "means.go" : "means.stop");
const squares = () => `<span class="squares" aria-hidden="true">${[0, 1, 2, 7, 0, 3, 6, 5, 4].map((k) => `<i style="animation-delay:${(k * 0.15 - 1.2).toFixed(2)}s"></i>`).join("")}</span>`;
/** what works and what is still missing, one mark each */
const mark = (yes, text) => `<span>${sign(yes ? "yes" : "no", yes ? "#86d858" : "#f0524a")}${text}</span>`;
const marks = (me) => `<p class="marks">${mark(me.signedIn, "xbox")}${mark(me.store, "microsoft store")}${mark(me.game, "minecraft")}</p>`;
const window_ = (title, inner, tools = "", page = state.page) => `<img class="back" src="art/back_${BEHIND[page]}.jpg" alt=""><section class="win"><header data-tauri-drag-region><h1>${words(title)}</h1><span class="tools">${tools}${plate()}${me_()}</span></header>${inner}</section>`;
/** a dark panel: its line stands still, what is in it scrolls. kind: how that is laid out; attrs, tag and box belong to the scrolling part, the frame's tag and the frame's class */
const panel = (inner, kind = "", { attrs = "", tag = "div", box = "", frame = "" } = {}) => `<${tag} class="panel ${box}" ${frame}><div class="fill ${kind}" ${attrs}>${inner}</div></${tag}>`;
/** somebody is asked, and the answer is not here yet */
const looking = (line) => `<div class="empty">${squares()}<p>${words(line)}</p></div>`;

// ------------------------------------------------------------------ the bar at the side
/** a page: its slot, its name, and at the end what is new about it. (Slim it is only the slot: then the name comes out beside the mouse) */
function tab(id) {
  const [, name, art] = pageOf(id), here = state.friends?.friends?.filter((f) => f.online).length ?? 0, one = state.mine.realm && state.realms.one, now = id === state.page;
  const [end, says] = id === "friends" && state.me?.signedIn && here ? [here, "online now"] : id === "realm" && one?.open && one.count ? [one.count, "playing now"] : id === "settings" && unsaved() ? [`<i class="lamp on"></i>`, "not saved yet"] : [];
  return `<button class="go" data-to="${id}" ${now ? 'aria-current="page"' : ""}><span class="slot"><img src="art/${art}.png" alt=""></span><span class="name">${words(name)}</span>${end ? `<span class="end" title="${says}">${end}</span>` : ""}<span class="tip" aria-hidden="true">${words(name)}</span></button>`;
}
/** the one thing that is going on, on whatever page one is. On the home page the panel with the big button says it already */
function going_on() {
  const home = state.page === "home", { start } = state;
  if (state.game) return home ? null : { art: "cube", name: "Playing now", line: state.to ? small(state.to) : "minecraft is open", to: "home" };
  if (state.busy) return home ? null : { name: start?.engine.found === false ? "The engine" : state.load === null ? "One moment" : "Minecraft", line: state.load === null ? small(state.says || "working on it...") : `${state.load}%${state.left ? `, ${state.left}` : ""}`, load: state.load, to: "home" };
  if (!navigator.onLine) return { art: "cloud", name: "No internet", line: "your own worlds still work" };
  const u = state.update;
  if (u?.version) return { art: "download", name: "New launcher", line: u.load !== null ? `${u.load}% is here` : u.stuck ? `get ${u.version} from its page` : `press to ${u.ready ? "open" : "get"} ${u.version}`, load: u.load, act: "update" };
  return null;
}
function side() {
  const n = going_on(), slim = slimmed(), fold = slim ? "make the side wide" : "make the side slim";
  const inside = n && `${n.art ? icon(n.art) : squares()}<span><b>${words(n.name)}</b><span class="soft">${safe(n.line)}</span></span>${n.load == null ? "" : `<span class="xp" role="progressbar" aria-valuenow="${n.load}" aria-valuemin="0" aria-valuemax="100"><i style="transform:scaleX(${n.load / 100})"></i></span>`}<span class="tip" aria-hidden="true">${words(n.name)}, ${safe(n.line)}</span>`;
  const card = !n ? "" : n.to || n.act ? `<button class="news" ${n.to ? `data-to="${n.to}"` : `data-act="${n.act}"`}>${inside}</button>` : `<div class="news" role="status">${inside}</div>`;
  return [SIDE().map(([name, ids]) => `<div class="part" role="group" aria-label="${name}">${ids.map(tab).join("")}</div>`).join(""), `${card}${tab("settings")}<button class="fold" data-act="fold" aria-label="${fold}" title="${fold}">${sign(slim ? "right" : "left")}</button>`];
}
/** slim by itself where the pages need the room, else as the player has it */
const slimmed = () => (state.mine.side === "auto" ? innerWidth < 1040 : state.mine.side === "slim");
/** nothing is here: a picture (art/, or one of icons.js), what is the matter, and one button that helps */
const empty = (art, title, line, more = "", low = "") => `<div class="empty ${low}">${/^:/.test(art) ? icon(art.slice(1)) : `<img src="art/${art}.png" alt="">`}<h2>${words(title)}</h2>${line ? `<p>${words(line)}</p>` : ""}${more}</div>`;

// ------------------------------------------------------------------ the settings: where each lives, what it may be, what it says
const LEVEL = { low: 1, medium: 2, high: 3 };
const level = (l) => (LEVEL[l] ? `<span class="${l}"><span class="blocks">${[1, 2, 3].map((n) => `<i class="${n <= LEVEL[l] ? "lit" : ""}"></i>`).join("")}</span>${l}</span>` : `<span class="soft">${l}</span>`);
const flip = (yes, word = yes ? "on" : "off") => `<span class="flip ${yes ? "on" : "off"}">${word}<span class="switch"></span></span>`;
const plain = (names = {}) => (v) => `<span class="value">${names[v] ?? v}</span>`;
/** the most frames, and vsync. The engine takes only both together. For the page 0 is "as many as the screen shows" with vsync, and no limit without it.
 *  With vsync every picture stays for a whole number of the screen's turns: only the screen's number divided by 2, 3 or 4 is even, any other jumps (90 on a screen of 120) */
const hz = () => state.start?.mac.hz || 60;
const evens = () => [4, 3, 2].map((n) => hz() / n).filter((n) => Number.isInteger(n) && n >= 24);
const most = (fps, vsync) => (!vsync || !fps ? fps : fps >= hz() ? 0 : [...evens(), hz()].reduce((a, b) => (Math.max(b / fps, fps / b) < Math.max(a / fps, fps / a) ? b : a)) % hz());
const rates = () => [...(value(ROWS.vsync) ? evens() : [30, 60, 90, 120, 240].filter((n) => n <= 2 * hz())), 0];
/** how pictures wait for the screen. balanced: the engine is told the screen's own number as the limit, so no picture waits long in line (measured in real games
 *  on a screen of 60: 32 to 42 ms from the picture to the screen, and 49 without that limit). quick: only two in line. smooth: a full line, no limit.
 *  half is the frame limit at half the screen's number, so both rows always say the same */
const half = () => (Number.isInteger(hz() / 2) ? hz() / 2 : null);
/** the even number for a Mac that can't keep up with vibrant visuals. Some screens have none (75 or 165 a second) */
const fewer = () => evens().find((n) => n >= 30 && n < 45);
const SYNC = { balanced: "balanced", quick: "quick answer", smooth: "extra smooth" };
const ENGINE = (rate, vsync, sync) => (vsync && !rate ? (sync === "smooth" ? 0 : hz()) : rate);
// at: "me" the engine, "inside" Minecraft's own (0 and 1), "mine" this launcher, "look" the debug display. art: icons.js
const S = (at, id, art, name, note, list = null, show = null, more = {}) => ({ at, id, art, name, note, list: list ?? (at === "inside" ? [0, 1] : [false, true]), show: show ?? ((v) => flip(!!v)), ...more });
const SHOWN = "debug display";
/** something to press, not something to choose */
const DO = (id, art, name, note, word, more = {}) => S("act", id, art, name, note, null, () => plain()(typeof word === "function" ? word() : word), { if: () => true, ...more });
/** the settings: their parts at the left, each with a name, a small picture and its groups of rows. What matters most comes first */
const PARTS = [
  ["speed", "speed", [["", [
    S("inside", "graphics", "gem", "graphics", "vibrant is slowest", [0, 1, 2], plain({ 0: "simple", 1: "fancy", 2: "vibrant" })),
    S("inside", "distance", "eye", "view distance", "6 to 10 is plenty", [80, 96, 128, 160, 192, 256, 352, 512], (v) => plain()(`${Math.round(v / 16)} chunks`)),
  ]], ["frames", [
    S("me", "rate", "film", "most frames", "how smooth", rates, (v) => plain()(v ? `${v} fps` : value(ROWS.vsync) ? `${hz()} (screen)` : "no limit")),
    S("me", "vsync", "screen", "vsync", "no torn picture"),
    S("mine", "sync", "layers", "vsync style", "how frames wait in line", () => [...Object.keys(SYNC), ...(half() ? ["half"] : [])], (v) => plain({ ...SYNC, half: `steady ${half()} fps` })(v), { if: () => value(ROWS.vsync) === true }),
  ]], ["a smaller picture", [
    S("me", "scale", "resize", "speed boost", "a softer picture", ["off", "1.5", "1.75", "2"], (v) => flip(v !== "off", v === "off" ? "off" : `x${v}`)),
    S("me", "edge", "pencil", "sharpen", "makes it clear again", ["auto", "0", "10", "15", "25"], plain({ auto: "by itself", 0: "off", 10: "a little", 15: "more", 25: "a lot" }), { if: () => { const v = value(ROWS.scale); return !!v && v !== "off"; } }),
  ]]]],
  ["picture", "gem", [["", [
    S("me", "sharp", "sparkle", "full retina picture", "sharper but slower"),
    S("inside", "edges", "stairs", "smooth edges", "for slanted lines", [1, 2, 4], plain({ 1: "off", 2: "x2", 4: "x4" })),
    S("inside", "light", "bulb", "smooth light", "soft dark corners"),
    S("inside", "leaves", "leaf", "see through leaves", "off is faster"),
    S("inside", "sky", "sun", "nice sky", "sun and sunrise glow"),
    S("inside", "clouds", "cloud", "clouds", "off is a little faster"),
    S("inside", "sway", "foot", "walking sway", "the view moves a bit"),
  ]]]],
  ["vibrant", "sun", [["", [
    S("inside", "preset", "person", "who chooses", "the game, or you", [0, 1, 2], plain({ 0: "game: fast", 1: "game: pretty", 2: "me" })),
    S("inside", "vsize", "resize", "drawing size", "smaller is much faster", [0, 50, 66, 75, 100], (v) => plain({ 0: "by itself", 100: "full" })(v === 0 || v === 100 ? v : `${v}%`)),
    S("inside", "vsoft", "lens", "making it big again", "simple is faster", [0, 1], plain({ 0: "fine", 1: "simple" })),
    S("inside", "vfar", "eye", "view distance", "in vibrant visuals", [8, 10, 12, 16, 20, 24], (v) => plain()(`${v} chunks`)),
    S("inside", "shadows", "moon", "shadows", "how sharp and how far", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "fog", "haze", "light in the fog", "sun rays. costs a lot", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "mirror", "drop", "reflections", "shiny water and metal", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "lamps", "torch", "light of lamps", "high: torches throw shadows", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "vclouds", "cloud", "clouds", "how far they reach", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "half", "half", "light at half size", "softer, and less work"),
  ].map((r) => ({ ...r, vibrant: true, needs: "vibrant visuals", if: () => value(ROWS.graphics) === 2 && value(r) !== undefined }))]
  ]],
  ["my mac", "chip", [["while you play", [
    S("mine", "room", "windows", "room for apps", "if the game is hidden"),
    S("mine", "rest", "moon", "launcher rests", "frees memory"),
    S("mine", "cool", "cold", "keep my mac cool", "fewer frames when it gets hot", null, null, { if: () => state.start?.engine.cools }),
  ]], ["lost packets", [
    S("net", "net", "lens", "internet check", "6 seconds", null, () => plain()(state.net ?? "press to check"), { if: () => true }),
  ]], ["how minecraft runs", [
    S("engine", "own", "cog", "engine", "HaveN's can do more", [false, true], plain({ false: "blockintosh", true: "HaveN" }), { if: () => state.start?.engine.found && state.start.engine.other }),
    S("me", "fex", "chip", "run with", "fex is newer", [false, true], (on) => plain({ false: "rosetta", true: "fex" })(on) + (on && parseInt(state.start?.mac.system) < 27 ? `<span class="needs">macos 27 required</span>` : "")),
    S("me", "draw", "brush", "who draws", "mullion is not finished", ["apple", "mullion"], plain()),
    S("mine", "quick", "glass", "faster waiting", "off if it freezes", null, null, { if: () => state.start?.engine.quick && !state.me?.fex }),
    S("me", "older", "back", "older metal", "if it flickers"),
    S("me", "fresh", "reload", "fresh start", "if the start hangs"),
  ]]]],
  ["debug", "chart", [["", [
    S("mine", "meter", "chart", "debug display", "control + option + d"),
    S("look", "much", "list", "what it shows", "or its two arrows", ["fps", "graph", "all", "full"], plain({ fps: "only fps", graph: "and a graph", all: "what i pick", full: "everything" }), { needs: SHOWN, if: () => state.mine.meter && state.look }),
    S("look", "out", "list", "", "", null, null, { if: () => state.mine.meter && state.look?.much === "all" }),
  ]], ["its look", [
    S("look", "graph", "stairs", "graph", "how frames are drawn", ["bars", "line"], plain(), { needs: SHOWN, if: () => state.mine.meter && state.look && state.look.much !== "fps" }),
    S("look", "hue", "brush", "colour", "of its frame and graph", ["blue", "purple", "green", "gold"], plain(), { needs: SHOWN, if: () => state.mine.meter && state.look }),
    S("mine", "corner", "corner", "where it stands", "or drag it anywhere", ["top right", "top left", "bottom left", "bottom right"], plain(), { needs: SHOWN, if: () => state.mine.meter }),
    S("look", "big", "resize", "how big", "small hides less", [75, 100, 125, 150], plain({ 75: "small", 100: "normal", 125: "big", 150: "very big" }), { needs: SHOWN, if: () => state.mine.meter && state.look }),
    S("look", "solid", "ghost", "see through", "the game shows behind it", [100, 80, 55], plain({ 100: "no", 80: "a bit", 55: "a lot" }), { needs: SHOWN, if: () => state.mine.meter && state.look }),
  ]], ["from apple", [
    S("mine", "apple", "screen", "apple's own display", "drawn by your mac"),
  ]]]],
  ["launcher", "castle", [["how it looks", [
    S("mine", "size", "resize", "launcher size", "how big all is drawn", ["auto", "smaller", "bigger"], plain({ auto: "by itself" })),
    S("mine", "side", "list", "side bar", "slim: only pictures", ["auto", "wide", "slim"], plain({ auto: "by itself" })),
    S("mine", "still", "leaf", "calm pages", "nothing moves"),
  ]], ["when you press play", [
    S("mine", "menu", "cube", "HaveN world menu", "your worlds, here"),
    S("mine", "direct", "castle", "start in my realm", "play opens it", null, null, { if: () => state.start?.engine.realm && state.mine.realm }),
    S("mine", "cover", "film", "loading screen", "ours, not minecraft's"),
  ]], ["by itself", [
    S("mine", "copies", "layers", "world copies", "after each game"),
    S("mine", "newest", "cube", "newest minecraft", "realms need it"),
    S("mine", "updates", "download", "newest launcher", "you only press it"),
  ]]]],
  ["discord", "chat", [["", [
    S("mine", "discord", "eye", "show on discord", "that you are playing"),
    S("mine", "say", "pencil", "in the launcher", "", null, null, { write: "In the launcher", if: () => state.mine.discord }),
    S("mine", "saygame", "pencil", "in the game", "", null, null, { write: "Playing Minecraft", if: () => state.mine.discord }),
    S("mine", "pic", "sparkle", "picture", "", null, null, { if: () => state.mine.discord }),
  ]]]],
  ["more", "person", [["when something is wrong", [
    DO("mend", "cog", "repair minecraft", "looks at every file", "look now", { if: () => !!state.me?.game }),
    DO("good", "back", "last good ones", "from a good game", () => { const n = Object.keys(changedSince()).length; return `${n} changed`; }, { if: () => Object.keys(changedSince()).length > 0 }),
    DO("safe", "leaf", "safe settings", "if it closes itself", "use them", { if: () => !!state.me?.game }),
    DO("report", "page", "problem report", "for whoever helps you", "make one"),
  ]], ["files", [
    DO("file", "download", "world or pack", "or drop it here", "pick a file"),
  ]], ["this launcher", [
    DO("version", "castle", () => `launcher ${state.start?.version ?? ""}`, "asks on github", () => (state.update?.load != null ? `getting it, ${state.update.load}%` : state.update?.version ? `${state.update.ready ? "open" : "get"} ${state.update.version}` : state.asking ? "looking..." : "look now")),
    DO("before", "back", "version before", "if the new one is worse", () => state.update?.before, { if: () => !!state.update?.before }),
    DO("whatnew", "sparkle", "what is new", "in this version", "read it", { if: () => !!fresh() }),
  ]], ["for makers", [
    S("mine", "dev", "code", "developer mode", "for making packs", null, null, { if: () => true }),
    S("mine", "game", "cube", "play with", "cinnabar is off", ["minecraft", "cinnabar"], plain(), { off: !CINNABAR, if: () => state.mine.dev && state.start && "cinnabar" in state.start }),
  ]]]],
];
/** these show at once what they do, so they do not wait for the save button */
const LIVE = ["meter", "corner", "dev", "auto", "link", "discord", "say", "saygame", "pic", "size", "side", "still", "menu", "direct", "cover", "copies", "newest", "updates"];
/** the rows of the debug display (face.rs), to pick from */
const LINES = { average: "average", slowest: "slowest frame", stops: "short stops", delay: "screen delay", picture: "picture", chip: "graphics chip", work: "game's work", cores: "all cores", helper: "wine helper", memory: "memory", disk: "disk", packets: "packets", lost: "packets lost", battery: "battery", heat: "heat", tip: "tips" };
const picks = () => `<div class="picks" data-help="out">${Object.entries(LINES).map(([id, name]) => { const on = !state.look.out.includes(id); return `<button class="btn ${on ? "green" : ""}" data-line="${id}" aria-pressed="${on}">${name}</button>`; }).join("")}</div>`;
/** what Discord can show beside the name (activity.rs has the same names) */
const FACES = { logo: "h", portal: "portal", ship: "sky_ship", core: "core", generator: "generator", skerry: "skerry", ping: "ping" };
const faces = () => `<div class="picks faces" data-help="pic">${Object.entries(FACES).map(([id, art]) => `<button class="slot ${id === state.mine.pic ? "green" : ""}" data-face="${id}" aria-pressed="${id === state.mine.pic}" aria-label="${id}"><img src="art/${art}.png" alt=""></button>`).join("")}</div>`;
/** how friends see it there */
const SAID = { off: "not shown right now", looking: "discord is not open on this mac", shown: "shown on your discord now", refused: "discord did not take it" };
const shownThere = () => { const own = (state.game ? state.mine.saygame : state.mine.say).trim(), doing = state.game ? "Playing Minecraft" : "In the launcher"; return `<div class="seen"><img src="art/${FACES[state.mine.pic] ?? "h"}.png" alt=""><div><b>HaveN Launcher</b><span>${safe(own.length > 1 ? own : doing)}</span>${own.length > 1 ? `<span>${doing}</span>` : ""}</div><span class="soft">${lamp(state.discord === "shown")}${SAID[state.discord] ?? ""}</span></div>`; };
/** how the last game ran (ran.rs): three numbers, once there was one of a minute or more */
const lastGame = () => { const l = state.ran?.last, one = (n, word, good) => `<span><b class="${good ? "high" : "medium"}">${n}</b>${word}</span>`, most_ = l && Math.min(l.with?.most || l.most || 60, l.hz || 60); return l ? `<div class="last" data-help="last" data-name="your last game"><span class="soft">last game</span>${one(l.fps, "fps", l.fps >= most_ * 0.9)}${one(l.low, "when slow", l.low >= most_ * 0.75)}${one(l.stops, l.stops === 1 ? "stop a minute" : "stops a minute", l.stops < 3)}</div>` : ""; };
const ROWS = Object.fromEntries(PARTS.flatMap(([, , groups]) => groups.flatMap(([, rows]) => rows)).map((r) => [r.id, r]));
/** a value as it is saved, and as the player sees it: with what they changed and did not save yet */
const saved = (r) => (r.id === "rate" ? (state.me?.fps === undefined || state.me.fps === null ? undefined : state.me.vsync && state.mine.full ? 0 : most(state.me.fps, state.me.vsync)) : r.at === "engine" ? state.start?.engine?.[r.id] : r.at === "inside" ? state.hopes[r.id] ?? state.me?.inside?.[r.id] : state[r.at]?.[r.id]);
const value = (r) => { const v = state.draft[r.id] ?? saved(r); return r.id === "rate" && v ? most(v, value(ROWS.vsync)) : r.id === "sync" && half() && value(ROWS.rate) === half() ? "half" : v; };
const unsaved = () => Object.keys(state.draft).length;
/** a plan, as the rows name its values */
const wishes = (p) => { const { fps, ...rest } = p.wish; return { rate: most(fps, rest.vsync), ...rest, ...p.inside }; };
/** which of the plans is set: everything a plan names counts, as far as this Minecraft has it */
const planned = () => state.start.plans.find((p) => Object.entries(wishes(p)).every(([id, v]) => id === "edge" || (p.id === "vibrant" && ["rate", "vsize"].includes(id)) || value(ROWS[id]) === undefined || value(ROWS[id]) === null || String(value(ROWS[id])) === String(v)))?.id ?? "mixed";

/** vibrant visuals ran slowly last time, and what helps is not set yet */
const slowly = () => { const next = state.ran?.next; return !!next?.slow && value(ROWS.graphics) === 2 && (value(ROWS.vsize) !== next.vsize || (next.even && !!fewer() && value(ROWS.rate) !== fewer())); };
/** what Play starts, in the panel beside it: the green word opens the other choices above it */
const NAMES = { game: { minecraft: "minecraft", cinnabar: "cinnabar" }, own: { true: "HaveN", false: "blockintosh" } };
function choice(id, title) {
  const now = id === "game" ? way() : String(value(ROWS[id])), row = ROWS[id], open = !row.if || row.if();
  const one = (v) => { const off = v !== now && row.off; return `<button data-take="${id}:${v}" aria-pressed="${v === now}" ${off ? "disabled" : ""}>${v === now ? sign("yes", "#86d858") : "<i></i>"}${NAMES[id][v]}${off ? " (off for now)" : ""}</button>`; };
  return `<span class="choice">${title} ${open ? `<button class="chosen" aria-haspopup="true">${NAMES[id][now]}</button><span class="others">${row.list.map((v) => one(String(v))).join("")}</span>` : `<span class="only">${NAMES[id][now]}</span>`}</span>`;
}
const choices = () => (state.start?.engine?.found ? `<div class="choices">${choice("game", "play with")}${choice("own", "engine")}</div>` : "");

/** a line of the Index: a colored square before it, a **strong** beginning, "- " for a list, "-# " for a small note, `12%` before a prize */
const HUES = { blue: "8cc8f0", green: "86d858", red: "ff8a7a", gold: "f7c24e", gray: "a8acb8", coin: "f7c24e", shard: "7fe0f0" };
function said(line) {
  const strong = (x) => safe(small(x)).replace(/\*\*(.+?)\*\*/g, "<b>$1</b>").replace(/&#96;|`/g, "");
  if (!line) return `<p class="gap"></p>`;
  const [, dot, rest] = line.match(/^:([a-z_]+): (.*)$/) ?? [], [, odds, prize] = line.match(/^`([^`]+)` (.*)$/) ?? [];
  if (dot && (HUES[dot] || /^(armor|shield)_/.test(dot))) return `<p class="dot" style="--dot:#${HUES[dot] ?? LOOKS.tier[dot.split("_")[1]]?.[0] ?? "a8acb8"}">${strong(rest)}</p>`;
  if (odds) return `<p class="odds"><span>${safe(odds.trim())}</span>${strong(prize)}</p>`;
  if (/^\*\*[^*]+\*\*$/.test(line)) return `<h3>${strong(line.slice(2, -2))}</h3>`;
  return line.startsWith("- ") ? `<p class="dot" style="--dot:#6d7280">${strong(line.slice(2))}</p>` : line.startsWith("-# ") ? `<p class="soft">${strong(line.slice(3))}</p>` : `<p>${strong(line)}</p>`;
}
/** the film of a topic's first page. (Read whole and played from memory: the launcher's own files can't be asked for piece by piece, as a video player wants it) */
const FILMS = {};
async function film() {
  const box = $("film"), topic = state.text.guide.topics.find((x) => x.id === state.topic);
  if (!box) return;
  const name = box.dataset.film;
  try { FILMS[name] ??= URL.createObjectURL(new Blob([await (await fetch(`art/clips/${name}.mp4`)).arrayBuffer()], { type: "video/mp4" })); } catch { return box.parentElement.remove(); }
  if (!box.isConnected) return;
  box.src = FILMS[name];
  box.addEventListener("timeupdate", () => { const now = small(topic.says.findLast(([at]) => box.currentTime >= at)?.[1] ?? topic.says[0][1]); if ($("says") && $("says").textContent !== now) $("says").textContent = now; });
  box.play().catch(() => (box.controls = true));
}

// ------------------------------------------------------------------ the settings' page: one part of it, or what a search finds in all of them
/** whether Minecraft's settings are known yet */
const isSet = () => !!state.me && !state.me.failed && state.me.fps !== undefined && state.me.fps !== null;
const seen = (r) => !!(r.if ? r.if() : value(r) !== undefined && value(r) !== null);
const called = (r) => (typeof r.name === "function" ? r.name() : r.name);
const line_ = (art, name, note, end) => `${icon(art)}<span>${name}</span><span class="soft">${note}</span><span class="end">${end}</span>`;
const row_ = (r, name = safe(called(r))) => (r.id === "out" ? picks() : r.id === "pic" ? faces() + shownThere() : r.write ? `<label class="row set own" data-help="${r.id}">${icon(r.art)}<span>${name}</span><input class="field" id="own-${r.id}" data-own="${r.id}" maxlength="60" placeholder="${r.write}" value="${safe(state.mine[r.id])}" spellcheck="false" autocomplete="off"></label>`
  : `<button class="row set ${r.id in state.draft ? "fresh" : ""}" data-set="${r.id}" ${r.off ? "disabled" : ""}>${line_(r.art, name, r.note, r.show(value(r)))}</button>`);
const everything = (name = "everything") => `<button class="row set" data-set="all" data-name="everything">${line_("speed", name, "all in one click", level(planned()))}</button>`;
const account = (name) => { const { me } = state, on = me?.signedIn; return `<div class="row set">${on ? me_() : icon("person")}<span>${name ?? (on ? safe(String(me.name ?? "signed in").toLowerCase()) : "not signed in")}</span><span class="soft">${on ? `<span class="marks">${mark(on, "xbox")}${mark(me.store, "store")}</span>` : "on microsoft's page"}</span><span class="end">${on ? btn("red", "Sign out", 'id="signout"') : btn("blue", "Sign in", 'id="signin"')}</span></div>`; };
/** which Mac this is, and what it should do well: a first guess by its chip and screen, which real games correct (mac.rs, ran.rs) */
const GOOD = ["", "fancy graphics suit it. vibrant ones only as a small picture", "fancy graphics suit it. vibrant ones a bit smaller", "strong enough for vibrant visuals", "strong enough for everything on high"];
const theMac = () => { const m = state.start?.mac; return m ? `<div class="mac">${icon("screen")}<span><b>${safe(String(m.name ?? "your mac").toLowerCase())}</b><span class="soft">${safe(m.chip.toLowerCase().replace("apple ", ""))}${m.cores ? `, ${m.cores} graphics cores` : ""}, ${m.memory} gb, macos ${safe(m.system)}, ${hz()} hz</span>${GOOD[m.good] ? `<span class="soft">${GOOD[m.good]}</span>` : ""}</span></div>` : ""; };
const group = (t, inner) => (inner ? `${t ? `<h2 class="row top">${t}</h2>` : ""}${inner}` : "");
function part_(part) {
  const { start, me } = state, set = isSet(), [, , all] = PARTS.find(([id]) => id === part) ?? PARTS[0];
  const groups = all.map(([t, rows]) => group(t, rows.filter(seen).map((r) => row_(r)).join(""))).join("");
  const missing_ = start && !start.engine.found ? empty("generator", "First comes the engine", "Press set up on the home page. Then the settings of Minecraft are here.", btn("blue", "Go to the home page", 'data-to="home"'))
    : me?.failed ? empty("ping", "That did not work", me.failed, btn("blue", "Try again", 'id="refresh"')) : looking("Looking at your settings...");
  const before = {
    speed: () => (set ? lastGame() + everything() : missing_),
    vibrant: () => (groups ? "" : set ? empty(":sun", "Vibrant visuals are off", "They give Minecraft real light, long shadows and shiny water. That is a lot of work for a Mac, so the launcher switches them on as light as they still look good.", btn("gold", "Switch them on", 'data-set="vibrant"')) : missing_),
    "my mac": theMac, more: () => account(),
  }[part]?.() ?? "";
  const after = { "my mac": () => (start?.engine.found ? group("room on your disk", diskRows()) : ""), more: () => `<div class="row set">${line_("cube", "made with", "", `<button class="code" data-open="blockintosh">blockintosh</button> <button class="code" data-open="source">open source</button>`)}</div>` }[part]?.() ?? "";
  return before + groups + after;
}
/** what else a player may type for a setting: the words of other games, of the technique, and of what is wrong */
const ALSO = {
  all: "low medium high preset quality lag slow", graphics: "simple fancy vibrant shaders lag slow", distance: "render chunks far fog lag slow", rate: "fps frames limit cap hz smooth lag", vsync: "tearing torn screen v-sync", sync: "delay latency input lag mouse", scale: "metalfx fsr upscaling resolution lag slow",
  edge: "sharpness blurry soft", sharp: "resolution hidpi 4k blurry", edges: "anti aliasing msaa aa stairs", light: "shadows ambient occlusion", sky: "sun moon stars", sway: "bobbing sick", preset: "quality", vsize: "resolution upscaling blurry", vsoft: "upscaling", vfar: "render chunks", fog: "volumetric rays sun",
  mirror: "water shiny", lamps: "torch point lights", half: "resolution", room: "background other apps", rest: "memory ram", cool: "hot heat fan battery loud", net: "wifi ping lag packets lost connection realm", own: "blockintosh wine", fex: "rosetta", draw: "renderer d3dmetal metal mullion", quick: "msync stutter freeze stuck lag",
  older: "metal flicker purple black", fresh: "stuck start crash loading cache", meter: "fps counter hud numbers overlay", much: "fps counter", corner: "position place", solid: "transparent", apple: "hud metal", size: "zoom text letters big small font", side: "menu sidebar slim", still: "animation motion", menu: "start worlds", direct: "auto join start", cover: "picture start",
  copies: "backup back up save restore lost world", newest: "update version", updates: "update version new", discord: "status friends activity", say: "status discord text", saygame: "status discord text", pic: "status discord", mend: "fix broken files crash reinstall", good: "undo back reset old", safe: "crash reset default closes", report: "help bug crash log error",
  file: "import mcworld mcpack addon zip", version: "update new launcher about", before: "old downgrade", whatnew: "changes update", dev: "addon make pack reload", account: "sign in out log xbox microsoft store name password", disk: "storage space room free full delete old versions gb",
};
/** these stand in the parts, but are no rows of PARTS */
const EXTRA = [["speed", "all", "everything", everything, isSet], ["more", "account", "account", account, () => true], ["my mac", "disk", "room on your disk", () => { if (!state.disk) lookDisk(); return diskRows(); }, () => !!state.start?.engine.found]];
/** how well a setting answers what was typed: every word has to be somewhere. 0: not at all */
function suits(typed, name, note, id) {
  const help = (state.text.help[id]?.text ?? "").toLowerCase(), has = (list, w) => list.split(/[^a-z0-9-]+/).some((x) => x.startsWith(w)), also = ALSO[id] ?? "";
  let sum = 0;
  for (const w of typed) {
    const at = name.toLowerCase().indexOf(w), n = at === 0 ? 5 : at > 0 && (name[at - 1] === " " || w.length > 2) ? 4 : has(also, w) ? 3 : has(note, w) ? 2 : w.length > 2 && has(help, w) ? 1 : 0;
    if (!n) return 0;
    sum += n;
  }
  return sum;
}
/** the letters that were typed stand out in the name */
function lit(name, typed) {
  const at = typed.map((w) => [name.toLowerCase().indexOf(w), w.length]).filter(([k]) => k >= 0).sort((a, b) => b[1] - a[1])[0];
  return at ? `${safe(name.slice(0, at[0]))}<mark>${safe(name.slice(at[0], at[0] + at[1]))}</mark>${safe(name.slice(at[0] + at[1]))}` : safe(name);
}
function found(text) {
  const typed = text.toLowerCase().split(/\s+/).filter(Boolean), parts = PARTS.map(([part, , groups]) => {
    const rows = groups.flatMap(([, list]) => list).map((r) => [suits(typed, called(r), r.note, r.id), r]).filter(([n, r]) => n && (seen(r) || (r.needs && isSet())));
    const more = EXTRA.filter(([p, , , , there]) => p === part && there()).map(([, id, name, html]) => [suits(typed, name, "", id), { id, html, name }]).filter(([n]) => n);
    return { part, rows: [...more, ...rows].sort((a, b) => b[0] - a[0]) };
  }).filter((p) => p.rows.length).sort((a, b) => b.rows[0][0] - a.rows[0][0]);
  // (a setting that waits for another one leads there, instead of being missing without a word)
  const row = (r, part) => (r.html ? r.html(lit(r.name, typed)) : seen(r) ? row_(r, lit(called(r), typed)) : `<button class="row set" data-part-of="${part}">${line_(r.art, lit(called(r), typed), "", `<span class="soft">needs ${r.needs}</span>`)}</button>`);
  return typed.length && !parts.length ? empty(":lens", "Nothing found", "Try another word, like shadows, fps, lag or discord.", btn("blue", "Show all settings", 'data-act="nofind"')) : parts.map((p) => group(p.part, p.rows.map(([, r]) => row(r, p.part)).join(""))).join("");
}
/** something was typed: only the list changes, so one goes on typing */
function sift(text) {
  state.find = text.trimStart();
  const box = document.querySelector(".side-by"), next = document.createElement("div");
  if (!box) return show("settings", true);
  next.innerHTML = drawn = draw.settings();
  box.replaceWith(next.querySelector(".side-by"));
  document.querySelectorAll("[data-part-of]").forEach((b) => (state.find || b.dataset.partOf !== state.part ? b.removeAttribute("aria-current") : b.setAttribute("aria-current", "true")));
  document.querySelector(".find").classList.toggle("on", !!state.find);
  more();
}

const draw = {
  ...MORE,
  home() {
    const s = step(), here = state.friends?.friends?.filter((f) => f.online).length ?? 0, { realm, tips } = state.text, one = state.mine.realm && state.realms.one, places = s.ready && !state.note ? into() : "", heed_ = !s.ready ? "" : state.note ? helps() : heed();
    // (a tip is for whoever has to wait, or has nothing else here yet)
    const tip = state.game || (state.busy && !state.coming && state.load === null) || s.step === 1 ? "" : state.busy || (s.ready && !places && !heed_ && !state.note) ? tips.tips[state.tip % tips.tips.length] : "";
    return `<div class="views" id="views" aria-hidden="true"><img src="art/view_${VIEWS[state.view]}.jpg" alt=""></div>
      <div class="bar top" data-tauri-drag-region></div><div class="bar low"></div><img class="title" src="art/title.png" alt="HaveN Launcher">
      <div class="deck"><button class="badge l" data-to="realm" ${one ? `data-tab="mine" title="${safe(one.name)}"` : ""}><span class="slot"><img src="art/portal.png" alt=""></span><span><b>${tinted("HaveN clash", "brand")}</b><span class="soft">${lamp(one ? one.open !== false : realm.code)}<span class="${one ? "wider" : "wide"}">season 1, </span>${one ? `${one.count ?? "?"} playing` : realm.code ? "open" : "soon"}</span></span></button>
      ${state.me?.signedIn ? `<button class="badge r" data-to="friends" aria-label="friends"><span>${plate()}<span class="soft">${lamp(here)}${here || "no"} friend${here === 1 ? "" : "s"}<span class="wide"> online</span></span></span>${me_()}</button>` : `<button class="btn blue badge-in" id="signin">Sign in</button>`}
      <div class="box"><div class="says" aria-live="polite"><h1>${s.turns ? squares() : ""}<span>${places ? "jump back in" : words(s.name)}</span></h1>
        ${s.line ? `<p>${words(s.line)}</p>` : ""}
        ${state.load === null || !state.busy ? "" : `<span class="xp" role="progressbar" aria-valuenow="${state.load}" aria-valuemin="0" aria-valuemax="100"><i style="transform:scaleX(${state.load / 100})"></i></span>`}
        ${s.step ? steps(s.step) : ""}${places}${s.ready && state.mine.dev ? choices() : ""}${tip ? `<p>${words(tip)}</p>` : ""}</div>
        <div class="with">${state.game ? btn("red play long", "Close game", 'id="stop"') : btn(`${s.hue ?? ""} play ${s.word.length > 7 ? "long" : ""}`, s.word, `id="play" ${s.off ? "disabled" : ""}`)}${s.ready ? `<span class="soft">minecraft ${safe(state.me.game)}</span>` : ""}</div>${heed_}</div></div>`;
  },
  friends() {
    const f = state.friends, list = f?.friends ?? [];
    const face = (x) => `<span class="face">${x.face ? `<img src="${safe(x.face)}" alt="" loading="lazy">` : safe(x.name[0]?.toLowerCase())}</span>`;
    const crowd = (w) => (w.players === null ? "" : `, ${w.players}${w.most ? ` of ${w.most}` : ""} playing`);
    // (a world of another version of Minecraft can't be entered: that is told instead of a button that does not work)
    const go = (w) => (w.closed ? `<span class="soft">invite only</span>` : w.full ? `<span class="soft">full</span>` : !fits(w.version) ? `<span class="soft">needs minecraft ${safe(w.version)}</span>` : btn("green", "Join", `data-join="${safe(w.key)}"`));
    const row = (x) => (x.world ? `<div class="row tall">${face(x)}<span class="what"><span class="name">${safe(x.name.toLowerCase())}</span><span class="soft name">${safe(small(x.world.name))}${crowd(x.world)}</span></span><span class="end acts">${go(x.world)}</span></div>`
      : `<div class="row">${face(x)}<span class="name">${safe(x.name.toLowerCase())}</span><span class="end">${x.minecraft ? tinted("in minecraft", "means.go") : x.away ? tinted("away", "means.money") : online(x.online)}</span></div>`);
    const part = (name, all, how) => (all.length ? `<div class="row top"><span>${name}</span><span class="end">${all.length}</span></div>${all.map(how).join("")}` : "");
    const open = list.filter((x) => x.world).sort((a, b) => a.world.closed - b.world.closed || a.world.full - b.world.full), rest = list.filter((x) => !x.world);
    const inner = !state.me?.signedIn ? empty("twill", "Sign in to see your friends", "Your Xbox friends show up here, and who is playing right now.", btn("blue", "Sign in with Xbox", 'id="signin"'))
      : !f ? looking("Looking for your friends...") : f.state !== "ready" ? empty("ping", "I can't see your friends right now", f.message, btn("blue", "Try again", 'id="again"'))
      : !list.length ? empty("ping", "No friends here yet", "Add friends on Xbox or in Minecraft, and they show up here.")
      : part("open worlds", open, row) + part("online", rest.filter((x) => x.online).sort((a, b) => b.minecraft - a.minecraft), row) + part("offline", rest.filter((x) => !x.online), row);
    return window_("Friends", `${panel(inner, "list")}<p class="under">inviting friends, and saying yes to an invite, works inside minecraft.</p>`);
  },
  story() {
    const { chapters } = state.text.season, c = chapters[state.chapter], k = state.chapter;
    const slot = (x, i) => `<button class="slot ${x.text ? "gold" : "shut"}" data-chapter="${i}" aria-pressed="${i === k}" aria-label="chapter ${i + 1}, ${safe(small(x.name))}"><img src="art/${x.who}.png" alt="">${x.text ? "" : `<img class="lock" src="art/lock.png" alt="locked">`}</button>`;
    const slots = chapters.map(slot);
    slots.splice(3, 0, `<button class="slot gold" data-to="book" aria-label="the HaveN Clash trilogy"><img src="art/book.png" alt=""></button>`);
    return window_("Season 1", `<div class="quests"><div class="grid">${slots.join("")}</div>
      ${panel(`<div class="who"><img src="art/${c.who}.png" alt=""><div>${tinted(c.who, `people.${c.who}`)}<br><span class="soft">${safe(LOOKS.trade[c.who])}</span></div></div>
      <div class="told"><span class="soft">chapter ${k + 1} of ${chapters.length}</span><h2>${words(c.name)}</h2><p>${c.text ? words(c.text) : `finish chapter ${k} first. then ${tinted(c.who, `people.${c.who}`)} tells you this one in game.`}</p></div>`, "card", { box: "striped", frame: `style="--stripe:#${LOOKS.people[c.who][2]}"` })}</div>
      <div class="foot">${btn("green", "Play", 'data-to="home"')}${btn("gold", "Read the book", 'data-to="book"')}</div>`);
  },
  /** at the left what is in it, at the right the text, to scroll */
  book() {
    const b = state.text.book, ORDER = ["one", "two", "three"], all = b.books.flatMap((x) => x.chapters), open = all.filter((c) => c.text);
    const line = (c) => (c.text ? `<button data-read="${c.n}"><span>${c.n}. ${words(c.name)}</span></button>` : `<div class="shut"><span>chapter ${c.n}</span><img src="art/lock.png" alt="still sealed"></div>`);
    const first = (c) => b.books.findIndex((x) => x.chapters[0] === c);
    return window_("The book", `<div class="book"><nav class="toc" aria-label="chapters">${b.books.map((x, n) => `<h2>book ${ORDER[n]}: ${words(x.name)}</h2>${x.chapters.map(line).join("")}`).join("")}</nav>
      <div class="read" id="read" tabindex="0">${open.map((c) => `<section data-n="${c.n}">${first(c) < 0 ? "" : `<p class="plain">book ${ORDER[first(c)]}: ${words(b.books[first(c)].name)}</p>`}<h2>${c.n}. ${words(c.name)}</h2>${c.text.map((x) => `<p>${words(x)}</p>`).join("")}</section>`).join("")}
      <section class="ends"><img src="art/lock.png" alt=""><p class="plain">${words(b.sealed)}</p><p class="plain">${open.length} of ${all.length} chapters are open</p></section></div></div>`);
  },
  /** the game's menu, but ours: HaveN clash first, one's own worlds with their pictures, then realms and friends. A click goes right in */
  worlds() {
    const { list } = state.realms, code = state.text.realm.code, known = list?.realms ?? [], haven = known.find(isHaven), rest = known.filter((x) => x !== haven), fr = (state.friends?.friends ?? []).filter((f) => f.world && !f.world.closed && !f.world.full && fits(f.world.version));
    const some = state.worlds;
    const card = (w) => `<div class="world ${w.id === state.open ? "open" : ""}"><button ${w.gone ? `data-world="${safe(w.id)}"` : `data-go="${some.indexOf(w)}"`}><span class="shot-in">${w.face ? `<img src="${safe(w.face)}" alt="" decoding="async">` : `<img class="none" src="art/sky_ship.png" alt="">`}</span><b title="${safe(w.name.toLowerCase())}">${safe(w.name.toLowerCase())}</b><span class="soft">${w.gone ? `${w.copies} ${w.copies === 1 ? "copy" : "copies"} left` : w.played ? ago(w.played) : "never played"}</span></button>${w.gone ? "" : `<button class="about" data-world="${safe(w.id)}" aria-label="copies and more of ${safe(w.name.toLowerCase())}" aria-expanded="${w.id === state.open}">${icon("list")}</button>`}</div>`;
    const mine = some?.filter((w) => !w.gone) ?? [], gone = some?.filter((w) => w.gone) ?? [], one = theWorld();
    const line = (name, note, attrs) => `<button class="row tall" ${attrs}><span class="what"><span class="name">${safe(name.toLowerCase())}</span><span class="soft name">${safe(small(note))}</span></span></button>`;
    const far = [...rest.map((x) => line(x.name, x.open && !x.over ? `realm${x.count === null || x.count === undefined ? "" : `, ${x.count} playing`}` : "this realm is closed", x.open && !x.over ? `data-into="${safe(x.id)}"` : "disabled")), ...fr.map((f) => line(f.world.name, `${f.name.toLowerCase()}'s world`, `data-join="${safe(f.world.key)}"`))];
    const open = haven && haven.open && !haven.over;
    return `<img class="back" src="art/view_evening.jpg" alt=""><div class="bar top" data-tauri-drag-region></div><div class="bar low"></div><img class="title" src="art/title.png" alt="HaveN Launcher">
      <section class="menu"><div class="mine fill"><button class="first" ${open ? `data-into="${safe(haven.id)}"` : code && !haven ? 'id="join"' : 'data-to="realm"'}><img src="art/view_island.jpg" alt=""><span><b>${tinted("HaveN clash", "brand")}</b><span class="soft">${open ? `${haven.count ?? 0} playing now. press to play` : code && !haven ? "press to join the realm" : haven ? "the realm is closed right now" : "the realm opens soon"}</span></span></button>
        <h2>your worlds</h2><div class="shelf">${some === null ? `<p class="soft">looking for your worlds...</p>` : mine.length ? mine.map(card).join("") : `<p class="soft">no worlds yet. press new world to make your first one.</p>`}</div>${gone.length ? `<h2>thrown away in minecraft</h2><div class="shelf">${gone.map(card).join("")}</div>` : ""}</div>
        ${one ? aboutWorld(one) : panel(`<div class="row top">realms and friends</div>${far.join("") || `<div class="row soft">${!state.mine.realms && !list ? "no friend has an open world right now." : "nobody is playing right now."}</div>`}${state.mine.realms || list ? "" : `<button class="row tall" data-realm="connect"><span class="what"><span>show my realms</span><span class="soft">looks them up at microsoft</span></span></button>`}`, "list")}</section>
      <div class="menu-foot">${btn("", "Back", 'data-to="home"')}${btn("blue", "New world", 'data-plain="1"')}${btn("darkblue", "From a file", 'data-act="file"')}<span class="soft wide">or drop one on this window</span>${plate()}${me_()}</div>`;
  },
  /** until Minecraft's window is there: the same picture as the loading screen over the game (cover.html) */
  going() {
    return `<img class="back clear" src="art/view_${VIEWS[state.view]}.jpg" alt=""><div class="bar top" data-tauri-drag-region></div><div class="bar low"></div><img class="title" src="art/title.png" alt="HaveN Launcher">
      <div class="on-way"><div class="big">${/^haven clash$/i.test(state.to ?? "") ? tinted("HaveN clash", "brand") : safe(small(state.to ?? "minecraft"))}</div><div class="xp" role="progressbar" aria-label="loading"><i></i></div><div id="on-way" aria-live="polite">${words(state.says || "getting ready...")}</div></div>`;
  },
  /** the Index of the Discord, the same pages: all topics first, then one topic with its list of pages, and its little film on the first */
  learn() {
    const all = state.text.guide.topics, one = all.find((x) => x.id === state.topic), pic = (n) => `<span class="slot"><img src="art/guide/${n}.png" alt=""></span>`;
    if (!one) return window_("How to play", `<div class="fill parts">${all.map((x) => `<button class="panel" data-topic="${x.id}">${pic(x.art)}<span class="what"><b>${safe(small(x.name))}</b><span class="soft">${safe(small(x.line))}</span></span></button>`).join("")}</div>`);
    const k = Math.min(state.leaf, one.pages.length - 1), p = one.pages[k];
    return window_(one.name, `<div class="guide">${panel(one.pages.map((x, n) => `<button data-leaf="${n}" ${n === k ? 'aria-current="true"' : ""}>${safe(small(x.name))}</button>`).join(""), "", { tag: "nav", frame: 'aria-label="pages"' })}
      ${panel(`${k === 0 && one.film ? `<figure><video id="film" data-film="${one.film}" muted loop playsinline aria-label="a little film: ${safe(small(one.line))}"></video><figcaption id="says">${safe(small(one.says[0][1]))}</figcaption></figure>` : ""}
      <header>${pic(p.art)}<h2 style="color:#${p.colour}">${safe(small(p.title))}</h2></header>${p.text.map(said).join("")}`, "told", { attrs: 'id="leaf" tabindex="0"' })}</div>`, btn("blue", "All topics", 'data-topic=""'));
  },
  realm() {
    const r = state.text.realm, tab = state.tab, one = state.realms.one, own = !!one?.mine, making = own || tab === "packs" || tab === "news";
    // (the owner's tools: only for a realm of one's own, or for makers. A player of a realm sees who is there, and nothing to press by mistake)
    const tools = [...(state.mine.realm && (own || !making) ? [["mine", own ? "dashboard" : one?.name ?? "realm"]] : []), ...(making ? [["packs", "packs"], ["news", "messages"]] : [])];
    const parts = tab === "all" ? [] : [["all", "all realms"], ...(tab === "haven" ? [["haven", "HaveN clash"]] : tab === "get" ? [["get", "get a realm"]] : tools)];
    const tabs = parts.length ? `<div class="places" style="grid-template-columns:repeat(${parts.length},minmax(0,1fr))">${parts.map(([id, name]) => `<button class="btn ${id === tab ? "green" : id === "all" ? "darkblue" : "blue"}" data-tab="${id}" ${id === tab ? 'aria-current="true"' : ""}><span class="name">${words(name)}</span></button>`).join("")}</div>` : "";
    return window_("The realm", tabs + realms[tab](r));
  },
  /** the parts at the left, one plain list at the right: a small picture, the name, a few words, the value. Always in the same places */
  settings() {
    const { me, part, find } = state, set = isSet(), wait = unsaved();
    const news = (groups) => groups.some(([, rows]) => rows.some((r) => r.id in state.draft));
    const nav = PARTS.map(([id, art, groups]) => `<button data-part-of="${id}" ${id === part && !find ? 'aria-current="true"' : ""}>${icon(art)}<span>${id}</span>${news(groups) ? `<i class="lamp on" title="not saved yet"></i>` : ""}</button>`).join("");
    const save = `${wait ? btn("", "Undo", 'id="undo"') : ""}${btn("green", "Save changes", `id="save" ${wait ? "" : "disabled"}`)}`;
    const seek = `<label class="find ${find ? "on" : ""}">${icon("lens")}<input id="find" placeholder="search" value="${safe(find)}" aria-label="search the settings" maxlength="40" spellcheck="false" autocomplete="off"><button data-act="nofind" aria-label="empty the search">${sign("no")}</button></label>`;
    return window_("Settings", `<div class="guide sets"><div class="left">${seek}${panel(nav, "", { tag: "nav", frame: 'aria-label="parts of the settings"' })}</div><div class="side-by">${panel(find ? found(find) : part_(part), "", { attrs: 'id="rows"' })}
      ${part === "speed" && set && !find ? `<div class="foot">${btn("blue", "Best for my Mac", 'data-set="best" data-name="best for my mac"')}${me.inside?.graphics !== undefined ? btn("gold", "Smooth vibrant", 'data-set="vibrant" data-name="smooth vibrant"') : ""}</div>` : ""}</div></div>
      <p class="under note">${state.game ? "minecraft is open: changes count from its next start.<br>" : ""}NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.</p>`, save);
  },
  dev() {
    const d = state.dev, l = state.line, KIND = { bp: ["behavior", "means.go"], rp: ["resource", "rarity.rare"], skin: ["skins", "rarity.epic"] };
    const pack = (p) => `<div class="row tall pack"><span class="slot">${p.icon ? `<img src="${safe(p.icon)}" alt="">` : ""}</span><span class="what"><span class="name">${safe(p.name ?? p.folder)}</span><span class="soft">${p.fine ? `${tinted(KIND[p.kind][0], KIND[p.kind][1])} ${safe(p.version)}` : "its manifest.json can't be read"}</span></span>
      <span class="end acts"><button class="btn darkblue" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="folder">Folder</button>${d.editor ? `<button class="btn blue" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="edit">Edit</button>` : ""}<button class="btn gold" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="export" ${p.fine ? "" : "disabled"}>Export</button></span></div>`;
    const places = [["mojang", "com.mojang"], ["bp", "behavior"], ["rp", "resource"], ["worlds", "worlds"], ["logs", "logs"], ["kept", "replaced"]];
    const inside = !d ? `<div class="row soft">looking for your packs...</div>` : d.failed ? `<div class="row">${words(d.failed)}</div>` : d.packs.length ? d.packs.map(pack).join("") : `<div class="row soft">no packs yet. drop a .mcpack or .mcaddon on this window.</div>`;
    const how = l.on ? `${tinted("connected", "means.go")}. ${safe(l.said || "press reload after a change.")}` : !state.me?.inside?.link && !state.hopes.link ? "to reload from here, minecraft has to talk to this launcher. that is a setting of the game." : state.hopes.link ? "saved. close minecraft once, then this is switched on." : `in your world, type this in the chat: <button class="code" id="connect">/connect localhost:${d?.port ?? 19135}</button>`;
    return window_("Developer", `<div class="places">${places.map(([id, name]) => `<button class="btn darkblue" data-place="${id}">${name}</button>`).join("")}</div>
      ${panel(`<div class="row top"><span>your packs</span></div>${inside}
      <div class="row top"><span>update in game</span></div><div class="row tall"><span class="what"><span>${how}</span></span></div>
      <button class="row tall" data-set="auto"><span class="what"><span>reload by itself</span><span class="soft">each time you save a script or a function</span></span><span class="end">${flip(state.mine.auto)}</span></button>`)}
      <div class="foot">${btn("blue", "Import a pack", 'id="import"')}${btn("gold", "Export all", `id="export" ${d?.packs?.some((p) => p.fine) ? "" : "disabled"}`)}${l.on ? btn("green", "Reload", 'id="reload"') + btn("green", "Reload all", 'id="reload-all"') : btn("green", state.me?.inside?.link || state.hopes.link ? "Waiting for the game" : "Allow the reload line", `id="allow" ${state.me?.inside?.link || state.hopes.link ? "disabled" : ""}`)}</div>
      <p class="under">reload takes scripts and functions. reload all takes everything, and you enter the world again. for both you need cheats on.</p>`);
  },
};

// ------------------------------------------------------------------ the realm page's three parts
const ago = (ms) => { const m = Math.max(0, Math.round((Date.now() - ms) / 60000)); return m < 1 ? "just now" : m < 60 ? `${m} min ago` : m < 2880 ? `${Math.round(m / 60)} hours ago` : `${Math.round(m / 1440)} days ago`; };
/** is this one HaveN Clash itself? By its number, once the realm is open; before that its owner sees it by its name */
const isHaven = (x) => (state.text.realm.id ? x.id === state.text.realm.id : x.mine && /haven/i.test(x.name));
const realms = {
  /** HaveN Clash always first and biggest: this is its launcher. What a player has besides is a row below */
  all(r) {
    const { list, wrong } = state.realms, known = list?.realms ?? [], it = known.find(isHaven), rest = known.filter((x) => x !== it);
    const live = it?.open && !it.over, here = it?.count ?? null;
    const hero = `<article class="hero"><img class="hero-back" src="art/view_island.jpg" alt=""><img class="hero-mark" src="art/h.png" alt=""><div><h2>${tinted("HaveN clash", "brand")}</h2>
      <p>${it?.mine ? "your realm. season 1" : "season 1"}</p><p>${it ? `${online(live)}${here === null ? "" : `, ${here} playing`}` : r.code ? tinted("the realm is open", "means.go") : `<span class="soft">the realm opens soon</span>`}</p></div>
      <div class="hero-go">${it?.mine ? btn("green", "Dashboard", `data-realm="pick" data-id="${safe(it.id)}"`) : r.code ? (it ? btn("green", "Play", 'data-to="home"') : btn("green", "Join the realm", 'id="join"')) : ""}${btn(it?.mine || r.code ? "blue" : "green", "How to join", 'data-tab="haven"')}</div></article>`;
    const row = (x) => `<button class="row tall" data-realm="pick" data-id="${safe(x.id)}"><span class="what"><span class="name">${safe(x.name)}</span><span class="soft">${x.mine ? "yours" : "you are a member"}${x.count === null || x.count === undefined ? "" : `, ${x.count} playing`}</span></span><span class="end">${online(x.open && !x.over)}</span></button>`;
    const asked = (x) => `<div class="row tall"><span class="what"><span class="name">${safe(x.name)}</span><span class="soft">${safe(x.from || "somebody")} invites you</span></span><span class="end acts"><button class="btn green" data-realm="yes" data-id="${safe(x.id)}">Join</button><button class="btn red" data-realm="no" data-id="${safe(x.id)}">No</button></span></div>`;
    const below = !signedIn() ? empty("portal", "Your own realms", "Sign in, and they show up here.", btn("blue", "Sign in with Xbox", 'id="signin"'), "low")
      : list ? (rest.length || list.invites.length ? `<div class="row top"><span>${it ? "your other realms" : "your realms"}</span></div>${list.invites.map(asked).join("")}${rest.map(row).join("")}` : it ? `<div class="row soft">you have no other realm.</div>` : empty("portal", "No realm of your own yet", "You do not need one to play HaveN Clash.", "", "low"))
      : wrong && wrong !== "asking" ? empty("ping", "That did not work", wrong, btn("blue", "Try again", 'data-realm="connect"'), "low")
      : wrong || state.mine.realms ? looking("Looking for your realms...")
      : empty("portal", "Your own realms", "See who is playing, and open or close them.", btn("blue", "Show my realms", 'data-realm="connect"'), "low");
    const make = state.mine.dev && !it?.mine ? `<div class="row top">for makers</div><button class="row tall" data-tab="packs"><span class="what"><span>packs and messages</span><span class="soft">make a pack update, and tell your players on discord</span></span><span class="end">${plain()("open")}</span></button>` : "";
    return `${hero}${panel(below + make)}
      <div class="foot">${signedIn() && list ? `<input class="field" id="code-in" placeholder="a realm code" maxlength="60" spellcheck="false" autocomplete="off" aria-label="realm code">${btn("green", "Join with the code", 'data-realm="code"')}` : ""}${btn("gold", "Get your own realm", 'data-tab="get"')}</div>`;
  },
  haven(r) {
    return `<div class="two"><div class="panel"><img class="shot" src="art/view_island.jpg" alt="The island of HaveN Clash"></div>${panel(`<div class="row top">how to join</div>${r.steps.map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}
      <div class="row soft">joining is free. only the owner of a realm pays for it.</div>
      <div class="row top">rules</div>${r.rules.map((s) => `<div class="row">${words(s)}</div>`).join("")}`, "list")}</div>
      <div class="foot">${r.code ? btn("green", "Join the realm", 'id="join"') + btn("gold", "Copy the code", 'id="code"') : btn("", "Opens soon", "disabled")}${btn("blue", "Open our Discord", 'data-open="discord"')}</div>`;
  },
  /** like a server's page on Discord: it is told anew twice a minute */
  mine() {
    const { one, wrong } = state.realms;
    if (!one) return panel(wrong && wrong !== "asking" ? empty("ping", "I can't see your realm", wrong, btn("blue", "Try again", 'data-realm="look"')) : looking("Looking at your realm..."));
    const go = btn("green", "Play here", `data-into="${safe(one.id)}" ${one.open && !one.over ? "" : "disabled"}`);
    // (Microsoft tells only its owner who is there: a member gets one calm page and the way in)
    if (!one.mine && one.count === null) return `${panel(empty("portal", one.name, one.over ? "This realm is not paid for any more, so nobody can go in." : one.open ? "The realm is open. Only its owner can see who is playing." : "The realm is closed right now. Its owner can open it."))}<div class="foot">${go}</div>`;
    const flat = (name, told) => `<div class="row"><span class="soft">${name}</span><span class="end">${told}</span></div>`;
    const set = (what, name, note, shown) => `<button class="row tall" data-realm="set" data-what="${what}"><span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end">${shown}</span></button>`;
    const who = (p) => `<div class="row"><span class="face">${safe(p.name[0]?.toLowerCase())}</span><span class="name">${safe(p.name.toLowerCase())}</span><span class="end">${p.op ? `${tinted("op", "means.money")} ` : ""}${online(p.on)}</span></div>`;
    const people = one.people.length ? one.people.map(who).join("") : `<div class="row soft">${one.count === null ? "microsoft shows the players only to the owner." : "nobody is here right now."}</div>`;
    return `<div class="two dash">${panel(`<div class="count"><b>${one.count ?? "?"}</b><span><span class="name">${safe(one.name)}</span><br><span class="soft">${one.count === null ? "only its owner sees who is playing" : `of ${one.most ?? "?"} are playing`}${state.realms.at ? `, ${new Date(state.realms.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}` : ""}</span></span></div>
      ${one.mine ? `<div class="row top">settings</div>${set("open", "the realm", "when it is closed, nobody can come in", flip(one.open, one.open ? "open" : "closed"))}${set("may", "new players", "may build, or only look around", plain({ VISITOR: "look", MEMBER: "build", OPERATOR: "do all" })(one.may))}` : flat("the realm", online(one.open))}
      ${one.over || one.mine || one.members !== null || one.saved ? `<div class="row top">about it</div>` : ""}${one.over ? flat("paid", tinted("run out", "means.stop")) : one.mine && one.days !== null ? flat("paid for", `${one.days} more days`) : ""}${one.members !== null ? flat("members", one.members) : ""}${one.saved ? flat("last save", ago(one.saved)) : ""}${wrong && wrong !== "asking" ? `<div class="row soft">${words(wrong)}</div>` : ""}`, "list")}
      ${panel(`<div class="row top">players</div>${people}`, "list")}</div>
      <div class="foot">${go}${one.mine ? btn("blue", one.link ? "Copy the invite" : "Make an invite", 'data-realm="link"') : ""}${one.mine ? btn("darkblue", "Manage it", 'data-open="my realms"') : ""}</div>
      ${one.mine ? `<p class="under">manage it opens minecraft.net: worlds, members, backups and your plan are there.</p>` : ""}`;
  },
  /** what the realm has beside what is on this Mac. Microsoft tells the versions, but takes new packs only from Minecraft itself */
  packs() {
    const d = state.dev, there = state.realms.packs, mine = state.realms.one?.mine, picked = chosen(), raised = picked.some((p) => stands(p) !== "new") || !picked.length;
    const SAYS = { new: ["update ready", "means.go"], same: ["the realm has it", "place.sky"], old: ["the realm is newer", "means.stop"], none: ["not in the realm", "means.money"] };
    const row = (p) => { const it = realmOf(p), on = picked.includes(p), s = SAYS[stands(p)]; return `<button class="row tall pack" data-pick="${safe(p.kind)}/${safe(p.folder)}" aria-pressed="${on}"><span class="slot ${on ? "green" : ""}">${p.icon ? `<img src="${safe(p.icon)}" alt="">` : ""}</span><span class="what"><span class="name">${safe(p.name ?? p.folder)}</span><span class="soft">${tinted(p.kind === "bp" ? "behavior" : "resource", p.kind === "bp" ? "means.go" : "rarity.rare")} here ${safe(p.version)}${it ? `, in the realm ${safe(it.version)}` : ""}</span></span><span class="end">${on ? (there?.packs ? tinted(...s) : "picked") : `<span class="soft">not picked</span>`}</span></button>`; };
    const list = (d?.packs ?? []).filter((p) => p.fine && p.kind !== "skin"), foreign = (there?.packs ?? []).filter((x) => !list.some((p) => String(p.id).toLowerCase() === x.id));
    const inside = !d ? `<div class="row soft">looking...</div>` : d.failed ? `<div class="row">${words(d.failed)}</div>` : list.map(row).join("") || `<div class="row soft">there are no packs in your development folders yet.</div>`;
    const steps = [raised ? "close minecraft and press new version. the number goes up, so every device takes it anew." : "your new version is ready.", "open minecraft, press play, then realms, then the pencil beside your realm.", "under behavior packs and under resource packs: take the old one off and pick the new one.", mine ? "come back here. when the realm has it, it says so above." : "send your players a message."];
    return `${panel(`<div class="row top"><span>your packs</span><span class="end">${mine ? (there?.wrong ? words(there.wrong) : there ? "beside what the realm has" : "asking the realm...") : "no realm of yours is open here yet"}</span></div>${inside}
      ${foreign.map((x) => `<div class="row"><span class="soft">a ${x.kind === "bp" ? "behavior" : "resource"} pack that is not on this mac</span><span class="end">${safe(x.version)}</span></div>`).join("")}
      ${typeof there?.must === "boolean" ? `<button class="row tall" data-realm="must"><span class="what"><span>everybody takes the looks</span><span class="soft">who does not want the resource pack can't come in</span></span><span class="end">${flip(there.must)}</span></button>` : ""}
      <div class="row top">how it gets into the realm</div>${steps.map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}`)}
      <div class="foot">${btn("green", state.game ? "Close Minecraft first" : "New version", `data-realm="raise" ${picked.length && !state.game ? "" : "disabled"}`)}${btn("gold", "Save as a file", `data-realm="file" ${picked.length ? "" : "disabled"}`)}${btn("blue", "Tell the players", 'data-tab="news"')}</div>
      <p class="under">new version keeps a copy of the old files first. only minecraft itself can put packs into a realm.</p>`;
  },
  /** a message to the players, into a Discord channel, or as a DM to whoever asked the bot for them */
  news() {
    const n = state.news, l = n.link;
    if (!l) return `<div class="two">${panel(`<div class="row top">any discord server</div>${["open your server in discord. beside your news channel press the gear.", "press integrations, webhooks, new webhook, then copy webhook url.", "paste it here and press connect. it can only post in that one channel."].map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${s}</span></div>`).join("")}`, "list")}
      ${panel(`<div class="row top">with the HaveN bot, for DMs too</div>${["in your server type /launcher connect and pick your news channel.", "the bot shows you a link that only you can see. copy all of it.", "paste it here and press connect. DMs only go to people who pressed get HaveN mail."].map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}`, "list")}</div>
      <div class="foot"><input class="field" id="hook-in" type="password" placeholder="paste the link here" maxlength="300" spellcheck="false" autocomplete="off" aria-label="discord link">${btn("blue", "Connect Discord", 'data-news="connect"')}</div>
      <p class="under">the link is like a key: who has it can post there. it stays in your mac's keychain. show it to nobody.</p>`;
    const pick = (id, name, note) => `<button class="row tall" data-news="${id}"><span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end">${flip(n[id])}</span></button>`;
    return `<div class="two">${panel(`<div class="row top">what is new?</div><input class="field" id="news-title" maxlength="200" placeholder="a title, like update ${safe(chosen()[0]?.version ?? "1.0.1")}" value="${safe(n.title)}" aria-label="title"><textarea class="field" id="news-text" maxlength="1800" placeholder="write it in short, simple lines" aria-label="message">${safe(n.text)}</textarea>`, "list write")}
      ${panel(`<div class="row top">it goes to</div>${l.bot ? pick("channel", "the news channel", "posted by HaveN clash") + pick("dms", "DMs", "only people who pressed get HaveN mail") : `<div class="row tall"><span class="what"><span class="name">${safe(l.name)}</span><span class="soft">your channel. for DMs connect the HaveN bot</span></span></div>`}
      <div class="row top">how it looks</div><div class="letter"><b id="see-title"></b><p id="see-text"></p></div>${n.said ? `<div class="row">${words(n.said)}</div>` : ""}`, "list")}</div>
      <div class="foot">${btn("green", "Send", 'data-news="send"')}${btn("", "Disconnect", 'data-news="forget"')}</div>
      <p class="under">nobody gets a ping from this. it is sent when you press send, and never by itself.</p>`;
  },
  get(r) {
    const card = (p) => `<article class="panel plan"><h2>${tinted(p.name, p.look)}</h2><div><b>${safe(p.price)}</b> <span class="soft">a month</span></div><p>${safe(p.who)}<br>${safe(p.room)} for your worlds</p><p class="soft">${words(p.note)}</p>${p.where === "web" ? btn("green", "Get it on the web", 'data-open="realms pro"') : btn("blue", "How to get it", 'data-realm="how"')}</article>`;
    return `<div class="fill"><div class="plans">${r.plans.map(card).join("")}</div>
      <div class="panel" id="how"><div class="row top">how to get core or plus</div>${["Minecraft can't sell anything on a Mac yet. So use Minecraft on a phone, a tablet, a console or a Windows PC, just for buying.", "Sign in there with the same Microsoft account as here.", "Press Play, then Realms, and choose your plan.", "Come back here and press Connect. The realm belongs to your account, so it is in your Minecraft on the Mac too."].map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}</div></div>
      <div class="foot">${btn("gold", "Compare on minecraft.net", 'data-open="realms"')}${btn("blue", "Connect my realm", 'data-realm="connect"')}</div>
      <p class="under">to join HaveN clash you do not have to buy a realm. ask a grown up before you buy anything. you pay on minecraft.net, never here. prices are from there, december 2026, and can change.</p>`;
  },
};
/** asks for the list or the chosen realm; what is on the page stays there until the answer is here */
let asking = null;
function askRealms(quiet = false) {
  if (asking) return asking;
  const id = state.page === "realm" && state.tab === "all" ? null : state.mine.realm, r = state.realms;
  if (!quiet) { r.wrong = "asking"; if (state.page === "realm") show("realm", true); }
  asking = (id ? ask("realm", { what: "one", args: [id] }) : ask("realm", { what: "list", args: [] })).then((told) => {
    if (id && id !== state.mine.realm) return;
    Object.assign(r, { wrong: null, at: Date.now() }, id ? { one: told } : { list: told });
  }).catch((e) => { r.wrong = String(e); }).finally(() => { asking = null; const typing = document.activeElement?.matches("input,textarea"); if (["realm", "home"].includes(state.page) && !typing) show(state.page, true); });
  return asking;
}
function pick(id) {
  state.mine.realm = id;
  state.tab = "mine";
  Object.assign(state.realms, { one: null, wrong: null, packs: null });
  keep();
  if (state.page === "realm") show("realm", true);
  asking = null;
  return askRealms(true);
}
/** the packs that belong to the realm: those the player picked, else those the realm has already */
const realmOf = (p) => state.realms.packs?.packs?.find((x) => x.id === String(p.id).toLowerCase());
const chosen = () => { const all = (state.dev?.packs ?? []).filter((p) => p.fine && p.kind !== "skin"), by = state.mine.packs; return by ? all.filter((p) => by.includes(`${p.kind}/${p.folder}`)) : all.filter(realmOf); };
const over = (a, b) => { const [x, y] = [a, b].map((v) => String(v).split(".").map(Number)); for (let k = 0; k < 3; k++) if (x[k] !== y[k]) return x[k] > y[k] ? 1 : -1; return 0; };
const stands = (p) => { const it = realmOf(p); return it ? ["old", "same", "new"][over(p.version, it.version) + 1] : "none"; };
async function askPacks() {
  if (!state.dev || state.dev.failed) await look();
  const id = state.mine.realm;
  if (id && state.realms.one?.mine) state.realms.packs = await ask("realm", { what: "packs", args: [id] }).catch((e) => ({ wrong: String(e) }));
  if (state.page === "realm" && state.tab === "packs") show("realm", true);
}
async function raise() {
  const packs = chosen(), least = packs.map(realmOf).filter(Boolean).map((x) => [x.id, x.version]);
  const told = await ask("dev_raise", { packs: packs.map((p) => [p.kind, p.folder]), least }).catch((e) => void tell(String(e)));
  if (!told) return;
  await look();
  tell(`Done: ${told[0].now} is ready.`);
  if (!state.news.title) state.news.title = `Update ${told[0].now}`;
  show("realm", true);
}
/** the preview beside the message changes with every letter; the page itself is not drawn anew while somebody writes */
function preview() {
  if (!$("see-title")) return;
  const n = state.news;
  $("see-title").textContent = n.title || "a title";
  $("see-text").textContent = n.text || "your message";
}
async function onNews(b) {
  const n = state.news, what = b.dataset.news;
  if (what === "connect") {
    const link = $("hook-in").value;
    $("hook-in").value = "";
    if (!link.trim()) return tell("Paste the link first.");
    tell("One moment...");
    const told = await ask("news_connect", { link }).catch((e) => void tell(String(e)));
    if (told) { n.link = told; tell("Discord is connected."); }
  } else if (what === "forget") {
    if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
    await ask("news_forget").then(() => { n.link = null; }).catch((e) => tell(String(e)));
  } else if (what === "send") {
    if (!n.title.trim() && !n.text.trim()) return tell("Write something first.");
    if (n.link.bot && !n.channel && !n.dms) return tell("Pick where it goes first.");
    // (it can't be called back: it asks once, in the button itself)
    if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = !n.link.bot ? "send it now?" : n.channel && n.dms ? "post it and send DMs?" : n.dms ? "send the DMs?" : "post it now?"); }
    b.disabled = true;
    b.textContent = "sending...";
    const said = await ask("news_send", { title: n.title, text: n.text, channel: n.channel || !n.link.bot, dms: !!n.link.bot && n.dms }).catch((e) => void (n.said = String(e)));
    if (said) Object.assign(n, { said: `Sent. ${said}`, title: "", text: "" });
  } else n[what] = !n[what];
  if (state.page === "realm") show("realm", true);
}
async function changeRealm(what, value) {
  tell("One moment...");
  const told = await ask("realm", { what: "change", args: [state.mine.realm, what, value] }).catch((e) => void tell(String(e)));
  if (told) tell("Done.");
  await askRealms(true);
  return told;
}
async function joinRealm(code) {
  if (!code.trim()) return tell("Type the code first.");
  if (!signedIn()) return signIn();
  tell("One moment...");
  const told = await ask("realm", { what: "join", args: [code] }).catch((e) => void tell(String(e)));
  if (told) { tell(`You are in ${told.name}. It is now in your list of Realms in Minecraft.`); state.realms.list = null; }
  return told;
}
async function onRealm(b) {
  const { one } = state.realms;
  switch (b.dataset.realm) {
    case "connect": state.mine.realms = true; state.tab = "all"; keep(); return askRealms();
    case "look": return askRealms();
    case "pick": return pick(b.dataset.id);
    case "raise": return raise();
    case "file": return send(chosen().map((p) => [p.kind, p.folder]));
    case "must": await changeRealm("must", state.realms.packs.must ? "no" : "yes"); return askPacks();
    case "yes": case "no": await ask("realm", { what: "answer", args: [b.dataset.id, b.dataset.realm] }).catch((e) => tell(String(e))); return askRealms(true);
    case "code": if (await joinRealm($("code-in").value)) return askRealms(); return;
    case "how": return $("how").scrollIntoView({ block: "end" });
    case "link": { const url = one.link ?? (await changeRealm("link", ""))?.link; if (url) { await navigator.clipboard.writeText(url); tell("The invite is copied. Send it only to people you know."); } return; }
    case "set":
      if (b.dataset.what === "may") return changeRealm("may", one.may === "MEMBER" ? "VISITOR" : "MEMBER");
      // (closing throws everybody out: it asks once, in the button itself)
      if (one.open && !b.dataset.sure) { b.dataset.sure = 1; return void (b.querySelector(".end").textContent = one.count ? "close it for everybody?" : "close it?"); }
      return changeRealm("open", one.open ? "no" : "yes");
  }
}

let drawn = "", tabbed = [];
/** nothing moves for whoever asked macOS for that, or the launcher itself, and nothing that nobody sees */
const still = () => state.mine.still || document.hidden || matchMedia("(prefers-reduced-motion:reduce)").matches;
/** the side is drawn anew only where something changed, and the key that was pressed there stays under the finger */
function rail() {
  document.body.classList.toggle("slim", slimmed());
  const now = side(), at = document.activeElement?.closest?.(".side button"), again = at && (at.dataset.to ? `[data-to="${at.dataset.to}"]` : `[data-act="${at.dataset.act}"]`);
  if (now.every((part, k) => part === tabbed[k])) return;
  const open = () => document.querySelector(".go[aria-current]"), was = open(), from = was && [was.dataset.to, was.getBoundingClientRect().top];
  ["tabs", "below"].forEach((id, k) => { if (now[k] !== tabbed[k]) $(id).innerHTML = now[k]; });
  tabbed = now;
  // (the green plate slides from the page that was open to the one that is)
  const to = open(), way = from && to && to.dataset.to !== from[0] ? from[1] - to.getBoundingClientRect().top : 0;
  if (way && !still()) to.animate([{ transform: `translateY(${way}px)` }, { transform: "none" }], { duration: 170, easing: "cubic-bezier(.2,.7,.3,1)", pseudoElement: "::before" });
  if (again) document.querySelector(`.side ${again}`)?.focus({ focusVisible: false });
}
/** one of the realm's pixels is a whole number of the screen's own dots, however big the launcher is drawn (src/fit.rs): so every edge stays sharp */
function sharpen() {
  // (newer systems count the size of the page into devicePixelRatio already, older ones do not: then it is not a whole number of it)
  const size = Math.max(1, Math.round((8 * outerWidth) / innerWidth) / 8 || 1), dots = devicePixelRatio * (Number.isInteger(Math.round((8 * devicePixelRatio) / size) / 8) ? 1 : size);
  document.documentElement.style.setProperty("--p", `${Math.round(3 * dots) / dots}px`);
}
/** a page comes in from a little below: only when one goes to it, not when something on it is told anew */
let coming_in;
function turned() {
  const m = $("main");
  clearTimeout(coming_in);
  m.classList.add("in");
  coming_in = setTimeout(() => m.classList.remove("in"), 220);
}
const scrolls = () => $("rows") ?? $("leaf") ?? document.querySelector("main .fill");
/** what goes on below what one sees melts away at its foot, so that nobody takes the cut for the end */
const more = () => document.querySelectorAll(".fill,.toc").forEach((box) => box.classList.toggle("more", box.scrollHeight - box.clientHeight - box.scrollTop > 12));
function show(page = state.page, quiet = false) {
  const moved = page !== state.page || !quiet;
  if (state.page === "settings" && page !== "settings" && page !== "home" && unsaved()) tell("Your new settings are not saved yet. Go back and press save changes.");
  state.page = page;
  document.body.classList.toggle("whole", WHOLE.includes(page));
  watch();
  rail();
  if (moved) turned();
  // (on the home page only what is told changes while it is open: its pictures go on moving)
  if (!moved && page === "home" && document.querySelector(".deck")) {
    const next = document.createElement("div");
    next.innerHTML = draw.home();
    return document.querySelector(".deck").replaceWith(next.querySelector(".deck"));
  }
  const at = moved ? 0 : (scrolls()?.scrollTop ?? 0);
  const page_ = draw[page]();
  // (told again, and nothing is new: then nothing is drawn anew)
  if (!moved && page_ === drawn) return hint();
  // (somebody writes in a field while something else is told: they go on writing)
  const field = document.activeElement, typed = !moved && field?.matches?.("[data-own],#find") ? { id: field.id, at: [field.selectionStart, field.selectionEnd] } : null;
  // (and whoever goes by keyboard stays at the button they pressed)
  const spot = !moved && !typed && field?.closest?.("main") && [...field.attributes].find((a) => a.name.startsWith("data-"));
  $("main").innerHTML = drawn = page_;
  if (scrolls()) scrolls().scrollTop = at;
  more();
  if (typed) { const again = $(typed.id); again?.focus(); again?.setSelectionRange(...typed.at); }
  if (spot) document.querySelector(`main [${spot.name}="${CSS.escape(spot.value)}"]`)?.focus({ focusVisible: !mouse, preventScroll: true });
  if (page === "book") reading();
  if (page === "learn") film();
  hint(moved);
  if (page === "realm") preview();
  if (page === "photos") fillPhotos();
  if (moved && page === "photos") { state.photo = null; lookPhotos(); }
  if (moved && page === "fresh") state.fresh = false;
  if (page === "settings" && state.part === "my mac" && !state.disk && state.start?.engine.found) lookDisk();
  if (moved && page === "dev") look();
  if (moved && page === "realm") enter(state.tab);
  if (moved && page === "worlds") { state.open = null; look_up(); if (signedIn() && state.mine.realms) askRealms(true).then(() => state.page === "worlds" && show("worlds", true)); }
}
/** the worlds are read in the background, long before the player presses Play: so the menu is there at once */
async function look_up() {
  const now = await ask("my_worlds").catch(() => []), same = JSON.stringify(now) === JSON.stringify(state.worlds);
  state.worlds = now;
  if (!same && state.page === "worlds") show("worlds", true);
}
/** Play: to our own world menu, or right on, as the player has it in the settings */
const open_ = () => (state.mine.menu && !(state.mine.direct && state.mine.realm) ? show("worlds") : play());
/** the pictures on the home page: only the one that is seen, and the next one for the moment they change. Unpacked each of them holds 6 MB, so none is
 *  kept for later. While Minecraft runs, or somebody works in another program, nothing moves */
async function nextView() {
  if (state.page !== "home" || state.game || document.hidden || !document.hasFocus()) return;
  const next = (state.view + 1) % VIEWS.length;
  const box = $("views"), old = box?.lastElementChild;
  if (!box) return;
  const img = Object.assign(new Image(), { src: `art/view_${VIEWS[next]}.jpg`, alt: "", className: "new" });
  await img.decode().catch(() => {});
  state.view = next;
  box.append(img);
  setTimeout(() => old?.remove(), 1300);
}
/** what a setting does, beside the mouse as with an item in Minecraft, or under the row that the keyboard is on. Its last line: what it does to the speed */
let mouse = null;
function hint(gone = false) {
  const box = $("hint"), under = !gone && mouse && document.elementFromPoint(mouse.x, mouse.y), key = !mouse && document.activeElement;
  const row = state.page === "settings" && (under || key)?.closest?.("[data-set],[data-help]"), help = row && state.text.help[row.dataset.set ?? row.dataset.help];
  box.classList.toggle("on", !!help);
  if (!help) return;
  const id = row.dataset.set ?? row.dataset.help;
  if (box.dataset.id !== id) { box.dataset.id = id; box.innerHTML = `<b>${(ROWS[id] && safe(called(ROWS[id]))) || row.dataset.name || "what it shows"}</b><p>${safe(help.text)}</p><p class="speed ${help.kind}"><span>speed</span>${safe(help.speed)}</p>`; }
  const r = row.getBoundingClientRect(), at = mouse ?? { x: r.left + 40, y: r.bottom - 12 }, w = box.offsetWidth, h = box.offsetHeight;
  const low = at.y + 22 + h > innerHeight - 8;
  box.style.left = `${Math.min(at.x + 18, innerWidth - w - 8)}px`;
  box.style.top = `${Math.max(8, low ? at.y - h - 14 : at.y + 22)}px`;
}
/** what a part of the realm page needs to know, asked when it is opened */
function enter(tab) {
  if (tab === "all" ? state.mine.realms : tab === "mine" && state.mine.realm) { if (signedIn()) askRealms(true); }
  if (tab === "packs" || tab === "news") askPacks();
  if (tab === "news") ask("news_look").then((l) => { state.news.link = l; if (state.tab === "news" && state.page === "realm" && !document.activeElement?.matches("input,textarea")) show("realm", true); });
}
/** the debug display is there while the game runs, and in the settings, to see what one gets */
let watched = false;
function watch() {
  const on = state.mine.meter, now = on && state.mine.corner;
  if (now === watched) return;
  watched = now;
  ask("meter", { on, corner: state.mine.corner }).catch((e) => tell(String(e)));
}

// ------------------------------------------------------------------ the book: the chapter one is reading is marked at the left
function reading() {
  const box = $("read"), mark = () => {
    const now = [...box.querySelectorAll("[data-n]")].findLast((s) => s.offsetTop <= box.scrollTop + 60)?.dataset.n;
    document.querySelectorAll("[data-read]").forEach((b) => b.toggleAttribute("aria-current", b.dataset.read === now));
  };
  box.addEventListener("scroll", mark, { passive: true });
  mark();
}
let hide;
function tell(text) {
  $("toast").innerHTML = words(text);
  $("toast").classList.add("on");
  clearTimeout(hide);
  hide = setTimeout(() => $("toast").classList.remove("on"), Math.max(5000, 90 * String(text).length));
}
// (it can lie over a button: a click puts it away)
$("toast").addEventListener("click", () => $("toast").classList.remove("on"));

// ------------------------------------------------------------------ doing things
async function refresh() {
  state.start = await ask("start");
  localStorage.start = JSON.stringify(state.start);
  // (a new version says once what is new; not to somebody who is here for the first time)
  const was = localStorage.version ?? (localStorage.me ? "older" : null);
  if (was && was !== state.start.version) state.fresh = true;
  localStorage.version = state.start.version;
  show(state.page, true);
  if (!state.start.engine.found || !state.start.engine.supported) return;
  state.me = await ask("session").catch((e) => ({ failed: String(e) }));
  Object.assign(state.me, due); // (chosen meanwhile, and not written yet)
  state.game = !!state.me.running;
  if (!state.me.failed) localStorage.me = JSON.stringify(state.me); // (the next opening shows this at once, and asks meanwhile)
  show(state.page, true);
  await tune();
  await watched_();
  remember();
  if (state.me.game && state.worlds === null) look_up();
  if (state.me.signedIn) await meet();
  // (their picture may be new, or not fetched yet: asked once an opening, after everything else)
  if (state.me.signedIn && !faced) { faced = true; const face = await ask("my_face").catch(() => null); if (face && face !== state.me.face) { state.me.face = face; localStorage.me = JSON.stringify(state.me); show(state.page, true); } }
}
let faced = false;
/** how the last game ran: seen by the Rust side while it was open */
const watched_ = async () => { state.ran = await ask("how_it_ran").catch(() => null); if (state.ran?.wrong && !state.note) state.note = state.ran.wrong; if (state.page === "home") show("home", true); };
/** what would make Minecraft slow right now: asked while the home page is open, and never while the game runs */
async function check() {
  if (state.game || state.busy || way() !== "minecraft") return;
  const now = await ask("ready").catch(() => []), same = JSON.stringify(now) === JSON.stringify(state.ready);
  state.ready = now;
  if (!same && state.page === "home") show("home", true);
}
async function meet() {
  state.friends = await ask("friends").catch((e) => ({ state: "failed", message: String(e), friends: [] }));
  if (["home", "friends"].includes(state.page)) show(state.page, true);
}
/** can this Minecraft go there? 1.26.70 and 1.26.71 play together, 1.26.80 is another one */
const same = (v) => String(v).split(".").slice(0, 3).map(Number).map((n, k) => (k === 2 ? Math.floor(n / 10) : n)).join(".");
const fits = (version) => !version || !state.me?.game || same(version) === same(state.me.game);
/** into a friend's world. Minecraft gets the way there when it starts; one that is open already does not take it from outside */
async function joinWorld(key) {
  const who = state.friends?.friends?.find((f) => f.world?.key === key)?.name ?? "your friend";
  if (state.game) return tell(`Minecraft is open: press Play there, then Friends. ${who}'s world is in the list.`);
  if (!step().ready) { show("home"); return step().go?.(); }
  await play({ world: key }, `${who.toLowerCase()}'s world`);
}
async function long(what, args) {
  if (state.busy) return tell("One moment, I'm still busy with the last thing.");
  Object.assign(state, { busy: true, says: "", got: "", left: "", stopped: false });
  show(state.page, true);
  let fine = true;
  state.note = "";
  state.told = await ask(what, args).catch((e) => { fine = false; if (state.stopped) return; state.note = String(e); if (state.page !== "home") tell(state.note); });
  Object.assign(state, { busy: false, game: false, load: null, got: "", left: "", stopped: false });
  await refresh();
  return fine;
}
const signedIn = () => !!(state.me?.signedIn && state.me.store);

// ------------------------------------------------------------------ what is missing comes by itself: a new player only signs in
async function getGame(version) {
  const first = !version && state.me && !state.me.game;
  state.coming = version;
  const went = await long("get_game", { version });
  state.coming = null;
  if (went) state.newer = null;
  // (somebody's very first Minecraft here: it begins with what is fast on their Mac. Whoever has one keeps what they chose)
  if (went && first && state.me?.game) { put(best(), true); tell("Minecraft is set up for your Mac. You can change everything in the settings."); }
  if (state.page === "home") show("home", true);
  return went;
}
const notNow = () => { state.stopped = true; show("home", true); return ask("stop_load"); };
/** what this Mac still needs, in this order: the engine, the game, a newer game */
function missing() {
  const { start, me } = state;
  if (!start || state.game || way() !== "minecraft") return null;
  if (!start.engine.found || !start.engine.supported) return "engine";
  if (!signedIn()) return null;
  return me.game ? (state.mine.newest && state.newer) || null : "game";
}
const tried = new Set(); // (each once an opening: what did not work, or was not wanted now, waits for a click)
async function fill() {
  let what;
  while (!state.busy && (what = missing()) && !tried.has(what)) {
    tried.add(what);
    if (!(await (what === "engine" ? long("get_engine") : getGame(what === "game" ? null : what)))) return;
  }
}
/** asked at the start and every three hours: is there a newer Minecraft? Without an answer, nothing happens */
async function askNewer() {
  if (state.busy || state.game || way() !== "minecraft" || !signedIn() || !state.me.game) return;
  state.newer = await ask("newer").catch(() => null);
  if (state.page === "home") show("home", true);
  await fill();
}
async function signIn() {
  if (state.start && !state.start.engine.found) return step().go?.();
  const again = state.wants;
  state.wants = false;
  if (!(await long("sign_in"))) return;
  if (!signedIn()) return;
  tell("You are signed in. Welcome!");
  await fill();
  if (again && state.me?.game) await play(); // (they pressed Play before: it goes on by itself, once)
}
/** to: where it starts, {load: one's own world}, {realm} or {world: a friend's}; nothing: Minecraft's own menu. name: what the loading screen calls it */
async function play(to = {}, name = "") {
  state.tip += 1;
  // (the Mac may stand at another screen than when this was saved, and older versions told the engine another number)
  if (state.me?.vsync && !saved(ROWS.rate) && state.me.fps !== ENGINE(0, true, state.mine.sync)) put({ rate: 0 }, true);
  await (unsaved() ? save() : flush());
  const { cool, room, rest, apple, quick, direct, realm } = state.mine;
  // (without vsync only two frames in line would still hold Minecraft at the screen's own number: measured, 60 instead of 118)
  const buffer = value(ROWS.sync) !== "quick" || state.me?.vsync === false;
  if (state.busy) return tell("One moment, I'm still busy with the last thing.");
  const plain = !to.load && !to.realm && !to.world, into = plain && direct && realm ? { realm } : to;
  state.to = name || (into.realm && state.realms.one?.name) || "";
  localStorage.view = state.view;
  state.says = "";
  state.missed = false;
  if (state.mine.cover) show("going");
  const went = await long("play", { extras: { cool, room, rest, apple, buffer, quick, copies: state.mine.copies, realm: into.realm ?? null, world: into.world ?? null, load: into.load ?? null, cover: state.mine.cover ? state.to : null } });
  state.to = null;
  if (!went && !signedIn()) state.wants = true;
  if (state.page === "going") show("home");
  await watched_();
  look_up();
}
/** the player's choices are written once they stop clicking, one after the other, and always before the game starts */
let due = {}, timer, trouble = false, saving = Promise.resolve();
function flush() {
  clearTimeout(timer);
  if (state.busy) return void (timer = setTimeout(flush, 1500)); // (a download is on its way: what was chosen meanwhile waits for its end)
  const wish = due, hopes = { ...state.hopes };
  due = {};
  const went = (e) => { trouble = true; tell(String(e)); return refresh(); };
  // (each way to draw has its own speed boost: so what is saved is read anew after a change of it)
  if (Object.keys(wish).length) saving = saving.then(() => ask("save", { wish })).then(() => (wish.draw ? refresh() : null)).catch(went);
  // (while the game runs it would write its own settings over ours: they wait here)
  if (Object.keys(hopes).length) saving = saving.then(() => ask("save_inside", { wish: hopes })).then(() => {
    Object.assign((state.me.inside ??= {}), hopes);
    for (const [k, v] of Object.entries(hopes)) if (state.hopes[k] === v) delete state.hopes[k];
    keep();
  }).catch((e) => (String(e) === "open" ? null : went(e)));
  return saving;
}
/** the green button: everything that was changed in the settings counts now */
async function save() {
  if (!unsaved()) return;
  if (state.busy) return tell("One moment, I'm still busy with the last thing.");
  const { own, fex, ...rest } = state.draft;
  if (own !== undefined && state.game) return tell("Close Minecraft first: another engine can't be put in while it runs.");
  state.draft = {};
  trouble = false;
  put(rest, true);
  await flush();
  const other = async (what, args) => ask(what, args).catch((e) => { trouble = true; tell(String(e)); });
  if (own !== undefined) await other("engine_of", { own });
  if (fex !== undefined) await other("run_with", { fex });
  if (own !== undefined || fex !== undefined) await refresh();
  if ("room" in rest) ask("room", { on: state.mine.room && state.game });
  if (!trouble) tell(state.game ? "Saved. It counts from your next start." : "Saved.");
}
/** takes new values, wherever each of them lives. In the settings they wait for the save button */
function put(values, now = state.page !== "settings") {
  for (const [id, v] of Object.entries(values)) {
    const r = ROWS[id] ?? { at: id === "link" ? "inside" : "mine" };
    if (!now && !LIVE.includes(id)) { if (String(saved(r)) === String(v)) delete state.draft[id]; else state.draft[id] = v; }
    else if (["rate", "vsync", "sync"].includes(id)) {
      const vsync = values.vsync ?? state.me.vsync, rate = most(values.rate ?? saved(ROWS.rate) ?? 0, vsync);
      state.mine.sync = values.sync ?? state.mine.sync;
      const two = { fps: ENGINE(rate, vsync, state.mine.sync), vsync };
      state.mine.full = !rate;
      Object.assign(state.me, two); Object.assign(due, two);
    }
    else if (r.at === "mine") state.mine[id] = v;
    else if (r.at === "inside") state.hopes[id] = v;
    else { state.me[id] = v; due[id] = v; }
  }
  keep();
  show(state.page, true);
  clearTimeout(timer);
  timer = setTimeout(flush, 700);
}
/** what stops the short stands: in real games on one Mac 9 to 18 of 100 seconds had one with these two, most games without them 26 to 61. Not where they can't be chosen */
const FAST = () => ({ ...(state.start.engine.quick && !state.me.fex ? { quick: true } : {}), ...(state.me.older ? { older: false } : {}) });
/** what of Minecraft's own settings a plan may change: only those this version has */
const has = (values) => Object.fromEntries(Object.entries(values).filter(([id]) => ROWS[id].at !== "inside" || state.me.inside?.[id] !== undefined));
const done = (text) => tell(unsaved() ? `${text} Press save changes.` : state.page === "settings" ? `${text} You have it already.` : text);
/** what runs best on this Mac, and never heavier than the player has it */
function best() {
  const p = state.start.plans.find((x) => x.id === state.start.mac.best), lighter = Object.fromEntries(Object.entries(p.inside).map(([k, v]) => [k, Math.min(v, value(ROWS[k]) ?? v)]));
  return has({ ...wishes(p), ...lighter, ...FAST() });
}
/** a click on a setting takes its next value, as in the realm */
function change(id) {
  const next = (list, now) => list[(list.findIndex((v) => String(v) === String(now)) + 1) % list.length], plan = (name) => state.start.plans.find((p) => p.id === name);
  if (id === "auto") return put({ auto: !state.mine.auto });
  if (ROWS[id]?.at === "act") return ACTS[id]?.();
  if (id === "net") return checkNet();
  if (id === "all") return put(has(wishes(plan(next(["low", "medium", "high"], planned())))));
  if (id === "best") {
    // (it never makes anything heavier than the player has it: whoever sees 5 chunks keeps 5)
    if (value(ROWS.graphics) === 2 && state.start.mac.best !== "high") return change("vibrant");
    put(best());
    return done("This runs best on your Mac.");
  }
  // (vibrant visuals for this Mac: how big the picture is, and whether fewer but even frames are better, says how the last game with them ran: ran.rs)
  if (id === "vibrant") {
    const all = wishes(plan("vibrant")), next = state.ran?.next, even = next?.even && fewer();
    put(has({ ...all, ...FAST(), sync: "balanced", ...(state.ran?.vibrant ? { vsize: next.vsize } : {}), ...(even ? { rate: even } : {}) }));
    return done(next?.says ?? "Vibrant visuals, as light as they still look good.");
  }
  if (id === "sync") {
    const now = value(ROWS.sync), to = next(ROWS.sync.list(), now);
    return put(to === "half" ? { rate: half() } : { sync: to, ...(now === "half" ? { rate: 0 } : {}) });
  }
  if (id === "own" && state.page !== "settings") {
    const own = !state.start.engine.own;
    tell("One moment...");
    ask("engine_of", { own }).then(refresh).then(() => tell(state.start.engine.own === own ? "Done. It counts from your next start." : "That did not work, so everything stays as it was.")).catch((e) => tell(String(e)));
    return;
  }
  const r = ROWS[id], v = next(typeof r.list === "function" ? r.list() : r.list, value(r));
  if (r.at === "look") return shape({ [id]: v });
  // (the game listens to one's own choices only with "me", and then it can't choose the drawing size by itself)
  const mine = r.vibrant && (id !== "preset" || v === 2) ? { preset: 2, ...(id !== "vsize" && !value(ROWS.vsize) ? { vsize: 100 } : {}) } : {};
  put({ [id]: r.vibrant && id === "vsize" && v === 0 ? 50 : v, ...mine });
  if (id === "dev" && state.mine.dev) listen();
  if (id === "discord") activity();
  if (id === "size") ask("fit", { wish: v }).then(sharpen).catch(() => {});
  if (id === "updates" && state.mine.updates) askUpdate();
}
/** Discord's own program on this Mac gets it, if it is open (activity.rs) */
const activity = () => ask("activity", { wish: { on: state.mine.discord, text: state.mine.say, game: state.mine.saygame, picture: state.mine.pic } }).then(noted).catch(() => {});
const noted = (now) => { state.discord = now; if (state.page === "settings") show("settings", true); };
/** how the debug display looks lives on the Rust side: the display itself and the menu bar change it too */
const shape = (change) => ask("meter_look", { change }).then((look) => { state.look = look; if (state.page === "settings") show("settings", true); }).catch((e) => tell(String(e)));
/** once, the first time: the picture settings that suit this Mac. (Until 0.2 "high" drew at full Retina size, which was slow) */
async function tune() {
  if (localStorage.tuned || state.me.failed || state.me.fps === undefined || state.busy) return;
  localStorage.tuned = "2";
  const p = state.start.plans.find((x) => x.id === state.start.mac.best);
  if (state.me.fps === null || state.me.sharp) { const { fps, ...rest } = p.wish; put({ rate: fps, ...rest }, true); }
}

// ------------------------------------------------------------------ Developer mode
async function look() {
  state.dev = await ask("dev_look").catch((e) => ({ failed: String(e), packs: [] }));
  state.line = { ...state.line, on: !!state.dev.linked };
  if (state.page === "dev") show("dev", true);
}
const listen = () => ask("dev_link").catch((e) => tell(String(e)));
async function send(packs) {
  tell("Packing...");
  const name = await ask("dev_export", { packs }).catch((e) => void tell(String(e)));
  if (name) tell(`${name} is in your Downloads.`);
}
async function report() {
  tell("Writing it...");
  const { realm, packs, say, saygame, ...mine } = state.mine, { name, face, ...me } = state.me ?? {};
  const file = await ask("report", { about: { mine, me }, name: name ?? null }).catch((e) => void tell(String(e)));
  if (file) tell(`${file} is in your Downloads. Read it before you give it to somebody.`);
}
/** where packets get lost: at home, or behind the router (net.rs) */
async function checkNet() {
  if (state.net === "checking...") return;
  state.net = "checking...";
  show(state.page, true);
  const seen = await ask("net_look").catch(() => null);
  state.net = seen?.word ?? "press to check";
  show(state.page, true);
  tell(seen?.says ?? "I could not look. Please try again.");
}
const reload = (all) => ask("dev_reload", { all }).catch((e) => tell(String(e)));

/** what the buttons of the side and of the launcher itself do */
const ACTS = {
  nofind() { state.find = ""; show("settings", true); $("find")?.focus(); },
  file: () => bring(null),
  report: () => report(),
  mend,
  fresh: () => show("fresh"),
  whatnew: () => show("fresh"),
  update: () => { const u = state.update; return u.stuck ? ask("open", { what: "newest" }) : u.ready ? useUpdate() : ((u.asked = true), getUpdate()); },
  before: () => useUpdate(true),
  async version() {
    if (state.update?.version) return ACTS.update();
    state.asking = true;
    show(state.page, true);
    await askUpdate(true);
    state.asking = false;
    show(state.page, true);
    if (!state.update?.version) tell(navigator.onLine ? "You have the newest launcher." : "There is no internet right now.");
  },
  good() { put(changedSince()); state.note = ""; done("These settings ran well before."); show(state.page, true); },
  safe() { put(SAFE()); state.note = ""; done("Safe settings: nothing fancy, and nothing that is still new."); show(state.page, true); },
  devices: () => ask("open", { what: "devices" }),
  room() { Object.assign(state, { part: "my mac", find: "", disk: null }); show("settings"); },
  async clear(b) {
    if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
    tell("Clearing...");
    const freed = await ask("disk_clear").catch((e) => void tell(String(e)));
    if (freed !== undefined) tell(`Done. ${inMB(freed)} more are free now.`);
    state.disk = null;
    show("settings", true);
  },
  // (whoever folds it wants it so from now on; back to how it is by itself: the settings)
  fold() { state.mine.side = slimmed() ? "wide" : "slim"; keep(); show(state.page, true); },
};
document.addEventListener("click", async (e) => {
  const b = e.target.closest("button");
  if (!b || b.disabled) return;
  if (b.dataset.to === "learn") state.topic = "";
  if (b.dataset.act) return ACTS[b.dataset.act]?.(b);
  if (b.dataset.to) { if (b.dataset.to === "realm") state.tab = b.dataset.tab ?? "all"; return show(b.dataset.to); }
  if (b.dataset.open) return ask("open", { what: b.dataset.open }).catch((x) => tell(String(x)));
  if (b.dataset.chapter) { state.chapter = +b.dataset.chapter; return show("story", true); }
  if (b.dataset.topic !== undefined) { state.topic = b.dataset.topic; state.leaf = 0; return show("learn"); }
  if (b.dataset.leaf) { state.leaf = +b.dataset.leaf; show("learn", true); return void ($("leaf").scrollTop = 0); }
  if (b.dataset.tab) { state.tab = b.dataset.tab; state.news.said = ""; show("realm", true); return enter(state.tab); }
  if (b.dataset.news) return onNews(b);
  if (b.dataset.pick) { const id = b.dataset.pick, now = chosen().map((p) => `${p.kind}/${p.folder}`); state.mine.packs = now.includes(id) ? now.filter((x) => x !== id) : [...now, id]; keep(); return show("realm", true); }
  if (b.dataset.realm) return onRealm(b);
  if (b.id === "join") return joinRealm(state.text.realm.code);
  if (b.dataset.set) return change(b.dataset.set);
  if (b.dataset.take) { const [id, v] = b.dataset.take.split(":"); return String(value(ROWS[id])) === v ? undefined : change(id); }
  if (b.dataset.face) return put({ pic: b.dataset.face }, true), activity();
  if (b.dataset.line) { const id = b.dataset.line, { out } = state.look; return shape({ out: out.includes(id) ? out.filter((x) => x !== id) : [...out, id] }); }
  if (b.dataset.place) return ask("dev_open", { what: b.dataset.place, folder: null, edit: false }).catch((x) => tell(String(x)));
  if (b.dataset.pack) {
    const [kind, ...rest] = b.dataset.pack.split("/"), folder = rest.join("/");
    return b.dataset.do === "export" ? send([[kind, folder]]) : ask("dev_open", { what: kind, folder, edit: b.dataset.do === "edit" }).catch((x) => tell(String(x)));
  }
  if (b.id === "import") return bring(null);
  if (b.id === "export") return send(state.dev.packs.filter((p) => p.fine).map((p) => [p.kind, p.folder]));
  if (b.id === "reload" || b.id === "reload-all") return reload(b.id === "reload-all");
  if (b.id === "allow") return put({ link: true }, true);
  if (b.id === "connect") { await navigator.clipboard.writeText(b.textContent); return tell("Copied! Paste it in the chat of your world."); }
  if (b.dataset.read) return $("read").scrollTo({ top: document.querySelector(`[data-n="${b.dataset.read}"]`).offsetTop - 14, behavior: "smooth" });
  if (b.dataset.world !== undefined) return openWorld(b.dataset.world);
  if (b.dataset.worldDo) return worldDo(b);
  if (b.dataset.photo !== undefined) return openPhoto(b.dataset.photo || null);
  if (b.dataset.photoDo) return photoDo(b);
  if (b.dataset.partOf) { state.part = b.dataset.partOf; state.find = ""; $("rows").scrollTop = 0; return show("settings", true); }
  if (b.dataset.join) return joinWorld(b.dataset.join);
  if (b.dataset.go) { const w = state.worlds[+b.dataset.go]; return play({ load: w.id }, w.name); }
  if (b.dataset.into) return play({ realm: b.dataset.into }, state.realms.list?.realms.find((x) => x.id === b.dataset.into)?.name ?? "");
  if (b.dataset.plain) return play();
  if (b.id === "save") return save();
  if (b.id === "undo") { state.draft = {}; keep(); return show("settings", true); }
  if (b.id === "play") return step().go?.();
  if (b.id === "signin") return signIn();
  if (b.id === "newer") return getGame(state.newer);
  if (b.id === "signout") { if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); } state.friends = null; return long("sign_out"); }
  if (b.id === "again") return meet();
  if (b.id === "refresh") { state.me = null; show("settings", true); return refresh(); }
  if (b.id === "code") { await navigator.clipboard.writeText(state.text.realm.code); return tell("Copied!"); }
  // (closing Minecraft from outside loses what is not saved: it asks once, in the button itself)
  if (b.id === "stop") { if (b.dataset.sure) return ask("stop").catch((x) => tell(String(x))); b.dataset.sure = 1; b.textContent = "sure?"; }
});
document.addEventListener("pointermove", (e) => { mouse = { x: e.clientX, y: e.clientY }; if (state.page === "settings") hint(); });
document.addEventListener("scroll", () => { more(); if (state.page === "settings") hint(); if (state.page === "photos") fillPhotos(); }, { passive: true, capture: true });
document.documentElement.addEventListener("pointerleave", () => hint(true));
document.addEventListener("focusin", () => state.page === "settings" && !mouse && hint());
let typing;
document.addEventListener("input", (e) => {
  if (e.target.id === "find") return sift(e.target.value);
  const own = e.target.dataset?.own;
  if (own) { state.mine[own] = e.target.value; keep(); clearTimeout(typing); typing = setTimeout(activity, 900); return; } const id = { "news-title": "title", "news-text": "text" }[e.target.id]; if (id) { state.news[id] = e.target.value; preview(); } });
document.addEventListener("keydown", (e) => {
  if (e.key === "Tab") mouse = null;
  if (e.key === "Escape" && state.page === "worlds") return state.open ? openWorld(state.open) : show("home");
  if (e.key === "Escape" && state.page === "photos" && state.photo) return openPhoto(null);
  if (state.page === "settings") {
    if (e.key === "Escape" && state.find) { e.preventDefault(); return ACTS.nofind(); }
    if (e.key === "f" && e.metaKey) { e.preventDefault(); return $("find")?.select(); }
    // (from the search down into what it found, and from row to row)
    const all = [...document.querySelectorAll("#rows button.row:not(:disabled)")], at = all.indexOf(e.target), way = { ArrowDown: 1, ArrowUp: -1, Enter: at < 0 ? 1 : 0 }[e.key];
    if (way && (e.target.id === "find" || at >= 0)) {
      e.preventDefault();
      mouse = null;
      const to = all[at + way] ?? (at + way < 0 ? $("find") : null);
      return to?.focus({ focusVisible: true });
    }
  }
  const box = $("read") ?? $("leaf"), by = { ArrowDown: 72, ArrowUp: -72, PageDown: box?.clientHeight - 48, PageUp: 48 - box?.clientHeight, " ": box?.clientHeight - 48 }[e.key];
  if (box && by && !e.target.closest("button")) { e.preventDefault(); box.scrollBy({ top: by, behavior: "smooth" }); }
  if (state.page === "settings" && e.key === "s" && e.metaKey) { e.preventDefault(); save(); }
  // (command and a number: that page. command and comma: the settings, as in every app of a Mac)
  if (e.metaKey && !e.shiftKey && !e.altKey && !WHOLE.includes(state.page)) {
    const to = e.key === "," ? "settings" : SIDE().flatMap(([, ids]) => ids)[+e.key - 1];
    if (to) { e.preventDefault(); if (to === "realm") state.tab = "all"; if (to === "learn") state.topic = ""; show(to); }
  }
});
let sizing;
addEventListener("resize", () => { cancelAnimationFrame(sizing); sizing = requestAnimationFrame(() => { sharpen(); rail(); more(); }); });
for (const what of ["online", "offline"]) addEventListener(what, rail);
hear("say", (t) => { state.says = t; if (state.load === 100) Object.assign(state, { load: null, got: "", left: "" }); if (state.page === "home") show("home", true); else rail(); if ($("on-way")) $("on-way").innerHTML = words(t); });
const gb = (n) => (n / 1e9).toFixed(1);
hear("load", (l) => {
  Object.assign(state, { load: Math.min(100, Math.round((100 * l.done) / l.all)), got: `${gb(l.done)} of ${gb(l.all)} GB`, left: left(l.done, l.all) });
  if (state.page === "home") show("home", true); else rail();
});
hear("game", (on) => { state.game = on; state.load = null; if (on && state.page === "going") state.page = "home"; show(state.page, true); });
hear("arrived", (yes) => { if (yes || !state.to) return; state.missed = true; if (state.page === "home") show("home", true); });
hear("display", ({ on, wrong }) => { if (wrong) tell(wrong); state.mine.meter = on; watched = on && state.mine.corner; keep(); show(state.page, true); });
hear("activity", noted);
hear("update", (percent) => { if (state.update) state.update.load = percent; told_(); });
hear("look", (l) => { state.look = l; if (state.page === "settings") show("settings", true); });
hear("link", (l) => { state.line = l; if (l.fine === false) tell(`Minecraft says: ${l.said || "that did not work."}`); if (state.page === "dev") show("dev", true); });
hear("changed", (c) => {
  if (state.mine.dev && state.mine.auto && c.code && !c.rest) return reload(false);
  if (state.mine.dev && c.rest) tell("Your packs changed. Press reload all to see it.");
  if (state.page === "dev") look();
});
hear("tauri://drag-drop", ({ paths }) => { if (paths?.length) { if (state.mine.dev) show("dev"); paths.reduce((before, p) => before.then(() => bring(p)), Promise.resolve()); } });

(async () => {
  const names = ["season", "book", "guide", "realm", "tips", "colours", "help", "new"];
  (await Promise.all([...names.map(content), document.fonts.load("16px HaveN")])).slice(0, names.length).forEach((t, k) => (state.text[names[k]] = t));
  Object.assign(LOOKS, state.text.colours);
  try { state.me = JSON.parse(localStorage.me ?? "null"); state.start = JSON.parse(localStorage.start ?? "null"); Object.assign(state.mine, JSON.parse(localStorage.mine ?? "{}")); state.hopes = JSON.parse(localStorage.hopes ?? "{}"); state.draft = Object.fromEntries(Object.entries(JSON.parse(localStorage.draft ?? "{}")).filter(([id, v]) => ROWS[id] && (id !== "rate" || +v >= 0))); } catch { /* (nothing remembered) */ }
  if (state.mine.realm) state.mine.realms = true; // (connected before there was a list)
  // (the page may be a new one while the game runs: then the display is as it is, not as this page remembers it)
  state.look = await ask("meter_look", { change: null }).catch(() => null);
  if (typeof state.look?.on === "boolean") { state.mine.meter = state.look.on; watched = state.look.on && state.mine.corner; }
  sharpen();
  show("home");
  if (state.mine.dev) listen();
  activity();
  await refresh().catch((e) => tell(String(e)));
  setInterval(() => state.me?.signedIn && !document.hidden && !state.busy && meet(), 60000);
  // (the connected realm: twice a minute while its page is open, else every two minutes, and never behind other windows)
  let round = 0;
  setInterval(() => { round += 1; if (state.page === "realm" && state.tab === "packs" && !document.hidden) askPacks(); if ((state.mine.realm || (state.mine.realms && state.page === "realm")) && signedIn() && !document.hidden && !state.busy && (state.page === "realm" ? ["mine", "all"].includes(state.tab) : state.page === "home" && round % 4 === 0)) askRealms(true); }, 30000);
  if (state.mine.realm && signedIn()) askRealms(true);
  check();
  fill().then(askNewer);
  // (all that can wait does: first the page is there and calm)
  setTimeout(() => { if (state.mine.copies && !state.game && !state.busy) ask("keep_worlds").then((n) => n && look_up()).catch(() => {}); askUpdate(); }, 9000);
  setInterval(() => !state.game && askUpdate(), 6 * 3600 * 1000);
  setInterval(askNewer, 3 * 3600 * 1000);
  setInterval(nextView, 14000);
  setInterval(() => !document.hidden && state.page === "home" && check(), 30000);
  addEventListener("focus", check);
  setInterval(() => { state.tip += 1; if (state.page === "home" && !document.hidden) show("home", true); }, 12000);
})();
