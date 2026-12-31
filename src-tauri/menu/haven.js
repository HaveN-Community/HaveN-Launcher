// HaveN's part of Minecraft's own menu page. The launcher lays it in when it starts the game (src/menu.rs). It does two things: it opens
// the world the player picked in the launcher's menu, with the same calls Minecraft's own Play button makes, and it tells the launcher
// when the player is back in the menu. It reads and writes nothing else.
(function () {
  "use strict";
  var E = window.engine;
  if (!E || window.HaveN) return;
  var AT = "/hbui/haven/", MANY = 4000, WORDS = 60, NOTHING = /^\/(idle-route|gameplay|core|pre-start)?(\/|$)/;
  var told = "", paged = 0, talked = null, seen = {}, last = {}, started = null, tries = 0, inGame = false, wasIn = false, route = "", at = 1 + Math.floor(Math.random() * MANY);

  /** a small file of the launcher's is read, once; the page can't write, and the launcher sees which one was read */
  function read(name, then) {
    var s = document.createElement("script");
    var late, done = function () { clearTimeout(late); s.onload = s.onerror = null; if (s.parentNode) s.parentNode.removeChild(s); if (then) then(); then = null; };
    s.src = AT + name + ".js";
    s.onload = s.onerror = done;
    // (should the game never tell when it has read one)
    late = setTimeout(done, 1500);
    document.head.appendChild(s);
  }
  function say(word) {
    seen[word] = ((seen[word] || Math.floor(Math.random() * WORDS)) % WORDS) + 1;
    read("say-" + word + "-" + seen[word]);
  }
  /** Minecraft's own switches, by their names in its menu */
  function ask(name, then) {
    E.on("facet:updated:" + name, function (now) { last[name] = now; if (then) then(now); });
    E.trigger("facet:request", name, name, {});
  }
  var again = function (name) { E.trigger("facet:request", name, name, {}); };
  var go = function (where) { E.trigger("core:router:push", where); };

  function failed(where) { started = null; say("no"); if (where) go(where); }
  function tryIt() {
    var w = started;
    if (!w || inGame) return;
    tries += 1;
    // (a page of the menu: when the player goes back from it, they are in our menu again)
    if (w.page) { say("yes"); started = null; paged = 1; return go(w.page); }
    if (w.realm) { say("yes"); started = null; return go("/realms-join-from-backend-transient/" + w.realm + "/0"); }
    if (w.friend) {
      var list = (last["vanilla.friendworldlist"] || {}).friendWorlds || [], join = last["vanilla.networkWorldJoiner"], found = null;
      for (var k = 0; k < list.length; k++) if (list[k] && list[k].ownerName === w.friend) found = list[k];
      if (found && join && join.joinFriendServer) { say("yes"); started = null; return join.joinFriendServer(found.id); }
      if (tries > 30) return failed("/play/all");
      if (tries % 6 === 1) { again("vanilla.friendworldlist"); again("vanilla.networkWorldJoiner"); }
      return setTimeout(tryIt, 500);
    }
    var s = last["vanilla.worldStartup"];
    if (!s || !s.startLocalWorld) {
      if (tries > 30) return failed("/play/all");
      again("vanilla.worldStartup");
      return setTimeout(tryIt, 500);
    }
    if (s.clearStartLocalWorldResult) s.clearStartLocalWorldResult();
    s.startLocalWorld(w.world);
    setTimeout(function () {
      if (started !== w || inGame) return;
      var r = (last["vanilla.worldStartup"] || {}).startLocalWorldResult;
      // (0: fine. 1 and 3: its list or its server is not ready yet. Everything else is for the player to read in Minecraft's own menu)
      if (r === undefined || r === null || r === 0) { started = null; return say("yes"); }
      if ((r === 1 || r === 3) && tries < 20) return tryIt();
      failed("/play/all");
    }, 700);
  }

  window.HaveN = {
    /** the launcher's menu over the game again (pages.js) */
    menu: function () { veil(); say("open"); },
    /** what the launcher wants: {n: its number, at: when, world | realm | friend | page} */
    told: function (m) {
      if (!m || !m.n || m.n === seen.told || Math.abs(Date.now() - m.at) > 120000) return;
      seen.told = m.n;
      started = m; tries = 0;
      say("heard");
      tryIt();
    },
    /** the chat's last lines: {rev, on, me: may they write, list: [who, text, "staff" or not]}. They are put in as text and never as page */
    chat: function (c) { if (c && c.rev !== talked) { talked = c.rev; talk(c); } },
  };

  /** three times a second while the menu waits, less often after ten minutes, never in a world */
  var since = Date.now();
  function listen() {
    if (inGame) return setTimeout(listen, 3000);
    at = (at % MANY) + 1;
    read("n-" + at, function () { setTimeout(listen, Date.now() - since < 600000 ? 300 : 1000); });
  }

  /** on Minecraft's first page: our picture behind it, and the way back into HaveN's menu */
  function el(id, kind, inside) { var d = document.createElement("div"); if (id) d.id = id; if (kind) d.className = kind; (inside || []).forEach(function (x) { d.appendChild(x); }); return d; }
  var scene = el("haven-scene", "", ["view", "dim", "top", "low", "logo"].map(function (n) { return el("", n, n === "top" || n === "low" ? [el("", "haven-line")] : []); })), back = el("", "haven-button"), word = el("", "haven-word");
  back.appendChild(document.createTextNode("HaveN menu"));
  word.appendChild(document.createTextNode("your worlds, realms and friends"));
  back.addEventListener("click", function () { veil(); say("open"); });
  var foot = el("haven-foot", "", [back, word]), veiled = null;
  var said = el("", "rows"), write = el("", "haven-button", [document.createTextNode("Write")]), side = el("haven-chat", "", [el("", "head", [document.createTextNode("chat")]), said, write]);
  write.addEventListener("click", function () { veil(); say("chat"); });
  /** one line of the chat: name and words in two colours (cohinline: the game's page engine sets them in one line of text) */
  function span(kind, text) { var s = document.createElement("span"); s.className = kind; s.appendChild(document.createTextNode(text)); return s; }
  function row_(parts) { var p = document.createElement("p"); p.className = "line"; p.setAttribute("cohinline", ""); parts.forEach(function (x) { p.appendChild(x); }); return p; }
  function talk(c) {
    while (said.firstChild) said.removeChild(said.firstChild);
    (c.list || []).forEach(function (m) { said.appendChild(row_([span(m[2] === "staff" ? "who staff" : "who", m[0] + ":"), span("text", " " + m[1])])); });
    if (!said.firstChild) said.appendChild(row_([span("text", "nobody wrote anything yet. say hi!")]));
    side.className = c.on ? "on" : "";
    document.body.classList[c.on ? "add" : "remove"]("haven-talk");
    soon();
  }
  /** only whole lines: the oldest one that would be cut at the top stays away */
  var fits = null;
  function whole() {
    var all = said.children, i, top;
    for (i = 0; i < all.length; i++) all[i].style.display = "";
    top = said.getBoundingClientRect().top;
    if (!said.getBoundingClientRect().height) return;
    for (i = 0; i < all.length - 1 && all[i].getBoundingClientRect().top < top; i++) all[i].className = "line cut";
    for (i = 0; i < all.length; i++) if (all[i].className === "line cut") { all[i].style.display = "none"; all[i].className = "line"; }
  }
  /** (the page has to be laid out before its lines can be measured) */
  function soon() { clearTimeout(fits); fits = setTimeout(whole, 60); }
  window.addEventListener("resize", function () { soon(); });
  function sign() {
    if (!document.body) return;
    soon();
    if (!scene.parentNode) { document.body.insertBefore(scene, document.body.firstChild); document.body.appendChild(foot); document.body.appendChild(side); }
    var put = function (name, yes) { document.body.classList[yes ? "add" : "remove"](name); };
    // (on some of the game's addresses this page draws nothing, or something small: then one of the game's older screens or the world is
    // seen through it, and nothing of ours may lie over that)
    var ours = !!route && !NOTHING.test(route), first = route === "/main-menu";
    put("haven-out", !inGame && (!!veiled || ours));
    put("haven-main", !inGame && (!!veiled || first));
    put("haven-page", !veiled && ours && !first);
    put("haven-set", !veiled && route.indexOf("/oreui-settings") === 0);
    var tabs = /^\/play\/\w+$/.test(route);
    put("haven-play", !veiled && tabs);
    put("haven-else", !veiled && !tabs && ours && !/^\/(main-menu|oreui-settings)/.test(route));
    var now = !ours ? "none" : first ? "first" : tabs ? "play" : /^\/(create-new|edit)-world/.test(route) ? "world" : /^\/oreui-settings/.test(route) ? "set" : "else";
    if (now !== told) { told = now; say("p-" + now); }
  }
  /** out of a world: at once our picture, so that nothing else is seen until the launcher's menu stands over it */
  function veil() {
    clearTimeout(veiled);
    veiled = setTimeout(function () { veiled = null; document.body.classList.remove("haven-veil"); sign(); }, 2500);
    document.body.classList.add("haven-veil");
    sign();
  }

  ask("vanilla.inGame", function (g) {
    inGame = !!(g && g.isInGame);
    if (inGame) { paged = 0; if (!wasIn) say("in"); wasIn = true; started = null; }
    else if (wasIn) { wasIn = false; since = Date.now(); veil(); say("back"); }
    sign();
  });
  ask("vanilla.worldStartup");
  ask("vanilla.networkWorldJoiner");
  ask("vanilla.friendworldlist");
  E.on("core:router:changed", function (r) {
    var h = r && r.history, one = h && h[h.length - 1];
    route = String((one && one.pathname) || "");
    if (paged && route !== "/main-menu") paged = 2;
    else if (paged === 2) { paged = 0; veil(); say("open"); }
    sign();
  });

  function ready() {
    say("here");
    sign();
    listen();
    // (only a menu that can open worlds counts as ready)
    var round = 0, look = setInterval(function () {
      var s = last["vanilla.worldStartup"];
      round += 1;
      if (inGame) return clearInterval(look);
      if (s && s.startLocalWorld) { clearInterval(look); say("ready"); } else if (round % 5 === 0) again("vanilla.worldStartup");
      if (round > 300) clearInterval(look);
    }, 200);
  }
  if (document.body) ready(); else document.addEventListener("DOMContentLoaded", ready);
})();
