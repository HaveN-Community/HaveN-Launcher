"""Draws the small pictures Minecraft's own menus stretch over their buttons, lists, tabs and text fields, in HaveN's look (ui/style.css).
All of them are drawn here, pixel by pixel; none is taken from the game. Run: python3 skin.py"""
from pathlib import Path
from PIL import Image

OUT = Path(__file__).parent / "skin"
CLEAR = (0, 0, 0, 0)
WHITE = "#ffffff"
# line, rim, face, foot: the same four colours as .btn in ui/style.css
HUES = {
    "primary": ("#1a2c1c", "#97b983", "#557f45", "#335632"),
    "neutral": ("#17223a", "#8caace", "#4a6c9c", "#2c4570"),
    "secondary": ("#2b2b2b", "#a8a8a8", "#757575", "#505050"),
    "destructive": ("#2e141b", "#c98070", "#8f4340", "#5a2832"),
    "gold": ("#33200f", "#d0ac5c", "#a67a30", "#6c431d"),
}
GRAY = ("#2b2b2b", "#8b8b8b", "#757575", "#505050")


def rgb(c):
    return c if isinstance(c, tuple) else tuple(int(c[k:k + 2], 16) for k in (1, 3, 5)) + (255,)


def light(c, by):
    r = rgb(c)
    to = 255 if by > 0 else 0
    return tuple(round(v + (to - v) * abs(by)) for v in r[:3]) + (255,)


def rings(size, colours, middle):
    """one ring of a colour inside the other, then the middle"""
    w, h = size
    im = Image.new("RGBA", size, rgb(middle))
    for k, c in enumerate(colours):
        for x in range(k, w - k):
            for y in (k, h - 1 - k):
                im.putpixel((x, y), rgb(c))
        for y in range(k, h - k):
            for x in (k, w - 1 - k):
                im.putpixel((x, y), rgb(c))
    return im


def button(size, hue, white=False, feet=0, lift=0.0, down=False):
    line, rim, face, foot = hue
    if down:
        rim, face = foot, light(face, -0.18)
    rim, face = light(rim, lift), light(face, lift)
    w, h = size
    edge = 1 if white else 0
    im = Image.new("RGBA", size, rgb(WHITE) if white else rgb(line))
    for y in range(edge, h - edge):
        for x in range(edge, w - edge):
            im.putpixel((x, y), rgb(line))
    top, left, right, low = edge + 1, edge + 1, w - edge - 2, h - edge - 2
    for y in range(top, low + 1):
        for x in range(left, right + 1):
            if y > low - feet:
                c = foot
            elif y == top or x == left:
                c = rim
            elif x == right or y == low - feet:
                c = light(face, 0.12) if feet else light(face, -0.12)
            else:
                c = face
            im.putpixel((x, y), rgb(c))
    return im


def flat(size, colours):
    """rows from top to bottom; the last colour fills what is left"""
    im = Image.new("RGBA", size)
    for y in range(size[1]):
        for x in range(size[0]):
            im.putpixel((x, y), rgb(colours[min(y, len(colours) - 1)]))
    return im


def save(name, im):
    im.save(OUT / f"{name}.png")


def wait():
    """the launcher's nine squares, one lit after the other (.sq in pages.css), instead of the little ring Minecraft turns while it loads"""
    ring = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)]
    steps = [(0, "#f4ffdf"), (0.12, "#aeee7a"), (0.35, "#3b7d46"), (1, "#263229")]

    def colour(t):
        for (a, one), (b, two) in zip(steps, steps[1:]):
            if t <= b:
                k = (t - a) / (b - a)
                return tuple(round(x + (y - x) * k) for x, y in zip(rgb(one)[:3], rgb(two)[:3]))

    frames, many, big = [], 16, 4
    for f in range(many):
        im = Image.new("P", (11 * big, 11 * big), 255)
        table = [0] * 768
        for k, (x, y) in enumerate(ring):
            table[k * 3:k * 3 + 3] = colour((f / many - k / 8) % 1)
            im.paste(k, (x * 4 * big, y * 4 * big, (x * 4 + 3) * big, (y * 4 + 3) * big))
        im.putpalette(table)
        frames.append(im)
    frames[0].save(OUT.parent / "wait.gif", save_all=True, append_images=frames[1:], duration=75, loop=0, transparency=255, disposal=2)


def main():
    wait()
    OUT.mkdir(exist_ok=True)
    for old in OUT.glob("*.png"):
        old.unlink()
    for name, hue in [("pressable_" + k, HUES[k]) for k in ("primary", "neutral", "secondary", "destructive")] + [("realms_pressable", HUES["gold"])]:
        tall = name.replace("pressable", "pressable_elevated")
        save(name + "_default", button((5, 5), hue))
        save(name + "_hovered", button((5, 5), hue, lift=0.14))
        save(name + "_pressed", button((5, 5), hue, down=True))
        save(name + "_focused", button((7, 7), hue, white=True))
        save(tall + "_default", button((5, 7), hue, feet=2))
        save(tall + "_hovered", button((5, 7), hue, feet=2, lift=0.14))
        save(tall + "_focused", button((7, 9), hue, white=True, feet=2))
    save("pressable_disabled", rings((3, 3), [GRAY[0]], GRAY[2]))
    low = rings((3, 5), [GRAY[0]], GRAY[2])
    for y in (2, 3):
        low.putpixel((1, y), rgb(GRAY[3]))
    save("pressable_elevated_disabled", low)
    # tabs: gray, the chosen one green, as on our own pages
    dark = HUES["secondary"]
    save("tabBar_neutral_default", button((5, 7), dark, feet=2))
    save("tabBar_neutral_default_focused", button((7, 9), dark, white=True, feet=2))
    save("tabBar_neutral_hovered", button((5, 7), dark, feet=2, lift=0.12))
    save("tabBar_neutral_pressed", button((5, 5), HUES["primary"]))
    save("tabBar_neutral_pressed_focused", button((7, 7), HUES["primary"], white=True))
    # rows of a list
    rows = {"default": ("#33353c", "#24262b", "#17181c"), "hovered": ("#5a5e6b", "#33353c", "#202127"), "pressed": ("#335632", "#3f5f37", "#26361f")}
    for name, (up, face, low) in rows.items():
        save(f"listItem_action_{name}", flat((3, 3), [up, face, low]))
    for name, (up, face, low) in (("focused", rows["default"]), ("pressed_focused", rows["pressed"])):
        im = rings((7, 7), [WHITE, CLEAR], face)
        for x in range(2, 5):
            im.putpixel((x, 2), rgb(up))
            im.putpixel((x, 4), rgb(low))
        save(f"listItem_action_{name}", im)
    save("listItem_action_disabled", flat((1, 1), ["#1c1d21"]))
    save("listItem_action_disabled_focused", rings((5, 5), [WHITE, CLEAR], "#1c1d21"))
    save("listItem_disabled_default", rings((3, 3), ["#050508"], "#1c1d21"))
    save("listItem_disabled_focused", rings((5, 5), [WHITE, "#050508"], "#1c1d21"))
    # text fields: a slot, dark inside
    save("baseTextField_default", flat((3, 5), ["#373737", "#0b0b0e", "#0b0b0e", "#17181c", "#d8dbdf"]))
    save("baseTextField_recessed_default", flat((3, 5), ["#373737", "#0b0b0e", "#0b0b0e", "#17181c", "#8b8b8b"]))
    save("baseTextField_disabled", flat((3, 5), ["#373737", "#5e5e62", "#5e5e62", "#5e5e62", "#8a8a8e"]))
    for name in ("baseTextField_focused", "baseTextField_recessed_focused"):
        im = rings((5, 7), [WHITE, "#373737"], "#17181c")
        for x in range(2, 3):
            im.putpixel((x, 2), rgb("#0b0b0e"))
        save(name, im)
    print(len(list(OUT.glob("*.png"))), "pictures")


if __name__ == "__main__":
    main()
