// Every page in every state at many sizes, looked at by a program: for whoever works on the launcher.
// In the folder of the launcher: python3 -m http.server 8475, then open http://localhost:8475/docs/make/sweep.html (the made-up player of ui/ask.js answers).
// It tells: errors of the scripts, words that are cut off, things outside the window, pictures that are missing, buttons without a name, and words no player should read.
const SIZES = [[900, 560], [1000, 620], [1180, 740], [1440, 860], [1920, 1080]];
const STATES = ["", "new", "none", "new none", "empty", "playing", "broken", "fresh", "update", "update ready", "before", "ran", "crash", "slow", "owner", "holds", "talk", "gone", "noface", "creator", "linked", "unsure", "hurt", "other", "onlyother"];
const nap = (ms) => new Promise((done) => setTimeout(done, ms));
const short = (e) => `${e.tagName.toLowerCase()}${e.id ? "#" + e.id : ""}${typeof e.className === "string" && e.className ? "." + e.className.trim().split(/\s+/).join(".") : ""}`;
function look(w, where, told) {
  // (what slides or fades in is looked at where it ends. A window nobody sees never gets there by itself)
  for (const a of w.document.getAnimations()) try { a.finish(); } catch { a.cancel(); }
  const d = w.document, say = (what, e) => { const line = `${what} | ${short(e)} | ${(e.textContent || e.getAttribute("src") || "").trim().slice(0, 60)}`; if (!told.has(line)) told.set(line, where); };
  // (what can be seen of it: a list that scrolls hides the rest)
  const shown = (e) => {
    const r = e.getBoundingClientRect(), box = { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    for (let p = e.parentElement; p && p !== d.body; p = p.parentElement) {
      if (w.getComputedStyle(p).overflowY === "visible" && w.getComputedStyle(p).overflowX === "visible") continue;
      const q = p.getBoundingClientRect();
      box.left = Math.max(box.left, q.left); box.top = Math.max(box.top, q.top); box.right = Math.min(box.right, q.right); box.bottom = Math.min(box.bottom, q.bottom);
    }
    return box;
  };
  const scrolls = (e) => { for (let p = e.parentElement; p; p = p.parentElement) if (/auto|scroll/.test(w.getComputedStyle(p).overflowY) && p.scrollHeight > p.clientHeight + 1) return true; return false; };
  const seen = (e) => { const s = w.getComputedStyle(e), r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && +s.opacity > 0.05; };
  for (const e of d.querySelectorAll("body *")) {
    if (!seen(e)) continue;
    const s = w.getComputedStyle(e), r = e.getBoundingClientRect(), own = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
    if (own && /\b(undefined|NaN|null|Infinity)\b|\[object/.test(e.textContent)) say("a word no player should read", e);
    // (a name that ends with three dots says so itself: that is meant. Only names and values may)
    if (own && s.overflowX !== "visible" && e.scrollWidth > e.clientWidth + 1 && s.textOverflow !== "ellipsis" && s.overflowX !== "auto" && s.overflowX !== "scroll") say("cut off", e);
    // (words that reach over the right edge of their panel: nobody can scroll there. "connected" on the page of Discord, 1 January 2027)
    if (own) for (let p = e.parentElement; p && p !== d.body; p = p.parentElement) {
      const o = w.getComputedStyle(p).overflowX;
      if (o === "visible") continue;
      if (r.right > p.getBoundingClientRect().left + p.clientLeft + p.clientWidth + 2 && !e.closest(".tip,.others,.toc")) say("over the edge of its panel", e);
      break;
    }
    if (own && s.textOverflow === "ellipsis" && e.scrollWidth > e.clientWidth + 1 && !e.closest(".name,[class*=name]") && !/A Very|long name|A Player With/i.test(e.textContent)) say("shortened", e);
    if (e.matches("button,input,a") && !e.closest(".fill,.toc,nav") && !scrolls(e) && (r.right > w.innerWidth + 1 || r.bottom > w.innerHeight + 1 || r.left < -1 || r.top < -1)) say("outside the window", e);
    if (e.matches("button") && !(e.textContent.trim() || e.getAttribute("aria-label") || e.title)) say("a button without a name", e);
    if (e.matches("input,textarea") && !(e.getAttribute("aria-label") || e.closest("label") || e.placeholder)) say("a field without a name", e);
    if (e.matches("img") && e.complete && !e.naturalWidth && e.getAttribute("src")) say("a missing picture", e);
    if (e.matches("button") && !e.closest(".fill,.toc") && r.width && r.height < 18) say("a very small button", e);
  }
  // (the pages at the left and what stands under them share one height: what does not fit would lie on the card under it)
  // (its last row counts, and not how far it could be scrolled: the green plate that slides to the next page would count too)
  const tabs = d.querySelector("#tabs"), much = tabs?.lastElementChild ? Math.round(tabs.lastElementChild.getBoundingClientRect().bottom - tabs.getBoundingClientRect().bottom) : 0;
  if (tabs && seen(tabs) && much > 1) say(`the side bar is ${much} too high`, tabs);
  // (two buttons may not lie on each other, except where one of them is meant to lie on top)
  const all = [...d.querySelectorAll("main button,main input")].filter((e) => seen(e) && !e.closest(".fill,.toc,.hint-box,.others,label")).map((e) => [e, shown(e)]);
  for (let a = 0; a < all.length; a++) for (let b = a + 1; b < all.length; b++) {
    const [x, p] = all[a], [y, q] = all[b], over = Math.min(p.right, q.right) - Math.max(p.left, q.left), down = Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top);
    if (over > 7 && down > 7 && !x.contains(y) && !y.contains(x)) say(`lies on ${short(y)}`, x);
  }
}
/** what a page remembers, for one window alone: so several can be looked at at the same time. */
function memory(extra) {
  const all = { ...extra }, own = { getItem: (k) => all[k] ?? null, setItem: (k, v) => void (all[k] = String(v)), removeItem: (k) => void delete all[k], clear: () => Object.keys(all).forEach((k) => delete all[k]) };
  return new Proxy(all, { get: (t, k) => (k in own ? own[k] : t[k]), set: (t, k, v) => ((t[k] = String(v)), true) });
}
/** one window of this size, with the page in this state. run: what it is asked, in its own words (top-level names of a plain script are not on its window) */
async function open_([wide, high], state, told, extra = {}) {
  const f = Object.assign(document.createElement("iframe"), { width: wide, height: high, style: "position:fixed;left:0;top:0;border:0;opacity:.01;pointer-events:none" }), at = `${wide}x${high} #${state}`;
  document.body.append(f);
  // (written into the empty window instead of opened in it: only so its memory is there before the first script)
  const html = await (await fetch("../../ui/index.html")).text(), w = f.contentWindow;
  w.document.open();
  Object.defineProperty(w, "localStorage", { value: memory(extra) });
  w.history.replaceState(null, "", `/ui/index.html?s=${Math.random()}#${state}`);
  const loaded = new Promise((done) => { f.onload = done; }), wrong = (e) => { const line = `SCRIPT ERROR ${String(e.reason?.stack ?? e.reason ?? e.error?.stack ?? e.message ?? e).slice(0, 300)}`; if (!told.has(line)) told.set(line, `${at} ${w.where ?? ""}`); };
  w.addEventListener("error", wrong); w.addEventListener("unhandledrejection", wrong);
  w.document.write(html);
  w.document.close();
  await Promise.race([loaded, nap(4000)]);
  for (let k = 0; k < 40 && !w.document.querySelector(".deck,.win"); k++) await nap(50);
  await nap(700);
  return { f, w, at, run: (code) => w.eval(code) };
}
/** one window: all its pages, all parts of its settings, all tabs of the realms */
async function one(size, state, told, extra = {}) {
  const { f, w, at, run } = await open_(size, state, told, extra);
  const there = async (code, name) => { w.where = name; try { run(code); } catch (e) { told.set(`SCRIPT ERROR at ${name}: ${e}`, at); return; } await nap(30); look(w, `${at} ${name}`, told); };
  let count = 0;
  look(w, `${at} first`, told);
  for (const id of run("Object.keys(draw)")) { if (id === "realm") continue; await there(`show(${JSON.stringify(id)})`, id); count += 1; }
  for (const tab of run("Object.keys(realms)")) { await there(`state.tab=${JSON.stringify(tab)};show("realm")`, `realm ${tab}`); await nap(430); look(w, `${at} realm ${tab}`, told); count += 1; }
  for (const id of run("PARTS.map((p)=>p[0])")) { await there(`state.find="";state.part=${JSON.stringify(id)};show("settings")`, `settings ${id}`); count += 1; }
  await there(`state.find="";state.part="check-up";show("settings");checkAll()`, "check-up looking"); await nap(1900); look(w, `${at} check-up`, told); count += 1;
  await there(`show("versions")`, "versions looking"); await nap(700); look(w, `${at} versions`, told); count += 1;
  await there(`state.dtab="me";show("discord")`, "discord, my activity"); await there(`state.picking=true;show("discord",true)`, "discord, pick a picture"); await there(`state.picking=false;state.dtab="server";state.bests=true;show("discord")`, "discord, best players"); await nap(900); look(w, `${at} discord`, told); await there(`state.bests=false`, "discord away"); count += 3;
  await there(`show("settings");sift("vibrant")`, "search"); await there(`sift("xyzxyz")`, "search for nothing"); await there(`state.find=""`, "search away");
  for (const id of run("state.text.guide.topics.map((t)=>t.id)")) { await there(`state.topic=${JSON.stringify(id)};state.leaf=0;show("learn")`, `learn ${id}`); count += 1; }
  await there(`show("home");state.note="Minecraft closed by itself. That happens now and then: just start it again.";show("home",true)`, "home with a note");
  await there(`state.note="";state.busy=true;state.load=42;state.got="0.4 of 0.9 GB";state.left="about 12 minutes";show("home",true)`, "home that loads");
  await there(`state.busy=false;state.load=null;state.mine.talk=true;show("home")`, "with the chat"); await there(`show("settings")`, "settings with the chat"); await there(`state.mine.dev=true;show("home")`, "developer");
  f.remove();
  return count + 9;
}
async function sweep(sizes = SIZES, states = STATES) {
  const told = new Map(), since = performance.now();
  let pages = 0;
  const left = sizes.flatMap((size) => states.map((state) => [size, state]));
  const go = async () => { for (let next; (next = left.shift()); ) { const n = await one(...next, told).catch((e) => (told.set(`THE CHECK ITSELF FAILED ${e}`, next.join(" #")), 0)); pages += n; } };
  await Promise.all(Array.from({ length: 6 }, go));
  return { pages, seconds: Math.round((performance.now() - since) / 1000), wrong: [...told].map(([what, where]) => `${what}   <- ${where}`) };
}
/** The left side alone: in every look of it, wide and slim, with every card that can stand there, at every height a window can have */
async function sides(heights = [560, 590, 620, 658, 680, 700, 740, 800, 900]) {
  const told = new Map();
  let count = 0;
  const { f, run, w } = await open_([1205, 560], "", told);
  const cards = { nothing: "", game: "state.game=true;state.to='a world with a really long name here';", busy: "state.busy=true;state.load=42;state.left='about 12 minutes';", update: "state.update={version:'0.9.1',load:55,ready:false};" };
  for (const high of heights) {
    f.height = high;
    for (const style of run("Object.keys(STYLES)")) for (const side of ["wide", "slim"]) for (const [name, card] of Object.entries(cards)) {
      run(`Object.assign(state,{game:false,busy:false,load:null,update:null,to:null});state.mine.style=${JSON.stringify(style)};state.mine.side="${side}";dress();${card}show("packs")`);
      await nap(40);
      look(w, `${high} high, ${style} ${side}, ${name}`, told);
      count += 1;
    }
  }
  f.remove();
  return { count, wrong: [...told].map(([what, where]) => `${what}   <- ${where}`).filter((l) => /side bar|ERROR/.test(l)) };
}
/** Every button of every page, pressed once, and each time from the same page anew: does any of them break something? The made-up player answers, so nothing happens outside.
 *  answers: "fail" or "null", so every question goes wrong, or is answered with nothing */
async function press(states = ["", "new", "empty", "playing", "owner", "talk", "other", "creator"], answers = "", size = [1180, 740]) {
  const told = new Map(), since = performance.now(), left = [...states];
  let pressed = 0;
  const go = async () => {
    for (let state; (state = left.shift()) !== undefined; ) {
      const { f, w, at, run } = await open_(size, state, told), d = w.document;
      // (a window nobody looks at may not copy. Half of the time it "works", half of the time it is refused)
      let turn = 0;
      // (an answer takes a moment, as the real ones do: whoever asks again and again without end shows, and does not stop the window)
      w.asked = {};
      if (answers) run(`for (const k of Object.keys(sample.answers)) sample.answers[k] = async () => { asked[k] = (asked[k] ?? 0) + 1; await new Promise((done) => setTimeout(done)); ${answers === "null" ? "return null;" : `throw "This went wrong on purpose.";`} }`);
      Object.defineProperty(w.navigator, "clipboard", { value: { writeText: async () => { if (turn++ % 2) throw new Error("refused on purpose"); } } });
      const pages = [...run("Object.keys(draw)").filter((id) => id !== "realm").map((id) => [`show(${JSON.stringify(id)})`, id]), ...run("Object.keys(realms)").map((tab) => [`state.tab=${JSON.stringify(tab)};show("realm")`, `realm ${tab}`]), ...run("PARTS.map((p)=>p[0])").map((id) => [`state.find="";state.part=${JSON.stringify(id)};show("settings")`, `settings ${id}`])];
      const calm = "Object.assign(state,{busy:false,load:null,note:''});", key = (b) => `${short(b)}|${b.textContent.trim().slice(0, 40)}|${[...b.attributes].filter((a) => a.name.startsWith("data-")).map((a) => a.name + "=" + a.value).join()}`;
      for (const [code, name] of pages) {
        const done = new Set();
        for (let k = 0; k < 90; k++) {
          w.where = name;
          run(calm + code);
          await nap(k ? 12 : 400);
          const b = [...d.querySelectorAll("main button:not(:disabled),.talk button:not(:disabled)")].find((x) => !done.has(key(x)));
          if (!b) break;
          done.add(key(b));
          w.where = `${name}: ${key(b)}`;
          b.click();
          pressed += 1;
          await nap(12);
          for (const [what, n] of Object.entries(w.asked)) if (n > 40) told.set(`ASKS WITHOUT END: ${what} ${w.where}`, at);
          w.asked = {};
          if (/this page is broken/i.test(d.querySelector("main h1")?.textContent ?? "")) told.set(`BROKE THE PAGE ${w.where}`, at);
          if (!d.querySelector(".deck,.win,.loads")) told.set(`NOTHING IS THERE ANY MORE ${w.where}`, at);
        }
      }
      await nap(1500);
      f.remove();
    }
  };
  await Promise.all(Array.from({ length: 6 }, go));
  return { pressed, seconds: Math.round((performance.now() - since) / 1000), wrong: [...told].map(([what, where]) => `${what}   <- ${where}`) };
}
