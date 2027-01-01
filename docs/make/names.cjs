// The pages' scripts share one room: a name that stands in two of them ("let later" in app.js and in check.js) stops the second file, and the launcher shows its safety page. node docs/make/names.cjs
const fs = require("fs"), path = require("path"), ui = path.join(__dirname, "../../ui"), html = fs.readFileSync(path.join(ui, "index.html"), "utf8"), files = [...html.matchAll(/<script[^>]*src="([^"]+\.js)"/g)].map((m) => m[1]), seen = new Map();
let bad = 0;
for (const f of files) {
  const text = fs.readFileSync(path.join(ui, f), "utf8"), names = new Set();
  for (const m of text.matchAll(/^(?:async )?(?:function\*? (\w+)|class (\w+)|(?:const|let|var) (.+))/gm)) {
    if (m[1] || m[2]) { names.add(m[1] ?? m[2]); continue; }
    // (let a = 1, b = [2, 3], c; only what stands outside every bracket and every text)
    let depth = 0, quote = "", part = "";
    const parts = [];
    for (const c of m[3]) {
      if (quote) { if (c === quote) quote = ""; continue; }
      if ("\"'`".includes(c)) { quote = c; continue; }
      if ("([{".includes(c)) depth++; else if (")]}".includes(c)) depth--; else if (!depth && c === ";") break; else if (!depth && c === ",") { parts.push(part); part = ""; continue; } else if (!depth) part += c;
    }
    for (const p of [...parts, part]) { const n = p.match(/^\s*(\w+)\s*(=|$)/)?.[1]; if (n) names.add(n); }
  }
  for (const n of names) { if (seen.has(n)) { bad++; console.log(`WRONG ${n} stands in ${seen.get(n)} and in ${f}`); } else seen.set(n, f); }
}
console.log(`${files.length} files, ${seen.size} names, ${bad} twice`);
process.exit(bad ? 1 : 0);
