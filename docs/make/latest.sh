#!/bin/bash
# Writes latest.json, the file by which launchers learn that there is a new version: bash docs/make/latest.sh <HaveN-Launcher-x.y.z.zip>
# Put the zip on the release first and this file LAST: whoever reads it gets the zip a moment later.
set -e
zip="$1"; here="$(cd "$(dirname "$0")/../.." && pwd)"
[ -f "$zip" ] || { echo "Which zip? bash docs/make/latest.sh <HaveN-Launcher-x.y.z.zip>"; exit 1; }
python3 - "$zip" "$here" <<'P'
import hashlib, json, os, plistlib, sys, zipfile
file, here = sys.argv[1:]
with zipfile.ZipFile(file) as z:
    name = next(n for n in z.namelist() if n.endswith(".app/Contents/Info.plist") and n.count("/") == 2)
    app = plistlib.loads(z.read(name))
version = app["CFBundleShortVersionString"]
if os.path.basename(file) != f"HaveN-Launcher-{version}.zip":
    sys.exit(f"The app inside is {version}, so the zip has to be called HaveN-Launcher-{version}.zip")
new = json.load(open(f"{here}/ui/content/new.json")).get(version, [])
told = {"version": version, "sum": hashlib.sha256(open(file, "rb").read()).hexdigest(), "size": os.path.getsize(file),
        "macos": app["LSMinimumSystemVersion"], "new": [title for _, title, _ in new]}
out = os.path.join(os.path.dirname(os.path.abspath(file)), "latest.json")
json.dump(told, open(out, "w"), indent=2)
print(out, json.dumps(told, indent=2), sep="\n")
P
