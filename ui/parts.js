// The settings: every one of them, in its part. What each may be, where it lives, and the words a player may look for it with. How a row looks and what a click does: app.js.
/** Cinnabar's own launcher is only for trying things out: players never get it (the plan is its game part inside this launcher) */
/** switched off for now (the user, 30 December 2026): the row in the settings is gray, and Play is always Minecraft */
const CINNABAR = false;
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
/** how pictures wait for the screen. steady, the usual one: nothing holds Minecraft back but the screen itself. Two pictures in line, the engine's vsync off and no limit: then macOS gives a picture back
 *  once a turn of the screen, and that is the whole clock. Measured on 1 January 2027, always the same flight: with vibrant visuals 60 frames, slowest tenth 60, no stand in a minute; with vsync and a
 *  limit, which both want to set the pace, 57, 51 and 5. That is how 0.6.0 ran for whoever had vsync off there, and why players went back to it. balanced: the engine is told the screen's own number as the limit, so no picture waits long in line (measured in real games
 *  on a screen of 60: 32 to 42 ms from the picture to the screen, and 49 without that limit). quick: only two in line. smooth: a full line, no limit.
 *  half is the frame limit at half the screen's number, so both rows always say the same */
const half = () => (Number.isInteger(hz() / 2) ? hz() / 2 : null);
/** the even number for a Mac that can't keep up with vibrant visuals. Some screens have none (75 or 165 a second) */
const fewer = () => evens().find((n) => n >= 30 && n < 45);
const SYNC = { steady: "steady", balanced: "balanced", quick: "quick answer", smooth: "extra smooth" };
/** the steady way, as the player sees it (vsync on, as many as the screen), and as the engine has to be told (off, and no limit) */
const calmly = (rate, vsync, sync) => !PC && !!vsync && !rate && sync === "steady";
const ENGINE = (rate, vsync, sync) => (PC ? rate : vsync && !rate ? (sync === "smooth" ? 0 : hz()) : rate);
// at: "me" the engine, "inside" Minecraft's own (0 and 1), "mine" this launcher, "look" the debug display. art: icons.js
const S = (at, id, art, name, note, list = null, show = null, more = {}) => ({ at, id, art, name, note, list: list ?? (at === "inside" ? [0, 1] : [false, true]), show: show ?? ((v) => flip(!!v)), ...more });
/** something between two ends: a slider. k steps make one whole */
const SLIDE = (at, id, art, name, note, [from, to, k = 20], show = percent, more = {}) => S(at, id, art, name, note, Array.from({ length: Math.round((to - from) * k) + 1 }, (_, n) => (Math.round(from * k) + n) / k), (v) => plain()(show(v)), { slide: true, ...more });
const percent = (v) => (v ? `${Math.round(v * 100)}%` : "off");
const SHOWN = "debug display";
/** something to press, not something to choose */
const DO = (id, art, name, note, word, more = {}) => S("act", id, art, name, note, null, () => plain()(typeof word === "function" ? word() : word), { if: () => true, ...more });
/** the settings: their parts at the left, each with a name, a small picture and its groups of rows. What matters most comes first */
const VIEWS = ["friends", "barn", "market", "portal", "night", "square", "lantern", "roofs", "lane", "evening", "island", "dock"];
/** how the side bar can look (style.css, "the side's other looks"): only the bar, everything beside it stays */
const STYLES = { regular: "regular", old: "old", smooth: "smooth", ore: "ore style" };
const INKS = { purple: "purple", blue: "blue", green: "green", red: "red", gold: "gold", night: "night" };
/** the sound of a new message while the chat is closed (ui/sounds, docs/make/sounds.py made them) */
const DINGS = { none: "no sound", pop: "pop", bubble: "bubble", wood: "wood", harp: "harp", bell: "bell", star: "star" };
/** all of them side by side: a click plays one, and that is the one */
const dings = () => `<div class="picks" data-help="ding">${Object.entries(DINGS).map(([id, name]) => `<button class="btn ${id === state.mine.ding ? "green" : ""}" data-ding="${id}" aria-pressed="${id === state.mine.ding}">${name}</button>`).join("")}</div>`;
/** the launcher's own picture in the Dock. classic: the app's own one ("the default app icon should be the purple background and blue h", the user, 1 January 2027) */
const DOCKS = { classic: "HaveN", launcher: "HaveN launcher", realms: "HaveN clash", realm: "realms", pack: "resource pack" };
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
  ["picture", "gem", [["the picture", [
    S("me", "sharp", "sparkle", "full retina picture", "sharper but slower"),
    S("inside", "edges", "stairs", "smooth edges", "for slanted lines", [1, 2, 4], plain({ 1: "off", 2: "x2", 4: "x4" })),
    S("inside", "light", "bulb", "smooth light", "soft dark corners"),
    S("inside", "leaves", "leaf", "see through leaves", "off is faster"),
    S("inside", "sky", "sun", "nice sky", "sun and sunrise glow"),
    S("inside", "clouds", "cloud", "clouds", "off is a little faster"),
    S("inside", "sway", "foot", "walking sway", "the view moves a bit"),
  ]], ["your view", [
    SLIDE("inside", "fov", "eye", "how wide you see", "called fov too", [30, 110, 1], (v) => v),
    SLIDE("inside", "bright", "bulb", "brightness", "for dark caves", [0, 1]),
    S("inside", "gui", "resize", "size of menus", "in the game", [0, -1, -2], plain({ 0: "biggest", "-1": "smaller", "-2": "smallest" })),
    SLIDE("inside", "hud", "ghost", "buttons and hearts", "how solid they are", [0, 1]),
    S("inside", "nodoll", "person", "hide the little you", "the figure top left"),
    S("inside", "nohand", "ghost", "hide your hand", "for films and pictures"),
  ]], ["easy on the eyes", [
    SLIDE("inside", "hurt", "stairs", "tilt when hurt", "0 is calm", [0, 1]),
    S("inside", "shake", "cog", "camera shakes", "in big moments"),
    SLIDE("inside", "wobble", "haze", "wobbly view", "in portals, and when sick", [0, 1]),
    SLIDE("inside", "dark", "moon", "darkness", "from the warden", [0, 1]),
    S("inside", "noflash", "sun", "no flashes", "in the sky of the end"),
    SLIDE("inside", "glint", "sparkle", "enchanted shine", "how strong it is", [0, 1]),
  ]]]],
  ["vibrant", "sun", [["", [
    S("inside", "preset", "person", "who chooses", "the game, or you", [0, 1, 2], plain({ 0: "game: fast", 1: "game: pretty", 2: "me" })),
    S("inside", "vsize", "resize", "drawing size", "smaller is faster", [0, 50, 66, 75, 100], (v) => plain({ 0: "by itself", 100: "full" })(v === 0 || v === 100 ? v : `${v}%`)),
    S("inside", "vsoft", "lens", "making it big again", "simple is faster", [0, 1], plain({ 0: "fine", 1: "simple" })),
    S("inside", "vfar", "eye", "view distance", "in vibrant visuals", [8, 10, 12, 16, 20, 24], (v) => plain()(`${v} chunks`)),
    S("inside", "shadows", "moon", "shadows", "how sharp and how far", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "fog", "haze", "light in the fog", "sun rays. costs a lot", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "mirror", "drop", "reflections", "shiny water and metal", [0, 1, 2, 3, 4], plain(["off", "low", "medium", "high", "ultra"])),
    S("inside", "lamps", "torch", "light of lamps", "high: torches throw shadows", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    S("inside", "vclouds", "cloud", "clouds", "how far they reach", [0, 1, 2, 3], plain(["low", "medium", "high", "ultra"])),
    SLIDE("inside", "glow", "sparkle", "glow", "round bright things", [0, 1]),
    S("inside", "half", "half", "light at half size", "softer, and less work"),
  ].map((r) => ({ ...r, vibrant: true, needs: "vibrant visuals", if: () => value(ROWS.graphics) === 2 && value(r) !== undefined }))]
  ]],
  ["sound", "note", [["how loud", [
    SLIDE("inside", "loud", "note", "everything", "all sounds together", [0, 1]),
    ...[["music", "note", "music", ""], ["blocks", "cube", "blocks", "breaking and building"], ["monsters", "ghost", "monsters", ""], ["animals", "leaf", "animals", ""], ["players", "person", "players", "steps of others"], ["weather", "cloud", "weather", "rain and thunder"], ["caves", "haze", "caves and air", "wind, water, spooky sounds"], ["jukebox", "layers", "jukebox", "and note blocks"]].map((x) => SLIDE("inside", ...x, [0, 1])),
    S("mine", "hush", "moon", "quiet when i leave", "no sound in another app", null, null, { if: () => state.start?.engine.hush }),
  ]], ["words", [
    S("inside", "captions", "page", "subtitles", "says what you hear"),
    S("inside", "aloud", "chat", "read the chat to me", "a voice reads it"),
  ]]]],
  ["controls", "mouse", [["mouse", [
    SLIDE("inside", "mouse", "mouse", "mouse speed", "how fast you turn", [0, 1]),
    S("inside", "invert", "stairs", "up is down", "turns the mouse around"),
  ]], ["moving", [
    S("inside", "jump", "foot", "jump by itself", "up one block"),
    S("inside", "sneak", "moon", "press once to sneak", "and once more to stop"),
  ]], ["chat, players, windows", [
    SLIDE("inside", "chatback", "chat", "dark behind the chat", "so you can read it", [0, 1]),
    S("inside", "trusted", "person", "only known skins", "off: you see all skins"),
    S("inside", "leave", "windows", "stop when i leave", "opens the pause menu"),
  ]]]],
  ["my mac", "chip", [["while you play", [
    S("mine", "room", "windows", "room for apps", "if the game is hidden"),
    S("mine", "rest", "moon", "launcher rests", "frees memory"),
    S("mine", "cool", "cold", "keep my mac cool", "fewer frames when it gets hot", null, null, { if: () => state.start?.engine.cools }),
  ]], ["lost packets", [
    S("net", "net", "lens", "internet check", "6 seconds", null, () => plain()(state.net ?? "press to check"), { if: () => true }),
  ]], ["how minecraft runs", [
    S("engine", "own", "cog", "engine", "HaveN's can do more", [false, true], plain({ false: "blockintosh", true: "HaveN" }), { if: () => state.start?.engine.found && state.start.engine.other }),
    S("me", "draw", "brush", "who draws", "mullion is not finished", ["apple", "mullion"], plain()),
    S("mine", "quick", "glass", "faster waiting", "off if it freezes", null, null, { if: () => state.start?.engine.quick }),
    S("me", "older", "back", "older metal", "if it flickers"),
  ]]]],
  ["check-up", "heart", []],
  ["benchmark", "glass", [["your next one", [
    S("mine", "bench", "glass", "how long", "it stops by itself", [30, 60, 120], plain({ 30: "30 seconds", 60: "1 minute", 120: "2 minutes" })),
    DO("benchcopy", "page", "copy it as text", "to ask for help", "copy", { if: () => !!state.bench?.runs.length }),
    DO("benchdrop", "back", "forget all of them", "", "forget", { if: () => !!state.bench?.runs.length }),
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
  ["start", "castle", [["when you press play", [
    S("mine", "direct", "castle", "start in my realm", "play opens it", null, null, { if: () => state.start?.engine.realm && state.mine.realm }),
    S("mine", "cover", "film", "loading screen", "ours, not minecraft's"),
  ]], ["by itself", [
    S("mine", "copies", "layers", "world copies", "after each game"),
    DO("worlds", "cube", "bring a world back", "out of a copy", "open"),
    S("mine", "newest", "cube", "newest minecraft", "realms need it"),
    S("mine", "updates", "download", "newest launcher", "comes by itself"),
  ]], ["if it hangs", [
    S("me", "fresh", "reload", "fresh start", "if the start hangs"),
  ]]]],
  ["launcher", "brush", [["how it looks", [
    S("mine", "style", "brush", "side bar look", "try them all", Object.keys(STYLES), plain(STYLES)),
    S("mine", "size", "resize", "launcher size", "how big all is drawn", ["auto", "smaller", "bigger"], plain({ auto: "by itself" })),
    S("mine", "ink", "drop", "side bar colour", "for regular and smooth", Object.keys(INKS), plain(INKS), { if: () => ["regular", "smooth"].includes(state.mine.style) }),
    S("mine", "side", "list", "side bar size", "slim: only pictures", ["auto", "wide", "slim"], plain({ auto: "by itself" })),
    S("mine", "dock", "gem", "picture in the dock", "while the launcher is open", Object.keys(DOCKS), (v) => `<span class="value dock"><img src="art/dock_${v}.png" alt="">${DOCKS[v]}</span>`),
    S("mine", "view", "sun", "home picture", "behind the play button", ["all", ...VIEWS], plain({ all: "changes", friends: "friends", barn: "the barn", market: "market", portal: "the portal", night: "at night", square: "the square", lantern: "the lantern", roofs: "over the roofs", lane: "the lane", evening: "evening", island: "island", dock: "dock" })),
    S("mine", "letters", "pencil", "letters", "plain is easy to read", ["pixel", "plain"], plain()),
    S("mine", "still", "leaf", "calm pages", "nothing moves"),
  ]], ["the chat", [
    S("mine", "chatlook", "chat", "chat look", "how messages stand", ["roomy", "bubbles", "game"], plain({ game: "like the game" })),
    S("mine", "chatsize", "resize", "chat text", "how big it is", ["normal", "big", "bigger"], plain()),
    S("mine", "chatnew", "bulb", "new messages", "a number on the chat"),
    S("mine", "ding", "note", "message sound", "while the chat is closed", Object.keys(DINGS), plain(DINGS)),
    SLIDE("mine", "dingloud", "speed", "how loud it is", "only this sound", [0.1, 1, 10], percent, { if: () => state.mine.ding !== "none" }),
  ]]]],
  ["discord", "chat", [["", [
    S("mine", "discord", "eye", "show on discord", "that you are playing"),
    S("mine", "say", "pencil", "in the launcher", "", null, null, { write: "In the launcher", if: () => state.mine.discord }),
    S("mine", "saygame", "pencil", "in the game", "", null, null, { write: "Minecraft", if: () => state.mine.discord }),
    S("mine", "sayline", "person", "my line in the friends list", "instead of the name", null, null, { if: () => state.mine.discord }),
    S("mine", "saywhere", "castle", "where i play", "never a name", null, null, { if: () => state.mine.discord }),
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
/** the list at the left, in three shelves with a name that can be folded, as those of the bar at the side. Vibrant stands above them, in none */
const SHELVES = [[null, "", ["vibrant"]], ["set-game", "Minecraft", ["speed", "picture", "sound", "controls"]], ["set-mac", "Your Mac", ["my mac", "check-up", "benchmark", "debug"]], ["set-own", "Launcher", ["start", "launcher", "more"]]];
/** these show at once what they do, so they do not wait for the save button */
/** how Minecraft comes, for whoever wants it back (only what is not about speed: for that there are the plans) */
const NORMAL = { sway: 1, fov: 60, bright: 0.5, gui: 0, hud: 1, nodoll: 0, nohand: 0, hurt: 1, shake: 1, wobble: 1, dark: 1, noflash: 0, glint: 0.75, loud: 1, music: 1, blocks: 1, monsters: 1, animals: 1, players: 1, weather: 1, caves: 1, jukebox: 1, captions: 0, aloud: 0, mouse: 0.5, invert: 0, jump: 0, sneak: 0, chatback: 0.7, trusted: 1, leave: 1 };
const LIVE = ["dock", "chatlook", "chatsize", "chatnew", "ding", "dingloud", "style", "ink", "letters", "view", "bench", "meter", "corner", "dev", "auto", "link", "discord", "say", "saygame", "sayline", "pic", "small", "size", "side", "still", "direct", "cover", "copies", "newest", "updates"];
/** the rows of the debug display (face.rs), to pick from */
const LINES = { average: "average", slowest: "slowest frame", stops: "short stops", delay: "screen delay", picture: "picture", chip: "graphics chip", work: "game's work", cores: "all cores", helper: "wine helper", memory: "memory", disk: "disk", packets: "packets", lost: "packets lost", battery: "battery", heat: "heat", tip: "tips" };
const picks = () => `<div class="picks" data-help="out">${Object.entries(LINES).map(([id, name]) => { const on = !state.look.out.includes(id); return `<button class="btn ${on ? "green" : ""}" data-line="${id}" aria-pressed="${on}">${name}</button>`; }).join("")}</div>`;
/** what Discord can show beside the name (activity.rs has the same names) */
/** what else a player may type for a setting: the words of other games, of the technique, and of what is wrong */
const ALSO = {
  checkup: "broken crash crashes repair fix mend help error problem slow does not start sign in rosetta doctor test health",
  fov: "field of view fov zoom wide", bright: "gamma dark night brightness", gui: "gui scale hud big small", dock: "icon logo app picture", packs: "haven resource pack menus ore ui theme skin look global resource pack texture addon add-on java mcpack import download get", ding: "sound notification bell ping message chat alert mute none volume", dingloud: "volume chat sound notification loud quiet", hud: "hud opacity hotbar transparent", nodoll: "paper doll figure", nohand: "hand hide f1", hurt: "damage bobbing tilt shake sick", shake: "camera shake sick", wobble: "distortion nausea portal sick", dark: "warden darkness", noflash: "flash end light epilepsy", glint: "enchantment glint shimmer",
  loud: "volume master audio sound quiet mute", music: "volume audio sound", blocks: "volume audio sound", monsters: "volume audio hostile", animals: "volume audio friendly", players: "volume audio", weather: "volume audio rain", caves: "volume audio ambient environment", jukebox: "volume audio record disc", captions: "subtitles deaf hear", aloud: "text to speech voice blind",
  mouse: "sensitivity mouse speed", invert: "invert y mouse", jump: "auto jump", sneak: "toggle crouch shift", leave: "pause focus lost alt tab", chatback: "chat background opacity", trusted: "skins trusted steve",
  bench: "benchmark run test fps measure", benchcopy: "benchmark share", benchdrop: "benchmark delete clear", glow: "bloom", chatlook: "chat messages bubbles style design", chatsize: "chat font text letters zoom", chatnew: "chat badge unread count", ink: "theme colour color sidebar purple", letters: "font text read dyslexia pixel", style: "sidebar theme look design old smooth ore ui", view: "background picture home wallpaper",
  shaders: "shader pack texture packs rtx ray tracing pbr deferred import add strong", all: "low medium high preset quality lag slow", graphics: "simple fancy vibrant shaders lag slow", distance: "render chunks far fog lag slow", rate: "fps frames limit cap hz smooth lag", vsync: "tearing torn screen v-sync", sync: "delay latency input lag mouse", scale: "metalfx fsr upscaling resolution lag slow",
  edge: "sharpness blurry soft", sharp: "resolution hidpi 4k blurry", edges: "anti aliasing msaa aa stairs", light: "shadows ambient occlusion", sky: "sun moon stars", sway: "bobbing sick", preset: "quality", vsize: "resolution upscaling blurry", vsoft: "upscaling", vfar: "render chunks", fog: "volumetric rays sun",
  mirror: "water shiny", lamps: "torch point lights", half: "resolution", room: "background other apps", rest: "memory ram", hush: "mute silent stutter background discord sound", cool: "hot heat fan battery loud", net: "wifi ping lag packets lost connection realm", own: "blockintosh wine", draw: "renderer d3dmetal metal mullion", quick: "msync stutter freeze stuck lag",
  older: "metal flicker purple black", fresh: "stuck start crash loading cache", meter: "fps counter hud numbers overlay", much: "fps counter", corner: "position place", solid: "transparent", apple: "hud metal", size: "zoom text letters big small font", side: "menu sidebar slim", still: "animation motion", direct: "auto join start", cover: "picture start",
  copies: "backup back up save restore lost world", worlds: "backup copies restore lost broken gone", newest: "update version", updates: "update version new", discord: "status friends activity", say: "status discord text", saygame: "status discord text", pic: "status discord", mend: "fix broken files crash reinstall", good: "undo back reset old", safe: "crash reset default closes", report: "help bug crash log error",
  file: "import mcworld mcpack addon zip", version: "update new launcher about", before: "old downgrade", whatnew: "changes update", dev: "addon make pack reload", account: "sign in out log xbox microsoft store name password", disk: "storage space room free full delete old versions gb",
};
/** what only a PC has (src-windows/src/extras.rs). A row whose value Windows does not tell stays away by itself: the cards where there is only one, the Preview where it is not installed */
if (PC) {
  const into = (part, name, rows, first) => PARTS.find(([p]) => p === part)?.[2][first ? "unshift" : "push"]([name, rows]);
  const s = () => state.ran?.smooth;
  into("speed", "on this pc", [
    DO("smooth", "sparkle", "make it smooth", () => (s()?.on ? "play for some minutes, again and again" : "i try what helps on your pc"), () => (s()?.on ? "stop" : "start"), { if: () => !!s() }),
    S("me", "card", "gem", "graphics card", "for pcs with two", ["auto", "saving", "fast"], plain({ auto: "windows picks", saving: "the one that saves", fast: "the fast one" })),
    S("me", "first", "speed", "minecraft first", "before your other programs"),
    S("me", "gamemode", "sun", "windows game mode", "less work beside the game"),
    DO("wingraphics", "screen", "more for graphics", "windows' own page", "open"),
  ]);
  into("picture", "the window", [S("me", "whole", "screen", "full screen", "or press f11 in the game")], true);
  into("start", "which minecraft", [S("me", "edition", "cube", "minecraft", "the preview has what comes next", ["normal", "preview"], plain())], true);
}
/** what only a Mac has: the engine, Apple's displays, and what the launcher for Windows does not do yet (src-windows) */
if (PC) {
  const gone = ["room", "rest", "cool", "net", "own", "draw", "quick", "older", "hush", "apple", "direct", "cover", "fresh", "sharp", "scale", "edge", "sync", "dock", "size", "mend", "report", "newest"];
  // (they stay in the list, for other parts ask what is set; only nobody sees them)
  for (const [, , groups] of PARTS) for (const [, rows] of groups) for (const r of rows) if (gone.includes(r.id)) r.if = () => false;
  for (let k = PARTS.length - 1; k >= 0; k--) if (["check-up", "benchmark"].includes(PARTS[k][0])) PARTS.splice(k, 1);
  // (fps: Windows has to allow it once. What it does not tell at all is not there to pick)
  PARTS.find(([p]) => p === "debug")[2][0][1].push(DO("frames", "chart", "show fps", "windows asks you once", "allow", { if: () => state.mine.meter && state.look?.frames === "ask" }), DO("framesnew", "reload", "show fps", "restart your pc once", "almost", { if: () => state.mine.meter && state.look?.frames === "restart" }));
  for (const id of ["delay", "helper", "disk", "heat"]) delete LINES[id];
  LINES.chip = "graphics card";
  for (const shelf of SHELVES) shelf[2] = shelf[2].filter((id) => PARTS.some(([p]) => p === id));
  for (let k = SHELVES.length - 1; k >= 0; k--) if (!SHELVES[k][2].length) SHELVES.splice(k, 1);
}
