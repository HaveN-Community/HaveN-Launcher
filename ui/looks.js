// How words look, as in the realm: all small letters but for "HaveN", and a gradient only where the realm has one (content/colours.json comes from the realm's own tables).
const safe = (t) => String(t ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const small = (t) => String(t ?? "").toLowerCase().replace(/\bhaven\b/g, "HaveN");
/** The same pages on a Mac and on Windows. There, what belongs to a Mac is called as it is on a PC; everything that is written comes through here (words, and the files of ui/content) */
const PC = /win/i.test(navigator.platform);
const CALLED = [[/\bMacBook\b/g, "PC"], [/\bMac's\b/g, "PC's"], [/\bMacs\b/g, "PCs"], [/\bMac\b/g, "PC"], [/\bmacbook\b/g, "pc"], [/\bmac's\b/g, "pc's"], [/\bmacs\b/g, "pcs"], [/\bmac\b/g, "pc"], [/\b(the )?Finder\b/g, "the Explorer"], [/\b(the )?finder\b/g, "the explorer"], [/\bTrash\b/g, "Recycle Bin"], [/\btrash\b/g, "recycle bin"], [/\bDock\b/g, "taskbar"], [/\bdock\b/g, "taskbar"], [/\b[Cc]ommand \+/g, "Ctrl +"], [/\bmacOS\b/g, "Windows"], [/\bmacos\b/g, "windows"], [/control \+ option \+/g, "ctrl + alt +"], [/control, option/g, "ctrl, alt"]];
const here = (t) => (PC ? CALLED.reduce((s, [what, to]) => s.replace(what, to), String(t ?? "")) : t);
// (and whatever a page writes by itself comes through here before anybody sees it. What players called their worlds and packs stays as they wrote it: class "name")
if (PC) {
  const mend = (n) => { const t = n.nodeType === 3 && !n.parentElement?.closest(".name,.field,input,textarea,.msg") && here(n.data); if (t && t !== n.data) n.data = t; };
  const all = (n) => { mend(n); if (n.nodeType === 1) { const w = document.createTreeWalker(n, NodeFilter.SHOW_TEXT); while (w.nextNode()) mend(w.currentNode); } };
  new MutationObserver((list) => { for (const m of list) { if (m.type === "characterData") mend(m.target); m.addedNodes.forEach(all); } }).observe(document.documentElement, { childList: true, subtree: true, characterData: true });
}
const LOOKS = {};
/** a word in one of the realm's gradients: "rarity.rare", "tier.echo", "place.farm", "people.skerry", "means.go", "brand" */
function tinted(text, look) {
  const inks = look.split(".").reduce((o, k) => o?.[k], LOOKS);
  return inks ? `<span class="tint" style="--ink:linear-gradient(90deg,${inks.map((c) => `#${c}`).join(",")})">${safe(small(text))}</span>` : safe(small(text));
}
/** a text of content/*.json: {place.farm:The farm} is a word in a gradient */
const words = (t) => String(here(t) ?? "").split(/(\{[a-z.]+:[^}]+\})/).map((p) => { const m = p.match(/^\{([a-z.]+):([^}]+)\}$/); return m ? tinted(m[2], m[1]) : safe(small(p)); }).join("");
/** the realm's own arrows and signs (flat.py UP, GEAR ...), white with a dark foot */
const SIGNS = { left: "...#.... ..##.... .####### ######## ######## .####### ..##.... ...#....", right: "....#... ....##.. #######. ######## ######## #######. ....##.. ....#...", up: "...##... ..####.. .######. ######## ..####.. ..####.. ..####.. ..####..", down: "..####.. ..####.. ..####.. ..####.. ######## .######. ..####.. ...##...", yes: "........ ......## .....### ##..###. #####... .###.... ..#..... ........", plus: "...##... ...##... ...##... ######## ######## ...##... ...##... ...##...", no: "........ .##..##. .######. ..####.. ..####.. .######. .##..##. ........" };
function sign(name, ink = "#fff") {
  const dots = SIGNS[name].split(" ").flatMap((r, y) => [...r].flatMap((c, x) => (c === "#" ? [[x, y]] : []))), at = (dy) => dots.map(([x, y]) => `M${x} ${y + dy}h1v1h-1z`).join("");
  return `<svg class="sign" viewBox="0 0 8 9" shape-rendering="crispEdges" aria-hidden="true"><path d="${at(1)}" fill="#3a3a3a"/><path d="${at(0)}" fill="${ink}"/></svg>`;
}
/** nothing in the window comes along with the mouse: a picture held and pulled would hang on it like a loose piece (the window itself still moves by its top) */
addEventListener("dragstart", (e) => e.preventDefault());
/** THE LOADING SCREEN, the same as in the game (the HaveN Resource Pack's: own.py LOADING, 270 units high): the town, somebody large at the right, the title, and the box with the squares, the bar and a tip.
 *  Once here for both places it stands in: the launcher's page until Minecraft's window is there, and over Minecraft until the world is (cover.html) */
const SCENES = ["town", "street", "shops", "harbour", "forge"];
const scene = (k) => { const n = SCENES[k % SCENES.length]; return `<div class="scene"><img src="art/load_${n}.jpg" alt=""><img class="guest" src="art/load_${n}_guest.png" alt=""></div>`; };
const loadBox = (name, says, tip) => `<div class="load-low"></div><div class="load-top" data-tauri-drag-region></div><img class="load-title" src="art/title_game.png" alt="HaveN Minecraft Bedrock"><div class="load-box"><i class="load-spin"></i><div><div class="load-says"><span id="name">${name}</span><span id="says" aria-live="polite">${says}</span></div><div class="load-bar" role="progressbar" aria-label="loading" aria-valuemin="0" aria-valuemax="100"><i id="bar"></i></div><div class="load-tip" id="tip">${tip}</div></div></div>`;
