// Every Minecraft there was, and the previews of the next one (versions.rs): behind the number under Play. Only to look at: old ones are locked, since realms need the newest.
const over_ = (a, b) => { const [x, y] = [a, b].map((v) => String(v).split(".").map(Number)); for (let k = 0; k < 4; k++) if ((x[k] || 0) !== (y[k] || 0)) return (x[k] || 0) - (y[k] || 0); return 0; };
const redrawVersions = () => { if (state.page === "versions") show("versions", true); };
let onItsWay = null;
/** asked when the page is opened, and every few minutes while it is: a new preview shows up by itself */
const lookVersions = () => (onItsWay ??= (async () => {
  const had = state.versions, v = (await ask("versions").catch((e) => ({ failed: String(e) }))) ?? { failed: "I got no answer. Please try again." };
  // (no answer this time: what was there stays, and says that it is older)
  state.versions = v.failed && had?.all ? { ...had, live: false } : v;
  const newest = state.versions.all?.[0]?.version;
  if (newest && state.versions.live && signedIn() && state.me.game && over_(newest, state.me.game) > 0) state.newer = newest;
  redrawVersions();
})().finally(() => (onItsWay = null)));
setInterval(() => { if (state.page === "versions" && !document.hidden) lookVersions(); }, 120000);

const dated = (d) => { const t = new Date(d); return d && !isNaN(t) ? t.toLocaleDateString("en", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" }).toLowerCase() : ""; };
Object.assign(MORE, {
  versions() {
    const v = state.versions, mine = state.me?.game;
    const row = (x, says, day, end, now = "") => `<div class="row tall ${now}"><span class="what"><b>${safe(x.version)}</b><span class="soft name">${safe(small([says, day].filter(Boolean).join(", ")))}</span></span><span class="end acts">${end}</span></div>`;
    const shut = (x) => `<button class="btn small" data-act="oldone" aria-label="${safe(x.version)} is locked"><img src="art/lock.png" alt=""></button>`;
    const about = (x) => x.name ?? (x.of ? `small fixes for ${x.of}` : x.small ? "small fixes" : "an update");
    const head = (name, end = "") => `<h2 class="row top"><span>${name}</span><span class="end">${end}</span></h2>`;
    const old = (x) => {
      const own = x.version === mine, first = x === v.all[0];
      const end = own ? `<span class="soft">on your mac</span>` : first && mine && over_(x.version, mine) > 0 ? btn("green", "Get it", `id="newer" ${state.busy || state.game || !signedIn() ? "disabled" : ""}`) : first ? "" : shut(x);
      return row(x, about(x), dated(x.day), end, own ? "mine" : "");
    };
    const list = () => {
      let year = "";
      return v.all.map((x, k) => { const y = x.year ?? year, top = k === 0 ? head("newest") : y !== year || k === 1 ? head(y || "older") : ""; year = y; return top + old(x); }).join("");
    };
    const live = () => (v.live ? `${lamp(true)} live` : `no internet, from ${ago(v.at * 1000)}`);
    const inner = !v ? looking("Looking at all versions...") : v.failed ? empty(":cloud", "I can't see them right now", v.failed, btn("blue", "Try again", 'data-act="versions"'))
      : head("coming next", live()) + (v.next.length ? v.next.map((x) => row(x, "preview", x.made ? `made on ${dated(x.made)}` : "", `<span class="soon">soon</span>`)).join("") : `<div class="row soft">no preview right now. the next one shows up here by itself.</div>`) + list();
    return window_("Minecraft versions", `${panel(inner, "list")}<p class="under">old versions are locked. realms only work with the newest one.</p><div class="foot">${btn("blue", "Back to play", 'data-to="home"')}</div>`);
  },
});
