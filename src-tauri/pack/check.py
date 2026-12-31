"""Looks the made pack over before it goes anywhere: every JSON readable, every picture there, every name found. Run: python3 check.py"""
import json
import re
from pathlib import Path

PACK = Path(__file__).parent / "HaveN Vanilla"
bad, names = [], {}
ui = {f.name: json.loads(f.read_text()) for f in (PACK / "ui").glob("*.json")}
for f, d in ui.items():
    if f[0] != "_":
        names[d["namespace"]] = {k.split("@")[0] for k in d if k != "namespace"}
text = json.dumps(ui)
for n in set(re.findall(r'@?(haven_vanilla\.(?!json)[a-z_0-9]+)', text)):
    if n.split(".")[1] not in names["haven_vanilla"]:
        bad.append(f"no element {n}")
for t in set(re.findall(r'"(textures/ui/[A-Za-z0-9_/-]+)"', text)):
    if not (PACK / f"{t}.png").is_file():
        bad.append(f"no picture {t}")
used = set(re.findall(r'textures/ui/(haven_vanilla/[a-z_0-9]+)', text))
for f in (PACK / "textures/ui/haven_vanilla").glob("*.png"):
    if f"haven_vanilla/{f.stem}" not in used:
        bad.append(f"never used: {f.name}")
rust = (Path(__file__).parent.parent / "src/vanilla.rs").read_text()
m = json.loads((PACK / "manifest.json").read_text())
if m["header"]["uuid"] not in rust or json.dumps(m["header"]["version"]) not in rust:
    bad.append("src/vanilla.rs has another number or version")
print("\n".join(bad) or f"fine: {len(ui)} screens' files, {len(used)} pictures of its own")
raise SystemExit(bool(bad))
