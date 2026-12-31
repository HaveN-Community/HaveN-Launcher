#!/bin/bash
# Takes the pictures of the front page again. Needs Xcode's command line tools and python3 with Pillow: bash docs/make/make.sh [name ...]
cd "$(dirname "$0")/../.." || exit 1
python3 -m http.server 8473 >/dev/null 2>&1 & W=$!; sleep 1
T=$(mktemp -d)
swift docs/make/shoot.swift "$T" ${@:-home friends realm settings story learn worlds 1-download 2-install 3-warning 4-allow 5-signin 6-loading}
python3 - "$T" <<'P'
import glob, os, sys
from PIL import Image
for f in glob.glob(sys.argv[1] + "/*.png"):
    i = Image.open(f).convert("RGB")
    if "home" not in f: i = i.resize((1600, 1000), Image.LANCZOS)
    i.save("docs/pictures/" + os.path.basename(f)[:-3] + "jpg", quality=86, subsampling=0, optimize=True)
P
kill $W
