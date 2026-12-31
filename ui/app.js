// The pages. What they say is in content/*.json, so new chapters, features or the realm's code need no change here. How they look: the realm's windows (style.css).
const $ = (id) => document.getElementById(id);
const content = (name) => fetch(`content/${name}.json`).then((r) => r.json());
const PAGES = [["home", "Home", "sky_ship"], ["friends", "Friends", "chat"], ["story", "Season 1", "skerry"], ["book", "The book", "book"], ["learn", "How to play", "generator"], ["realm", "The realm", "portal"], ["settings", "Settings", "gear"]];
const DEV = ["dev", "Developer", "hal"]; // (only with Developer mode switched on)
const VIEWS = ["friends", "island", "dock", "market", "farm", "chests", "auction", "evening"];
const BEHIND = { friends: "friends", story: "dock", book: "evening", learn: "farm", realm: "island", settings: "auction", dev: "market" };
const state = { page: "home", start: null, me: null, friends: null, busy: false, game: false, says: "", note: "", wants: false, load: null, chapter: 0, spread: 0, text: {}, tip: 0, tab: "all", realms: { list: null, one: null, wrong: null, at: 0, packs: null }, news: { link: null, title: "", text: "", channel: true, dms: false, said: "" }, dev: null, line: {}, hopes: {}, mine: { cool: true, room: true, meter: false, corner: "top right", apple: false, buffer: false, dev: false, auto: true, realm: null, realms: false, packs: null, game: "minecraft", newest: true, quick: false, direct: false }, ready: [], newer: null, coming: null, stopped: false, got: "" };
/** the launcher's own switches are remembered here; what the player wished for inside Minecraft waits until the game is closed */
const keep = () => { localStorage.mine = JSON.stringify(state.mine); localStorage.hopes = JSON.stringify(state.hopes); };

/** what it is doing, with how much of a download is there */
const far = (says) => (state.got ? says.replace(/\.+$/, "") + state.got : says);
/** Cinnabar's own launcher is only for trying things out: players never get it (the plan is its game part inside this launcher) */
/** switched off for now (the user, 30 December 2026): the row in the settings is gray, and Play is always Minecraft */
const CINNABAR = false;
const way = () => (CINNABAR && state.mine.dev ? state.mine.game : "minecraft");

// ------------------------------------------------------------------ what the big button does now (green goes, blue opens something, as in the realm)
function step() {
  const { start, me } = state;
  if (state.game) return { word: "Playing", line: "Have fun!", off: true };
  if (state.busy) return state.coming ? { word: "Not now", line: state.stopped ? "Stopping it..." : far(state.load === null ? state.says : `Getting the new Minecraft ${state.coming}`), hue: "blue", off: state.stopped, turns: true, go: notNow } : { word: "Wait", line: far(state.says || "Working on it..."), off: true, turns: true };
  if (way() === "cinnabar" && start) return start.cinnabar ? { word: "Play", line: state.note || "Cinnabar is ready. The first time, you sign in inside it.", hue: "green", go: () => ask("play_cinnabar").then(() => tell("Cinnabar opens now.")).catch((e) => tell(String(e))) }
    : { word: "Get it", line: state.note || "Downloads Cinnabar, about 100 MB. It is free.", hue: "blue", go: () => long("get_cinnabar") };
  if (!start) return { word: "Loading", line: "Getting ready...", off: true, turns: true };
  if (!start.engine.found) return { word: "Set up", line: state.note || "First I get the part that runs Minecraft on your Mac. It is free, and 914 MB big.", hue: "blue", go: () => long("get_engine").then(fill) };
  if (!start.engine.supported) return { word: "Update", line: state.note || "The part that runs Minecraft is too old. I get the new one, 914 MB.", hue: "blue", go: () => long("get_engine").then(fill) };
  if (!me) return { word: "Loading", line: "Looking for your account...", off: true, turns: true };
  if (me.failed) return { word: "Try again", line: me.failed, hue: "blue", go: refresh };
  if (!me.signedIn || !me.store) return { word: "Sign in", line: state.note || (me.signedIn ? "One step is missing: the Microsoft Store has to know that you own Minecraft." : "Sign in with the Microsoft account that owns Minecraft."), hue: "blue", go: signIn, marks: true };
  if (!me.game) return { word: "Get game", line: state.note || "Downloads your own Minecraft from the Microsoft Store.", hue: "blue", go: () => getGame(null), marks: true };
  return { word: "Play", line: state.note || `Minecraft ${me.game} is ready`, hue: "green", go: play, tip: true };
}

// ------------------------------------------------------------------ the pieces
const btn = (hue, text, attrs = "") => `<button class="btn ${hue}" ${attrs}>${words(text)}</button>`;
const plate = () => (state.me?.signedIn ? `<span class="plate">${safe(String(state.me.name ?? "signed in").toLowerCase())}</span>` : "");
const online = (yes) => tinted(yes ? "online" : "offline", yes ? "means.go" : "means.stop");
const squares = () => `<span class="squares" aria-hidden="true">${[0, 1, 2, 7, 0, 3, 6, 5, 4].map((k) => `<i style="animation-delay:${(k * 0.15 - 1.2).toFixed(2)}s"></i>`).join("")}</span>`;
/** what works and what is still missing, one mark each */
const mark = (yes, text) => `<span>${sign(yes ? "yes" : "no", yes ? "#86d858" : "#f0524a")}${text}</span>`;
const marks = (me) => `<p class="marks">${mark(me.signedIn, "xbox")}${mark(me.store, "microsoft store")}${mark(me.game, "minecraft")}</p>`;
const window_ = (title, inner, page = state.page) => `<img class="back" src="art/view_${BEHIND[page]}.jpg" alt=""><section class="win"><header data-tauri-drag-region><h1>${words(title)}</h1>${plate()}</header>${inner}</section>`;
const empty = (art, title, line, more = "") => `<div class="empty"><img src="art/${art}.png" alt=""><h2>${words(title)}</h2><p>${words(line)}</p>${more}</div>`;

// ------------------------------------------------------------------ the settings: where each lives, what it may be, what it says
const LEVEL = { low: 1, medium: 2, high: 3 };
const level = (l) => (LEVEL[l] ? `<span class="${l}"><span class="blocks">${[1, 2, 3].map((n) => `<i class="${n <= LEVEL[l] ? "lit" : ""}"></i>`).join("")}</span>${l}</span>` : `<span class="soft">${l}</span>`);
const flip = (yes, word = yes ? "on" : "off") => `<span class="${yes ? "on" : "off"}"><span class="switch"></span>${word}</span>`;
const plain = (names = {}) => (v) => `<span class="value">${names[v] ?? v}</span>`;
// at: "me" Blockintosh, "inside" Minecraft's own (0 and 1), "mine" this launcher
const S = (at, id, name, note, list = null, show = null, more = {}) => ({ at, id, name, note, list: list ?? (at === "inside" ? [0, 1] : [false, true]), show: show ?? ((v) => flip(!!v)), ...more });
const SETTINGS = [
  ["how minecraft runs", [
    S("mine", "game", "play with", "minecraft is the real game. cinnabar is a bedrock game written from scratch for speed. it is not finished: HaveN clash can look wrong in it, and some servers may ban it", ["minecraft", "cinnabar"], CINNABAR ? plain() : () => `<span class="soft">cinnabar is off for now</span>`, { off: !CINNABAR, if: () => state.mine.dev && state.start && "cinnabar" in state.start }),
    S("mine", "newest", "newest minecraft", "a new version comes by itself when you open the launcher, about 2 GB. realms need the newest one"),
    S("engine", "own", "engine", "HaveN's own one can do more. it is made from blockintosh, and your worlds stay the same", [false, true], plain({ false: "blockintosh", true: "HaveN" }), { if: () => state.start?.engine.found && state.start.engine.other }),
    S("me", "fex", "run with", "rosetta is the normal way. fex is newer and may be faster, but it needs macos 27. its first start takes longer", [false, true], (on) => plain({ false: "rosetta", true: "fex" })(on) + (on && parseInt(state.start?.mac.system) < 27 ? `<span class="needs">macos 27 required</span>` : "")),
    S("me", "draw", "who draws", "apple is the normal way. mullion is newer and needs less memory, but it is not finished", ["apple", "mullion"], plain()),
    S("mine", "quick", "faster waiting", "new, try it. less work for your mac between two frames. turn it off if minecraft freezes", null, null, { if: () => state.start?.engine.quick && !state.me?.fex }),
    S("mine", "direct", "start in my realm", "new, try it. play takes you straight into the realm you connected", null, null, { if: () => state.start?.engine.realm && state.mine.realm }),
  ]],
  ["picture", [
    S("me", "sharp", "full retina picture", "sharper, but four times the work for your mac"),
    S("me", "scale", "speed boost", "the game draws a smaller picture, and your mac makes it big again", ["off", "1.5", "1.75", "2"], (v) => flip(v !== "off", v === "off" ? "off" : `x${v}`)),
    S("me", "edge", "sharpen", "clears up the picture of the speed boost", ["auto", "0", "10", "15", "25"], plain({ auto: "by itself", 0: "off", 10: "a little", 15: "more", 25: "a lot" }), { if: () => state.me.scale !== "off" }),
    S("me", "fps", "frames a second", "fewer frames keep your mac cool and the game even", [30, 60, 90, 120, 0], plain({ 0: "no limit" })),
    S("me", "vsync", "smooth frames", "waits for your screen, so the picture never tears"),
    S("mine", "buffer", "one more frame in line", "steadier frames, but the mouse feels a bit slower"),
    S("mine", "room", "room for other apps", "minecraft runs slower while you are in another app. turn it off while friends play in your world"),
    S("mine", "cool", "keep my mac cool", "fewer frames when your mac gets hot", null, null, { if: () => state.start?.engine.cools }),
  ]],
  ["inside minecraft", [
    S("inside", "graphics", "graphics", "vibrant visuals looks best and is the slowest by far", [0, 1, 2], plain({ 0: "simple", 1: "fancy", 2: "vibrant visuals" })),
    S("inside", "distance", "how far you see", "the biggest one. on your plot, 6 to 10 is plenty", [80, 96, 128, 160, 192, 256, 352, 512], (v) => plain()(`${Math.round(v / 16)} chunks`)),
    S("inside", "edges", "smooth edges", "makes slanted lines smooth", [1, 2, 4], plain({ 1: "off", 2: "x2", 4: "x4" })),
    S("inside", "light", "smooth light", "soft shadows in corners"),
    S("inside", "leaves", "see through leaves", "off makes trees quicker to draw"),
    S("inside", "sky", "nice sky", "the glow of the sun and the sunrise"),
    S("inside", "clouds", "clouds", "off saves a little"),
    S("inside", "sway", "walking sway", "the picture moves with your steps. costs nothing"),
  ]],
  ["vibrant visuals", [
    S("inside", "preset", "who chooses", "the game chooses by itself, or you choose below", [0, 1, 2], plain({ 0: "the game: fast", 1: "the game: pretty", 2: "me" })),
    S("inside", "vsize", "drawing size", "the biggest one. smaller is much faster, and menus stay sharp", [0, 50, 66, 75, 100], (v) => plain({ 0: "by itself", 100: "full" })(v === 0 || v === 100 ? v : `${v}%`)),
    S("inside", "vsoft", "making it big again", "simple is faster, fine is clearer", [0, 1], plain({ 0: "fine", 1: "simple" })),
    S("inside", "vfar", "how far you see", "only counts in vibrant visuals", [8, 10, 12, 16, 20, 24], (v) => plain()(`${v} chunks`)),
    S("inside", "shadows", "shadows", "how sharp and how far", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "fog", "light in the fog", "sun rays through mist. costs a lot", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "mirror", "reflections", "shiny water and metal", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "lamps", "light of lamps", "high makes torches and lanterns throw shadows", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "vclouds", "clouds", "how far they reach", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "half", "light at half size", "a bit softer light, less work"),
  ].map((r) => ({ ...r, vibrant: true, if: () => value(ROWS.graphics) === 2 && value(r) !== undefined }))],
  ["watch how it runs", [
    S("mine", "meter", "debug display", "fps, a graph and what slows you down, in full screen too. control + option + d turns it on and off, or the H at the top of your screen"),
    S("look", "much", "what it shows", "only the number is the smallest. the arrows on the display change this too", ["fps", "graph", "all"], plain({ fps: "only fps", graph: "fps and graph", all: "everything i pick" }), { if: () => state.mine.meter && state.look }),
    S("look", "out", "", "", null, null, { if: () => state.mine.meter && state.look?.much === "all" }),
    S("look", "big", "how big", "smaller hides less of the game", [75, 100, 125, 150], plain({ 75: "small", 100: "normal", 125: "big", 150: "very big" }), { if: () => state.mine.meter && state.look }),
    S("look", "solid", "see through", "so you see the game behind it", [100, 80, 55], plain({ 100: "no", 80: "a bit", 55: "a lot" }), { if: () => state.mine.meter && state.look }),
    S("mine", "corner", "where it stands", "a corner of your screen, or drag it anywhere", ["top right", "top left", "bottom left", "bottom right"], plain(), { if: () => state.mine.meter }),
    S("mine", "apple", "apple's own display", "drawn into the game by your mac. works in full screen too"),
  ]],
  ["if something is wrong", [
    S("me", "older", "older metal", "only if the picture flickers or breaks"),
    S("me", "fresh", "fresh start", "only if minecraft hangs while it loads"),
  ]],
  ["for developers", [S("mine", "dev", "developer mode", "com.mojang, your packs, import, export and reload", null, null, { if: () => true })]],
];
const REPORT = `<button class="row tall" id="report"><span class="what"><span>problem report</span><span class="soft">a file about your last start, for whoever helps you. your name and sign-in are not in it, and it is sent nowhere</span></span><span class="end">${plain()("make one")}</span></button>`;
/** the rows of the debug display (meter.js), to pick from */
const PARTS = { slowest: "slowest frame", picture: "picture", chip: "graphics chip", work: "game's work", helper: "wine helper", memory: "memory", disk: "disk", heat: "heat", tip: "tips" };
const picks = () => `<div class="row tall picks">${Object.entries(PARTS).map(([id, name]) => { const on = !state.look.out.includes(id); return `<button class="btn ${on ? "green" : ""}" data-part="${id}" aria-pressed="${on}">${name}</button>`; }).join("")}</div>`;
const ROWS = Object.fromEntries(SETTINGS.flatMap(([, rows]) => rows).map((r) => [r.id, r]));
const value = (r) => (r.at === "engine" ? state.start?.engine?.[r.id] : r.at === "inside" ? state.hopes[r.id] ?? state.me?.inside?.[r.id] : state[r.at]?.[r.id]);
/** which of the three plans is set: everything a plan names counts, as far as this Minecraft has it */
const planned = () => state.start.plans.find((p) => Object.entries({ ...p.wish, ...p.inside }).every(([id, v]) => id === "edge" || value(ROWS[id]) === undefined || value(ROWS[id]) === null || String(value(ROWS[id])) === String(v)))?.id ?? "mixed";

/** what Play starts, in the panel beside it: the green word opens the other choices above it */
const NAMES = { game: { minecraft: "minecraft", cinnabar: "cinnabar" }, own: { true: "HaveN", false: "blockintosh" } };
function choice(id, title) {
  const now = id === "game" ? way() : String(value(ROWS[id])), row = ROWS[id], open = !row.if || row.if();
  const one = (v) => { const off = v !== now && row.off; return `<button data-take="${id}:${v}" aria-pressed="${v === now}" ${off ? "disabled" : ""}>${v === now ? sign("yes", "#86d858") : "<i></i>"}${NAMES[id][v]}${off ? " (off for now)" : ""}</button>`; };
  return `<span class="choice">${title} ${open ? `<button class="chosen" aria-haspopup="true">${NAMES[id][now]}</button><span class="others">${row.list.map((v) => one(String(v))).join("")}</span>` : `<span class="only">${NAMES[id][now]}</span>`}</span>`;
}
const choices = () => (state.start?.engine?.found ? `<div class="choices">${choice("game", "play with")}${choice("own", "engine")}</div>` : "");

const draw = {
  home() {
    const s = step(), here = state.friends?.friends?.filter((f) => f.online).length ?? 0, { realm, tips } = state.text;
    return `<div class="views" aria-hidden="true">${VIEWS.map((v, k) => `<img src="art/view_${v}.jpg" alt="" style="animation-delay:${k * 8 - 1.3}s">`).join("")}</div>
      <div class="bar top" data-tauri-drag-region></div><div class="bar low"></div><img class="title" src="art/title.png" alt="HaveN Clash">
      <div class="deck"><div class="corner l"><div>${tinted("HaveN Clash", "brand")}</div><div class="soft">season 1</div>${state.mine.realm && state.realms.one ? `<button data-to="realm" data-tab="mine" title="${safe(state.realms.one.name)}">realm: ${state.realms.one.count ?? "?"} playing</button>` : `<button data-to="realm">${realm.code ? "the realm is open" : "realm opens soon"}</button>`}</div>
      <div class="corner r">${plate() || `<button class="plate" id="signin">sign in</button>`}${state.me?.signedIn ? `<button data-to="friends">${here || "no"} friend${here === 1 ? "" : "s"} ${online(true)}</button>` : ""}</div>
      <div class="box"><div><div class="now" aria-live="polite">${s.turns ? squares() : ""}<span>${words(s.line)}</span></div>
        ${s.tip && !state.game ? choices() : ""}
        ${state.load === null ? "" : `<div class="xp" role="progressbar" aria-valuenow="${state.load}" aria-valuemin="0" aria-valuemax="100"><i style="width:${state.load}%"></i></div>`}
        ${s.marks ? marks(state.me) : ""}
        ${s.tip && state.newer ? `<p class="heed">Minecraft ${safe(state.newer)} is new, and realms need it. <button id="newer">get it</button></p>` : s.tip && !state.game && state.ready.length ? `<p class="heed">${words(state.ready[0].text)}${state.ready[0].fix ? ` <button data-open="${state.ready[0].fix}">open settings</button>` : ""}</p>` : s.tip || state.game || state.busy ? `<p>${words(tips.tips[state.tip % tips.tips.length])}</p>` : ""}</div>
        ${state.game ? btn("red play long", "Close game", 'id="stop"') : btn(`${s.hue ?? ""} play ${s.word.length > 7 ? "long" : ""}`, s.word, `id="play" ${s.off ? "disabled" : ""}`)}</div></div>`;
  },
  friends() {
    const f = state.friends, list = f?.friends ?? [];
    const row = (x) => `<div class="row"><span class="face">${x.face ? `<img src="${safe(x.face)}" alt="" loading="lazy">` : safe(x.name[0]?.toLowerCase())}</span><span class="name">${safe(x.name.toLowerCase())}</span><span class="end">${x.minecraft ? tinted("in minecraft", "means.go") : x.away ? tinted("away", "means.money") : online(x.online)}</span></div>`;
    const inner = !state.me?.signedIn ? empty("twill", "Sign in to see your friends", "Your Xbox friends show up here, and who is playing right now.", btn("blue", "Sign in with Xbox", 'id="signin"'))
      : !f ? empty("ping", "Looking for your friends...", "") : f.state !== "ready" ? empty("ping", "I can't see your friends right now", f.message, btn("blue", "Try again", 'id="again"'))
      : !list.length ? empty("ping", "No friends here yet", "Add friends on Xbox or in Minecraft, and they show up here.")
      : `<div class="row top"><span>${list.filter((x) => x.online).length} of ${list.length} online</span></div>${[...list].sort((a, b) => b.online - a.online || b.minecraft - a.minecraft).map(row).join("")}`;
    return window_("Friends", `<div class="panel fill list">${inner}</div><p class="under">to invite a friend: open the menu in minecraft, press invite and pick your friend.</p>`);
  },
  story() {
    const { chapters } = state.text.season, c = chapters[state.chapter], k = state.chapter;
    const slot = (x, i) => `<button class="slot ${x.text ? "gold" : "shut"}" data-chapter="${i}" aria-pressed="${i === k}" aria-label="chapter ${i + 1}, ${safe(small(x.name))}"><img src="art/${x.who}.png" alt="">${x.text ? "" : `<img class="lock" src="art/lock.png" alt="locked">`}</button>`;
    const slots = chapters.map(slot);
    slots.splice(3, 0, `<button class="slot gold" data-to="book" aria-label="the HaveN Clash trilogy"><img src="art/book.png" alt=""></button>`);
    return window_("Season 1", `<div class="quests"><div class="grid">${slots.join("")}</div>
      <div class="panel card" style="--stripe:#${LOOKS.people[c.who][2]}"><div class="who"><img src="art/${c.who}.png" alt=""><div>${tinted(c.who, `people.${c.who}`)}<br><span class="soft">${safe(LOOKS.trade[c.who])}</span></div></div>
      <div class="told"><span class="soft">chapter ${k + 1} of ${chapters.length}</span><h2>${words(c.name)}</h2><p>${c.text ? words(c.text) : `finish chapter ${k} first. then ${tinted(c.who, `people.${c.who}`)} tells you this one in game.`}</p></div></div></div>
      <div class="foot">${btn("green", "Play", 'data-to="home"')}${btn("gold", "Read the book", 'data-to="book"')}</div>`);
  },
  book() {
    const b = state.text.book, ORDER = ["one", "two", "three"], open = b.books.flatMap((x) => x.chapters).filter((c) => c.text).length, all = b.books.flatMap((x) => x.chapters).length;
    const chapter = (c, k, book, n) => `<section data-name="chapter ${c.n}">${c.text ? `${k ? "" : `<h2>book ${ORDER[n]}: ${words(book.name)}</h2>`}<h2>${words(c.name)}</h2>${c.text.map((t) => `<p>${words(t)}</p>`).join("")}` : `<h2>chapter ${c.n}</h2><p class="plain">${words(b.sealed)}</p>`}</section>`;
    return window_("The book", `<div class="shelf"><div class="book" id="book"><div class="heads"><span id="head-l"></span><span id="head-r"></span></div><div class="pages" id="pages"><div class="flow">
      <section data-name="HaveN clash"><h2>the HaveN clash</h2><h2>trilogy</h2>${b.books.map((x, n) => `<p class="plain">${ORDER[n]}: ${words(x.name)}</p>`).join("")}<p class="plain">${open} of ${all} are open</p></section>
      ${b.books.map((x, n) => x.chapters.map((c, k) => chapter(c, k, x, n)).join("")).join("")}</div></div></div>
      <div class="arrows"><button class="slot" id="before" aria-label="page before">${sign("up")}</button><button class="slot" id="after" aria-label="next page">${sign("down")}</button></div></div><p class="under">click a page to turn it.</p>`);
  },
  learn() {
    return window_("How to play", `<div class="fill parts">${state.text.play.parts.map((p) => `<article class="panel"><span class="slot"><img src="art/${p.art}.png" alt=""></span><h2>${words(p.name)}</h2><p>${words(p.text)}</p></article>`).join("")}</div>`);
  },
  realm() {
    const r = state.text.realm, tab = state.tab, one = state.realms.one, own = !!one?.mine, making = own || tab === "packs" || tab === "news";
    // (the owner's tools: only for a realm of one's own, or for makers. A player of a realm sees who is there, and nothing to press by mistake)
    const tools = [...(state.mine.realm && (own || !making) ? [["mine", own ? "dashboard" : one?.name ?? "realm"]] : []), ...(making ? [["packs", "packs"], ["news", "messages"]] : [])];
    const parts = tab === "all" ? [] : [["all", "all realms"], ...(tab === "haven" ? [["haven", "HaveN clash"]] : tab === "get" ? [["get", "get a realm"]] : tools)];
    const tabs = parts.length ? `<div class="places" style="grid-template-columns:repeat(${parts.length},minmax(0,1fr))">${parts.map(([id, name]) => `<button class="btn ${id === tab ? "green" : id === "all" ? "blue" : ""}" data-tab="${id}" ${id === tab ? 'aria-current="true"' : ""}><span class="name">${words(name)}</span></button>`).join("")}</div>` : "";
    return window_("The realm", tabs + realms[tab](r));
  },
  settings() {
    const { start, me, mine } = state, set = me && !me.failed && me.fps !== undefined && me.fps !== null, plan = set ? planned() : null;
    const row = (r) => r.id === "out" ? picks() : `<button class="row tall" data-set="${r.id}" ${r.off ? "disabled" : ""}><span class="what"><span>${r.name}</span><span class="soft">${r.note}</span></span><span class="end">${r.show(value(r))}</span></button>`;
    const part = ([title, rows]) => { const seen = rows.filter((r) => (r.if ? r.if() : value(r) !== undefined && value(r) !== null)); return seen.length ? `<div class="row top">${title}</div>${seen.map(row).join("")}` : ""; };
    return window_("Settings", `<div class="panel fill"><div class="row top"><span>${start ? `${safe(start.mac.chip.toLowerCase())}, ${start.mac.memory} gb` : "..."}</span><span class="end">macos ${safe(start?.mac.system)}</span></div>
      ${set ? `<button class="row tall" data-set="all"><span class="what"><span>all</span><span class="soft">${plan === start.mac.best ? "this is the best one for your mac" : `best for your mac: ${start.mac.best}`}</span></span><span class="end">${level(plan)}</span></button>${SETTINGS.slice(0, -1).map(part).join("")}${REPORT}${part(SETTINGS.at(-1))}`
      : `<div class="row soft">${words(me?.failed ?? (start && !start.engine.found ? "Press Set up on the home page first, then your settings are here." : "Looking..."))}</div>${part([SETTINGS[0][0], SETTINGS[0][1].slice(0, 2)])}${me?.failed ? REPORT : ""}${part(SETTINGS.at(-1))}`}
      <div class="row top">account</div><div class="row"><span>${me?.signedIn ? safe(String(me.name ?? "signed in").toLowerCase()) : "not signed in"}</span><span class="end">${online(!!me?.signedIn)}</span></div>
      ${me?.signedIn ? `<div class="row"><span>works</span><span class="end">${marks(me)}</span></div>` : ""}
      <div class="row soft">you sign in on microsoft's own page. HaveN launcher never sees your password.</div></div>
      <div class="foot">${btn("green", "Best for my Mac", `data-set="best" ${set ? "" : "disabled"}`)}${set && me.inside?.graphics !== undefined ? btn("gold", "Smooth vibrant", 'data-set="vibrant"') : ""}${me?.signedIn ? btn("red", "Sign out", 'id="signout"') : btn("blue", "Sign in with Xbox", 'id="signin"')}</div>
      <p class="under">${state.game ? `minecraft is open: what you change here counts from its next start.` : `changes count from the next time you press play.`} HaveN launcher runs your own minecraft with <button data-open="blockintosh">blockintosh</button>, a free <button data-open="source">open source</button> project${start?.engine.found ? ` (${start.engine.own ? "HaveN's own engine is made from" : "yours is"} ${safe(start.engine.version)})` : ""}.</p>
      <p class="under">NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.</p>`);
  },
  dev() {
    const d = state.dev, l = state.line, KIND = { bp: ["behavior", "means.go"], rp: ["resource", "rarity.rare"], skin: ["skins", "rarity.epic"] };
    const pack = (p) => `<div class="row tall pack"><span class="slot">${p.icon ? `<img src="${safe(p.icon)}" alt="">` : ""}</span><span class="what"><span class="name">${safe(p.name ?? p.folder)}</span><span class="soft">${p.fine ? `${tinted(KIND[p.kind][0], KIND[p.kind][1])} ${safe(p.version)}` : "its manifest.json can't be read"}</span></span>
      <span class="end acts"><button class="btn" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="folder">Folder</button>${d.editor ? `<button class="btn blue" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="edit">Edit</button>` : ""}<button class="btn gold" data-pack="${safe(p.kind)}/${safe(p.folder)}" data-do="export" ${p.fine ? "" : "disabled"}>Export</button></span></div>`;
    const places = [["mojang", "com.mojang"], ["bp", "behavior"], ["rp", "resource"], ["worlds", "worlds"], ["logs", "logs"], ["kept", "replaced"]];
    const inside = !d ? `<div class="row soft">Looking...</div>` : d.failed ? `<div class="row">${words(d.failed)}</div>` : d.packs.length ? d.packs.map(pack).join("") : `<div class="row soft">no packs yet. drop a .mcpack or .mcaddon on this window.</div>`;
    const how = l.on ? `${tinted("connected", "means.go")}. ${safe(l.said || "press reload after a change.")}` : !state.me?.inside?.link && !state.hopes.link ? "to reload from here, minecraft has to talk to this launcher. that is a setting of the game." : state.hopes.link ? "saved. close minecraft once, then this is switched on." : `in your world, type this in the chat: <button class="code" id="connect">/connect localhost:${d?.port ?? 19135}</button>`;
    return window_("Developer", `<div class="places">${places.map(([id, name]) => `<button class="btn" data-place="${id}">${name}</button>`).join("")}</div>
      <div class="panel fill"><div class="row top"><span>your packs</span></div>${inside}
      <div class="row top"><span>update in game</span></div><div class="row tall"><span class="what"><span>${how}</span></span></div>
      <button class="row tall" data-set="auto"><span class="what"><span>reload by itself</span><span class="soft">each time you save a script or a function</span></span><span class="end">${flip(state.mine.auto)}</span></button></div>
      <div class="foot">${btn("blue", "Import a pack", 'id="import"')}${btn("gold", "Export all", `id="export" ${d?.packs?.some((p) => p.fine) ? "" : "disabled"}`)}${l.on ? btn("green", "Reload", 'id="reload"') + btn("green", "Reload all", 'id="reload-all"') : btn("green", state.me?.inside?.link || state.hopes.link ? "Waiting for the game" : "Allow the reload line", `id="allow" ${state.me?.inside?.link || state.hopes.link ? "disabled" : ""}`)}</div>
      <p class="under">reload takes scripts and functions. reload all takes everything, and you enter the world again. for both you need cheats on.</p>`);
  },
};

// ------------------------------------------------------------------ the realm page's three parts
const ago = (ms) => { const m = Math.max(0, Math.round((Date.now() - ms) / 60000)); return m < 60 ? `${m} min ago` : m < 2880 ? `${Math.round(m / 60)} hours ago` : `${Math.round(m / 1440)} days ago`; };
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
    const line = (told, note, button) => `<div class="row tall"><span class="what"><span>${words(told)}</span><span class="soft">${words(note)}</span></span><span class="end acts">${button}</span></div>`;
    const below = !signedIn() ? line("your own realms", "sign in, and they show up here", btn("blue", "Sign in with Xbox", 'id="signin"'))
      : list ? `${list.invites.map(asked).join("")}${rest.map(row).join("")}${rest.length || list.invites.length ? "" : `<div class="row soft">${it ? "you have no other realm." : "you have no realm of your own yet. you do not need one to play HaveN clash."}</div>`}`
      : wrong && wrong !== "asking" ? line("that did not work", wrong, btn("blue", "Try again", 'data-realm="connect"'))
      : wrong || state.mine.realms ? `<div class="row soft">looking for your realms...</div>`
      : line("your own realms", "see who is playing, open and close them. only this launcher on your mac asks for it, with your own sign-in", btn("blue", "Connect", 'data-realm="connect"'));
    const make = state.mine.dev && !it?.mine ? `<div class="row top">for makers</div><button class="row tall" data-tab="packs"><span class="what"><span>packs and messages</span><span class="soft">make a pack update, and tell your players on discord</span></span><span class="end">${plain()("open")}</span></button>` : "";
    return `${hero}<div class="panel fill"><div class="row top"><span>your realms</span></div>${below}${make}</div>
      <div class="foot">${signedIn() && list ? `<input class="field" id="code-in" placeholder="a realm code" maxlength="60" spellcheck="false" autocomplete="off" aria-label="realm code">${btn("green", "Join with the code", 'data-realm="code"')}` : ""}${btn("gold", "Get your own realm", 'data-tab="get"')}</div>`;
  },
  haven(r) {
    return `<div class="two"><img class="shot" src="art/view_island.jpg" alt="The island of HaveN Clash"><div class="panel list"><div class="row top">how to join</div>${r.steps.map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}
      <div class="row soft">joining is free. only the owner of a realm pays for it.</div>
      <div class="row top">rules</div>${r.rules.map((s) => `<div class="row">${words(s)}</div>`).join("")}</div></div>
      <div class="foot">${r.code ? btn("green", "Join the realm", 'id="join"') + btn("gold", "Copy the code", 'id="code"') : btn("", "Opens soon", "disabled")}${btn("blue", "Open our Discord", 'data-open="discord"')}</div>`;
  },
  /** like a server's page on Discord: it is told anew twice a minute */
  mine() {
    const { one, wrong } = state.realms;
    if (!one) return `<div class="panel fill">${empty("ping", wrong ? "I can't see your realm" : "Looking at your realm...", wrong ?? "", wrong ? btn("blue", "Try again", 'data-realm="look"') : "")}</div>`;
    const flat = (name, told) => `<div class="row"><span class="soft">${name}</span><span class="end">${told}</span></div>`;
    const set = (what, name, note, shown) => `<button class="row tall" data-realm="set" data-what="${what}"><span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end">${shown}</span></button>`;
    const who = (p) => `<div class="row"><span class="face">${safe(p.name[0]?.toLowerCase())}</span><span class="name">${safe(p.name.toLowerCase())}</span><span class="end">${p.op ? `${tinted("op", "means.money")} ` : ""}${online(p.on)}</span></div>`;
    const people = one.people.length ? one.people.map(who).join("") : `<div class="row soft">${one.count === null ? "microsoft shows the players only to the owner." : "nobody is here right now."}</div>`;
    return `<div class="two dash"><div class="panel list"><div class="count"><b>${one.count ?? "?"}</b><span><span class="name">${safe(one.name)}</span><br><span class="soft">${one.count === null ? "only its owner sees who is playing" : `of ${one.most ?? "?"} are playing`}${state.realms.at ? `, ${new Date(state.realms.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}` : ""}</span></span></div>
      ${one.mine ? `<div class="row top">settings</div>${set("open", "the realm", "when it is closed, nobody can come in", flip(one.open, one.open ? "open" : "closed"))}${set("may", "new players", "may build, or only look around", plain({ VISITOR: "look", MEMBER: "build", OPERATOR: "do all" })(one.may))}` : flat("the realm", online(one.open))}
      ${one.over || one.mine || one.members !== null || one.saved ? `<div class="row top">about it</div>` : ""}${one.over ? flat("paid", tinted("run out", "means.stop")) : one.mine && one.days !== null ? flat("paid for", `${one.days} more days`) : ""}${one.members !== null ? flat("members", one.members) : ""}${one.saved ? flat("last save", ago(one.saved)) : ""}${wrong ? `<div class="row soft">${words(wrong)}</div>` : ""}</div>
      <div class="panel list"><div class="row top">players</div>${people}</div></div>
      <div class="foot">${one.mine ? btn("green", one.link ? "Copy the invite" : "Make an invite", 'data-realm="link"') : ""}${one.mine ? btn("blue", "Manage it", 'data-open="my realms"') : ""}${one.mine ? "" : btn("green", "Play", 'data-to="home"')}</div>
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
    return `<div class="panel fill"><div class="row top"><span>your packs</span><span class="end">${mine ? (there?.wrong ? words(there.wrong) : there ? "beside what the realm has" : "asking the realm...") : "no realm of yours is open here yet"}</span></div>${inside}
      ${foreign.map((x) => `<div class="row"><span class="soft">a ${x.kind === "bp" ? "behavior" : "resource"} pack that is not on this mac</span><span class="end">${safe(x.version)}</span></div>`).join("")}
      ${typeof there?.must === "boolean" ? `<button class="row tall" data-realm="must"><span class="what"><span>everybody takes the looks</span><span class="soft">who does not want the resource pack can't come in</span></span><span class="end">${flip(there.must)}</span></button>` : ""}
      <div class="row top">how it gets into the realm</div>${steps.map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}</div>
      <div class="foot">${btn("green", state.game ? "Close Minecraft first" : "New version", `data-realm="raise" ${picked.length && !state.game ? "" : "disabled"}`)}${btn("gold", "Save as a file", `data-realm="file" ${picked.length ? "" : "disabled"}`)}${btn("blue", "Tell the players", 'data-tab="news"')}</div>
      <p class="under">new version keeps a copy of the old files first. only minecraft itself can put packs into a realm.</p>`;
  },
  /** a message to the players, into a Discord channel, or as a DM to whoever asked the bot for them */
  news() {
    const n = state.news, l = n.link;
    if (!l) return `<div class="two"><div class="panel list"><div class="row top">any discord server</div>${["open your server in discord. beside your news channel press the gear.", "press integrations, webhooks, new webhook, then copy webhook url.", "paste it here and press connect. it can only post in that one channel."].map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${s}</span></div>`).join("")}</div>
      <div class="panel list"><div class="row top">with the HaveN bot, for DMs too</div>${["in your server type /launcher connect and pick your news channel.", "the bot shows you a link that only you can see. copy all of it.", "paste it here and press connect. DMs only go to people who pressed get HaveN mail."].map((s, k) => `<div class="row"><span class="num">${tinted(String(k + 1), "rarity.uncommon")}</span><span>${words(s)}</span></div>`).join("")}</div></div>
      <div class="foot"><input class="field" id="hook-in" type="password" placeholder="paste the link here" maxlength="300" spellcheck="false" autocomplete="off" aria-label="discord link">${btn("blue", "Connect Discord", 'data-news="connect"')}</div>
      <p class="under">the link is like a key: who has it can post there. it stays in your mac's keychain. show it to nobody.</p>`;
    const pick = (id, name, note) => `<button class="row tall" data-news="${id}"><span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end">${flip(n[id])}</span></button>`;
    return `<div class="two"><div class="panel list write"><div class="row top">what is new?</div><input class="field" id="news-title" maxlength="200" placeholder="a title, like update ${safe(chosen()[0]?.version ?? "1.0.1")}" value="${safe(n.title)}" aria-label="title"><textarea class="field" id="news-text" maxlength="1800" placeholder="write it in short, simple lines" aria-label="message">${safe(n.text)}</textarea></div>
      <div class="panel list"><div class="row top">it goes to</div>${l.bot ? pick("channel", "the news channel", "posted by HaveN clash") + pick("dms", "DMs", "only people who pressed get HaveN mail") : `<div class="row tall"><span class="what"><span class="name">${safe(l.name)}</span><span class="soft">your channel. for DMs connect the HaveN bot</span></span></div>`}
      <div class="row top">how it looks</div><div class="letter"><b id="see-title"></b><p id="see-text"></p></div>${n.said ? `<div class="row">${words(n.said)}</div>` : ""}</div></div>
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

function show(page = state.page, quiet = false) {
  const moved = page !== state.page || !quiet;
  state.page = page;
  watch();
  $("tabs").innerHTML = [...PAGES, ...(state.mine.dev ? [DEV] : [])].map(([id, name, art]) => `<button data-to="${id}" ${id === page ? 'aria-current="page"' : ""}><span class="slot"><img src="art/${art}.png" alt=""></span><span>${words(name)}</span></button>`).join("");
  // (on the home page only what is told changes while it is open: its pictures go on moving)
  if (!moved && page === "home" && document.querySelector(".deck")) {
    const next = document.createElement("div");
    next.innerHTML = draw.home();
    return document.querySelector(".deck").replaceWith(next.querySelector(".deck"));
  }
  const at = moved ? 0 : (document.querySelector(".fill")?.scrollTop ?? 0);
  $("main").innerHTML = draw[page]();
  if (document.querySelector(".fill")) document.querySelector(".fill").scrollTop = at;
  if (page === "book") turn(0);
  if (page === "realm") preview();
  if (moved && page === "dev") look();
  if (moved && page === "realm") enter(state.tab);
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

// ------------------------------------------------------------------ the book: two pages lie open, the text runs on through as many as it needs
function turn(by) {
  const box = $("pages"), flow = box.firstElementChild, wide = box.clientWidth + 56, half = wide / 2;
  const starts = [...flow.children].map((s) => [Math.round(s.getClientRects()[0].left - flow.getBoundingClientRect().left) / half, s.dataset.name]);
  const pages = Math.round((flow.scrollWidth + 56) / half), spreads = Math.ceil(pages / 2);
  state.spread = Math.max(0, Math.min(spreads - 1, state.spread + by));
  flow.style.transform = `translateX(${-state.spread * wide}px)`;
  $("head-l").textContent = starts.findLast(([p]) => p <= state.spread * 2 + 0.1)?.[1] ?? "";
  $("head-r").textContent = `${state.spread + 1}/${spreads}`;
  $("before").disabled = !state.spread;
  $("after").disabled = state.spread === spreads - 1;
}
let hide;
function tell(text) {
  $("toast").innerHTML = words(text);
  $("toast").classList.add("on");
  clearTimeout(hide);
  hide = setTimeout(() => $("toast").classList.remove("on"), 6000);
}

// ------------------------------------------------------------------ doing things
async function refresh() {
  state.start = await ask("start");
  localStorage.start = JSON.stringify(state.start);
  show(state.page, true);
  if (!state.start.engine.found || !state.start.engine.supported) return;
  state.me = await ask("session").catch((e) => ({ failed: String(e) }));
  Object.assign(state.me, due); // (chosen meanwhile, and not written yet)
  state.game = !!state.me.running;
  if (!state.me.failed) localStorage.me = JSON.stringify(state.me); // (the next opening shows this at once, and asks meanwhile)
  show(state.page, true);
  await tune();
  if (state.me.signedIn) await meet();
}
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
async function long(what, args) {
  if (state.busy) return tell("One moment, I'm still busy with the last thing.");
  Object.assign(state, { busy: true, says: "", got: "", stopped: false });
  show(state.page, true);
  let fine = true;
  state.note = "";
  await ask(what, args).catch((e) => { fine = false; if (state.stopped) return; state.note = String(e); if (state.page !== "home") tell(state.note); });
  Object.assign(state, { busy: false, game: false, load: null, got: "", stopped: false });
  await refresh();
  return fine;
}
const signedIn = () => !!(state.me?.signedIn && state.me.store);

// ------------------------------------------------------------------ what is missing comes by itself: a new player only signs in
async function getGame(version) {
  state.coming = version;
  const went = await long("get_game", { version });
  state.coming = null;
  if (went) state.newer = null;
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
async function play() {
  state.tip += 1;
  await flush();
  const { cool, room, apple, buffer, quick, direct, realm } = state.mine;
  if (!(await long("play", { extras: { cool, room, apple, buffer, quick, realm: direct ? realm : null } })) && !signedIn()) state.wants = true;
}
/** the player's choices are written once they stop clicking, one after the other, and always before the game starts */
let due = {}, timer, saving = Promise.resolve();
function flush() {
  clearTimeout(timer);
  if (state.busy) return void (timer = setTimeout(flush, 1500)); // (a download is on its way: what was chosen meanwhile waits for its end)
  const wish = due, hopes = { ...state.hopes };
  due = {};
  const went = (e) => { tell(String(e)); return refresh(); };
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
/** takes new values, wherever each of them lives */
function put(values) {
  for (const [id, v] of Object.entries(values)) {
    const r = ROWS[id] ?? { at: id === "link" ? "inside" : "mine" };
    if (r.at === "mine") state.mine[id] = v;
    else if (r.at === "inside") state.hopes[id] = v;
    else { state.me[id] = v; due[id] = v; }
  }
  // (Blockintosh takes these two together)
  if ("fps" in due || "vsync" in due) Object.assign(due, { fps: state.me.fps || 0, vsync: !!state.me.vsync });
  keep();
  show(state.page, true);
  clearTimeout(timer);
  timer = setTimeout(flush, 700);
}
/** what of Minecraft's own settings a plan may change: only those this version has */
const own = (inside) => Object.fromEntries(Object.entries(inside).filter(([id]) => state.me.inside?.[id] !== undefined));
/** a click on a setting takes its next value, as in the realm */
function change(id) {
  const next = (list, now) => list[(list.findIndex((v) => String(v) === String(now)) + 1) % list.length], plan = (name) => state.start.plans.find((p) => p.id === name);
  if (id === "auto") return put({ auto: !state.mine.auto });
  if (id === "all") { const p = plan(next(["low", "medium", "high"], planned())); return put({ ...p.wish, ...own(p.inside) }); }
  if (id === "best") {
    // (it never makes anything heavier than the player has it: whoever sees 5 chunks keeps 5)
    if (value(ROWS.graphics) === 2 && state.start.mac.best !== "high") return change("vibrant");
    const p = plan(state.start.mac.best), lighter = Object.entries(own(p.inside)).map(([k, v]) => [k, Math.min(v, value(ROWS[k]))]);
    put({ ...p.wish, ...Object.fromEntries(lighter) });
    return tell("Done. This runs best on your Mac.");
  }
  // (vibrant visuals for a small Mac: with one more frame in line, a slow frame does not halve the speed)
  if (id === "vibrant") { const p = plan("vibrant"); put({ ...p.wish, ...own(p.inside), buffer: true, room: true }); return tell("Done. Vibrant visuals, as light as it gets."); }
  if (id === "own") {
    const own = !state.start.engine.own;
    tell("One moment...");
    ask("engine_of", { own }).then(refresh).then(() => tell(state.start.engine.own === own ? "Done. It counts from your next start." : "That did not work, so everything stays as it was.")).catch((e) => tell(String(e)));
    return;
  }
  if (id === "fex") {
    // (first what still waits to be saved, for the way it was meant for)
    const on = !state.me.fex;
    flush().then(() => ask("run_with", { fex: on })).then(refresh).then(() => tell(on ? "Done. Your next start is with FEX." : "Done. Your next start is with Rosetta.")).catch((e) => tell(String(e)));
    return;
  }
  const r = ROWS[id], v = next(r.list, value(r));
  if (r.at === "look") return shape({ [id]: v });
  // (the game listens to one's own choices only with "me", and then it can't choose the drawing size by itself)
  const mine = r.vibrant && (id !== "preset" || v === 2) ? { preset: 2, ...(id !== "vsize" && !value(ROWS.vsize) ? { vsize: 100 } : {}) } : {};
  put({ [id]: r.vibrant && id === "vsize" && v === 0 ? 50 : v, ...mine });
  if (id === "room") ask("room", { on: state.mine.room && state.game });
  if (id === "dev" && state.mine.dev) listen();
}
/** how the debug display looks lives on the Rust side: the display itself and the menu bar change it too */
const shape = (change) => ask("meter_look", { change }).then((look) => { state.look = look; if (state.page === "settings") show("settings", true); }).catch((e) => tell(String(e)));
/** once, the first time: the picture settings that suit this Mac. (Until 0.2 "high" drew at full Retina size, which was slow) */
async function tune() {
  if (localStorage.tuned || state.me.failed || state.me.fps === undefined || state.busy) return;
  localStorage.tuned = "2";
  const p = state.start.plans.find((x) => x.id === state.start.mac.best);
  if (state.me.fps === null || state.me.sharp) put(p.wish);
}

// ------------------------------------------------------------------ Developer mode
async function look() {
  state.dev = await ask("dev_look").catch((e) => ({ failed: String(e), packs: [] }));
  state.line = { ...state.line, on: !!state.dev.linked };
  if (state.page === "dev") show("dev", true);
}
const listen = () => ask("dev_link").catch((e) => tell(String(e)));
async function bring(file) {
  const names = await ask("dev_import", { file }).catch((e) => void tell(String(e)));
  if (names?.length) { tell(`${names.join(" and ")} ${names.length > 1 ? "are" : "is"} in.`); await look(); }
}
async function send(packs) {
  tell("Packing...");
  const name = await ask("dev_export", { packs }).catch((e) => void tell(String(e)));
  if (name) tell(`${name} is in your Downloads.`);
}
async function report() {
  tell("Writing it...");
  const { realm, packs, ...mine } = state.mine, { name, ...me } = state.me ?? {};
  const file = await ask("report", { about: { mine, me }, name: name ?? null }).catch((e) => void tell(String(e)));
  if (file) tell(`${file} is in your Downloads. Read it before you give it to somebody.`);
}
const reload = (all) => ask("dev_reload", { all }).catch((e) => tell(String(e)));

document.addEventListener("click", async (e) => {
  if (e.target.closest("#book")) { const r = $("book").getBoundingClientRect(); return turn(e.clientX > r.left + r.width / 2 ? 1 : -1); }
  const b = e.target.closest("button");
  if (!b || b.disabled) return;
  if (b.dataset.to) { if (b.dataset.to === "realm") state.tab = b.dataset.tab ?? "all"; return show(b.dataset.to); }
  if (b.dataset.open) return ask("open", { what: b.dataset.open }).catch((x) => tell(String(x)));
  if (b.dataset.chapter) { state.chapter = +b.dataset.chapter; return show("story", true); }
  if (b.dataset.tab) { state.tab = b.dataset.tab; state.news.said = ""; show("realm", true); return enter(state.tab); }
  if (b.dataset.news) return onNews(b);
  if (b.dataset.pick) { const id = b.dataset.pick, now = chosen().map((p) => `${p.kind}/${p.folder}`); state.mine.packs = now.includes(id) ? now.filter((x) => x !== id) : [...now, id]; keep(); return show("realm", true); }
  if (b.dataset.realm) return onRealm(b);
  if (b.id === "join") return joinRealm(state.text.realm.code);
  if (b.dataset.set) return change(b.dataset.set);
  if (b.dataset.take) { const [id, v] = b.dataset.take.split(":"); return String(value(ROWS[id])) === v ? undefined : change(id); }
  if (b.dataset.part) { const id = b.dataset.part, { out } = state.look; return shape({ out: out.includes(id) ? out.filter((x) => x !== id) : [...out, id] }); }
  if (b.dataset.place) return ask("dev_open", { what: b.dataset.place, folder: null, edit: false }).catch((x) => tell(String(x)));
  if (b.dataset.pack) {
    const [kind, ...rest] = b.dataset.pack.split("/"), folder = rest.join("/");
    return b.dataset.do === "export" ? send([[kind, folder]]) : ask("dev_open", { what: kind, folder, edit: b.dataset.do === "edit" }).catch((x) => tell(String(x)));
  }
  if (b.id === "report") return report();
  if (b.id === "import") return bring(null);
  if (b.id === "export") return send(state.dev.packs.filter((p) => p.fine).map((p) => [p.kind, p.folder]));
  if (b.id === "reload" || b.id === "reload-all") return reload(b.id === "reload-all");
  if (b.id === "allow") return put({ link: true });
  if (b.id === "connect") { await navigator.clipboard.writeText(b.textContent); return tell("Copied! Paste it in the chat of your world."); }
  if (b.id === "before") return turn(-1);
  if (b.id === "after") return turn(1);
  if (b.id === "play") return step().go?.();
  if (b.id === "signin") return signIn();
  if (b.id === "newer") return getGame(state.newer);
  if (b.id === "signout") { if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); } state.friends = null; return long("sign_out"); }
  if (b.id === "again") return meet();
  if (b.id === "code") { await navigator.clipboard.writeText(state.text.realm.code); return tell("Copied!"); }
  // (closing Minecraft from outside loses what is not saved: it asks once, in the button itself)
  if (b.id === "stop") { if (b.dataset.sure) return ask("stop").catch((x) => tell(String(x))); b.dataset.sure = 1; b.textContent = "sure?"; }
});
document.addEventListener("input", (e) => { const id = { "news-title": "title", "news-text": "text" }[e.target.id]; if (id) { state.news[id] = e.target.value; preview(); } });
document.addEventListener("keydown", (e) => { const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]; if (state.page === "book" && by) { e.preventDefault(); turn(by); } });
addEventListener("resize", () => state.page === "book" && turn(0));
hear("say", (t) => { state.says = t; if (state.load === 100) Object.assign(state, { load: null, got: "" }); if (state.page === "home") show("home", true); });
const gb = (n) => (n / 1e9).toFixed(1);
hear("load", (l) => { state.load = Math.min(100, Math.round((100 * l.done) / l.all)); state.got = `: ${gb(l.done)} of ${gb(l.all)} GB`; if (state.page === "home") show("home", true); });
hear("game", (on) => { state.game = on; state.load = null; show(state.page, true); });
hear("display", ({ on, wrong }) => { if (wrong) tell(wrong); state.mine.meter = on; watched = on && state.mine.corner; keep(); show(state.page, true); });
hear("look", (l) => { state.look = l; if (state.page === "settings") show("settings", true); });
hear("link", (l) => { state.line = l; if (l.fine === false) tell(`Minecraft says: ${l.said || "that did not work."}`); if (state.page === "dev") show("dev", true); });
hear("changed", (c) => {
  if (state.mine.dev && state.mine.auto && c.code && !c.rest) return reload(false);
  if (state.mine.dev && c.rest) tell("Your packs changed. Press reload all to see it.");
  if (state.page === "dev") look();
});
hear("tauri://drag-drop", ({ paths }) => { if (state.mine.dev && paths?.length) { show("dev"); paths.reduce((before, p) => before.then(() => bring(p)), Promise.resolve()); } });

(async () => {
  const names = ["season", "book", "play", "realm", "tips", "colours"];
  (await Promise.all([...names.map(content), document.fonts.load("16px HaveN")])).slice(0, names.length).forEach((t, k) => (state.text[names[k]] = t));
  Object.assign(LOOKS, state.text.colours);
  try { state.me = JSON.parse(localStorage.me ?? "null"); state.start = JSON.parse(localStorage.start ?? "null"); Object.assign(state.mine, JSON.parse(localStorage.mine ?? "{}")); state.hopes = JSON.parse(localStorage.hopes ?? "{}"); } catch { /* (nothing remembered) */ }
  if (state.mine.realm) state.mine.realms = true; // (connected before there was a list)
  show("home");
  if (state.mine.dev) listen();
  shape(null);
  await refresh().catch((e) => tell(String(e)));
  setInterval(() => state.me?.signedIn && !document.hidden && !state.busy && meet(), 60000);
  // (the connected realm: twice a minute while its page is open, else every two minutes, and never behind other windows)
  let round = 0;
  setInterval(() => { round += 1; if (state.page === "realm" && state.tab === "packs" && !document.hidden) askPacks(); if ((state.mine.realm || (state.mine.realms && state.page === "realm")) && signedIn() && !document.hidden && !state.busy && (state.page === "realm" ? ["mine", "all"].includes(state.tab) : state.page === "home" && round % 4 === 0)) askRealms(true); }, 30000);
  if (state.mine.realm && signedIn()) askRealms(true);
  check();
  fill().then(askNewer);
  setInterval(askNewer, 3 * 3600 * 1000);
  setInterval(() => !document.hidden && state.page === "home" && check(), 30000);
  addEventListener("focus", check);
  setInterval(() => { state.tip += 1; if (state.page === "home" && !document.hidden) show("home", true); }, 12000);
})();
