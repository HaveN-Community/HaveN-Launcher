// The page "Discord" (the user, 1 January 2027: "add a discord button above settings, it has the ping parrot as the icon, and in the page is all the discord settings and links and live discord events"). At the left what friends see
// of the player there; at the right our own server: who is online, what is going on, and the ways to it. The numbers and the events come from the HaveN bot (talk.rs), names only when the server's owner lets Discord show them.
const dayOf = (at) => { const d = new Date(at), days = Math.round((new Date(d).setHours(0, 0, 0, 0) - new Date().setHours(0, 0, 0, 0)) / 864e5), time = d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }); return `${days === 0 ? "today" : days === 1 ? "tomorrow" : d.toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" })}, ${time}`; };
const soon = (at) => { const m = Math.round((at - Date.now()) / 60000); return m < 1 ? "any moment" : m < 60 ? `in ${m} min` : m < 1440 ? `in ${Math.round(m / 60)} h` : ""; };
/** asked when the page opens and once a minute while it is open */
async function lookServer() {
  const was = JSON.stringify([state.server, state.linked]);
  state.server = (await ask("discord_look").catch(() => null)) ?? state.server ?? false;
  // (the chat knows by which name this launcher is connected, once it was open)
  state.linked = (await ask("talk_now", {}).catch(() => null))?.me ?? null;
  if (state.page === "discord" && JSON.stringify([state.server, state.linked]) !== was) show("discord", true);
}
setInterval(() => !document.hidden && state.page === "discord" && lookServer(), 60000);
const OURS = {
  server() {
    const s = state.server, go = btn("blue", "Open our Discord", 'data-open="discord"');
    if (s === undefined || s === null) return looking("Looking into our Discord...");
    if (!s) return `<div class="ours-top"><img src="art/ping_head.png" alt=""><span class="what"><b>our discord</b><span class="soft">i can't see it right now</span></span></div><div class="acts">${go}</div>`;
    const more = s.online - s.names.length;
    return `<div class="ours-top"><img src="art/ping_head.png" alt=""><span class="what"><b>${safe(small(s.name || "our discord"))}</b><span>${lamp(true)}${s.online} online <span class="soft">of ${s.members}</span></span></span></div>
      ${s.names.length ? `<div class="chips">${s.names.map((n) => `<span>${safe(n.toLowerCase())}</span>`).join("")}${more > 0 ? `<span class="soft">and ${more} more</span>` : ""}</div>` : ""}<div class="acts">${go}</div>`;
  },
  events() {
    const all = state.server?.events ?? [];
    const one = (e) => `<button class="event ${e.live ? "live" : ""}" data-event="${safe(e.link)}"><b>${safe(small(e.name))}</b><span>${e.live ? `<span class="high">live now</span>` : `${dayOf(e.at)}${soon(e.at) ? ` <span class="medium">${soon(e.at)}</span>` : ""}`}</span>${e.where || e.coming ? `<span class="soft">${[e.where && !/https?:|discord\.(com|gg)/i.test(e.where) && safe(small(e.where)), e.coming ? `${e.coming} want to come` : ""].filter(Boolean).join(", ")}</span>` : ""}</button>`;
    return all.length ? all.map(one).join("") : `<p class="none soft">${state.server === undefined || state.server === null ? "looking..." : "nothing planned right now. new events show up here."}</p>`;
  },
  links() {
    const me = state.linked, line = (attrs, art, name, note, end = sign("right")) => `<button class="row set" ${attrs}>${icon(art)}<span class="what"><span>${name}</span><span class="soft">${note}</span></span><span class="end">${end}</span></button>`;
    return `${line('data-act="talk"', "chat", "chat", me ? `you are ${safe(me.toLowerCase())}` : "pictures too", me ? tinted("connected", "means.go") : "open")}${line('data-open="newest"', "down", "the launcher", "on github")}${line('data-open="pack"', "layers", "our pack", "on github")}`;
  },
};
const DISCORD = {
  discord() {
    const rows = PARTS.find(([p]) => p === "discord")[2].flatMap(([, list]) => list).filter(seen).map((r) => row_(r)).join("");
    return window_("Discord", `<div class="duo">${panel(rows, "", { attrs: 'id="rows"' })}${panel(`${OURS.server()}<h2 class="row top">events</h2>${OURS.events()}<h2 class="row top">links</h2>${OURS.links()}`, "beside", { attrs: 'id="beside"' })}</div>`);
  },
};
