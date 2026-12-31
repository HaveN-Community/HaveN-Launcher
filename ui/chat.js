// The chat on the menu's right side: the realm's Discord, passed on by the HaveN bot (src/talk.rs). It is one box that is made once and only
// put into the page again when that is drawn anew: so what somebody is typing never gets lost.
const chat = (() => {
  const box = document.createElement("aside");
  box.className = "panel talk";
  box.innerHTML = `<div class="row top">chat</div><div class="said" role="log" aria-live="polite" aria-label="chat"></div><div class="note" role="status" hidden></div><form class="say"></form>`;
  const at = (c) => box.querySelector(c), said = at(".said"), form = at(".say"), note = at(".note");
  let now = null, there = false, foot = "", code = "", drawn = "", noted;
  const tell_ = (text) => { clearTimeout(noted); note.hidden = !text; note.textContent = text; if (text) noted = setTimeout(() => tell_(""), 9000); };
  const line = (m) => `<p title="${safe(new Date(m.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }))}"><b class="${m.by === "staff" ? "staff" : ""}">${safe(m.who)}</b> ${safe(m.text)}</p>`;
  function draw_() {
    const list = now?.on ? now.list : [], html = list.length ? list.map(line).join("") : `<p class="soft">${!now || now.on === undefined ? "looking for the chat..." : now.on ? "nobody wrote anything yet. say hi!" : "the chat opens soon."}</p>`;
    if (html !== drawn) {
      // (whoever reads further up is not pulled down)
      const low = said.scrollHeight - said.scrollTop - said.clientHeight < 40;
      said.innerHTML = drawn = html;
      if (low) said.scrollTop = said.scrollHeight;
    }
    if (now?.me) code = "";
    const what = !now?.on ? "none" : now.me ? "write" : code ? `code ${code}` : "join";
    if (what === foot) return;
    foot = what;
    form.innerHTML = what === "none" ? "" : what === "write" ? `<input class="field" maxlength="200" placeholder="write something..." spellcheck="false" autocomplete="off" aria-label="write in the chat">${btn("green", "Send", 'type="submit"')}`
      : code ? `<p class="soft">write this in our discord, then you can chat here:</p>${btn("", `/chat ${code}`, 'type="button" data-talk="copy"')}` : btn("blue", "Write too", 'type="button" data-talk="join"');
  }
  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    const field = at(".field"), text = field?.value.trim();
    if (!text) return;
    field.value = "";
    const got = await ask("talk_say", { text }).catch(() => ({ wrong: "That did not work." }));
    tell_(got?.wrong ? small(got.wrong) : "");
    if (got?.wrong) { if (!field.value) field.value = text; }
    if (got?.join && now) { now.me = null; draw_(); }
  });
  form.addEventListener("click", async (e) => {
    const what = e.target.closest("[data-talk]")?.dataset.talk;
    if (what === "copy") { await navigator.clipboard.writeText(`/chat ${code}`); return tell_("copied. paste it in our discord."); }
    if (what !== "join") return;
    const got = await ask("talk_join").catch(() => ({ wrong: "That did not work." }));
    if (got?.code) { code = got.code; draw_(); } else tell_(small(got?.wrong ?? "That did not work."));
  });
  const heard_ = (v) => { if (!v || !("on" in v)) return; now = v; draw_(); };
  return {
    /** the field somebody is typing in: asked before the page is drawn anew, and given back to put() */
    typing: () => (box.contains(document.activeElement) ? document.activeElement : null),
    /** into its place on the page */
    put(typing) {
      const to = document.getElementById("talk");
      if (!to || to.contains(box)) return;
      to.replaceChildren(box);
      draw_();
      said.scrollTop = said.scrollHeight;
      typing?.focus();
    },
    heard: heard_,
    /** is there a chat at all? (none as long as the bot has no address, or its owner picked no channel) */
    open: () => there && now?.on !== false,
    async look() { const v = await ask("talk_now", { on: null }).catch(() => null); there = v?.on !== false; heard_(v); },
    /** somebody pressed "write" in Minecraft's own menu */
    write() { (at(".field") ?? at("[data-talk]"))?.focus(); },
    /** only while it is seen the bot is asked. null: just what is known (for the menu over the game src/cover.rs says when it is seen) */
    async shown(on) { const v = await ask("talk_now", { on }).catch(() => null); if (on !== false) heard_(v); },
  };
})();
