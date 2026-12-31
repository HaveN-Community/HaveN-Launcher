// How words look, as in the realm: all small letters but for "HaveN", and a gradient only where the realm has one (content/colours.json comes from the realm's own tables).
const safe = (t) => String(t ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const small = (t) => String(t ?? "").toLowerCase().replace(/\bhaven\b/g, "HaveN");
const LOOKS = {};
/** a word in one of the realm's gradients: "rarity.rare", "tier.echo", "place.farm", "people.skerry", "means.go", "brand" */
function tinted(text, look) {
  const inks = look.split(".").reduce((o, k) => o?.[k], LOOKS);
  return inks ? `<span class="tint" style="--ink:linear-gradient(90deg,${inks.map((c) => `#${c}`).join(",")})">${safe(small(text))}</span>` : safe(small(text));
}
/** a text of content/*.json: {place.farm:The farm} is a word in a gradient */
const words = (t) => String(t ?? "").split(/(\{[a-z.]+:[^}]+\})/).map((p) => { const m = p.match(/^\{([a-z.]+):([^}]+)\}$/); return m ? tinted(m[2], m[1]) : safe(small(p)); }).join("");
/** the realm's own arrows and signs (flat.py UP, GEAR ...), white with a dark foot */
const SIGNS = { left: "...#.... ..##.... .####### ######## ######## .####### ..##.... ...#....", right: "....#... ....##.. #######. ######## ######## #######. ....##.. ....#...", up: "...##... ..####.. .######. ######## ..####.. ..####.. ..####.. ..####..", down: "..####.. ..####.. ..####.. ..####.. ######## .######. ..####.. ...##...", yes: "........ ......## .....### ##..###. #####... .###.... ..#..... ........", plus: "...##... ...##... ...##... ######## ######## ...##... ...##... ...##...", no: "........ .##..##. .######. ..####.. ..####.. .######. .##..##. ........" };
function sign(name, ink = "#fff") {
  const dots = SIGNS[name].split(" ").flatMap((r, y) => [...r].flatMap((c, x) => (c === "#" ? [[x, y]] : []))), at = (dy) => dots.map(([x, y]) => `M${x} ${y + dy}h1v1h-1z`).join("");
  return `<svg class="sign" viewBox="0 0 8 9" shape-rendering="crispEdges" aria-hidden="true"><path d="${at(1)}" fill="#3a3a3a"/><path d="${at(0)}" fill="${ink}"/></svg>`;
}
/** nothing in the window comes along with the mouse: a picture held and pulled would hang on it like a loose piece (the window itself still moves by its top) */
addEventListener("dragstart", (e) => e.preventDefault());
