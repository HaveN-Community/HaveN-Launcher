"""java_facts.txt for src-tauri/src/java_more.rs: what the two Minecrafts call the same thing, beyond pictures. Names only, no text, picture or sound of the game.
python3 -I docs/make/java_facts.py <folder with all.json, models.json, en.json> <java_facts.txt>
all.json: lists out of the installed Bedrock (its sounds by event, the keys and words of en_US, its tiles) and Java's sounds by event. models.json, states.json and en.json: Java's models, blocks and words (misode/mcmeta).
s  a sound of Java, and the same one of Bedrock where it lies at another place       v  an event of Java, and Bedrock's
w  the key of a word in Java, and the keys of the same word in Bedrock               t  a tile of Bedrock and its pictures (blocks that look a little different each time need them)
m  a model of Java: which pictures it has that only its own block uses       b  the names of all blocks
p  the pictures of Java that Bedrock has no place for"""
import collections, json, re, sys
IN, OUT = sys.argv[1:3]; A = json.load(open(IN + "/all.json")); en = json.load(open(IN + "/en.json")); M = json.load(open(IN + "/models.json")); L = []
jp, bp, lang = A["jp"], A["bp"], A["lang"]; B = set(sum(bp.values(), [])) | set(A["files"]); short = lambda p: p[7:]
# ---- sounds
allj = sorted(set(sum(jp.values(), []))); same = {p for p in allj if "sounds/" + p in B}; taken = {"sounds/" + p for p in same}; by = collections.defaultdict(list)
plain = lambda s: re.sub(r"[_\-]", "", s.lower()); words = lambda p: set(re.split(r"[/_0-9]+", p.lower())) - {"", "mob", "block", "sounds"}
for b in B - taken: by[plain(b.rsplit("/", 1)[-1])].append(b)
moved = {}
for p in allj:
    if p in same: continue
    near = sorted(by.get(plain(p.rsplit("/", 1)[-1]), []), key=lambda b: -len(words(b.rsplit("/", 1)[0]) & words(p)))
    if near and words(near[0].rsplit("/", 1)[0]) & words(p): moved[p] = near[0]; L.append(f"s {p} {short(near[0])}")
where = lambda p: "sounds/" + p if p in same else moved.get(p); events = collections.defaultdict(set)
for e, l in bp.items():
    for f in set(l): events[f].add(e)
ev = 0
for e, l in sorted(jp.items()):
    mine = {where(p) for p in l} - {None}; c = collections.Counter(b for f in mine for b in events[f])
    like = lambda b: len(words(b.replace(".", "/")) & words(e.replace(".", "/")) | ({1} if b.startswith(("random.", "dig.", "step.", "mob.")) else set())); best = sorted(c, key=lambda b: (-c[b] / len(mine | set(bp[b])), -like(b), b))[:1]
    if best and c[best[0]] / len(mine | set(bp[best[0]])) >= .5: L.append(f"v {e} {best[0]}"); ev += 1
# ---- words
inv = collections.defaultdict(list); [inv[w].append(k) for k, w in lang.items()]; HOMES = dict(block=("tile.", "item."), item=("item.", "tile."), entity=("entity.", "item."), enchantment=("enchantment.",), effect=("potion.", "effect."), death=("death.",), container=("container.",), biome=("biome.",))
n = 0
for k, w in sorted(en.items()):
    homes = HOMES.get(k.split(".")[0]); got = [b for b in inv.get(w, []) if homes and b.startswith(homes)]
    if k in lang and homes is None and len(k) < 60 and lang[k] == w: got = [k]
    if got: L.append(f"w {k} {','.join(sorted(got)[:5])}"); n += 1
# ---- tiles
def path(x): return x if isinstance(x, str) else path(x["variations"][0]) if "variations" in x else x.get("path", "")
for t, v in sorted(A["tiles"].items()):
    x = v["textures"]; x = x if isinstance(x, list) else [x]; ps = [path(p) for p in x]
    if all(p.startswith("textures/") and " " not in p for p in ps) and not any(isinstance(p, dict) and set(p) - {"path"} for p in x): L.append(f"t {t} {','.join(p[9:] for p in ps)}" + ("" if isinstance(v["textures"], list) else " 1"))
# ---- models
ref = lambda r: re.sub(r"^minecraft:", "", r if isinstance(r, str) else r.get("sprite", "") if isinstance(r, dict) else "")
def slots(m, deep=0):
    d = M.get(m, {}); up = slots(ref(d["parent"]), deep + 1) if "parent" in d and deep < 9 else {}; return {**up, **{k: ref(v) for k, v in d.get("textures", {}).items()}}
def final(s, v, deep=0): return final(s, s.get(v[1:], ""), deep + 1) if v.startswith("#") and deep < 9 else v
use, all_ = collections.defaultdict(set), {}; root = lambda m: re.sub(r"(_(top|bottom|upper|lower|side|inner|outer|post|on|off|lit|open|left|right|hinge|horizontal|vertical|inventory|stage\d+|age\d+|\d+|pressed|noside|north|south|east|west|mirrored|height\d+|slab|double))+$", "", m.split("/")[-1])
for m in M:
    if not m.startswith("block/"): continue
    s = slots(m); all_[m] = {k: final(s, v) for k, v in s.items()}
    for v in all_[m].values(): use[v].add(root(m))
k = 0
for m, s in sorted(all_.items()):
    own = {a: v for a, v in s.items() if v.startswith("block/") and (use[v] == {root(m)} or v[6:] == m[6:] or v[6:].startswith(m[6:] + "_"))}
    if own: L.append(f"m {m[6:]} " + " ".join(f"{a}={v[6:]}" for a, v in sorted(own.items()))); k += 1
known = {l.split()[1] for l in open(OUT.replace("java_facts", "java_names"), encoding="utf-8") if l.strip()}; java = [p for p in json.load(open(IN + "/java.json")) if p.split("/")[0] in ("block", "item", "entity") and p.split("/", 1)[1] not in known]
L.append("p all " + ",".join(sorted(java)))
L.append("b all " + ",".join(sorted(json.load(open(IN + "/states.json")))))
open(OUT, "w", encoding="utf-8").write("\n".join(L) + "\n"); print("sounds moved", len(moved), "of", len(allj) - len(same), "| events", ev, "of", len(jp), "| words", n, "| models", k, "| lines", len(L), "bytes", sum(map(len, L)))
