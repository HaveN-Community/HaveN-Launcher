// The chat that comes out at the right side: the realm's own, which the HaveN bot joins with the Discord (src-tauri/src/talk.rs). The box is made once and stands beside
// the pages, never in them: so what somebody is typing is never lost. Each line says where it was written: in the game, in the Discord or here.
const chat = (() => {
  const box = document.getElementById("talk"), FROM = { game: "In game", discord: "Discord", launcher: "Launcher" };
  box.innerHTML = `<div class="grip" data-tauri-drag-region></div><div class="top"><span class="slot"><img src="art/h.png" alt=""></span><span class="what"><b>${tinted("HaveN clash", "brand")}</b><span class="soft">realm chat</span></span><button class="fold" data-act="talk" aria-label="close the chat" title="close the chat">${sign("right")}</button></div>
    <div class="said" role="log" aria-live="polite" aria-label="chat"></div><div class="wrong" role="status" hidden></div><form class="say"></form>`;
  const at = (c) => box.querySelector(c), said = at(".said"), form = at(".say"), wrong = at(".wrong");
  let now = null, foot = "", code = "", drawn_ = "", noted_, asked = null;
  const tell_ = (text) => { clearTimeout(noted_); wrong.hidden = !text; wrong.textContent = small(text); if (text) noted_ = setTimeout(() => tell_(""), 9000); };
  const from = (m) => (FROM[m.from] ? m.from : m.by === "launcher" ? "launcher" : "discord");
  const line = (m) => `<div class="line" title="${safe(new Date(m.at).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }))}"><span class="tag ${from(m)}">${words(FROM[from(m)])}</span><b class="${m.by === "staff" ? "staff" : ""}">${safe(m.who)}</b><p>${safe(m.text)}</p></div>`;
  const nothing = (art, title, text) => `<div class="none">${icon(art)}<b>${words(title)}</b><p>${words(text)}</p></div>`;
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
    const what = !now?.on ? "none" : now.me ? "write" : code ? `code ${code}` : "join";
    // (whoever reads further up is not pulled down)
    if (what === foot) return;
    foot = what;
    form.innerHTML = what === "none" ? "" : what === "write" ? `<input class="field" maxlength="200" placeholder="write something" spellcheck="false" autocomplete="off" aria-label="write in the chat">${btn("green", "Send", 'type="submit"')}`
      : code ? `<p>send this in our discord:</p>${btn("gold", `/chat ${code}`, 'type="button" data-talk="copy" title="copy it"')}${btn("", "Our Discord", 'type="button" data-open="discord"')}` : btn("green", "Connect chat", 'type="button" data-talk="join"');
    if (low) said.scrollTop = said.scrollHeight;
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
    if (what === "copy") { await navigator.clipboard.writeText(`/chat ${code}`); return tell_("Copied! Paste it in our Discord."); }
    if (what !== "join") return;
    const got = await ask("talk_join").catch(() => ({ wrong: "That did not work." }));
    if (got?.code) { code = got.code; draw_(); } else tell_(got?.wrong ?? "That did not work.");
  });
  // (the keys of the page beside it are not for who writes here)
  box.addEventListener("keydown", (e) => { if (e.key === "Escape") ACTS.talk(); if (!e.metaKey) e.stopPropagation(); });
  return {
    heard: heard_,
    /** the bot is asked only while the chat is to be seen */
    async look(on) {
      if (on === asked) return;
      asked = on;
      const v = await ask("talk_now", { on }).catch(() => null);
      if (on) { heard_(v ?? { on: false }); said.scrollTop = said.scrollHeight; }
    },
    write() { (at(".field") ?? at("[data-talk]") ?? at(".fold"))?.focus({ focusVisible: false }); },
  };
})();
