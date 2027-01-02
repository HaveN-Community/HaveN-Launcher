// The page "Discord" (the user, 1 January 2027: "add a discord button above settings, it has the ping parrot as the icon, and in the page is all the discord settings and links and live discord events"). Two tabs, so there is only a little at a time ("make it
// user friendly, very clean", the same day): our own server, one line for each thing, and what friends see of the player. The best players and the pictures to pick are shut until somebody opens them. The numbers and the events come from the HaveN bot (talk.rs), names only when the server's owner lets Discord show them.
const dayOf = (at) => { const d = new Date(at), days = Math.round((new Date(d).setHours(0, 0, 0, 0) - new Date().setHours(0, 0, 0, 0)) / 864e5), time = d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }); return `${days === 0 ? "today" : days === 1 ? "tomorrow" : d.toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" })}, ${time}`; };
const soon = (at) => { const m = Math.round((at - Date.now()) / 60000); return m < 1 ? "any moment" : m < 60 ? `in ${m} min` : m < 1440 ? `in ${Math.round(m / 60)} h` : ""; };
/** asked when the page opens and once a minute while it is open */
async function lookServer() {
  const was = JSON.stringify([state.server, state.linked, state.own]);
  state.server = (await ask("discord_look").catch(() => null)) ?? state.server ?? false;
  // (the chat knows by which name this launcher is connected, once it was open)
  state.own = (await ask("discord_mine").catch(() => null)) ?? state.own ?? null;
  state.linked = state.own?.me || ((await ask("talk_now", {}).catch(() => null))?.me ?? null);
  if (state.page === "discord" && JSON.stringify([state.server, state.linked, state.own]) !== was) show("discord", true);
}
setInterval(() => !document.hidden && state.page === "discord" && lookServer(), 60000);
/** "remind me": our bot writes to them ten minutes before. It has to know who they are: whoever is not connected yet is led there */
async function remind(event) {
  const on = !state.own?.reminders?.includes(event), said = (await ask("discord_remind", { event, on }).catch(() => null)) ?? { wrong: "That did not work." };
  if (said.join) { tell("Connect your Discord first. It takes a minute."); return ACTS.talk(); }
  if (said.wrong) return tell(said.wrong);
  state.own = { ...state.own, reminders: said.reminders };
  tell(on ? "Ping writes to you on Discord 10 minutes before." : "Done. No reminder.");
  if (state.page === "discord") show("discord", true);
}
/** one thing, one line: a picture, what it is, a word about it, and what can be done at the right */
const thing = (art, name, note, end, attrs = "") => `<${attrs ? "button" : "div"} class="row set" ${attrs}>${icon(art)}<span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end acts">${end}</span></${attrs ? "button" : "div"}>`;
const OURS = {
  top() {
    const s = state.server, names = s?.names ?? [], rest = (s?.online ?? 0) - 3;
    const says = !s ? "i can't see it right now" : `${lamp(true)}${s.online} online <span class="soft">of ${s.members}</span>`;
    return `<div class="ours"><img src="art/ping_head.png" alt=""><span class="what"><b>${safe(small(s?.name || "our discord"))}</b><span>${says}</span>${names.length ? `<span class="soft">${safe(names.slice(0, 3).join(", ").toLowerCase())}${rest > 0 ? ` and ${rest} more` : ""}</span>` : ""}</span>${btn("blue", "Open our Discord", state.linked && s?.home ? `data-event="${safe(s.home)}"` : 'data-open="discord"')}</div>`; // (an invite is only for who is not in it yet)
  },
  now() {
    const s = state.server, busy = (s?.voice ?? []).filter((c) => c.here), room = busy.length ? busy : (s?.voice ?? []).slice(0, 1), n = s?.newest;
    const post = n ? thing("page", safe(small(n.text)), `new in #${safe(small(n.where))}, ${ago(n.at)}`, sign("right"), `data-event="${safe(n.link)}"`) : "";
    const talk = room.map((c) => thing("note", safe(small(c.name)), !c.here ? "nobody talks yet" : c.names.length ? `${safe(c.names.slice(0, 3).join(", ").toLowerCase())}${c.here > 3 ? ` and ${c.here - 3} more` : ""}` : `${c.here} ${c.here === 1 ? "is" : "are"} talking`, tinted("join", "means.go"), `data-event="${safe(c.link)}"`)).join("");
    return post || talk ? `<h2 class="row top">right now</h2>${post}${talk}` : "";
  },
  events() {
    const all = state.server?.events ?? [], id = (e) => e.link.split("/").pop();
    const when = (e) => (e.live ? `<span class="high">live now</span>` : `${dayOf(e.at)}${soon(e.at) ? `, <span class="medium">${soon(e.at)}</span>` : ""}`), some = (e) => (e.coming ? `, ${e.coming} ${e.coming === 1 ? "person" : "people"}` : "");
    const bell = (e) => { const on = state.own?.reminders?.includes(id(e)); return e.live || e.at - Date.now() < 6e5 ? btn("green", "Open", `data-event="${safe(e.link)}"`) : btn(on ? "green" : "", on ? "Reminder on" : "Remind me", `data-remind="${safe(id(e))}" aria-pressed="${!!on}"`); };
    return `<h2 class="row top">events</h2>${all.length ? all.map((e) => `<div class="row set">${icon("sparkle")}<button class="what" data-event="${safe(e.link)}"><span>${safe(small(e.name))}</span><span class="soft">${when(e)}${some(e)}</span></button><span class="end acts">${bell(e)}</span></div>`).join("") : thing("sparkle", "nothing planned", "new events show up here", "")}`;
  },
  you() {
    const o = state.own, c = o?.clicker, me = state.linked;
    const chat = thing("chat", me ? safe(me.toLowerCase()) : "connect your discord", me ? "connected with this launcher" : "for the chat, reminders and your score", me ? tinted("connected", "means.go") : tinted("connect", "means.go"), 'data-act="talk"');
    if (!o?.me) return `<h2 class="row top">you</h2>${chat}`;
    const line = (n, who, x, you) => `<div class="best ${you ? "you" : ""}"><span>${n}.</span><span class="who">${who}</span><span class="soft">${safe(small(x.core))}${x.stars ? `, ${x.stars} ${x.stars === 1 ? "star" : "stars"}` : ""}</span></div>`;
    const list = state.bests ? o.top.map((x, k) => line(k + 1, safe(x.who.toLowerCase()), x, x.you)).join("") + (c && !o.top.some((x) => x.you) ? line(c.place, "you", c, true) : "") : "";
    return `<h2 class="row top">you</h2>${chat}${thing("cube", "HaveN clash clicker", c ? `you are number ${c.place}, ${safe(small(c.core))}` : "write /play in our discord", `<span class="value">${state.bests ? "close" : "best players"}</span>`, 'data-act="bests" aria-expanded="' + !!state.bests + '"')}${list}`;
  },
};
const MINE = {
  rows() {
    const list = PARTS.find(([p]) => p === "discord")[2].flatMap(([, all]) => all).filter((r) => seen(r) && r.id !== "pic");
    if (state.picking && state.mine.discord) return `<div class="row top"><span>pick a picture</span><span class="end acts">${btn("green", "Done", 'data-act="picking"')}</span></div>${faces()}`;
    return list.map((r) => row_(r)).join("") + (state.mine.discord ? `<button class="row set" data-act="picking" data-help="pic">${line_("sparkle", "picture", "", `<span class="value">change</span>`)}</button>` : "");
  },
};
const DISCORD = {
  discord() {
    const tab = state.dtab === "me" ? "me" : "server", one = (id, name) => btn(tab === id ? "green" : "blue", name, `data-dtab="${id}" aria-pressed="${tab === id}"`);
    const tabs = `<div class="places two">${one("server", "Our server")}${one("me", "My activity")}</div>`;
    if (tab === "me") return window_("Discord", `${tabs}<div class="duo">${panel(MINE.rows(), "", { attrs: 'id="rows"' })}${panel(state.mine.discord ? `<h2 class="row top">this is what friends see</h2>${shownThere()}` : empty("ping", "Nobody sees it", "Switch it on, and your friends on Discord see that you play."), "beside", { attrs: 'id="beside"' })}</div>`);
    const wait = state.server === undefined || state.server === null;
    return window_("Discord", `${tabs}${panel(wait ? looking("Looking into our Discord...") : `${OURS.top()}${state.server ? `${OURS.now()}${OURS.events()}` : ""}${OURS.you()}`, "calm")}`);
  },
};
