// The chat that comes out at the right side: the realm's own, which the HaveN bot joins with the Discord (src-tauri/src/talk.rs). The box is made once and stands beside
// the pages, never in them: so what somebody is typing is never lost. Each line says where it was written: in the game, in the Discord or here.
const chat = (() => {
  const box = document.getElementById("talk"), FROM = { game: "In realm", discord: "Discord", launcher: "Launcher" };
  box.innerHTML = `<div class="grip" data-tauri-drag-region></div><div class="top"><span class="slot"><img src="art/global.png" alt=""></span><span class="what"><b>${tinted("HaveN clash", "brand")}</b><span class="soft">global chat</span></span></div>
    <div class="said" role="log" aria-live="polite" aria-label="chat"></div><div class="wrong" role="status" hidden></div><form class="say"></form>`;
  const at = (c) => box.querySelector(c), said = at(".said"), form = at(".say"), wrong = at(".wrong");
  let picked = null, open = false, newest = null, now = null, foot = "", code = "", drawn_ = "", noted_, asked = null;
  const tell_ = (text) => { clearTimeout(noted_); wrong.hidden = !text; wrong.textContent = small(text); if (text) noted_ = setTimeout(() => tell_(""), 9000); };
  const from = (m) => (FROM[m.from] ? m.from : m.by === "launcher" ? "launcher" : "discord");
  const when = (at) => { const d = new Date(at), today = d.toDateString() === new Date().toDateString(); return d.toLocaleString([], { ...(today ? {} : { month: "short", day: "numeric" }), hour: "numeric", minute: "2-digit" }); };
  const mine = (m) => from(m) === "launcher" && !!now?.me && m.who === now.me;
  // (who goes on writing has their name once, and after a pause of an hour stands what time it is. How a line looks is the style sheet's work: settings, chat look)
  const line = (m, k, all) => {
    const was = all[k - 1], late = !was || m.at - was.at > 3600000, more = !late && was.who === m.who && from(was) === from(m) && m.at - was.at < 300000;
    return `${late ? `<div class="when">${safe(small(when(m.at)))}</div>` : ""}<div class="line ${from(m)}${more ? " again" : ""}${mine(m) ? " mine" : ""}" title="${safe(when(m.at))}"><div class="by"><span class="tag ${from(m)}">${words(FROM[from(m)])}</span><b class="${m.by === "staff" ? "staff" : ""}">${safe(m.who)}</b></div><p>${safe(small(m.text))}</p>${mine(m) || !now?.me ? "" : tools(m)}</div>`;
  };
  // (a small button on each message of somebody else: everybody can tell the staff of it. Staff can take it away, or give who wrote it a break)
  const tools = (m) => `<button class="dots" type="button" data-dots="${m.n}" aria-expanded="${picked === m.n}" aria-label="more about this message" title="more">...</button>${picked === m.n ? `<div class="do">${[["report", "report it", ""], ...(now.staff && m.by !== "staff" ? [["break", "10 minutes break", "gold"]] : []), ...(now.staff ? [["gone", "remove", "red"]] : [])].map(([id, name, hue]) => `<button class="btn small ${hue}" type="button" data-touch="${id}" data-n="${m.n}">${name}</button>`).join("")}</div>` : ""}`;
  const nothing = (art, title, text) => `<div class="none">${art === "chat" ? `<img src="art/chat.png" alt="">` : icon(art)}<b>${words(title)}</b><p>${words(text)}</p></div>`;
  const low_ = () => said.scrollHeight - said.scrollTop - said.clientHeight < 40;
  function draw_() {
    const low = low_();
    const list = now?.on ? now.list : [];
    const html = list.length ? list.map(line).join("") : !now || now.on === undefined ? nothing("lens", "Looking for the chat", "One moment...") : now.on ? nothing("chat", "No messages yet", "Say hi!") : nothing("chat", "The chat opens soon", "Here you can talk with everybody in the realm and in our Discord.");
    if (html !== drawn_) {
      said.innerHTML = drawn_ = html;
      if (low) said.scrollTop = said.scrollHeight;
    }
    if (now?.me) code = "";
    count_();
    const what = !now?.on ? "none" : now.me ? "write" : code ? `code ${code}` : "join";
    // (whoever reads further up is not pulled down)
    if (what === foot) return;
    foot = what;
    form.innerHTML = what === "none" ? "" : what === "write" ? `<input class="field" maxlength="200" placeholder="write something" spellcheck="false" autocomplete="off" aria-label="write in the chat"><button class="btn green" type="submit" aria-label="send" title="send">${sign("right")}</button>`
      : code ? `<p>type /chat in our discord and paste this code:</p>${btn("gold", code, 'type="button" data-talk="copy" title="copy it"')}${btn("", "Our Discord", 'type="button" data-open="discord"')}` : btn("green", "Connect chat", 'type="button" data-talk="join"');
    if (low) said.scrollTop = said.scrollHeight;
  }
  /** how many messages came while the chat was closed: the number on its tab. (n only ever grows, so the newest that was seen says it. What was there before the first look is not new) */
  function count_() {
    if (!now?.on || !now.list.length) return;
    const last = now.list.at(-1).n;
    // (what was there at the first look is not new, and nobody needs to hear what they wrote themself)
    if (newest !== null && last > newest && !open && now.list.some((m) => m.n > newest && !mine(m))) ring();
    newest = last;
    if (open || !Number(localStorage.chatseen)) localStorage.chatseen = last;
    const fresh = open ? 0 : now.list.filter((m) => m.n > Number(localStorage.chatseen) && !mine(m)).length, pull = document.getElementById("pull"), end = pull.querySelector(".end");
    if (end) { end.hidden = !fresh; end.textContent = fresh > 9 ? "9+" : fresh; }
    pull.title = pull.ariaLabel = open ? "close the chat" : fresh ? `open the chat, ${fresh} new` : "open the chat";
  }
  const heard_ = (v) => { if (v && "on" in v) { now = v; draw_(); } };
  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    const field = at(".field"), text = field?.value.trim();
    if (!text) return;
    field.value = "";
    const got = await ask("talk_say", { text }).catch(() => ({ wrong: "That did not work." }));
    tell_(got?.wrong ?? "");
    if (got?.wrong && !field.value) field.value = text;
    if (got?.join && now) { now.me = null; draw_(); }
  });
  form.addEventListener("click", async (e) => {
    const what = e.target.closest("[data-talk]")?.dataset.talk;
    if (what === "copy") return copied(code, "Copied! In our Discord type /chat, then paste it.", tell_);
    if (what !== "join") return;
    const got = await ask("talk_join").catch(() => ({ wrong: "That did not work." }));
    if (got?.code) { code = got.code; draw_(); } else tell_(got?.wrong ?? "That did not work.");
  });
  said.addEventListener("click", async (e) => {
    const dots = e.target.closest("[data-dots]"), b = e.target.closest("[data-touch]");
    if (dots) { picked = picked === +dots.dataset.dots ? null : +dots.dataset.dots; draw_(); return void (picked && said.querySelector(".do")?.scrollIntoView({ block: "nearest" })); }
    if (!b) return;
    const got = await ask("talk_touch", { what: b.dataset.touch, n: +b.dataset.n }).catch(() => ({ wrong: "That did not work." }));
    picked = null;
    draw_();
    tell_(got?.wrong ?? got?.say ?? "");
  });
  // (the keys of the page beside it are not for who writes here)
  box.addEventListener("keydown", (e) => { if (e.key === "Escape") ACTS.talk(); if (!e.metaKey) e.stopPropagation(); });
  return {
    heard: heard_,
    /** the bot is asked only while the chat, or the number on its tab, is to be seen */
    async look(on, shown) {
      const came = shown && !open, went = open && !shown;
      open = shown;
      const pull = document.getElementById("pull");
      pull.title = pull.ariaLabel = open ? "close the chat" : "open the chat";
      if (went) count_();
      if (came) { count_(); said.scrollTop = said.scrollHeight; }
      if (on === asked) return;
      asked = on;
      const v = await ask("talk_now", { on }).catch(() => null);
      if (on) { heard_(v ?? { on: false }); said.scrollTop = said.scrollHeight; }
    },
    /** its look was changed: the newest stays in sight */
    low() { said.scrollTop = said.scrollHeight; },
    write() { (at(".field") ?? at("[data-talk]") ?? document.getElementById("pull"))?.focus({ focusVisible: false }); },
  };
})();
