// The page "Find packs": texture packs from Modrinth, a free page for them (browse.rs). One click gets a pack, makes it over for Bedrock and switches it on, the
// same way as a file that somebody drops (more.js bring). state.seek: what is asked for, what came, and the pack that is on its way.

const seek_ = () => (state.seek ??= { what: "", list: null, more: false, busy: false, wrong: null, gets: null });
async function lookFor(what = seek_().what, on = false) {
  const s = seek_();
  Object.assign(s, { what, busy: true, wrong: null, ...(on ? {} : { list: null }) });
  const turn = (s.turn = (s.turn ?? 0) + 1);
  found_();
  const from = on ? s.list.length : 0, came = await ask("browse", { what, from }).catch((e) => ({ wrong: String(e) }));
  if (turn !== s.turn) return; // (something else was typed meanwhile)
  s.busy = false;
  if (came.wrong) s.wrong = came.wrong;
  else Object.assign(s, { list: [...(on ? s.list : []), ...came.filter((p) => !on || !s.list.some((x) => x.id === p.id))], more: came.length === 20 });
  found_();
}
/** only the list is drawn anew: whoever types keeps their place */
function found_() {
  const box = document.getElementById("found");
  if (state.page === "find" && box) box.innerHTML = packs_(); 
}
const many = (n) => (n >= 1e6 ? `${(n / 1e6).toFixed(1)} million` : n >= 1e3 ? `${Math.round(n / 1e3)} thousand` : String(n ?? 0));
function packs_() {
  const s = seek_(), in_ = (p) => state.packs?.packs.some((x) => x.java && x.name.toLowerCase() === p.name.toLowerCase());
  if (s.wrong) return empty("ping", "I can't see the packs", s.wrong, btn("blue", "Try again", 'data-act="seekagain"'), "half");
  if (!s.list) return looking("Looking for packs...");
  if (!s.list.length) return empty("packs", "Nothing found", "Try another word, like stone, sword or sky.", "", "half");
  const row = (p) => {
    const gets = s.gets?.id === p.id, end = gets ? `<span class="value">${s.gets.percent}%</span>` : in_(p) ? `<span class="soft">you have it</span>` : btn("green", "Get it", `data-get="${safe(p.id)}" ${s.gets || state.brings || state.game ? "disabled" : ""}`);
    return `<div class="row set pack-row"><span class="slot pack">${p.icon ? `<img src="${safe(p.icon)}" alt="" loading="lazy">` : icon("layers")}</span><span class="what"><span class="name" title="${safe(p.name)}">${safe(p.name.toLowerCase())}</span><span class="soft name" title="${safe(p.line)}">${safe(p.line.toLowerCase())}</span><span class="facts"><span class="soft">by ${safe(p.by.toLowerCase())}</span><span class="soft">${many(p.many)} downloads</span></span></span><span class="end">${end}</span></div>`;
  };
  return s.list.map(row).join("") + (s.more ? `<button class="row set" data-act="seekmore" ${s.busy ? "disabled" : ""}>${line_("download", s.busy ? "one moment" : "show more", "", "")}</button>` : "");
}
function findPage() {
  const s = seek_();
  if (!s.list && !s.busy && !s.wrong) setTimeout(() => lookFor(), 0);
  const lock = state.game ? `<div class="lock">${empty(":lock", "Packs are locked", "Close Minecraft to add one.", btn("red", "Close game", 'id="stop"'))}</div>` : "";
  return window_("Find packs", `<div class="crate side-by"><label class="find">${icon("lens")}<input id="seek" placeholder="search for a pack" value="${safe(s.what)}" aria-label="search for a pack" maxlength="60" spellcheck="false" autocomplete="off"></label>${panel(packs_(), "list", { attrs: 'id="found"' })}${lock}</div><p class="under">from modrinth.com. they are made for java, and i turn them into bedrock packs. not everything in them fits.</p>`, btn("blue", "Back", 'data-to="packs"'));
}
let seeking;
document.addEventListener("input", (e) => { if (e.target.id !== "seek") return; clearTimeout(seeking); const v = e.target.value; seeking = setTimeout(() => lookFor(v), 450); });
document.addEventListener("click", (e) => { const b = e.target.closest("[data-get]"); if (b && !b.disabled) getPack(b.dataset.get); });
hear("browse", (percent) => { if (state.seek?.gets) { state.seek.gets.percent = percent; found_(); } });
async function getPack(id) {
  const s = seek_();
  if (s.gets || state.brings) return tell("One moment, I am still busy with the other one.");
  s.gets = { id, percent: 0 };
  found_();
  const file = await ask("browse_get", { pack: id }).catch((e) => void tell(String(e)));
  s.gets = null;
  if (file) await bring(file); else found_();
}
