// HaveN Launcher. In Minecraft 26.71 the button "Settings" opens a page that no resource pack can change. The settings a pack can change
// are one press further, behind "Global Resources". This goes there by itself, and back again past that page.
// Whatever it does not know, or what takes too long: Minecraft's own page shows, as if this file was not there.
(function () {
  var engine = window.engine, root = document.documentElement, number = 987650000;
  if (!engine || !engine.on || !engine.trigger) return;
  // rest: nothing to do. asking: for the button. sent: it was pressed. late: that takes long, so the game's page shows. there: our settings are open. leaving: past the page
  var state = 'rest', timer = 0, path = '', from = '', away = '';

  function cover(on) { root.className = on ? 'haven-wait' : ''; }
  function rest() { state = 'rest'; clearTimeout(timer); cover(false); }
  function later(what, time) { clearTimeout(timer); timer = setTimeout(what, time); }
  function here(p) { return /^\/oreui-settings(\/accessibility)?$/.test(p); }
  // (the addresses the game itself uses for the settings a pack can change)
  function ours(p) { return p === away || /^\/settings(\/|$)/.test(p); }
  function open(action) {
    var all = window.__commands__, group = all && all.vanilla_menus_invoke_action_settings, one = group && group.invokeAction;
    if (!one || !one.callable) return rest();
    state = 'sent'; away = '';
    one.callable(action);
    later(function () { state = 'late'; cover(false); }, 2500);
  }
  // the page's own way to ask for the buttons of a part. Before it has answered, the game takes no press
  function ask() {
    var id = ++number, done = false;
    function answer(group) {
      var first = group && group.settings && group.settings[0];
      if (done || state !== 'asking' || !first || String(first.id).indexOf('json-navigation-') !== 0) return;
      done = true;
      engine.trigger('query:unsubscribe', id);
      open(first.id);
    }
    engine.on('query:subscribed/' + id, answer);
    engine.on('query:updated/' + id, answer);
    engine.trigger('query:subscribe/vanilla.menus.settingsGroupQuery', id, 'global_resources-jsonui');
  }
  engine.on('core:router:changed', function (change) {
    try {
      var list = (change.history && change.history.list) || change.history || [], last = list[list.length - 1], before = path;
      path = last ? String(last.pathname) : '';
      if (path === before) return;
      if (!here(path)) {
        // Our settings came. This page lies under them, and is laid open again as soon as they cover it: somebody who is thrown out of a world
        // while they are open goes on in this same document, and would see nothing
        if ((state === 'sent' && path !== from && !away) || ((state === 'sent' || state === 'late' || state === 'there') && ours(path))) {
          if (state !== 'there') later(function () { cover(false); }, 500);
          state = 'there'; away = path;
        } else if (state !== 'there' || !list.some(function (e) { return ours(String(e.pathname)); })) rest(); // (a page over our settings: they are still there)
        return;
      }
      if (state === 'there') {
        state = 'leaving'; cover(true);
        engine.trigger('core:router:back');
        later(rest, 1500);
      } else if (state === 'rest' && !/^\/(oreui-)?settings(\/|$)/.test(before)) {
        // (only for somebody who comes from outside: who looks through the game's own page is left alone)
        state = 'asking'; from = before; cover(true); ask();
        later(function () { if (state === 'asking') rest(); }, 2500);
      }
    } catch (e) { rest(); }
  });
  engine.trigger('core:router:requestState');
})();
