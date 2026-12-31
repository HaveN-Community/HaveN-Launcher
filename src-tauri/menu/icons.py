"""The launcher's small signs (ui/icons.js) as pictures for its pages in Minecraft's menu, and two of its pictures in a smaller size.
Run: python3 icons.py"""
import re
from pathlib import Path
from PIL import Image

HERE = Path(__file__).parent
ART = HERE.parents[1] / "ui" / "art"
OUT = HERE / "icon"
TIMES = 4

OUT.mkdir(exist_ok=True)
text = (ART.parent / "icons.js").read_text()
for name, dots in re.findall(r'^\s{2}(\w+): "([#+. ]+)"', text, re.M):
    rows, im = dots.split(" "), Image.new("RGBA", (12, 13), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                im.putpixel((x, y + 1), (0x3a, 0x3d, 0x47, 255))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                im.putpixel((x, y), (255, 255, 255, 255) if c == "#" else (0x9a, 0xa0, 0xb0, 255))
    im.resize((12 * TIMES, 13 * TIMES), Image.NEAREST).save(OUT / f"{name}.png", optimize=True)
island = Image.open(ART / "view_island.jpg").convert("RGB")
w, h = island.size
island.crop((0, round(h * .24), w, round(h * .24) + round(w * .3))).resize((1400, 420), Image.LANCZOS).save(HERE / "tile.jpg", quality=88)
ship = Image.open(ART / "sky_ship.png").convert("RGBA")
ship.thumbnail((360, 360), Image.LANCZOS)
wide = Image.new("RGBA", (640, 360), (0, 0, 0, 0))
wide.alpha_composite(ship, ((640 - ship.width) // 2, (360 - ship.height) // 2))
wide.save(HERE / "ship.png", optimize=True)
print(len(list(OUT.glob("*.png"))), "signs")
