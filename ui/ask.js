// The window's one way to the Rust side. Opened in a normal browser there is no Rust side: then a made-up player answers, to look at the pages.
const inApp = !!window.__TAURI__;
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const heard = {};
const sample = {
  set: { fps: 120, vsync: true, sharp: true, scale: "off", edge: "auto", older: false, fresh: false, fex: false, draw: "apple" }, own: true, cinnabar: false,
  inside: { graphics: 1, distance: 80, edges: 2, light: 1, leaves: 1, sky: 1, clouds: 1, sway: 1, link: false, preset: 0, vsize: 0, vsoft: 1, vfar: 12, shadows: 0, fog: 1, mirror: 1, lamps: 0, vclouds: 0, half: 0 },
  look: { much: location.hash.slice(1).split(" ")[0].match(/^(fps|graph|all)$/)?.[0] ?? "all", big: 100, solid: 100, out: [] },
  realm: { open: true, may: "MEMBER", link: null, must: true }, news: null, versions: ["0.1.18", "0.1.18", "?"],
  signedIn: !location.hash.includes("new"), engine: !location.hash.includes("none"), game: location.hash.includes("new") ? null : "1.26.70", stop: false,
  answers: {
    start: () => ({ mac: { chip: "Apple M4", memory: 16, system: "26.6", best: "medium" }, engine: { found: sample.engine, supported: true, cools: false, version: "0.7.1", own: sample.own, other: true, quick: sample.own, realm: sample.own }, cinnabar: sample.cinnabar, plans: [
      ["low", 60, false, "1.5", [0, 96, 1, 1, 0, 0, 0]], ["medium", 60, false, "off", [1, 160, 2, 1, 1, 1, 1]], ["high", 120, true, "1.5", [1, 256, 4, 1, 1, 1, 1]]].map(([id, fps, sharp, scale, [graphics, distance, edges, light, leaves, sky, clouds]]) => ({ id, wish: { fps, vsync: true, sharp, scale, edge: "auto" }, inside: { graphics, distance, edges, light, leaves, sky, clouds } })).concat({ id: "vibrant", wish: { fps: 60, vsync: true, sharp: false, scale: "off", edge: "auto" }, inside: { graphics: 2, preset: 2, vsize: 75, vsoft: 1, vfar: 8, shadows: 0, fog: 0, mirror: 0, lamps: 0, vclouds: 0, half: 1 } }) }),
    session: () => ({ name: sample.signedIn ? "Sample Player" : null, signedIn: sample.signedIn, store: sample.signedIn, game: sample.game, running: false, ...sample.set, inside: { ...sample.inside } }),
    friends: () => ({ state: "ready", friends: [["Sample One", 1, 0, 1, "Playing Minecraft"], ["Sample Two", 1, 0, 0, "Online"], ["Sample Three", 1, 1, 0, "Away"], ["Sample Four", 0, 0, 0, "Offline"], ["Sample Five", 0, 0, 0, "Offline"]].map(([name, online, away, minecraft, doing]) => ({ name, online: !!online, away: !!away, minecraft: !!minecraft, doing })) }),
    sign_in: async () => { heard.say?.("Opening Microsoft's sign-in window..."); await wait(900); sample.signedIn = true; },
    play: async () => { heard.say?.("Starting Minecraft..."); await wait(900); heard.game?.(true); await wait(4000); heard.game?.(false); },
    sign_out: async () => { await wait(500); sample.signedIn = false; },
    save: async ({ wish }) => { await wait(300); Object.assign(sample.set, wish); }, save_inside: async ({ wish }) => void Object.assign(sample.inside, wish), meter: () => {}, meter_off: () => {}, meter_fits: () => {}, meter_look: async ({ change }) => { Object.assign(sample.look, change); return { ...sample.look }; }, run_with: async ({ fex }) => void (sample.set.fex = fex), room: () => {}, dev_link: () => {}, dev_open: () => {}, dev_import: async () => ["Sample BP (bp)"], dev_export: async () => "Sample 0.1.0.mcaddon", dev_reload: () => heard.link?.({ on: true, fine: true, said: "scripts and functions are new" }),
    dev_look: () => ({ editor: "Visual Studio Code", port: 19135, linked: location.hash.includes("linked"), packs: [["bp", "Sample BP", "AA"], ["rp", "Sample RP", "BB"], ["rp", "Broken", "CC"]].map(([kind, folder, id], k) => ({ kind, folder, name: folder, id, version: sample.versions[k], icon: "art/h.png", fine: k < 2 })) }),
    dev_raise: async () => { await wait(300); sample.versions = ["0.1.19", "0.1.19", "?"]; return [{ folder: "Sample BP", was: "0.1.18", now: "0.1.19", worlds: 1 }]; },
    news_look: () => sample.news, news_connect: async ({ link }) => { await wait(400); if (!link.startsWith("https://discord.com/api/webhooks/")) throw "That is not a Discord link for messages. It begins with https://discord.com/api/webhooks/"; return (sample.news = { name: "news", bot: link.includes("#haven-") }); }, news_forget: async () => void (sample.news = null), news_send: async ({ channel, dms }) => { await wait(900); return dms ? "It is posted, and 12 DMs are on their way." : "It is in your channel."; },
    realm: async ({ what, args }) => {
      const r = sample.realm; await wait(400);
      if (what === "list") return { realms: [{ id: "77", name: location.hash.includes("owner") ? "HaveN Clash" : "Sample Realm", mine: true, open: r.open, over: false, count: 3 }, { id: "88", name: "Friends Fort", mine: false, open: true, over: false, count: null }], invites: [{ id: "5", name: "Castle Club", from: "Sample Two" }] };
      if (what === "one") return args[0] === "77" ? { id: "77", name: "Sample Realm", mine: true, open: r.open, over: false, days: 21, most: 50, may: r.may, count: 3, members: 6, link: r.link, saved: Date.now() - 5400000, people: [["Sample One", 1, 0], ["Sample Player", 1, 1], ["Sample Two", 1, 0], ["Sample Three", 0, 0], ["Sample Four", 0, 0], ["Sample Five", 0, 0]].map(([name, on, op]) => ({ name, on: !!on, op: !!op })) } : { id: "88", name: "Friends Fort", mine: false, open: true, over: false, days: 0, most: 10, may: "MEMBER", count: null, members: null, people: [] };
      if (what === "packs") return { packs: [{ kind: "bp", id: "aa", version: "0.1.18" }, { kind: "rp", id: "bb", version: "0.1.17" }, { kind: "rp", id: "zz", version: "1.0.0" }], must: r.must };
      if (what === "change" && args[1] === "must") return void (r.must = args[2] === "yes");
      if (what === "join") return { id: "88", name: "Friends Fort" };
      if (what === "change") { if (args[1] === "open") r.open = args[2] === "yes"; if (args[1] === "may") r.may = args[2]; if (args[1] === "link") r.link = "https://realms.gg/sample123"; return { link: r.link }; }
    },
    get_engine: async () => { heard.say?.("Getting the part that runs Minecraft..."); await coming(914e6); heard.say?.("Checking it and unpacking it..."); await wait(900); sample.engine = true; },
    get_game: async ({ version }) => { heard.say?.("Getting Minecraft from the Microsoft Store..."); await wait(600); await coming(2.3e9); heard.say?.("Getting it ready to play..."); await wait(900); sample.game = version ?? "1.26.71.1"; },
    newer: () => (location.hash.includes("fresh") && sample.game !== "1.26.71.1" ? "1.26.71.1" : null), stop_load: () => (sample.stop = true), get_cinnabar: async () => { heard.say?.("Getting Cinnabar..."); await wait(900); sample.cinnabar = true; }, play_cinnabar: () => {}, engine_of: async ({ own }) => void (sample.own = own), report: async () => "HaveN report.txt",
    ready: () => (location.hash.includes("slow") ? [{ text: "Low power mode is on, so Minecraft gets fewer frames.", fix: "battery" }] : []), stop: () => heard.game?.(false), open: () => {},
  },
};
const coming = async (all) => { sample.stop = false; for (let k = 0; k <= 20; k++) { if (sample.stop) throw "Operation interrupted."; heard.load?.({ done: (all * k) / 20, all }); await wait(250); } };
const ask = (name, args) => (inApp ? window.__TAURI__.core.invoke(name, args) : Promise.resolve(sample.answers[name](args)));
const hear = (name, then) => (inApp ? window.__TAURI__.event.listen(name, (e) => then(e.payload)) : (heard[name] = then));
