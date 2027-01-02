// The check-up: one button, and the launcher looks at everything Minecraft needs, one after the other (checkup.rs). What is wrong is said in plain words, with the one
// button that puts it right. And what somebody opened in Finder goes from there into the game.
const CHECKS = [["mac", "chip", "your mac"], ["engine", "cog", "the engine"], ["game", "cube", "minecraft"], ["sign", "person", "your sign-in"], ["net", "lens", "your internet"], ["options", "list", "minecraft's settings"], ["worlds", "castle", "your worlds"], ["packs", "brush", "shader pack"], ["last", "chart", "your last games"]];
const redrawCheck = () => { if (state.page === "settings" && state.part === "check-up" && !state.find) show("settings", true); };

/** all of them, or one again after it was put right. Two at once: the one that needs seconds (the internet) is not waited for */
async function checkAll(only = null) {
  if (state.game) return;
  const now = state.health;
  // (the others are still being looked at: then it goes to the end of the line)
  if (now?.running) { if (only) { delete now.told[only]; now.left.push(only); redrawCheck(); } return; }
  const left = only ? [only] : CHECKS.map(([id]) => id), mine = (state.health = { told: only ? now?.told ?? {} : {}, left, running: true });
  for (const id of left) delete mine.told[id];
  redrawCheck();
  const go = async () => {
    for (let id; (id = left.shift()); ) {
      const told = (await ask("check", { what: id }).catch((e) => ({ fine: false, says: String(e), fix: null }))) ?? { fine: false, says: "I got no answer. Please try again.", fix: null };
      if (!left.includes(id)) mine.told[id] = told;
      redrawCheck();
    }
  };
  await Promise.all([go(), go()]);
  mine.running = false;
  redrawCheck();
}
function checkPart() {
  const h = state.health;
  if (!h) return empty(":heart", "Does everything work?", "I look at your Mac, Minecraft, your sign-in, your worlds and more. Then I tell you what is wrong, and repair it if I can.", btn("green", "Check everything", 'data-act="checkall"'));
  const bad = Object.values(h.told).filter((t) => !t.fine).length, all = Object.keys(h.told).length;
  const row = ([id, art, name]) => {
    const t = h.told[id], end = !t ? (h.running ? squares() : "") : t.fine ? sign("yes", "#86d858") : t.fix ? btn("green", t.fix[0], `data-fix="${safe(t.fix[1])}" data-of="${id}"`) : sign("no", "#f0605a");
    return `<div class="row tall ${t && !t.fine ? "bad" : ""}">${icon(art)}<span class="what"><b>${name}</b><span class="soft">${t ? words(t.says) : "looking..."}</span></span><span class="end acts">${end}</span></div>`;
  };
  const says = h.running ? `looking at everything... ${all} of ${CHECKS.length}` : bad ? `${bad} ${bad === 1 ? "thing needs" : "things need"} you` : "everything is fine";
  return `<div class="row top" role="status"><span class="${h.running ? "" : bad ? "low" : "high"}">${says}</span></div>${CHECKS.map(row).join("")}
    <div class="row">${btn("blue", "Check again", `data-act="checkall" ${h.running ? "disabled" : ""}`)}<span class="end acts">${btn("gold", "Problem report", 'data-act="report"')}</span></div>`;
}
/** the button beside what is wrong. What it repairs is looked at once more */
async function onFix(b) {
  const fix = b.dataset.fix, of = b.dataset.of;
  if (fix.startsWith("open:")) return ask("open", { what: fix.slice(5) }).catch((e) => tell(String(e)));
  if (fix === "home" || fix === "worlds") return show(fix);
  if (fix === "shaders") { state.part = "vibrant"; return show("settings", true); }
  if (fix === "room") return ACTS.room();
  if (fix === "memory") return ACTS.memory();
  if (fix === "safe") return ACTS.safe();
  if (state.busy) return tell("One moment, I'm still busy with the last thing.");
  if (fix === "mend") await mend();
  else if (fix === "sign") await signIn();
  else if (fix === "get engine") { show("home"); await long("get_engine"); }
  else {
    b.disabled = true;
    b.textContent = "one moment...";
    if (await long("check_fix", { what: fix })) tell("Done. I look at it once more.");
  }
  return checkAll(of);
}

/** worlds and packs that were double-clicked in Finder, or dropped on the launcher's picture in the Dock. While the game runs, or something else does, they wait on the other side
 *  (the page may be gone by then, and the next one asks again) */
let taking = Promise.resolve(), later, waiting = 0;
const takeHanded = () => (taking = taking.then(async () => {
  const there = !!state.me?.game && !state.busy, { files, open, busy } = await ask("handed", { take: there });
  clearTimeout(later);
  if (files.length && (open || busy || !there)) {
    if (waiting !== files.length) tell(open ? "I bring it in when Minecraft is closed." : "I bring it in when I am done with the rest.");
    waiting = files.length;
    later = setTimeout(takeHanded, 8000);
    return;
  }
  waiting = 0;
  for (const file of files) {
    tell("Bringing it into Minecraft...");
    await bring(file);
  }
}).catch((e) => void tell(String(e))));

/** how long one played: "45 min", "1 h 20 min" */
const time_ = (s) => { const m = Math.round(s / 60), h = Math.floor(m / 60); return h ? `${h} h${m % 60 ? ` ${m % 60} min` : ""}` : `${m} min`; };
function playedLine() {
  const p = state.ran?.played;
  return !p || p.week < 60 ? "" : p.today >= 60 ? `you played ${time_(p.today)} today${p.week > p.today + 60 ? `, ${time_(p.week)} in seven days` : ""}` : `you played ${time_(p.week)} in seven days`;
}
