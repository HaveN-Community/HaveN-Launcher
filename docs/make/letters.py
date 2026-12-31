"""The realm's letters for the debug display (src-tauri/src/display/paint.rs): each letter from space to ~ as nine bytes, its width
and its eight rows of dots, the left dot in the highest bit. Run it again when ui/art/haven.ttf changes. Needs Pillow."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
font = ImageFont.truetype(os.path.join(ROOT, "ui/art/haven.ttf"), 16)  # (at 16 every dot is two pixels wide)
out = bytearray()
for code in range(32, 127):
    image = Image.new("L", (24, 24))
    draw = ImageDraw.Draw(image)
    draw.fontmode = "1"
    draw.text((0, 0), chr(code), font=font, fill=255)
    out.append(round(font.getlength(chr(code)) / 2))
    out += bytes(sum(128 >> x for x in range(8) if image.getpixel((2 * x, 2 * y))) for y in range(8))
with open(os.path.join(ROOT, "src-tauri/src/display/letters.bin"), "wb") as f:
    f.write(out)
print(len(out), "bytes")
