
// HaveN Launcher, "Jump back in". Minecraft 26.71 takes no link to a world any more, but it still opens at its Play page with one. From there this
// presses the player's world with the page's own commands. Whatever Minecraft would ask about first (a world from an older version, packs that
// are missing ...) the player answers on that page: then nothing is pressed, and the worlds are there to choose from.
// The launcher writes two lines in front of this. haven_world: the world this start goes to, once, and until when that counts. haven_again: the world that
// the main menu of the HaveN Resource Pack offers; its button leads to the page with the servers, where nothing else in that menu leads.
(function () {
  var first = window.haven_world, again = window.haven_again, engine = window.engine, root = document.documentElement, number = 987660000;
  if (first && !(Date.now() < first.until)) first = null;
  if ((!first && !again) || !engine || !engine.on || !engine.trigger) return;
  // rest: nothing to do. wait: for the Play page. ask: for the world and the command
  var state = first ? 'wait' : 'rest', go = first || again, starter = null, world = null, timer = 0, path = null;
  var had = false;

  function done() { state = 'rest'; world = null; clearTimeout(timer); root.style.opacity = ''; }
  function older(a, b) {
    for (var i = 0, keys = ['major', 'minor', 'patch', 'revision']; i < 4; i++) if (Number(a[keys[i]] || 0) !== b[i]) return Number(a[keys[i]] || 0) < b[i];
    return false;
  }
  // as the page itself looks at a world before it opens it
  function asks(w) {
    var made = w.gameVersion || {};
    return w.allContentOwned === false || w.requiresCloudSync || w.cloudSyncState === 1 || w.cloudSyncState === 3 || older(made, [1, 18, 0, 0]) || (w.isExperimental && older(made, go.game));
  }
  function press() {
    if (state !== 'ask' || !starter || !world) return;
    var ready = !asks(world), id = go.id;
    done();
    if (!ready) return;
    if (starter.clearStartLocalWorldResult) starter.clearStartLocalWorldResult();
    starter.startLocalWorld(id);
  }
  function safely(what) { return function (a) { try { what(a); } catch (e) { done(); } }; }
  function ask() {
    state = 'ask';
    root.style.opacity = '';
    var id = ++number, answer = safely(function (w) { if (state === 'ask' && id === number && w && w.id) { world = w; press(); } });
    engine.on('query:subscribed/' + id, answer);
    engine.on('query:updated/' + id, answer);
    engine.trigger('query:subscribe/vanilla.menus.localWorldQuery', id, go.id);
    if (!starter) engine.trigger('facet:request', 'vanilla.worldStartup', 'vanilla.worldStartup', {});
    clearTimeout(timer);
    timer = setTimeout(done, 12000);
  }
  engine.on('facet:updated:vanilla.worldStartup', safely(function (f) { if (f && f.startLocalWorld) { starter = f; press(); } }));
  engine.on('core:router:changed', safely(function (change) {
    var list = (change.history && change.history.list) || change.history || [], last = list[list.length - 1], before = path, walked = window.haven_walked;
    path = last ? String(last.pathname) : '';
    window.haven_walked = false;
    // (was the servers' page under the one before already? Then this is the way back to it, out of Friends or Settings, and nobody pressed the world's name)
    var back = had;
    had = list.some(function (e) { return String(e.pathname) === '/play/servers'; });
    // from the main menu to the servers: that is the button with the world's name. (Who goes there through the side of our frame wants the servers)
    if (state === 'rest' && again && before !== null && path === '/play/servers' && !/^\/play(\/|$)/.test(before) && !walked && !back) { go = again; state = 'wait'; }
    if (state === 'rest') return;
    if (!/^\/play(\/|$)/.test(path)) { if (state === 'ask') done(); return; } // (the player went somewhere else)
    if (path === '/play/all') { if (state === 'wait') ask(); return; }
    if (state !== 'wait') return done();
    // (the servers' page is only the way in. What Minecraft has to say about a world it says only beside the worlds)
    root.style.opacity = '0';
    clearTimeout(timer);
    timer = setTimeout(done, 4000);
    engine.trigger('core:router:replace', '/play/all');
  }));
  engine.trigger('core:router:requestState');
})();
