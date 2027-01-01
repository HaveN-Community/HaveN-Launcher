// The servers a player wrote down themselves (servers.rs): how many play there right now, and one press to go straight in.
const redrawServers = () => { if (state.page === "realm" && state.tab === "servers") show("realm", true); };
document.addEventListener("keydown", (e) => { if (e.key === "Enter" && e.target.closest?.(".adds .field")) document.querySelector("[data-server=add]:not(:disabled)")?.click(); });
async function lookServers() {
  const s = (state.servers ??= { list: null, told: {}, sure: null });
  s.list = (await ask("servers").catch(() => s.list)) ?? [];
  redrawServers();
  // (each says for itself: a server that does not answer keeps nobody waiting)
  const left = [...s.list], go = async () => { for (let x; (x = left.shift()); ) { s.told[x.id] = await ask("server_look", { id: x.id }).catch(() => null); redrawServers(); } };
  await Promise.all(Array.from({ length: 6 }, go));
}
function serversPage() {
  const s = state.servers, ready = signedIn() && state.me?.game && !state.busy && !state.game;
  const now = (x) => { const t = s.told[x.id]; return t === undefined ? "looking..." : t ? `${tinted("online", "means.go")}, ${t.players.toLocaleString("en")} playing` : "no answer right now"; };
  const row = (x) => `<div class="row tall"><span class="what"><span class="name">${safe(x.name.toLowerCase())}</span><span class="soft name">${now(x)}${x.name.toLowerCase() === x.host ? "" : `, ${safe(x.host)}`}</span></span>
    <span class="end acts">${btn("green", "Play", `data-server="play" data-id="${safe(x.id)}" ${ready ? "" : "disabled"}`)}<button class="btn small ${s.sure === x.id ? "red" : ""}" data-server="drop" data-id="${safe(x.id)}" aria-label="take ${safe(x.name.toLowerCase())} out of the list">${sign("no")}</button></span></div>`;
  const list = !s?.list ? looking("Looking at your servers...") : s.list.length ? s.list.map(row).join("") : empty(":castle", "No servers yet", "Write down the address of a server you like. Then you see how many play there, and go right in.");
  return `${panel(list, "list")}<div class="foot adds"><input class="field" id="server-in" placeholder="play.example.net" maxlength="260" spellcheck="false" autocomplete="off" autocapitalize="off" aria-label="address of a server"><input class="field" id="server-name" placeholder="a name for it" maxlength="40" spellcheck="false" autocomplete="off" aria-label="a name for the server">${btn("green", "Add", 'data-server="add"')}</div>
    <p class="under">on a server you play with strangers. only add one you trust.</p>`;
}
async function onServer(b) {
  const { server: what, id } = b.dataset, s = (state.servers ??= { list: null, told: {}, sure: null }), one = s.list?.find((x) => x.id === id);
  if (what === "play") return one && play({ server: id }, one.name);
  if (what === "drop") {
    // (kept here and not in the button: the list is drawn anew whenever a server answers)
    if (s.sure !== id) { s.sure = id; redrawServers(); return tell("Press it again to take this server out of your list."); }
    s.sure = null;
    await ask("server_drop", { id }).then(() => tell("It is out of your list.")).catch((e) => tell(String(e)));
    return lookServers();
  }
  const address = $("server-in").value.trim(), name = $("server-name").value.trim();
  if (!address) { $("server-in").focus(); return tell("Write the address of the server first."); }
  b.disabled = true;
  b.textContent = "asking it...";
  const got = await ask("server_add", { address, name }).catch((e) => void tell(String(e)));
  b.disabled = false;
  b.textContent = "add";
  if (!got) return;
  // (the player may be on another page by now)
  for (const f of document.querySelectorAll(".adds .field")) { f.blur(); f.value = ""; }
  s.told[got.id] = got.now ?? null;
  tell(got.now ? "It is in your list." : "It is in your list, but it does not answer right now.");
  s.list = await ask("servers").catch(() => s.list);
  redrawServers();
}
