// The page "Packs" (the user, 1 January 2027: "Below play in the sidebar is Packs. This page includes the HaveN Vanilla pack switcher at the top and below a panel for importing ... addon packs, texture packs. Uploading Java texture packs
// is possible in this page and a loader formats the pack"). At the top our own pack with its switch, below it the way in for every file, and then what there is (packs.rs). Texture packs are switched on here. An add-on is switched on
// in the settings of a world, by Minecraft itself. Texture packs of Minecraft Java are made over on this Mac (java.rs): state.brings is the one that is on its way in, and how far it is.

const lookPacks = async () => {
  state.packs = await ask("packs_look").catch((e) => ({ packs: [], wrong: String(e) }));
  if (state.page === "packs") show("packs", true);
};
const packOf = (b) => state.packs?.packs.find((p) => p.where === b.dataset.where && p.folder === b.dataset.folder);
/** our own pack, at the top */
function ourPack() {
  const v = state.vanilla, gets = state.gets !== null;
  const facts = gets ? "" : !v ? `<span class="soft">looking...</span>` : !v.there ? `<span class="soft">11 mb, free</span>` : [`<span class="soft">${safe(v.version ?? "")}</span>`,
    !v.light ? `<span class="medium">this old one keeps vibrant visuals and shaders off</span>` : v.on ? `<span class="high">works with vibrant visuals and shaders</span>` : "",
    v.newer ? `<button class="code" data-act="vanillanew">get ${safe(v.newer)}</button>` : ""].filter(Boolean).join("");
  const end = gets ? `<span class="value">${state.gets}%</span>` : !v ? "" : v.there ? `<button data-act="vanilla" aria-pressed="${v.on}" aria-label="HaveN resource pack">${flip(v.on)}</button>` : btn("green", "Get it", 'data-act="vanilla"');
  return `<section class="panel ours"><span class="slot pack"><img src="art/resource_pack.png" alt=""></span><span class="what"><b>${tinted("HaveN resource pack", "brand")}</b><span>our look for minecraft's own menus</span><span class="facts">${facts}</span>${gets ? `<span class="xp" role="progressbar" aria-label="loading"><i style="transform:scaleX(${Math.max(0.02, state.gets / 100)})"></i></span>` : ""}</span><span class="end">${end}</span></section>`;
}
/** what a Java pack goes through, by how far it is */
const JAVA = [[0, "opening it"], [3, "blocks and items get their bedrock names"], [55, "creatures, chests and clocks get their shape"], [90, "writing the new pack"]];
/** the way in: a place to drop a file on, or the loader while one is on its way */
function wayInto() {
  const b = state.brings;
  if (!b) return `<section class="panel drops"><span class="sign-in">${icon("download")}</span><span class="what"><b>add a pack</b><span class="soft">drop it here: add-ons, texture packs, shaders and worlds. java packs work too, old or new: i turn them into bedrock packs.</span></span><span class="end">${btn("green", "Find packs", 'data-to="find"')}${btn("blue", "Pick a file", 'data-act="bringin"')}</span></section>`;
  const java = b.percent !== null, line = java ? JAVA.filter(([from]) => b.percent >= from).at(-1)[1] : "looking what is in it";
  return `<section class="panel drops busy">${squares()}<span class="what"><b class="name">${safe(b.name.toLowerCase())}</b><span class="soft">${line}</span>${java ? `<span class="xp" role="progressbar" aria-label="loading" aria-valuenow="${b.percent}"><i style="transform:scaleX(${Math.max(0.02, b.percent / 100)})"></i></span>` : ""}</span><span class="end">${java ? `<span class="value">${b.percent}%</span>` : ""}</span></section>`;
}
const KIND = { textures: "texture pack", shader: "shader", addon: "add-on", world: "only inside of a world", changed: "needs a changed minecraft", old: "too old for this minecraft" };
/** how well a Java pack fits: the number goes from red over yellow to green ("say like 88% match ... red bad, green good", the user) */
function match([taken, all]) {
  if (!all) return "";
  const n = Math.min(taken < all ? 99 : 100, Math.round((100 * taken) / all)), hue = Math.round(Math.max(0, Math.min(1, (n - 40) / 50)) * 110);
  return `<span class="match" title="${taken} of its ${all} pictures. the rest is only for java"><b style="color:hsl(${hue} 78% 62%)">${n}%</b> match</span>`;
}
function packRow(p) {
  const at = `data-where="${p.where}" data-folder="${safe(p.folder)}"`, name = safe(p.name.toLowerCase()), turns = ["textures", "shader"].includes(p.kind);
  const facts = [p.java ? `<span class="soft">from java</span>${match(p.java)}` : `<span class="soft">${KIND[p.kind] ?? "pack"}${p.version ? ` ${safe(p.version)}` : ""}</span>`,
    p.on && !p.light ? `<span class="medium">keeps vibrant visuals off</span><button class="code" data-mine="fit" ${at} title="one line more in its manifest">mend it</button>` : "",
    turns && p.strong >= 2 ? `<span class="${p.strong > 2 ? "low" : "medium"}" title="its pictures need ${p.memory} mb">${p.strong > 2 ? "too strong" : "heavy"} for this mac</span>` : "",
    `<button class="code" data-mine="save" ${at} title="into your downloads, for a phone or a friend">as a file</button>`, `<button class="code low" data-mine="throw" ${at}>remove</button>`].filter(Boolean).join("");
  const end = turns ? `<button data-mine="on" ${at} aria-pressed="${p.on}" aria-label="${name}">${flip(p.on)}</button>` : `<span class="soft">${p.kind === "addon" ? "in a world's settings" : "off"}</span>`;
  return `<div class="row set pack-row"><span class="slot pack">${p.icon ? `<img src="${p.icon}" alt="">` : icon(p.kind === "addon" ? "code" : p.kind === "shader" ? "sun" : "layers")}</span><span class="what"><span class="name" title="${name}">${name}</span><span class="facts">${facts}</span></span><span class="end">${end}</span></div>`;
}
function packsPage() {
  const s = state.packs, list = s?.packs ?? [], open = state.game;
  if (state.start && !state.start.engine.found) return window_("Packs", panel(empty("generator", "First comes the engine", "Press set up on the play page. Then your packs are here.", btn("blue", "Go to the play page", 'data-to="home"'))));
  const rows = !s ? looking("Looking for your packs...") : s.wrong ? empty("ping", "I can't see your packs right now", s.wrong, btn("blue", "Try again", 'data-act="lookpacks"')) : list.length ? list.map(packRow).join("")
    : empty("packs", "No packs yet", "Drop one on this window. You find texture packs and add-ons on pages like MCPEDL or CurseForge.", "", "half");
  const lock = open ? `<div class="lock">${empty(":lock", "Packs are locked", "Close Minecraft to change them.", btn("red", "Close game", 'id="stop"'))}</div>` : "";
  return window_("Packs", `<div class="crate side-by">${ourPack()}${wayInto()}${panel(rows, "list")}${lock}</div><p class="under">you see a new pack from your next start. add-ons are switched on in the settings of a world, by minecraft itself.</p>`);
}
/** the name of a file, without its folder and its end */
const fileName = (file) => String(file).split(/[\\/]/).at(-1).replace(/\.[a-z0-9]+$/i, "");
const ONE = { "blocks with several looks": "block with several looks", "items with a shape": "item with a shape" };
/** a texture pack of Minecraft Java. false: it is something else */
async function bringJava(file) {
  const came = await ask("java_bring", { file });
  if (!came) return false;
  const p = (await lookPacks(), state.packs.packs.find((x) => x.where === "rp" && x.folder === came.folder));
  const on = p && p.strong < 3 && (await ask("pack_turn", { folder: came.folder, on: true }).then(() => true).catch((e) => void tell(String(e))));
  const more = (came.more ?? []).map(([what, n]) => `${n} ${n === 1 ? (ONE[what] ?? what.replace(/s$/, "")) : what}`), pics = came.all ? `${came.taken} of its ${came.all} pictures` : "";
  const list = [pics, ...more].filter(Boolean);
  tell(`${came.name} is ready${on ? " and on" : ""}. It has ${list.length > 1 ? `${list.slice(0, -1).join(", ")} and ${list.at(-1)}` : list[0] ?? "what Bedrock can use"}.${p?.strong > 2 ? " It is very big for this Mac, so I left it off." : " You see it from your next start."}`);
  return true;
}
async function onMine(b) {
  const p = packOf(b), what = b.dataset.mine, oops = (e) => void tell(String(e));
  if (!p) return;
  const at = { kind: p.where, folder: p.folder };
  if (what === "on") {
    if (p.kind === "shader") return turnShader(shaderOf(p.folder) ?? (await lookShaders(), shaderOf(p.folder)), !p.on).then(lookPacks);
    if (await ask("pack_turn", { folder: p.folder, on: !p.on }).then(() => true).catch(oops)) tell(p.on ? `${p.name} is off.` : `${p.name} is on. You see it from your next start.`);
  } else if (what === "fit") {
    if (await ask("pack_fit", { folder: p.folder }).then(() => true).catch(oops)) tell(`Done. Vibrant visuals and shaders work with ${p.name} now.`);
  } else if (what === "save") {
    tell("Writing the file...");
    const name = await ask("pack_save", at).catch(oops);
    return name && tell(`${name} is in your downloads.${p.java ? " It is for you: its pictures belong to who made them." : ""}`);
  } else if (what === "throw") {
    if (!b.dataset.sure) { b.dataset.sure = 1; return void (b.textContent = "sure?"); }
    if (await ask("pack_throw", at).then(() => true).catch(oops)) tell(`${p.name} is out of Minecraft. It lies with your replaced packs.`);
  }
  state.shaders = null;
  await lookPacks();
}
