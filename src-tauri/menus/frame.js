
// HaveN Launcher: the launcher's own frame round Minecraft's newer pages (Play, making a world, Inbox, Profile, Achievements ...). At the left the purple side with a slot for
// each page, beside it one light window with the page's title in its corner, and what the page shows in a dark pane. Minecraft's page itself stays as it is inside: only its bar at
// the top goes, because the side has the way back and the friends.
// haven_bar, how that bar is called in this version, is written in front of this by the launcher (menus.rs). Without it the pages keep their own frame.
(function () {
  var bar = window.haven_bar, engine = window.engine;
  if (!bar || !bar.top || !engine || !engine.on || !engine.trigger) return;
  var art = '/hbui/haven/art/', path = '', inGame = false, page = null;
  // name, picture, where it leads, and the addresses it is lit for. over: it opens over the page and not in its place
  var ROWS = [
    ['Worlds', 'sky_ship', '/play/all', /^\/(play\/all|play$|create-new-world|edit-world|start-from-template|export-world|import)/],
    ['Realms', 'portal', '/play/realms', /^\/(play\/realms|realms|edit-realm|reconcile-realm)/],
    ['Servers', 'global', '/play/servers', /^\/play\/servers/],
    null,
    ['Friends', 'friends', '/friends-drawer', /^\/(add-friend|friends-drawer)/, 'over'],
    ['Inbox', 'chat', '/inbox', /^\/(inbox|message)/],
    ['Profile', 'clover', '/profile', /^\/(profile|screenshot|showcase|manage-showcase)/],
    ['Achievements', 'book', '/achievements', /^\/achievement/],
  ];
  var FOOT = ['Settings', 'gear', '/settings', /^\/(settings|oreui-settings)/, 'over'];

  function make(kind, name, inside) {
    var e = document.createElement('div');
    e.className = name;
    (inside || []).forEach(function (c) { e.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
    return e;
  }
  function picture(name) {
    var e = make('div', 'haven-pic');
    e.style.backgroundImage = 'url(' + art + name + '.png)';
    return e;
  }
  var pressed = 0;
  function row(r) {
    var e = make('div', 'haven-go', [make('div', 'haven-slot', [picture(r[1])]), make('div', 'haven-name', [r[0]])]);
    e.addEventListener('click', function () {
      if (path === r[2] || (!r[4] && r[3].test(path)) || Date.now() - pressed < 500) return; // (pressed twice, Friends lay over itself, and Back was needed twice)
      pressed = Date.now();
      window.haven_walked = true; // (world.js: this is not the main menu's button)
      engine.trigger(r[4] ? 'core:router:push' : 'core:router:replace', r[2]);
    });
    e.haven = r;
    return e;
  }
  function build() {
    var rows = make('div', 'haven-rows'), foot = make('div', 'haven-foot', [row(FOOT)]);
    var back = make('div', 'haven-go haven-back', [make('div', 'haven-slot', [make('div', 'haven-arrow')]), make('div', 'haven-name', ['Back'])]);
    back.addEventListener('click', function () { engine.trigger('core:router:back'); });
    rows.appendChild(back);
    rows.appendChild(make('div', 'haven-shelf', ['Play']));
    ROWS.forEach(function (r) { rows.appendChild(r ? row(r) : make('div', 'haven-shelf', ['You'])); });
    var mark = make('div', 'haven-mark');
    mark.style.backgroundImage = 'url(' + art + 'h.png)';
    return make('div', 'haven-side', [mark, rows, foot, make('div', 'haven-edge')]);
  }
  // so little room (the biggest menu size, a small window) that the side keeps only its slots, as the launcher's does
  function narrow() {
    var unit = parseFloat(document.documentElement.style.fontSize) || 10;
    return window.innerWidth / unit < 100;
  }
  // every page has a side of its own: Minecraft keeps the page one came from for a while, and a single side could stay behind on that one
  function light() {
    var sides = document.getElementsByClassName('haven-side');
    for (var k = 0; k < sides.length; k++) {
      var all = sides[k].getElementsByClassName('haven-go');
      for (var i = 0; i < all.length; i++) if (all[i].haven) {
        var now = 'haven-go' + (all[i].haven[3].test(path) ? ' haven-here' : '');
        if (all[i].className !== now) all[i].className = now;
      }
      // (in a world the pages of the title lead nowhere: then there is only the way back)
      var how = 'haven-side' + (inGame ? ' haven-alone' : '');
      if (sides[k].className !== how) sides[k].className = how;
    }
    var root = document.getElementById('root'), slim = narrow();
    if (root && has(root, 'haven-slim') !== slim) root.className = slim ? 'haven-slim' : '';
  }
  function has(e, name) { return (' ' + e.className + ' ').indexOf(' ' + name + ' ') >= 0; }
  function tag(e, name) { if (e && !has(e, name)) e.className = (e.className ? e.className + ' ' : '') + name; }
  // the page that is on top: the last bar that is drawn. Its box becomes the window, what stands under the bar the pane
  function dress() {
    var tops = document.getElementsByClassName(bar.top), top = null, i;
    for (i = tops.length - 1; i >= 0 && !top; i--) if (tops[i].offsetWidth || tops[i].getBoundingClientRect().width) top = tops[i];
    if (!top) { page = null; return; }
    for (i = 0; i < tops.length; i++) {
      var box = tops[i].parentNode, ground = box.parentNode;
      tag(ground, 'haven-ground');
      tag(box, 'haven-window');
      for (var c = box.firstChild; c; c = c.nextSibling) if (c.nodeType === 1 && c !== tops[i] && !has(c, 'haven-realms')) { tag(c, 'haven-pane'); if (/^\/play/.test(path)) tabs(c); }
      title(tops[i], box);
      if (!ground.havenSide) ground.havenSide = build();
      if (ground.havenSide.parentNode !== ground) ground.appendChild(ground.havenSide);
    }
    page = top.parentNode.parentNode;
    cards(top.parentNode);
    light();
  }
  // The title stands at the left in the window's corner, as in the launcher, and not in a bar. Theirs goes, with their arrow (Back stands in the side) and their button for the
  // friends. Whatever else a page has at the right of its bar stays
  function title(top, box) {
    var signs = top.getElementsByTagName('img'), arrow = null, mates = null, i, e;
    for (i = 0; i < signs.length; i++) {
      var what = String(signs[i].src);
      if (what.indexOf('arrowBack') >= 0) arrow = signs[i];
      if (what.indexOf('navbar-friends-icon') >= 0) mates = signs[i];
    }
    if (!arrow) return;
    // (the arrow's own corner is the last part round it without a word in it; the line that holds them all is round that)
    for (e = arrow; e.parentNode !== top && !(e.parentNode.textContent || '').trim(); ) e = e.parentNode;
    var line = e.parentNode;
    tag(e, 'haven-gone');
    tag(line, 'haven-line');
    for (var up = line.parentNode; up && up !== top; up = up.parentNode) tag(up, 'haven-through'); // (so that the line's place counts from the window's own corner)
    for (; mates && mates !== top && mates.parentNode !== line; ) mates = mates.parentNode;
    if (mates && mates !== top) tag(mates, 'haven-gone');
    // (the real game draws that button in another way than with a picture: it is the part with a number of people in brackets, in every language)
    for (i = 0; i < line.childNodes.length; i++) if (line.childNodes[i] !== e && /\(\d+\)/.test(line.childNodes[i].textContent || '')) tag(line.childNodes[i], 'haven-gone');
    var theirs = e.nextSibling, words = '';
    while (theirs && !(words = (theirs.textContent || '').trim())) theirs = theirs.nextSibling;
    if (!theirs) return;
    tag(theirs, 'haven-gone');
    var ours = box.havenTitle;
    if (!ours) { ours = box.havenTitle = make('div', 'haven-title', ['']); }
    if (ours.parentNode !== top) top.appendChild(ours);
    // (the lines and the shadow of their bar)
    for (e = top.firstChild; e; e = e.nextSibling) if (e.nodeType === 1 && e !== ours && !e.contains(line)) tag(e, 'haven-gone');
    for (e = line; e !== top; e = e.parentNode) for (i = 0; i < e.parentNode.childNodes.length; i++) if (e.parentNode !== top && e.parentNode.childNodes[i] !== e) tag(e.parentNode.childNodes[i], 'haven-gone');
    for (i = 0; i < 3; i++) if (/^\/play/.test(path) && ROWS[i][3].test(path)) words = ROWS[i][0];
    if (ours.textContent !== words) ours.textContent = words;
  }
  // the tabs Worlds, Realms and Servers: the side has them. (Flat and not gone: a controller starts from them)
  function tabs(pane) {
    var one = pane.querySelector('[data-testid="play-screen-tab-bar-all"]');
    if (one) tag(one.parentNode.parentNode, 'haven-flat');
  }
  // HaveN's realms stand above the worlds while they are open. Only those the player is in: the list is Minecraft's own, and it holds no others
  var realms = [], shelf = null, asked = false;
  function open() {
    var all = [];
    for (var i = 0; i < realms.length && all.length < 2; i++) {
      var w = realms[i] && realms[i].world;
      if (w && w.isInitialized && !w.closed && !w.expired && /haven/i.test(w.realmName)) all.push(w);
    }
    return all;
  }
  function inside(w) {
    var n = 0, all = w.onlinePlayers || [];
    for (var i = 0; i < all.length; i++) if (all[i].xuid !== w.ownerXuid) n++; // (as Minecraft counts them on its own page)
    return n;
  }
  function cards(box) {
    var here = /^\/play(\/all)?\/?$/.test(path) && !inGame, list = here ? open() : [];
    if (here && !asked) { asked = true; if (!realms.length) engine.trigger('facet:request', 'vanilla.realmsListFacet', 'vanilla.realmsListFacet', {}); }
    var says = list.map(function (w) { return [w.id, w.realmName, inside(w), w.maxPlayers, w.full].join(); }).join('|');
    if (shelf && shelf.says === says && (!says || shelf.parentNode === box)) return;
    if (shelf && shelf.parentNode) shelf.parentNode.removeChild(shelf);
    shelf = make('div', 'haven-realms', list.map(card));
    shelf.says = says;
    if (says) box.insertBefore(shelf, box.getElementsByClassName('haven-pane')[0] || null);
  }
  function card(w) {
    var n = inside(w), e = make('div', 'haven-realm', [make('div', 'haven-slot', [picture('clash')]), make('div', 'haven-words', [
      make('div', 'haven-what', [String(w.realmName)]), make('div', 'haven-soft', [w.full ? 'full right now' : n ? n + ' of ' + w.maxPlayers + ' playing' : 'open now'])]),
      make('div', 'haven-play', ['Play'])]);
    e.addEventListener('click', function () { enter(w.id); });
    return e;
  }
  // Through Minecraft's own page of that realm and its own button, so all that Minecraft asks or checks there stays. Should the button not come, the player stands before it
  var entering = false;
  function enter(id) {
    if (entering) return;
    entering = true;
    engine.trigger('core:router:push', '/play/realms/' + id);
    var tries = 0, wait = setInterval(function () {
      var there = path === '/play/realms/' + id, button = there && document.querySelector('[data-testid="play-realm-button"]');
      if (button || ++tries > 25 || (tries > 5 && !there)) { clearInterval(wait); setTimeout(function () { entering = false; }, 600); }
      if (button) setTimeout(function () { if (path === '/play/realms/' + id) button.click(); }, 250);
    }, 120);
  }
  engine.on('facet:updated:vanilla.realmsListFacet', function (f) {
    realms = [];
    for (var i = 0; f && f.realms && i < f.realms.length; i++) realms.push(f.realms[i]);
    soon();
  });
  // Our letters are wider than Minecraft's, and the window is narrower than its page: a button whose word would be cut off gets smaller letters
  // (several times: the letters themselves come a little later than the page)
  var due = [];
  function fits() {
    due.forEach(clearTimeout);
    due = [120, 600, 1800].map(function (time) { return setTimeout(function () { try { fit(); } catch (e) { /* as it is */ } }, time); });
  }
  function fit() {
    if (!page) return;
    var all = page.querySelectorAll('.haven-pane [data-focusable-id]');
    for (var i = 0; i < all.length && i < 120; i++) {
      var texts = all[i].getElementsByTagName('div');
      if (all[i].getElementsByTagName('input').length) continue;
      for (var k = 0; k < texts.length && k < 30; k++) {
        var e = texts[k];
        if (e.childNodes.length !== 1 || e.firstChild.nodeType !== 3) continue;
        // (the same words in the same room: they fit already)
        if (e.havenSize && e.havenFor === e.firstChild.nodeValue + e.clientWidth) continue;
        if (e.havenSize) { e.style.fontSize = ''; e.havenSize = 0; }
        if (e.clientWidth < 10 || e.scrollWidth <= e.clientWidth + 1) continue;
        var size = parseFloat(getComputedStyle(e).fontSize);
        if (e.clientHeight > 2.2 * size) continue; // (several lines: that is a text and no button's word)
        e.havenSize = Math.max(0.68, e.clientWidth / e.scrollWidth) * size * 0.98;
        e.style.fontSize = e.havenSize + 'px';
        e.havenFor = e.firstChild.nodeValue + e.clientWidth;
      }
    }
  }
  function soon() {
    try { dress(); } catch (e) { /* Minecraft's own look stays */ }
    fits();
  }
  engine.on('core:router:changed', function (change) {
    var list = (change.history && change.history.list) || change.history || [], last = list[list.length - 1];
    path = last ? String(last.pathname) : '';
    soon();
  });
  engine.on('facet:updated:vanilla.inGame', function (f) { inGame = !!(f && f.isInGame); light(); });
  new MutationObserver(soon).observe(document.getElementById('root') || document.body, { childList: true, subtree: true });
  window.addEventListener('resize', soon);
  // should a page ever stand there without its side (Minecraft draws it anew, or says nothing about a change): without it nobody finds the way back
  setInterval(function () {
    var tops = document.getElementsByClassName(bar.top);
    for (var i = 0; i < tops.length; i++) {
      var ground = tops[i].parentNode && tops[i].parentNode.parentNode;
      if (ground && (!ground.havenSide || ground.havenSide.parentNode !== ground || !has(tops[i].parentNode, 'haven-window'))) return soon();
    }
  }, 500);
  engine.trigger('core:router:requestState');
})();
