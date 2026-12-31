// HaveN's own pages in Minecraft's menu: the first page, play, a new world and the settings. They are laid out by us from the first to the
// last line; Minecraft's own page of the same name stays open below them, unseen. So everything goes on working as it does without us: it
// fetches, it checks, it goes back on Escape, and its questions still come up on top. What is changed here is changed by the very calls
// Minecraft's page makes. Whatever we have no page for (or if one of its channels does not answer) is shown by Minecraft's page itself, in
// our colours (haven.css). Players with a controller or the screen reader always get Minecraft's page: ours is made for the mouse.
(() => {
  "use strict";
  const E = window.engine, H = window.HaveN;
  if (!E || !H || H.pages) return;
  H.pages = true;
  /** the Minecraft this was laid into, as 1.26.71.1 (src/menu.rs) */
  const GAME = "%GAME%";

  // ---------------------------------------------------------------- the talk with the game
  const facets = {};
  /** one of the game's facts, now and after every change. The answer ends it */
  const facet = (name, then) => {
    const f = facets[name] || (facets[name] = { now: null, all: [], on: false });
    if (!f.on) { f.on = true; E.on(`facet:updated:${name}`, (now) => { f.now = now; f.all.slice().forEach((x) => x(now)); }); }
    f.all.push(then);
    if (f.now) then(f.now);
    // (asked again every time: a page of Minecraft's may have ended it)
    E.trigger("facet:request", name, name, {});
    return () => { f.all = f.all.filter((x) => x !== then); };
  };
  let number = 700000;
  const query = (name, args, then) => {
    const id = ++number, all = ["subscribed", "updated"].map((w) => E.on(`query:${w}/${id}`, then));
    E.trigger(`query:subscribe/${name}`, id, ...args);
    return () => { all.forEach((o) => o && o.clear && o.clear()); E.trigger("query:unsubscribe", id); };
  };
  const tell = (group, name, ...args) => { try { return window.__commands__[group][name].callable(...args); } catch (e) { return undefined; } };
  const set = (name, ...args) => tell("vanilla_menus_update_settings", name, ...args);
  const go = (where) => E.trigger("core:router:push", where), swap = (where) => E.trigger("core:router:replace", where), back = () => E.trigger("core:router:back");

  // ---------------------------------------------------------------- pieces of a page
  const fill = (e, inside) => {
    while (e.firstChild) e.removeChild(e.firstChild);
    [].concat(inside).forEach((x) => { if (x !== null && x !== undefined && x !== false) e.appendChild(typeof x === "object" ? x : document.createTextNode(String(x))); });
    return e;
  };
  const kind = (e, name, yes) => { e.classList[yes ? "add" : "remove"](name); return e; };
  const el = (name, inside = [], press = null) => {
    const d = fill(document.createElement("div"), inside);
    d.className = name;
    if (press) { d.press = press; kind(d, "press", true); d.addEventListener("click", (ev) => { ev.stopPropagation(); if (!d.classList.contains("off")) d.press(ev); }); }
    return d;
  };
  const btn = (hue, text, press) => el(`btn ${hue}`, [el("face", [text])], press);
  const icon = (name) => { const i = el("icon"); i.style.backgroundImage = `url(/hbui/haven/icon/${name}.png)`; return i; };
  const picture = (name, src) => { const p = el(name); if (src) p.style.backgroundImage = `url("${String(src).replace(/["\\\n]/g, "")}")`; return p; };
  const small = (t) => String(t === undefined || t === null ? "" : t).toLowerCase();
  /** three by three squares, one after the other: the same as in the launcher */
  const wait = (text) => el("wait", [el("squares", [0, 1, 2, 3, 4, 5, 6, 7, 8].map((k) => el(`sq s${[0, 1, 2, 7, 9, 3, 6, 5, 4][k]}`))), el("soft", [text])]);
  const empty = (text) => el("wait", [el("soft", [text])]);
  /** a list that is longer than its place: the wheel, and a bar of our own at the right */
  const rolls = (list) => {
    const thumb = el("thumb"), rail = el("rail", [thumb]), box = el("rolls", [list, rail]);
    const measure = () => {
      const h = list.clientHeight, all = list.scrollHeight;
      kind(rail, "on", all > h + 2);
      if (all <= h + 2) return;
      const size = Math.max(0.08, h / all);
      thumb.style.height = `${size * 100}%`;
      thumb.style.top = `${(list.scrollTop / (all - h)) * (1 - size) * 100}%`;
    };
    list.addEventListener("scroll", measure);
    list.addEventListener("wheel", (ev) => { const at = list.scrollTop; setTimeout(() => { if (list.scrollTop === at && ev.deltaY) list.scrollTop = at + (ev.deltaY > 0 ? 1 : -1) * Math.max(40, Math.min(160, Math.abs(ev.deltaY))); measure(); }, 50); });
    drag(rail, (ev) => { const r = rail.getBoundingClientRect(), part = thumb.offsetHeight / r.height; list.scrollTop = ((ev.clientY - r.top) / r.height - part / 2) / (1 - part) * (list.scrollHeight - list.clientHeight); measure(); });
    box.measure = measure;
    [60, 400, 1200].forEach((ms) => setTimeout(measure, ms));
    return box;
  };
  function drag(e, move, end) {
    e.addEventListener("mousedown", (ev) => {
      if (ev.button) return;
      const on = (x) => move(x), off = () => { document.removeEventListener("mousemove", on, true); document.removeEventListener("mouseup", off, true); if (end) end(); };
      document.addEventListener("mousemove", on, true);
      document.addEventListener("mouseup", off, true);
      move(ev);
    });
  }
  const own = el("");
  own.id = "haven-own";
  const page = el("page"), over = el("over");
  fill(own, [page, over]);
  /** a gray window with its title, the way back, tabs, and what is in it */
  const window_ = (title, inside, tools = []) => el("win", [el("header", [el("title", [title]), el("tools", [...tools, btn("", "back", back)])]), ...inside]);
  const tabs = (all, now, press) => el("tabs", all.map(([id, name]) => btn(id === now ? "green" : "", name, () => id !== now && press(id))));
  /** a question of ours over the page: [text, colour, what it does] */
  const cover = (what) => { fill(over, what ? [what] : []); kind(over, "gone", !what); };
  const ask = (title, text, answers, inside = []) => {
    const close = () => cover(null);
    cover(el("shade", [el("ask", [el("title", [title]), text && el("words", [text]), ...inside, answers.length && el("answers", answers.map(([name, hue, press]) => btn(hue, name, () => { close(); if (press) press(); })))])], close));
    over.firstChild.firstChild.addEventListener("click", (ev) => ev.stopPropagation());
    return close;
  };

  // ---------------------------------------------------------------- every waiting moment
  /* Minecraft's menu has some thirty of them: a world is copied, brought in, taken out or downloaded, a realm is asked, friends are joined...
     All are the same small box of its own. Here each one is the one loading page the realm has everywhere, with the box's title, its words, how
     far it is, and its buttons. The way into a world begins with it as well, until the game's own page comes (the pack: it looks the same) */
  const boxes = () => { const r = document.getElementById("root"); return !r ? [] : [...r.children].filter((c) => /-overlay/.test(c.className) && !/neutral50/.test(c.className) && c.getBoundingClientRect().height > 0); };
  const leaves = (e, out = []) => { for (let k = 0; k < e.childNodes.length; k++) { const x = e.childNodes[k]; if (x.nodeType === 3) { if (x.data.trim()) out.push([x.data.trim(), e]); } else leaves(x, out); } return out; };
  /** a box of Minecraft's: its frame, its head, its middle, and the buttons below */
  const pieces = (box) => {
    const inner = box.firstElementChild && box.firstElementChild.firstElementChild, all = inner ? [...inner.children] : [], k = all.findIndex((c) => /neutral80-background/.test(c.className));
    return k > 0 ? { inner, head: all[0], middle: all[k], low: all.slice(k + 1) } : null;
  };
  /** does it only say "wait"? Then this is what it says */
  const waits = (box) => {
    const p = pieces(box);
    if (!p || box === bare || p.low.length > 1) return null;
    const bar = [...p.middle.querySelectorAll("div")].find((d) => /%$/.test(d.style.width) && d.style.backgroundColor);
    if (!bar && ![...p.middle.querySelectorAll("img")].some((i) => /\/animation-/.test(i.src))) return null;
    const words = leaves(p.middle).map((x) => x[0]), far = bar ? Math.max(0, Math.min(100, parseFloat(bar.style.width) || 0)) : null;
    const close = p.head.querySelector('[data-testid="closeModalTestId"]') || [...p.head.querySelectorAll("div")].find((d) => /-text-interactive/.test(d.className));
    const answers = [...(p.low[0] ? leaves(p.low[0]) : []), ...(close && !(p.low[0] && leaves(p.low[0]).length) ? [["cancel", close]] : [])];
    return { title: small((leaves(p.head)[0] || ["please wait"])[0]), words: words.filter((w) => !/^%?\s?\d+\s?%?$/.test(w)).map(small).join(" "), far, answers };
  };
  let way = null, bare = null;
  const leaving = (name, note = "opening your world...") => { way = { name, note, at: Date.now() }; watch(); };
  const load = el("");
  load.id = "haven-load";
  const full = el("full"), xp = el("xp", [full, el("marks10", [1, 2, 3, 4, 5, 6, 7, 8, 9].map((k) => { const m = el("m"); m.style.left = `${k * 10}%`; return m; }))]), who = el("name"), note_ = el("soft"), out = el("answers");
  fill(load, [el("bar top", [el("haven-line")]), el("bar low", [el("haven-line"), who, xp, note_, out]), el("logo")]);
  let seen = 0, last_ = "";
  /** pressed on our page: the same button of Minecraft's box. If the box stays, the player sees it and can press there */
  const pass = (box, e) => {
    ["mousedown", "mouseup", "click"].forEach((t) => e.dispatchEvent(new MouseEvent(t, { bubbles: true, cancelable: true, view: window })));
    setTimeout(() => { if (box.parentNode && box.getBoundingClientRect().height > 0) { bare = box; watch(); } }, 700);
  };
  function watch() {
    const all = boxes(), top = all[all.length - 1], w = top ? waits(top) : null;
    if (bare && !bare.parentNode) bare = null;
    all.forEach((b) => { const p = pieces(b); if (p) kind(p.inner, "haven-box", true); });
    // (Minecraft has something to say, or the world is open: our page has done its part)
    if (way && ((top && !w) || Date.now() - way.at > 25000 || !document.body.classList.contains("haven-out"))) way = null;
    const via = /^\/realms-join-from-backend-transient/.test(route) && (!top || !!w);
    kind(document.body, "haven-wait", !!w);
    if (!w && !way && !via) { seen = 0; last_ = ""; kind(load, "on", false); return; }
    seen = seen || Date.now();
    // (what is over in a moment does not flash up)
    if (!way && Date.now() - seen < 160) return;
    const name = way ? way.name : via && !w ? "the realm" : w.title, far = w ? w.far : null;
    const note = `${way ? (w && w.title) || way.note : via && !w ? "joining the realm..." : w.words || "please wait..."}${far === null ? "" : ` ${Math.round(far)}%`}`;
    kind(load, "on", true); kind(xp, "run", far === null);
    full.style.width = far === null ? "" : `${far}%`;
    const now = JSON.stringify([name, note, w ? w.answers.map((x) => x[0]) : []]);
    if (now === last_) return;
    last_ = now;
    fill(who, [name]); fill(note_, [note]);
    fill(out, w ? w.answers.map(([text, e]) => btn("", small(text), () => pass(top, e))) : []);
  }
  setInterval(watch, 120);
  /** one of Minecraft's own questions is open */
  const dialog = () => boxes().length > 0;

  // ---------------------------------------------------------------- which page is shown
  /** what has to end when the page is left */
  let bag = [], here = "", route = "", plain = "", mouse = true, aloud = false;
  const keep = (...all) => { bag.push(...all); };
  const PAGES = {
    first: [/^\/main-menu$/, () => first()],
    play: [/^\/play(\/(all|realms|friends|servers))?$/, () => play()],
    world: [/^\/create-new-world(\/(general|advanced|multiplayer|cheats))?$/, () => fresh()],
    settings: [/^\/oreui-settings(\/(?!gamma)[a-z_-]*)?$/, () => settings()],
  };
  function show() {
    const want = Object.keys(PAGES).find((k) => PAGES[k][0].test(route)) || "";
    if (want !== plain) plain = "";
    const now = want && !plain && mouse && !aloud ? want : "";
    if (!document.body) return;
    kind(document.body, "haven-own", !!now);
    kind(document.body, "haven-plain", !!plain || !mouse);
    if (now === shown) { if (now && follow) follow(); return; }
    bag.forEach((f) => f());
    bag = []; follow = null; shown = now; here = want;
    fill(page, []); cover(null);
    if (!now) return;
    page.className = `page at-${now}`;
    PAGES[now][1]();
  }
  let shown = "", follow = null;
  /** a channel that says nothing: Minecraft's page takes over. Counted in ticks and not by the clock: a Mac that is busy, or a menu that is still starting, answers late,
      and that is no reason to give up our page */
  const patient = (has, ticks = 40) => { const was = here, t = setInterval(() => { if (has()) return clearInterval(t); if (--ticks > 0) return; clearInterval(t); if (here === was && shown) { plain = was; show(); } }, 250); keep(() => clearInterval(t)); };

  // ---------------------------------------------------------------- the first page
  function first() {
    const tile = el("first-in", [picture("view"), el("over-it", [el("name brand", ["HaveN clash"]), el("soft", ["the realm opens soon"])])]);
    const box = el("tile", [tile], () => { if (haven) go(`/realms-join-from-backend-transient/${haven.id}/0`); else H.menu(); });
    let haven = null;
    const note = tile.lastChild.lastChild;
    keep(facet("vanilla.realmsListFacet", (r) => { const one = clash(r); haven = one && !one.expired && !one.closed ? one : null; fill(note, [haven ? `${online(haven)} playing now. press to play` : one ? "the realm is closed right now" : "the realm opens soon"]); }));
    const last = el("shelf three", [wait("looking for your worlds...")]), again = el("h2", ["your worlds"]);
    let bag2 = [];
    keep(worlds((all) => { bag2.forEach((f) => f()); bag2 = []; fill(again, [all.length ? "play again" : "your worlds"]); fill(last, all.length ? all.slice(0, 3).map((w) => card(w, bag2)) : [btn("wide", "make your first world", () => go("/create-new-world"))]); }), () => bag2.forEach((f) => f()));
    const big = (hue, art, name, where) => el(`btn ${hue}`, [icon(art), el("face", [name])], () => go(where));
    fill(page, [el("mine", [box, again, last, el("buttons", [
      el("line", [big("green play", "sparkle", "play", "/play"), big("", "cog", "settings", "/settings")]),
      el("line", [big("", "castle", "realms", "/play/realms"), big("", "person", "friends", "/play/friends"), big("", "brush", "skins", "/persona"), big("", "gem", "store", "/marketplace"), big("", "page", "inbox", "/inbox")]),
    ])])]);
  }

  // ---------------------------------------------------------------- worlds
  const MODE = ["survival", "creative", "adventure"];
  const ago = (s) => { const m = Math.max(0, Math.round((Date.now() / 1000 - s) / 60)); return !s ? "never played" : m < 2 ? "just now" : m < 60 ? `${m} min ago` : m < 2880 ? `${Math.round(m / 60)} hours ago` : `${Math.round(m / 1440)} days ago`; };
  const parts = (v) => (typeof v === "string" ? v.split(".").map(Number) : v ? [v.major, v.minor, v.patch, v.revision] : []);
  const older = (a, b) => { const x = parts(a), y = parts(b); for (let k = 0; k < 4; k++) if ((x[k] || 0) !== (y[k] || 0)) return (x[k] || 0) < (y[k] || 0); return false; };
  /** all worlds of the player, as Minecraft lists them */
  const worlds = (then) => { let was = null; return query("vanilla.menus.localWorldListQuery", [], (l) => { const all = [...((l && l.worlds) || [])].filter((w) => w.allContentOwned !== false).map((w) => ({ id: w.id, name: w.name })), key = JSON.stringify(all); if (key !== was) { was = key; then(all); } }); };
  /** the same start as Minecraft's own Play button makes, with its question before an old world changes for good */
  function start(id, w) {
    const s = (facets["vanilla.worldStartup"] || {}).now, open = () => {
      const n = (facets["vanilla.notificationOptions"] || {}).now;
      if (!s || !s.startLocalWorld) return plainNow();
      leaving(small((w || {}).name || "your world"));
      if (s.clearStartLocalWorldResult) s.clearStartLocalWorldResult();
      if (n) n.doNotShowOldWorldsWarning = true;
      s.startLocalWorld(id);
    };
    const old = w && w.gameVersion && (older(w.gameVersion, "1.18.0.0") || (w.isExperimental && older(w.gameVersion, GAME)));
    if (!old || !s || !s.backupThenStartLocalWorld) return open();
    ask("this world is from an older minecraft", "playing it changes it for good. a copy keeps the old one safe.", [["make a copy and play", "green", () => { leaving(small(w.name), "making a copy first..."); s.backupThenStartLocalWorld.run(id); }], ["just play", "", open], ["cancel", ""]]);
  }
  const plainNow = () => { plain = here; show(); };
  function card(w, to, more = false) {
    const face = picture("shot"), name = el("name", [small(w.name)]), note = el("soft", [" "]);
    let now = null;
    const it = el("world", [face, name, note], () => start(w.id, now));
    if (more) it.appendChild(el("change", [icon("pencil")], () => go(`/edit-world/${encodeURIComponent(w.id)}`)));
    to.push(query("vanilla.menus.localWorldQuery", [w.id], (x) => {
      if (!x || !x.id) return;
      now = x;
      if (x.previewImgPath) { face.style.backgroundImage = `url("${String(x.previewImgPath).replace(/["\\\n]/g, "")}")`; kind(face, "none", false); } else kind(face, "none", true);
      fill(name, [small(x.name)]);
      fill(note, [`${x.isHardcore ? "hardcore" : MODE[x.gameMode] || "survival"}, ${ago(x.lastSaved)}`]);
    }));
    return it;
  }

  // ---------------------------------------------------------------- play
  const clash = (r) => { const all = [...((r && r.realms) || [])], one = all.find((x) => x.world && /haven\W*clash/i.test(`${x.world.realmName} ${x.world.name || ""}`)); return one ? one.world : null; };
  const online = (w) => [...(w.onlinePlayers || [])].filter((p) => p.isOnline !== false).length;
  const line = (art, name, note, end, press) => { const l = el("row tall", [typeof art === "string" ? icon(art) : art, el("what", [el("name", [name]), el("soft", [note])]), el("end", end)], press); if (!press) kind(l, "still", true); return l; };
  /** a world that lies elsewhere: Minecraft's page with the warning first, until the player has seen it once */
  const join = (type, call, id, name) => {
    const n = (facets["vanilla.notificationOptions"] || {}).now, j = (facets["vanilla.networkWorldJoiner"] || {}).now;
    if (!n || !n.doNotShowMultiplayerOnlineSafetyWarning) return go(`/online-play-warning/${type}/${id}${call === "joinFriendServer" ? "?isFriendWorld=true" : ""}`);
    if (!j || !j[call]) return plainNow();
    leaving(small(name), "joining...");
    j[call](id);
  };
  function play() {
    keep(facet("vanilla.worldStartup", () => {}), facet("vanilla.notificationOptions", () => {}), facet("vanilla.networkWorldJoiner", () => {}), facet("vanilla.worldTransfer", () => {}));
    let part = "", ends = [];
    const list = el("list"), roll = rolls(list), head = el("head"), foot = el("foot");
    const PARTS = [["all", "worlds"], ["realms", "realms"], ["friends", "friends"], ["servers", "servers"]];
    const put = (inside) => { fill(list, inside); list.scrollTop = 0; setTimeout(roll.measure, 30); };
    const parts_ = {
      all() {
        fill(foot, [btn("green", "new world", () => go("/create-new-world")), btn("", "from a template", () => go("/start-from-template/owned-by-me")), btn("", "bring in a world", () => { const t = facets["vanilla.worldTransfer"]; if (t && t.now && t.now.importWorld && t.now.importWorld.run) t.now.importWorld.run(); else plainNow(); })]);
        put([wait("looking for your worlds...")]);
        const shelf = el("shelf"), some = [];
        ends.push(worlds((all) => {
          some.splice(0).forEach((f) => f());
          if (!all.length) return put([empty("no worlds yet. press new world to make your first one.")]);
          let made = 0;
          const more = () => { all.slice(made, made + 24).forEach((w) => shelf.appendChild(card(w, some, true))); made += 24; };
          fill(shelf, []); more(); put([shelf]);
          list.onscroll = () => { if (made < all.length && list.scrollTop + list.clientHeight > list.scrollHeight - 300) more(); };
        }), () => some.forEach((f) => f()));
      },
      realms() {
        fill(foot, [btn("green", "enter an invite code", () => go("/join-realms-server")), btn("", "get a realm", () => go("/realms-plan-picker")), btn("blue", "HaveN's menu", H.menu)]);
        put([wait("looking for your realms...")]);
        const r = facets["vanilla.realmsListFacet"];
        if (r && r.now && r.now.forceFetchRealmsList) r.now.forceFetchRealmsList();
        let was = null, came = false;
        const none = setTimeout(() => { if (!came) put([empty("no realms yet. a friend can invite you, or you enter a code below.")]); }, 6000);
        ends.push(() => clearTimeout(none), facet("vanilla.realmsListFacet", (f) => {
          const haven = clash(f), all = [...((f && f.realms) || [])].filter((x) => x.world).sort((a, b) => (b.world === haven) - (a.world === haven)), key = JSON.stringify(all.map((x) => [x.world.id, x.world.realmName, x.world.closed, x.world.expired, online(x.world)]));
          if (!all.length || key === was) return;
          was = key; came = true;
          put(all.map((x) => {
            const w = x.world, open = !w.expired && !w.closed, enter = () => { leaving(small(w.realmName), "joining the realm..."); go(`/realms-join-from-backend-transient/${w.id}/0`); };
            const l = line("castle", w === haven ? "HaveN clash" : small(w.realmName), w.expired ? "its time has run out" : w.closed ? "closed right now" : `${online(w)}${w.maxPlayers ? ` of ${w.maxPlayers}` : ""} playing${x.isOwner ? ". this is yours" : ""}`, [btn("", "members", () => go(`/realms/${w.id}/hub`)), x.isOwner && btn("", "change", () => go(`/edit-realm-world/${w.id}/general`)), btn("green", "play", enter)], open ? enter : null);
            if (w === haven) { kind(l, "rim", true); return el("tile low", [l]); }
            return l;
          }));
        }));
      },
      friends() {
        fill(foot, [btn("green", "add a friend", () => go("/friends-drawer"))]);
        put([wait("looking who is playing...")]);
        let fr = [], lan = [], was = null;
        const draw = () => {
          const all = [...fr.map((w) => [w, "LAN", "joinFriendServer", "person"]), ...lan.map((w) => [w, "LAN", "joinLanServer", "windows"])], key = JSON.stringify(all.map(([w]) => [w.id, w.name, w.playerCount]));
          if (key === was) return;
          was = key;
          put(all.length ? all.map(([w, type, call, art]) => { const enter = () => join(type, call, w.id, w.name); return line(art, small(w.name), `${w.ownerName ? `${small(w.ownerName)}'s world` : "near you"}, ${w.playerCount || 1}${w.capacity ? ` of ${w.capacity}` : ""} playing`, [btn("green", "play", enter)], enter); }) : [empty("no friend has an open world right now.")]);
        };
        const late = setTimeout(draw, 3500);
        ends.push(() => clearTimeout(late), facet("vanilla.friendworldlist", (f) => { fr = [...((f && f.friendWorlds) || [])]; if (fr.length || was) draw(); }), facet("vanilla.lanWorldList", (f) => { lan = [...((f && (f.lanWorlds || f.worlds)) || [])]; if (lan.length || was) draw(); }));
      },
      servers() {
        fill(foot, [btn("green", "add a server", () => go("/play/servers/add"))]);
        put([wait("looking for servers...")]);
        let mine = [], big = [], was = null;
        const draw = () => {
          const key = JSON.stringify([mine, big].map((l) => l.map((x) => [x.id, x.name])));
          if (key === was) return;
          was = key;
          const row = (s, type, call) => { const enter = () => join(type, call, s.id, s.name); return line(s.image ? picture("face", s.image) : "windows", small(s.name), small(s.msgOfTheDay || (type === "external" ? "your server" : "")).replace(/§./g, "").split("\n")[0], [type === "external" && btn("", "change", () => go(`/play/servers/${s.id}/external/edit`)), btn("green", "play", enter)], enter); };
          put([mine.length && el("row top", ["your servers"]), ...mine.map((s) => row(s, "external", "joinExternalServer")), big.length && el("row top", ["big servers"]), ...big.map((s) => row(s, "third-party", "joinThirdPartyServer")), !mine.length && !big.length && empty("no servers right now.")]);
        };
        const late = setTimeout(draw, 4000);
        ends.push(() => clearTimeout(late), facet("vanilla.externalServerWorldList", (f) => { mine = [...((f && f.externalServerWorlds) || [])]; if (mine.length || was) draw(); }), facet("vanilla.thirdPartyWorldList", (f) => { big = [...((f && f.featuredExperiences) || []), ...((f && f.creatorExperiences) || [])]; if (big.length || was) draw(); }));
      },
    };
    follow = () => {
      const want = (/^\/play\/(\w+)/.exec(route) || [])[1] || "all";
      if (want === part) return;
      part = want;
      ends.splice(0).forEach((f) => f());
      list.onscroll = null;
      fill(head, [tabs(PARTS, part, (id) => swap(`/play/${id}`))]);
      parts_[part]();
    };
    keep(() => ends.splice(0).forEach((f) => f()));
    fill(page, [window_("play", [head, el("panel fill", [roll]), foot])]);
    follow();
  }

  // ---------------------------------------------------------------- a new world
  function fresh() {
    let c = null;
    const write = (at, name, v) => { try { c.worldData[at][name] = v; } catch (e) { return; } draw(); };
    const live = [];
    /** a few big buttons, one of them chosen */
    const choice = (at, name, all) => { const b = all.map(([v, text]) => btn("", text, () => write(at, name, v))); live.push(() => { const now = c.worldData[at][name]; all.forEach(([v], k) => kind(b[k], "green", v === now)); }); return el("choice", b); };
    const field = (at, name, most, hint) => { const i = typing(most, hint, (v) => { try { c.worldData[at][name] = v; } catch (e) { /* the page went away */ } }); live.push(() => i.now(c.worldData[at][name])); return i; };
    const flip = (art, text, note, at, name) => { const s = lever(), l = el("row set", [icon(art), el("name", [text]), el("soft", [note]), el("end", [s])], () => write(at, name, !c.worldData[at][name])); live.push(() => s.now(!!c.worldData[at][name])); return l; };
    const draw = () => { if (c && c.worldData) live.forEach((f) => { try { f(); } catch (e) { /* this one is not in this Minecraft */ } }); };
    const list = el("list", [
      el("two", [
        el("half", [el("h2", ["world name"]), field("general", "worldName", 30, "my world"), el("h2", ["how to play"]), choice("general", "gameMode", [[0, "survival"], [1, "creative"], [2, "adventure"]]), el("h2", ["how hard"]), choice("general", "difficulty", [[0, "peaceful"], [1, "easy"], [2, "normal"], [3, "hard"]])]),
        el("half", [el("h2", ["land"]), choice("advanced", "useFlatWorld", [[false, "normal"], [true, "flat"]]), el("h2", ["seed (leave it empty for a surprise)"]), field("advanced", "worldSeed", 32, "a surprise"), el("h2", ["friends"]), choice("multiplayer", "multiplayerGame", [[true, "may join"], [false, "only me"]])]),
      ]),
      el("rows", [
        flip("foot", "show coordinates", "where you are, at the top left", "advanced", "showCoordinates"),
        flip("sun", "show days played", "how old the world is", "advanced", "showDaysPlayed"),
        flip("cube", "keep my things", "you lose nothing when you fall. needs cheats", "cheats", "keepInventory"),
        flip("code", "cheats", "for commands. no achievements in this world then", "cheats", "cheatsEnabled"),
      ]),
    ]);
    const make = btn("green", "create the world", () => { leaving(small(c.worldData.general.worldName || "your world"), "making your world..."); c.createWorld(); });
    keep(facet("vanilla.createNewWorld", (x) => { c = x; draw(); }));
    patient(() => c && c.worldData && c.worldData.general && c.createWorld);
    fill(page, [window_("new world", [el("panel fill", [rolls(list)]), el("foot", [make, btn("", "all options", plainNow)])])]);
    draw();
  }
  const lever = () => { const word = el("word"), s = el("flip", [word, el("switch", [el("knob")])]); s.now = (on) => { kind(s, "on", on); fill(word, [on ? "on" : "off"]); }; s.now(false); return s; };
  function typing(most, hint, done, end) {
    const i = document.createElement("input"), box = el("field", [i]);
    i.setAttribute("type", "text"); i.setAttribute("maxlength", String(most || 64)); i.setAttribute("placeholder", hint || "");
    i.addEventListener("input", () => done(i.value));
    i.addEventListener("blur", () => { kind(box, "in", false); if (end) end(); });
    i.addEventListener("focus", () => kind(box, "in", true));
    box.addEventListener("click", (ev) => { ev.stopPropagation(); i.focus(); });
    // (never while the player writes)
    box.now = (v) => { if (document.activeElement !== i && i.value !== String(v === undefined || v === null ? "" : v)) i.value = String(v === undefined || v === null ? "" : v); };
    return box;
  }

  // ---------------------------------------------------------------- settings
  const Q = (what, id, then) => query(`vanilla.menus.settings${what}Query`, [id], then);
  const NUMBER = 0, YESNO = 1, WORDS = 2, OPTION = 3, ACTION = 4, TEXT = 5, GROUP = 6, BANNER = 7, HIDDEN = 2, OFF = 1;
  /** our own order. Behind each tab stand the pages of Minecraft's settings that go into it */
  const TABS = [["main", []], ["picture", ["video"]], ["sound", ["audio"]], ["controls", ["keyboard-and-mouse", "controller", "touch", "joycon-mouse"]], ["game", ["general", "accessibility", "language", "multiplayer", "party"]], ["world", ["game", "level_texture_pack", "server"]], ["more", []]];
  const placeOf = (id) => (TABS.find(([, all]) => all.includes(id)) || ["more"])[0];
  /** what counts most, for the first tab: found by its name, in this order */
  const HUB = [/graphics_?mode$|graphics_?quality/i, /(view|render)_?distance(?!.*deferred)/i, /max_?frame_?rate|frame_?rate_?limit|\bfps\b/i, /v_?sync/i, /fullscreen$/i, /\bfov$|field_?of_?view/i, /ui_?scale(_modifier)?$|gui_?scale/i, /audio\.main$/i, /audio\.music$/i, /sensitivity$/i, /show_?coordinates$|coordinates/i, /(user|player)_?name$|change_?name$/i];
  /** settings Minecraft draws in a way of its own: its page does that better */
  const THEIRS = /^(controller\.inputGroup|joycon-mouse\.inputGroup|storage\.localStorage|touch\.|general\.nintendoCopyright)/;
  const ART = [[/graphics/i, "gem"], [/distance|chunk/i, "eye"], [/frame|fps|vsync/i, "film"], [/fullscreen|split|safe/i, "screen"], [/fov|view/i, "lens"], [/scale|size/i, "resize"], [/cloud/i, "cloud"], [/leaves|grass/i, "leaf"], [/bubble|water|particle/i, "drop"], [/light|glint|bright|gamma/i, "bulb"], [/sky|sun|endflash/i, "sun"], [/shake|bob|jump|sprint|sneak|walk/i, "foot"], [/dark|night/i, "moon"], [/skin|name|player|person|paperdoll/i, "person"], [/subtitle|chat|message|toast|language/i, "list"], [/tutorial|tip|help|licen|attribution|build/i, "page"], [/network|websocket|internet|mobile|cross/i, "windows"], [/creative|cube|block/i, "cube"], [/reset/i, "reload"], [/pause|time|duration|speed/i, "glass"], [/hud|opacity/i, "layers"], [/cache|download|update|storage/i, "download"]];
  const HOME = { video: "gem", audio: "sound", "keyboard-and-mouse": "list", controller: "chip", general: "cog", accessibility: "eye", language: "page", game: "castle", account: "person", storage: "download", global_resources: "layers", creator: "code" };
  const artOf = (id) => { const one = !/^audio/.test(id) && ART.find(([k]) => k.test(id)); return one ? one[1] : HOME[id.split(".")[0]] || (/^audio/.test(id) ? "sound" : /^keyboard/.test(id) ? "list" : "cog"); };
  function settings() {
    const book = {}, order = [], list = el("list"), roll = rolls(list), head = el("head"), side = el("side"), says = el("says", [" "]), body = el("panel fill", [side, roll]);
    let part = "", sub = "", ends = [], hub = [], late = null, asked = null;
    const quiet = "point at a setting to read what it does.";
    const say = (text) => fill(says, [text || quiet]);
    const stripes = () => { let k = 0; [...list.querySelectorAll(".set,.top,.line-of")].forEach((r) => { if (r.classList.contains("gone")) return; if (r.classList.contains("top")) { k = 0; return; } kind(r, "odd", k++ % 2 === 0); }); roll.measure(); };
    const soon = () => { clearTimeout(late); late = setTimeout(stripes, 30); };
    keep(() => { clearTimeout(late); clearTimeout(asked); ends.splice(0).forEach((f) => f()); });

    /** a change, after its question if it has one */
    const change = (now, v, send) => {
      const q = [...((now && now.confirmationRequests) || [])].find((r) => r.value === v);
      if (!q) return send();
      ask(small(q.title), small(q.description), [[small(q.acceptLabel) || "yes", "green", send], [small(q.cancelLabel) || "cancel", ""]]);
    };
    const press = (id, now) => {
      const send = () => tell("vanilla_menus_invoke_action_settings", "invokeAction", id), q = now && now.confirmationRequest;
      if (now && now.asyncProgressInformation) return plainNow();
      if (!q) return send();
      ask(small(q.title), small(q.description), [[small(q.acceptLabel) || "yes", "green", send], [small(q.cancelLabel) || "cancel", ""]]);
    };
    const KINDS = {
      [YESNO]: ["Boolean", (id, end, me) => { const s = lever(); fill(end, [s]); me.press = () => { const to = !me.at.value; change(me.at, to, () => { s.now(to); set("updateBoolean", id, to); }); }; return (now) => s.now(!!now.value); }],
      [NUMBER]: ["Number", (id, end, me) => {
        const full = el("full"), knob = el("knob"), rail = el("range", [el("groove", [full]), knob]), value = el("value");
        let held = null, sent = null, next = 0;
        const place = (v) => { const n = me.at, p = n.max > n.min ? Math.max(0, Math.min(1, (v - n.min) / (n.max - n.min))) : 0; full.style.width = `${p * 100}%`; knob.style.left = `${p * 100}%`; };
        const send = () => { if (held !== null && held !== sent) { sent = held; next = Date.now() + 60; set("updateNumber", id, held); } };
        drag(rail, (ev) => {
          const n = me.at;
          if (!n || n.state === OFF) return;
          const r = rail.getBoundingClientRect(), by = n.step || (n.max - n.min) / 100, p = Math.max(0, Math.min(1, (ev.clientX - r.left) / r.width));
          held = Math.min(n.max, Math.max(n.min, n.min + Math.round((p * (n.max - n.min)) / by) * by));
          held = Math.round(held * 10000) / 10000;
          place(held);
          if (Date.now() > next) send();
        }, () => { send(); setTimeout(() => { held = null; if (me.at) place(me.at.value); }, 250); });
        fill(end, [rail, value]);
        return (now) => { if (held === null) place(now.value); fill(value, [small(now.valueText || Math.round(now.value * 100) / 100)]); };
      }],
      [OPTION]: ["Option", (id, end, me) => {
        const value = el("value press"), all = () => [...(me.at.options || [])], at = () => all().findIndex((o) => o.value === me.at.value);
        const to = (o) => o && change(me.at, o.value, () => set("updateOption", id, o.value));
        const step = (by) => { const l = all(); to(l[(at() + by + l.length) % l.length]); };
        const pick = () => { const l = all(), close = ask(small(me.at.name), "", [["cancel", ""]], [rolls(el("list picks", l.map((o) => btn(o.value === me.at.value ? "green" : "", small(o.label), () => { close(); to(o); }))))]); };
        me.press = pick;
        fill(end, [btn("arrow", "<", () => step(-1)), value, btn("arrow", ">", () => step(1))]);
        return (now) => { const o = [...(now.options || [])].find((x) => x.value === now.value); fill(value, [small(o ? o.label : "")]); };
      }],
      [ACTION]: ["Action", (id, end, me) => { const b = btn("", "open", () => press(id, me.at)); fill(end, [b]); return (now) => { fill(b.firstChild, [small(now.actionLabel) || "open"]); kind(b, "off", now.state === OFF); }; }],
      [WORDS]: ["String", (id, end) => { const i = typing(64, "", (v) => set("updateString", id, v), () => set("commitString", id)); fill(end, [i]); return (now) => { if (now.maxLength) i.firstChild.setAttribute("maxlength", String(now.maxLength)); i.firstChild.setAttribute("placeholder", small(now.placeholder)); kind(i, "wrong", now.isValid === false); i.now(now.value); }; }],
      [TEXT]: ["Text", () => () => {}],
      [BANNER]: ["Banner", (id, end, me) => (now) => fill(end, now.ctaText ? [btn("", small(now.ctaText), () => press(id, me.at))] : [])],
    };
    /** one line: a small picture, the name, and what can be changed. What it does stands below the list while the mouse is on it */
    const row = (id, type, to) => {
      const [what, made] = KINDS[type] || KINDS[TEXT], end = el("end"), name = el("name", [" "]), it = el("row set gone", [icon(artOf(id)), name, end]), me = { at: null, press: null };
      const update = made(id, end, me);
      it.addEventListener("click", () => { if (me.press && me.at && me.at.state !== OFF) me.press(); });
      it.addEventListener("mouseenter", () => say(me.at && small(me.at.description)));
      if (me.press) kind(it, "press", true);
      if (type === TEXT || type === BANNER) kind(it, "told", true);
      to.push(Q(what, id, (now) => {
        if (!now) return;
        me.at = now;
        const words = type === TEXT && !now.name ? now.description : now.name;
        kind(it, "gone", now.state === HIDDEN || (!words && type !== WORDS));
        kind(it, "off", now.state === OFF);
        // (on the first tab nothing says that "main" is about the sound)
        fill(name, [id === "audio.main" && small(words) === "main" ? "sound" : small(words)]);
        update(now);
        soon();
      }));
      return it;
    };
    /** a key of the keyboard: press the button, then the key */
    const key = (id, all, to) => {
      const at = (w) => (all.find((s) => s.id === `${id}.${w}`) || {}).id, name = el("name", [" "]), set_ = btn("key", " ", () => tell("vanilla_menus_invoke_action_settings", "invokeAction", at("bind"))), undo = btn("arrow", "x", () => tell("vanilla_menus_invoke_action_settings", "invokeAction", at("reset"))), it = el("row set", [icon("list"), name, el("end", [undo, set_])]);
      fill(undo, [icon("reload")]);
      let now = " ", waits = false;
      const draw = () => { fill(set_.firstChild, [waits ? "press a key" : now || "none"]); kind(set_, "gold", waits); };
      it.addEventListener("mouseenter", () => say("press the button, then the key you want."));
      to.push(Q("GroupInfo", id, (g) => { fill(name, [small(g.name)]); kind(it, "gone", g.state === HIDDEN); soon(); }), Q("Action", at("bind"), (a) => { now = small(a.actionLabel); draw(); }));
      if (at("reset")) to.push(Q("Action", at("reset"), (a) => kind(undo, "gone", a.state !== 0)));
      if (at("captureState")) to.push(Q("Boolean", at("captureState"), (b) => { waits = !!b.value; draw(); }));
      return it;
    };
    /** a group and all that is in it, under its own headline */
    const group = (id, to, deep = 0) => {
      const title = el("row top gone"), box = el("group", [title]), mine = [];
      let was = null;
      to.push(() => mine.splice(0).forEach((f) => f()));
      if (deep) to.push(Q("GroupInfo", id, (g) => { if (!g) return; fill(title, [small(g.name)]); kind(title, "gone", !g.name); kind(box, "gone", g.state === HIDDEN); soon(); }));
      to.push(Q("Group", id, (g) => {
        const all = [...((g && g.settings) || [])].map((s) => ({ id: s.id, type: s.type })), k = JSON.stringify(all);
        if (k === was) return;
        was = k;
        mine.splice(0).forEach((f) => f());
        const inside = all.some((s) => /\.bind$/.test(s.id)) ? null : all;
        fill(box, [title, ...(inside || []).map((s) => (THEIRS.test(s.id) ? el("row set", [icon(artOf(s.id)), el("name", ["more of this"]), el("end", [btn("", "open", plainNow)])]) : s.type === GROUP ? group(s.id, mine, deep + 1) : row(s.id, s.type, mine)))]);
        if (!inside) { kind(title, "gone", true); box.replaceChild(key(id, all, mine), title); }
        soon();
      }));
      return box;
    };
    const open = () => {
      ends.splice(0).forEach((f) => f());
      say("");
      const mine = order.filter((t) => t.place === part && !t.hidden);
      const names = TABS.filter(([id]) => (id === "main" ? hub.length > 3 : order.some((t) => t.place === id && !t.hidden))).map(([id]) => [id, id]);
      fill(head, [tabs(names, part, (id) => { part = id; sub = ""; open(); })]);
      if (part !== "main" && !mine.some((t) => t.id === sub)) sub = mine.length ? mine[0].id : "";
      kind(body, "with-side", part !== "main" && mine.length > 1);
      fill(side, part !== "main" && mine.length > 1 ? mine.map((t) => el(`side-one${t.id === sub ? " now" : ""}`, [icon(HOME[t.id] || "cog"), el("name", [small(t.name)])], () => { if (t.jump) return tell("vanilla_menus_invoke_action_settings", "invokeAction", t.jump); sub = t.id; open(); })) : []);
      fill(list, part === "main" ? hub.map((s) => row(s.id, s.type, ends)) : sub ? [group(sub, ends)] : [wait("looking for your settings...")]);
      list.scrollTop = 0;
      soon();
    };
    /** once Minecraft has named all its pages, the first tab is made of what counts most */
    const known = [];
    const ready = () => {
      hub = HUB.map((k) => known.find((s) => k.test(s.id) && ![GROUP, TEXT, BANNER].includes(s.type))).filter((s, k, all) => s && all.indexOf(s) === k);
      if (!part) {
        const want = (/^\/oreui-settings\/([a-z_-]+)/.exec(route) || [])[1], t = order.find((x) => x.id === want);
        // (Minecraft opens its settings at "general" when it was not asked for a certain page)
        if (t && want !== "general") { part = t.place; sub = t.id; } else part = hub.length > 3 ? "main" : "picture";
      }
      open();
    };
    const again = () => { clearTimeout(asked); asked = setTimeout(ready, 150); };
    const gather = (id, deep, top) => {
      let was = null;
      keep(Q("Group", id, (g) => {
        const all = [...((g && g.settings) || [])], k = JSON.stringify(all.map((s) => s.id));
        if (k === was) return;
        was = k;
        if (deep === 0) return all.forEach((s) => gather(s.id, 1));
        if (deep === 1) return all.forEach((s) => {
          if (book[s.id]) return;
          const t = (book[s.id] = { id: s.id, name: s.id.replace(/[_-]/g, " "), place: placeOf(s.id), hidden: false, jump: null });
          order.push(t);
          keep(Q("GroupInfo", s.id, (i) => { if (!i) return; const h = i.state === HIDDEN; if (i.name && (i.name !== t.name || h !== t.hidden)) { t.name = i.name; t.hidden = h; again(); } }));
          gather(s.id, 2, t);
        });
        if (top && all[0] && all[0].type === ACTION && all[0].id.indexOf("json-navigation-") === 0) top.jump = all[0].id;
        all.forEach((s) => { if (s.type === GROUP) { if (deep < 5) gather(s.id, deep + 1); } else if (!known.some((x) => x.id === s.id)) known.push({ id: s.id, type: s.type }); });
        // (only until the player looks at something: then nothing jumps any more)
        if (!part) again();
      }));
    };
    fill(list, [wait("looking for your settings...")]);
    fill(page, [window_("settings", [head, body, el("foot", [says])])]);
    gather("settings-tabs-groups", 0);
    patient(() => part);
  }

  // ---------------------------------------------------------------- the keys, and what else decides
  /** Minecraft's page below must not take what is typed for its own unseen buttons. Escape stays its own: it goes back */
  window.addEventListener("keydown", (ev) => {
    if (!shown) return;
    if (ev.key === "Escape" || ev.keyCode === 27) { if (over.firstChild) { cover(null); ev.stopPropagation(); ev.preventDefault(); } return; }
    if (dialog()) return;
    ev.stopPropagation();
    const a = document.activeElement, writes = a && a.tagName === "INPUT", code = ev.key || "";
    if (writes) { if (code === "Enter") a.blur(); return; }
    const down = code === "Tab" ? !ev.shiftKey : code === "ArrowDown" || code === "ArrowRight", up = code === "Tab" ? ev.shiftKey : code === "ArrowUp" || code === "ArrowLeft";
    const all = [...(over.firstChild ? over : own).querySelectorAll(".press")].filter((e) => e.getBoundingClientRect().height > 0 && !e.classList.contains("off")), old = own.querySelector(".at"), k = all.indexOf(old);
    if (down || up) {
      ev.preventDefault();
      if (old) kind(old, "at", false);
      const one = all[(k + (down ? 1 : -1) + all.length) % all.length];
      if (one) { kind(one, "at", true); if (one.scrollIntoView) one.scrollIntoView({ block: "nearest" }); }
    } else if ((code === "Enter" || code === " ") && old) { ev.preventDefault(); old.click(); }
  }, true);
  window.addEventListener("mousemove", () => { const old = own.querySelector(".at"); if (old) kind(old, "at", false); });

  E.on("core:router:changed", (r) => { const h = r && r.history, one = h && h[h.length - 1]; route = String((one && one.pathname) || ""); show(); });
  const begin = () => {
    document.body.appendChild(own);
    document.body.appendChild(load);
    // (0: a controller is what the player holds)
    query("core.input", [], (i) => { const was = mouse; mouse = !i || i.lastInputMethod !== 0; if (was !== mouse) show(); });
    query("core.screenReader", [], (s) => { const was = aloud; aloud = !!(s && s.isUITextToSpeechEnabled); if (was !== aloud) show(); });
    E.trigger("core:router:requestState");
  };
  if (document.body) begin(); else document.addEventListener("DOMContentLoaded", begin);
})();
