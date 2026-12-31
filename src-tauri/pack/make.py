"""HaveN Vanilla: a resource pack that gives the screens Minecraft still lets packs change the launcher's own look: the loading screen of a
world, the pause menu, buttons, fields and sliders, the older title screen, the moving picture behind the menus and the letters.
(The newer menus, play, settings and the first page of 1.26.71, take nothing from packs. Those the launcher changes itself: ../menu.)
Every picture here is drawn by this script or comes from HaveN's own art; nothing is taken from the game. Run: python3 make.py"""
import json
import shutil
import sys
import zipfile
from pathlib import Path
from PIL import Image

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent / "menu"))
from skin import HUES, GRAY, WHITE, flat, light, rgb, rings  # noqa: E402

ART, UI, OUT = HERE / "art", HERE.parent.parent / "ui" / "art", HERE / "HaveN Vanilla"
# (a player gets a changed pack only with a higher number here and in src/vanilla.rs)
VERSION = [1, 0, 1]
HEADER, MODULE = "6f0c2f4e-9b3d-4f7e-a1c6-2d58e07b9a14", "c41e7a90-53d2-4b6f-8e0a-97b1f3d6c825"
HV = "textures/ui/haven_vanilla/"
VIEWS = ["friends", "island", "market"]
DARK = 0.5  # as on the first page: menu/haven.css, .dim
MENU = "13.5%"  # the bars of our menu
FOOT = 48  # the lower bar of the loading screen is never lower than its words
WIDE, GAP = 150, 3  # a button for itself; between two buttons
LONG, LONGER = 90, 170  # letters of a message in full size, and in the smaller one, when the connection was lost
SHORT, MIDDLE = 44, 110  # letters that fit under the loading bar in full size, and in the smaller one
WHITE3, DIM, SKY = [1.0, 1.0, 1.0], [0.66, 0.675, 0.72], [0.624, 0.863, 1.0]


# ---- pictures

def picture(where, im, cut=None):
    f = OUT / "textures" / "ui" / f"{where}.png"
    f.parent.mkdir(parents=True, exist_ok=True)
    im.save(f, optimize=True)
    if cut is not None:
        f.with_suffix(".json").write_text(json.dumps({"nineslice_size": cut, "base_size": list(im.size)}))


def face(size, hue, lift=0.0, down=False):
    """a button without its outer line: Minecraft draws that itself, in $light_border_... (it turns white under the mouse).
    The same as .btn in ui/style.css: a light edge above and on the left, two rows of foot; pressed, one row and a dark line above"""
    line, rim, mid, foot = hue
    im = Image.new("RGBA", size, light(mid, lift))
    w, h = size
    for y in range(h):
        im.putpixel((0, y), light(rim, lift))
    for x in range(w):
        im.putpixel((x, 0), light(line if down else rim, lift))
        if down:
            im.putpixel((x, 1), light(rim, lift))
        for y in range(h - (1 if down else 2), h):
            im.putpixel((x, y), light(foot, lift))
    return im


CUT = [1, 2, 1, 2]


def window(size, hole=None, face="#c6c6c6"):
    """our gray window; with a hole, the dark panel sunk into it, whose ground Minecraft draws itself"""
    im = Image.new("RGBA", size, rgb("#050508"))
    w, h = size
    im.paste(rgb(face), (1, 1, w - 1, h - 1))
    if hole:
        l, t, r, b = hole
        for x in range(l - 1, r + 2):
            im.putpixel((x, t - 1), rgb("#373737"))
            im.putpixel((x, b + 1), rgb(WHITE))
        for y in range(t - 1, b + 1):
            im.putpixel((l - 1, y), rgb("#373737"))
            im.putpixel((r + 1, y), rgb(WHITE))
        im.paste((0, 0, 0, 0), (l, t, r + 1, b + 1))
    return im


def switch(on, white=False):
    """.switch of the settings, in the size of Minecraft's: green with the knob on the right, dark red with it on the left"""
    im = Image.new("RGBA", (30, 16), (0, 0, 0, 0))
    edge, low, fill = ("#d2f5b0", "#357024", "#4d9a35") if on else ("#7d3431", "#2a1213", "#2a1213")
    im.paste(rgb(WHITE if white else edge), (0, 1, 30, 15))
    im.paste(rgb(fill), (1, 2, 29, 14))
    im.paste(rgb(low), (1, 12, 29, 14))
    a, face_, b = ("#ffffff", "#ffffff", "#b9c4b2") if on else ("#b9bcc6", "#8d919d", "#5b5e69")
    x = 17 if on else 1
    im.paste(rgb(b), (x, 2, x + 12, 14))
    im.paste(rgb(a), (x, 2, x + 11, 13))
    im.paste(rgb(face_), (x + 1, 3, x + 11, 13))
    return im


def framed(size, hue, line=None, **how):
    """the same with its line, for the pictures that bring their own"""
    im = Image.new("RGBA", size, rgb(line or hue[0]))
    im.paste(face((size[0] - 2, size[1] - 2), hue, **how), (1, 1))
    return im


def slot(size, line="#373737", low="#ffffff", inside="#0b0b0e"):
    im = Image.new("RGBA", size, rgb(inside))
    w, h = size
    for k in range(max(w, h)):
        for at, c in (((k, h - 1), low), ((w - 1, k), low), ((k, 0), line), ((0, k), line)):
            if at[0] < w and at[1] < h:
                im.putpixel(at, rgb(c))
    return im


def waiting():
    """the two pictures Minecraft moves while nobody knows how long something takes: a light that runs through our bar, and the launcher's nine squares"""
    many, wide, high = 10, 64, 8
    light = [(0x74, 0xA7, 0x4A, 255), (0xAE, 0xEE, 0x7A, 255), (0x69, 0x98, 0x43, 255)]
    strip = Image.new("RGBA", (many * wide, high))
    for f in range(many):
        for x in range(wide):
            for y in range(1, high - 1):
                edge = y in (1, high - 2) or x in (0, wide - 1)
                at_ = 1 + round(f * (wide - 2 - 20) / (many - 1))
                row = light[0 if y == 2 else 1 if y < 5 else 2]
                strip.putpixel((f * wide + x, y), (14, 17, 16, 255) if edge else row if at_ <= x < at_ + 20 else (0x13, 0x20, 0x1A, 255))
    picture("loading_bar", strip)
    ring = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)]
    glow = [(0xF4, 0xFF, 0xDF, 255), (0xAE, 0xEE, 0x7A, 255), (0x7A, 0xB6, 0x5F, 255), (0x3B, 0x7D, 0x46, 255)] + [(0x26, 0x32, 0x29, 255)] * 4
    squares = Image.new("RGBA", (8 * 11, 11))
    for f in range(8):
        for k, (x, y) in enumerate(ring):
            squares.paste(glow[(f - k) % 8], (f * 11 + x * 4, y * 4, f * 11 + x * 4 + 3, y * 4 + 3))
    picture("haven_vanilla/wait", squares)


def pictures():
    gray, green, dark = GRAY, HUES["primary"], ("#101114", "#4a4d58", "#24262b", "#17181c")
    gray = (gray[0], "#a8a8a8", gray[2], gray[3])
    four = (4, 6)
    # the light button, and the light tab: the chosen tab is green (Minecraft uses "lighthover" and "lightpressed" for it)
    picture("button_borderless_light", face(four, gray), CUT)
    picture("button_borderless_lightpressednohover", face(four, gray, lift=0.14), CUT)
    picture("button_borderless_lighthover", face(four, green, lift=0.14), CUT)
    picture("button_borderless_lightpressed", face(four, green), CUT)
    picture("button_borderless_dark", face(four, dark), CUT)
    picture("button_borderless_darkhover", face(four, dark, lift=0.12), CUT)
    picture("button_borderless_darkpressed", face(four, dark, down=True), CUT)
    picture("button_borderless_darkpressednohover", face(four, dark, down=True), CUT)
    for name, hue in (("gray", gray), ("green", green), ("blue", HUES["neutral"])):
        picture(f"haven_vanilla/{name}", face(four, hue), CUT)
        picture(f"haven_vanilla/{name}_over", face(four, hue, lift=0.14), CUT)
        picture(f"haven_vanilla/{name}_down", face(four, hue, down=True), CUT)
    picture("button_red", face(four, HUES["destructive"]), CUT)
    # (what cannot be pressed is flat and dark, so that nobody takes it for a button)
    picture("disabledButtonNoBorder", Image.new("RGBA", (2, 2), rgb("#3a3c42")), 1)
    picture("disabledButton", rings((3, 3), ["#1c1d21"], "#3a3c42"), 1)
    six, thick = (6, 8), [2, 3, 2, 3]
    picture("classic-button", framed(six, gray), thick)
    picture("classic-button-hover", framed(six, gray, line=WHITE, lift=0.14), thick)
    picture("classic-button-pressed", framed(six, gray, line=WHITE, down=True), thick)
    # fields to write in: a slot
    picture("edit_box_indent", slot((6, 6)), 2)
    picture("edit_box_indent_hover", slot((6, 6), line=WHITE), 2)
    # sliders
    three = (3, 3)
    for name in ("slider_background", "slider_step_background"):
        picture(name, rings(three, ["#0e1110"], "#24262b"), 1)
        picture(name + "_hover", rings(three, [WHITE], "#24262b"), 1)
    for name in ("slider_progress", "slider_step_progress"):
        picture(name, rings(three, ["#0e1110"], green[2]), 1)
        picture(name + "_hover", rings(three, [WHITE], light(green[2], 0.14)), 1)
    picture("slider_button_default", framed(six, gray), thick)
    picture("slider_button_hover", framed(six, green, line=WHITE), thick)
    picture("slider_button_indent", framed(six, green, line=WHITE, down=True), thick)
    # windows: gray, with the dark panel sunk into them. The places of the holes are Minecraft's: its screens count on them
    picture("dialog_background_opaque", window((16, 16)), 4)
    for name, size, cut in (("1", (18, 101), [8, 23, 8, 76]), ("2", (18, 67), [8, 23, 8, 42]), ("3", (18, 33), [8, 23, 8, 8]), ("4", (18, 18), [8, 8, 8, 8]), ("5", (18, 61), [8, 17, 8, 42]),
                            ("6", (18, 128), [8, 23, 8, 104]), ("7", (18, 76), [8, 66, 8, 8]), ("8", (42, 42), [8, 8, 33, 33]), ("4_thin", (14, 14), [6, 6, 6, 6])):
        picture(f"dialog_background_hollow_{name}", window(size, (cut[0], cut[1], size[0] - cut[2] - 1, size[1] - cut[3] - 1)), cut)
    picture("control", Image.new("RGBA", (4, 4), rgb("#1c1d21")), 1)
    # the switches of our settings
    for name, on in (("on", True), ("off", False)):
        picture(f"toggle_{name}", switch(on))
        picture(f"toggle_{name}_hover", switch(on, white=True))
    # a hint under the mouse, and the name of a thing in the inventory
    picture("purpleBorder", rings((16, 16), ["#050508", "#4a6c9c"], "#0b0c12"), 4)
    # the loading bar, as on the launcher's own loading screen: ten pieces
    picture("haven_vanilla/bar_full", flat((1, 3), ["#74a74a", "#aeee7a", "#699843"]))
    picture("haven_vanilla/bar_empty", flat((1, 3), ["#273329", "#13201a", "#263229"]))
    cuts = Image.new("RGBA", (300, 3), (0, 0, 0, 0))
    for k in range(1, 10):
        for y in range(3):
            cuts.putpixel((k * 30 - 1, y), rgb("#0e1110"))
    picture("haven_vanilla/bar_cuts", cuts)
    waiting()
    picture("haven_vanilla/dark", Image.new("RGBA", (2, 2), rgb("#050508")))
    picture("haven_vanilla/night", Image.new("RGBA", (2, 2), rgb("#000000")))
    # the panel of our menus (the chat, a world), and the white edge of the button on the black bar
    panel = rings((5, 5), ["#0b0c12"], "#0b0c12")
    for k in range(5):
        panel.putpixel((k, 4), rgb(WHITE))
        panel.putpixel((4, k), rgb(WHITE))
    for k in range(4):
        panel.putpixel((k, 0), rgb("#373737"))
        panel.putpixel((0, k), rgb("#373737"))
    picture("haven_vanilla/panel", panel, 1)
    picture("haven_vanilla/ring", rings((5, 5), [WHITE], (0, 0, 0, 0)), 1)
    picture("haven_vanilla/head", Image.new("RGBA", (2, 2), rgb("#24262b")))
    # the realm's frame, from violet over blue to white (.tile in ../menu/pages.css), and white under the mouse
    frame, stops = Image.new("RGBA", (256, 1)), [(0, "#b45cff"), (0.3, "#7d8ff2"), (0.65, "#58c8ff"), (1, "#e8f6ff")]
    for x in range(256):
        far, (p, a), (q, b) = next((x / 255, one, two) for one, two in zip(stops, stops[1:]) if x / 255 <= two[0])
        frame.putpixel((x, 0), tuple(round(m + (n - m) * (far - p) / (q - p)) for m, n in zip(rgb(a), rgb(b))))
    picture("haven_vanilla/edge", frame)
    picture("haven_vanilla/edge_left", Image.new("RGBA", (2, 2), rgb(stops[0][1])))
    picture("haven_vanilla/edge_right", Image.new("RGBA", (2, 2), rgb(stops[-1][1])))
    for k in ("", "_left", "_right"):
        picture(f"haven_vanilla/edge_over{k}", Image.new("RGBA", (2, 2), rgb(WHITE)))
    # the black behind a line of the chat: whole at first, gone at its right end (white here, coloured there)
    shade = Image.new("RGBA", (64, 2))
    for x in range(64):
        for y in range(2):
            shade.putpixel((x, y), (255, 255, 255, round(255 * min(1, (64 - x - .5) / 24))))
    picture("haven_vanilla/shade", shade)
    # something is new: a small red square
    picture("haven_vanilla/dot", rings((6, 6), ["#050508", "#ff8a7a"], "#d8453c"))
    # the launcher's own little pictures, in their real size
    for name in ("sparkle", "cog", "castle", "person", "brush", "gem", "page", "cloud", "sun", "bulb", "film", "pencil"):
        im = Image.open(HERE.parent / "menu" / "icon" / f"{name}.png").convert("RGBA")
        picture(f"haven_vanilla/icon_{name}", im.resize((im.width // 4, im.height // 4), Image.Resampling.NEAREST))
    # the blue line under and over the picture, dark at both ends
    line, a, b = Image.new("RGBA", (256, 1)), rgb("#1c3a66"), rgb("#9fdcff")
    for x in range(256):
        far = 1 - abs(x - 127.5) / 127.5
        line.putpixel((x, 0), tuple(round(a[c] + (b[c] - a[c]) * far) for c in range(3)) + (255,))
    picture("haven_vanilla/line", line)
    # Minecraft's earth behind the oldest screens: the dark of our own menus
    picture("bg32", Image.new("RGBA", (32, 32), rgb("#0d0e13")))
    title = Image.open(UI / "title.png").convert("RGBA")
    picture("title", title)
    for name in VIEWS:
        im = Image.open(UI / f"view_{name}.jpg").convert("RGB").resize((1280, 720), Image.Resampling.LANCZOS)
        picture(f"haven_vanilla/view_{name}", im.quantize(256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG))
    # the picture behind our menus, as dark as there
    im = Image.open(HERE.parent / "menu" / "back.jpg").convert("RGB")
    k = min(im.width / 16, im.height / 9)
    im = im.crop((round((im.width - 16 * k) / 2), round((im.height - 9 * k) / 2), round((im.width + 16 * k) / 2), round((im.height + 9 * k) / 2))).resize((1280, 720), Image.Resampling.LANCZOS)
    im = im.point(lambda v: round(v * (1 - DARK)))
    picture("haven_vanilla/back", im.quantize(256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG))
    for k in range(6):
        shutil.copy(ART / f"panorama_{k}.png", OUT / "textures" / "ui" / f"panorama_{k}.png")
    (OUT / "font").mkdir()
    shutil.copy(ART / "default8.png", OUT / "font" / "default8.png")
    icon = Image.new("RGBA", (300, 300), (0, 0, 0, 0))
    h = Image.open(UI / "h.png").convert("RGBA")
    icon.paste(h, ((300 - h.width) // 2, (300 - h.height) // 2))
    icon.resize((256, 256), Image.Resampling.LANCZOS).save(OUT / "pack_icon.png", optimize=True)


# ---- screens

def at(where, **more):
    return {"anchor_from": where, "anchor_to": where, **more}


def image(name, size, **more):
    return {"type": "image", "texture": HV + name, "size": size, "keep_ratio": False, **more}


def shown(name, **more):
    return {"binding_name": name, "binding_name_override": "#visible", **more}


def screens():
    alpha = lambda a, b, secs, then: {"anim_type": "alpha", "easing": "linear", "from": a, "to": b, "duration": secs, "next": f"@haven_vanilla.{then}"}  # noqa: E731
    stay, turn = 7.0, 1.2
    gauge = lambda seen, far, **kind: {"type": "panel", "size": ["100%", 6], "layer": 1, "bindings": [shown(seen, **kind)] if seen else [], "controls": [  # noqa: E731
        {"line": image("dark", ["100%", "100%"], layer=0)},
        {"empty": image("bar_empty", ["100% - 2px", "100% - 2px"], layer=1)},
        {"full": image("bar_full", ["100% - 2px", "100% - 2px"], layer=2, clip_direction="left", clip_pixelperfect=False, bindings=[{"binding_name": far, "binding_name_override": "#clip_ratio", **kind}])},
        {"cuts": image("bar_cuts", ["100% - 2px", "100% - 2px"], layer=3)}]}
    # the picture of the loading screen: as wide as the window. What is above and below it lies under the bars (in a very narrow window it is stretched a little)
    view = {"type": "image", "size": ["100%", "56.25%x"], "min_size": ["100%", "72%"], "keep_ratio": False, "bilinear": True, "layer": 1}
    # the picture of the menus: covers the window whatever its shape, like object-fit: cover (in a very wide one it is stretched a little)
    cover = {"type": "image", "size": ["177.78%y", "100%"], "min_size": ["100%", "100%"], "keep_ratio": False, "bilinear": True, "layer": 1}
    bar = lambda where, high, layer, **more: image("dark", ["100%", high], layer=layer, **at(f"{where}_middle"), controls=[  # noqa: E731
        {"line": image("line", ["100%", 1], layer=1, **at("bottom_middle" if where == "top" else "top_middle"))}], **more)
    logo = lambda high, down: {"type": "image", "texture": "textures/ui/title", "bilinear": True, "keep_ratio": False, "size": ["213.9%y", high], "layer": 6, **at("top_middle", offset=[0, down])}  # noqa: E731
    # (by the height and not the width of the window: in a very wide one it would hang over the buttons)
    # the frame of our menus: bars of 13.5 percent, the blue lines, the logo hanging over the upper one
    frame = [{"bar_top": bar("top", MENU, 4)}, {"bar_low": bar("bottom", MENU, 4)}, {"logo": logo("18%", "0.8%")}]
    whole = {"type": "panel", "size": ["100%", "100%"]}
    ours = {
        "namespace": "haven_vanilla",
        # three pictures, one over the other. The first is always there; the second comes and stays until the third covers it; then the third goes
        "second_waits": alpha(0, 0, stay, "second_comes"),
        "second_comes": alpha(0, 1, turn, "second_stays"),
        "second_stays": alpha(1, 1, stay + turn, "second_is_gone"),
        "second_is_gone": alpha(0, 0, stay + turn, "second_waits"),
        "third_waits": alpha(0, 0, 2 * stay + turn, "third_comes"),
        "third_comes": alpha(0, 1, turn, "third_stays"),
        "third_stays": alpha(1, 1, stay, "third_goes"),
        "third_goes": alpha(1, 0, turn, "third_waits"),
        "view": view,
        "scene": {**whole, "clips_children": True, "controls": [
            {"dark": image("dark", ["100%", "100%"], layer=0)},
            {"one@haven_vanilla.view": {"texture": f"{HV}view_{VIEWS[0]}"}},
            {"two@haven_vanilla.view": {"texture": f"{HV}view_{VIEWS[1]}", "layer": 2, "anims": ["@haven_vanilla.second_waits"]}},
            {"three@haven_vanilla.view": {"texture": f"{HV}view_{VIEWS[2]}", "layer": 3, "anims": ["@haven_vanilla.third_waits"]}},
        ]},
        # behind every loading screen (ui/cover.js): the whole window, also where a television would cut off the edge
        "loading": {**whole, "controls": [{"scene@haven_vanilla.scene": {}}, {"bar_top": bar("top", "15%", 4)}, {"bar_low": bar("bottom", "17%", 4, min_size=["100%", FOOT])}, {"logo": logo("29.9%", "2%")}]},
        # behind the title screen and the messages: the same as our menu
        "menu": {**whole, "controls": [{"scene": {**whole, "clips_children": True, "layer": 0, "controls": [{"back": {**cover, "texture": HV + "back"}}]}}, *frame]},
        # behind the pause menu: the world, as dark as the picture of our menu
        "paused": {**whole, "controls": [{"night": image("night", ["100%", "100%"], alpha=DARK, layer=1)}, *frame]},
        "bar": gauge("#loading_bar_visible", "#loading_bar_percentage"),
        # nobody knows how long: a light runs through the same bar
        "run": {"type": "panel", "size": ["100%", 6], "layer": 1, "clips_children": True, "controls": [
            {"line": image("dark", ["100%", "100%"], layer=0)}, {"empty": image("bar_empty", ["100% - 2px", "100% - 2px"], layer=1)},
            {"light": image("bar_full", ["30%", "100% - 2px"], layer=2, **at("left_middle"), offset="@haven_vanilla.runs", disable_anim_fast_forward=True)},
            {"cuts": image("bar_cuts", ["100% - 2px", "100% - 2px"], layer=3)}]},
        "runs": {"anim_type": "offset", "easing": "linear", "duration": 1.7, "from": ["-30%", 0], "to": ["100%", 0], "next": "@haven_vanilla.runs"},
        "wait": {"anim_type": "flip_book", "initial_uv": [0, 0], "frame_count": 8, "frame_step": 11, "fps": 10},
        "gap": {"type": "panel", "size": ["100%", 3]},
        "space": {"type": "panel", "size": [3, 0]},
        "panel": image("panel", ["100%", "100%"], alpha=0.91),
        # the foot of a menu: 13.5 percent, like the bar behind it
        "foot": {"type": "panel", "size": ["100%", MENU], "layer": 7, **at("bottom_middle")},
    }

    # ---- loading: Minecraft's own words, bar and buttons with their own bindings; the places are those of our loading screen
    words = lambda name, base, more: {f"{name}@progress.{base}": {"layer": 2, "offset": [0, 0], **at("center"), **more}}  # noqa: E731
    upto = lambda n: f"(('%.{n}s' * #progress_text) = #progress_text)"  # noqa: E731
    said = lambda name, scale, when: words(name, "progress_bar_text", {  # noqa: E731
        "localize": False, "size": ["default", "default"], "max_size": ["100%", 24], "color": DIM, "font_scale_factor": scale, "text_alignment": "center", **at("top_middle"),
        "bindings": [{"binding_name": "$progress_text_binding"}, {"binding_type": "view", "source_property_name": when, "target_property_name": "#visible"}]})
    # (Minecraft puts what is narrower than its column at the left edge, seen in the game: so every row is as wide as the column, and what is in it stands in its middle)
    middle = lambda wide, high, inside, **more: {"type": "panel", "size": ["100%", high], "controls": [{"inside": {"type": "panel", "size": [wide, high], "controls": inside, **more}}]}  # noqa: E731
    foot = {
        "size": ["100%", "17%"], "min_size": ["100%", FOOT], **at("bottom_middle"), "layer": 6,
        "controls": [
            {"middle": {"type": "stack_panel", "orientation": "vertical", "size": ["100%", "100%c"], **at("center"), "controls": [
                {"title": {"type": "panel", "size": ["100%", 10], "controls": [words("progress_title_text", "progress_title_text", {"size": ["default", 10], "max_size": ["100%", 10], "color": WHITE3, "bindings": [
                    {"binding_name": "$title_text_binding"}, {"binding_name": "#server_transfer_title_alpha", "binding_name_override": "#alpha"}]})]}},
                {"gap_1@haven_vanilla.gap": {}},
                {"bars": middle("56%", 6, [{"bar@haven_vanilla.bar": {}}, {"moving@haven_vanilla.run": {"bindings": [shown("#bar_animation_visible")]}}])},
                {"gap_2@haven_vanilla.gap": {}},
                # (a word or two in full size; Minecraft's tips have up to 143 letters, in other languages more: those smaller, so that nothing is cut off)
                {"text": middle(f"92.2% - {2 * (66 + 6)}px", 18, bindings=[shown("#server_transfer_body_visible")], inside=[
                    said("progress_bar_text", 1.0, upto(SHORT)), said("long_text", 0.65, f"((not {upto(SHORT)}) and {upto(MIDDLE)})"), said("longest_text", 0.55, f"(not {upto(MIDDLE)})")])},
            ]}},
            {"cancel": {"type": "panel", "size": [66, 26], "layer": 3, **at("right_middle", offset=["-3.9%", 0]), "controls": [
                {"edge": image("ring", ["100%", "100%"], layer=9, bindings=[shown("#cancel_visible")])},
                {"modal_button_panel@$modal_button_panel_type": {"size": ["100%", "100%"]}}]}},
        ],
    }
    panel = lambda kind: [{"world_modal_progress_panel@progress.world_modal_progress_panel": {"$modal_button_panel_type": f"progress.{kind}"}}]  # noqa: E731
    icon, pop = [{"mobile_data_icon@progress.mobile_data_icon": {}}], [{"popup_dialog_factory@progress.popup_dialog_factory": {}}]
    # (joining a realm: Minecraft also says which part of the world its server stands in, and how far away it is. That goes to the left, across from Cancel)
    region = [{"server_region_connected": {"type": "stack_panel", "orientation": "horizontal", "size": ["100%c", 10], "layer": 8, **at("bottom_left", offset=["3.9%", "-8.5% + 5px"]), "bindings": [shown("#server_region_connected_visible")], "controls": [
        {"server_region_ping_icon": {"type": "image", "texture": "#server_region_ping_icon", "size": [8, 8], "bindings": [{"binding_name": "#server_region_ping_icon", "binding_name_override": "#texture"}]}},
        {"space@haven_vanilla.space": {}},
        {"server_region_connected_text": {"type": "label", "text": "#server_region_text", "color": DIM, "font_scale_factor": 0.7, "size": ["default", 7], "bindings": [{"binding_name": "#server_region_text"}]}}]}}]
    # (Retry and Cancel beside each other need more room than Cancel alone: they stand over the foot, in the middle)
    again = [{"again": {"type": "panel", "size": [220, 30], "layer": 7, **at("bottom_middle", offset=[0, "-20%"]), "controls": [{"abort_button@progress.abort_button": {}}, {"retry_button@progress.retry_button": {}}]}}]
    progress = {
        "abort_button": {"size": [104, 26], "offset": [-54, 0]}, "retry_button": {"size": [104, 26], "offset": [54, 0]},
        "namespace": "progress",
        "world_modal_progress_panel": foot,
        "world_convert_modal_progress_screen_content": {"controls": icon + panel("modal_button_panel") + pop},
        "realms_loading_world_modal_progress_screen_content": {"controls": icon + panel("modal_button_panel") + pop + region},
        "world_save_modal_progress_screen_content": {"controls": panel("modal_button_panel") + again + [{"save_icon@progress.auto_save": at("bottom_left", offset=[14, -8])}] + pop},
    }
    # (what is deleted, fetched or joined, and everything Minecraft gives no page of its own: the same page)
    progress["progress_screen"] = {"$screen_bg_content": "haven_vanilla.loading"}
    progress["progress_screen_content"] = progress["modal_screen_content"] = {"controls": panel("modal_button_panel") + pop}
    for name in ("world_loading", "overworld_loading", "nether_loading", "theend_loading", "realms_stories_loading", "world_convert_modal", "world_saving"):
        progress[f"{name}_progress_screen"] = {"$screen_bg_content": "haven_vanilla.loading"}

    # (a world with packs: which of them to download. Our window: the title, Minecraft's words on the dark panel, its buttons. It stands on the lower edge, so the logo stays free;
    # it is wider than the bar behind it, so that nothing of that looks out beside it)
    told = lambda name, text, colour, **more: {name: {"type": "label", "layer": 1, "size": ["100%", "default"], "color": colour, "text": text, "font_scale_factor": 0.8, "bindings": [{"binding_name": text}], **more}}  # noqa: E731
    small_gap = {"type": "panel", "size": [0, 3]}
    pick = lambda name, kind, **more: {f"{name}@popup_dialog.popup_dialog_button{kind}": {"size": ["100%", 20], "$button_font_scale_factor": 0.75, "$pressed_button_name": f"${name}_press", "$button_text": f"${name}_text", **more}}  # noqa: E731
    bound = {"$button_binding_condition": "once", "$button_text_binding_type": "global"}
    progress["simple_popup_dialog_base"] = {
        "size": ["62%", "100%c"], "min_size": [270, 0], "max_size": ["100%", "100% - 4px"], **at("bottom_middle", offset=[0, -3]), "controls": [
            {"window": {"type": "image", "texture": "textures/ui/dialog_background_opaque", "size": ["100%", "100%c + 14px"], "layer": 1, "controls": [
                {"content_panel": {"type": "stack_panel", "orientation": "vertical", "size": ["100% - 18px", "100%c"], "layer": 1, "controls": [
                    {"title": {"type": "label", "size": ["100%", 10], "color": "$title_text_color", "shadow": False, "text": "$title_text"}}, {"gap_1": small_gap},
                    {"words": {"type": "image", "texture": HV + "panel", "size": ["100%", "100%c + 10px"], "controls": [{"lines": {"type": "stack_panel", "orientation": "vertical", "size": ["100% - 14px", "100%c"], "controls": [
                        told("description", "$description_text", WHITE3), told("description2", "$description_text2", DIM, ignored="(not $has_second_line)")]}}]}}, {"gap_2": small_gap},
                    pick("top_button", "_with_binding", **bound, ignored="(not $use_top_button)"), {"gap_3": {"type": "panel", "size": [0, 2], "ignored": "(not $use_top_button)"}},
                    pick("middle_button", "_with_binding", **bound), {"gap_4": {"type": "panel", "size": [0, 2]}}, pick("bottom_button", "")]}}]}}]}

    # ---- the screens that Minecraft made one by one and that only wait as well: their own words and buttons at the foot of the same page
    beside = lambda high, inside: middle("56%", high, inside, max_size=[f"100% - {2 * (66 + 16)}px", high])  # (never as wide that it reaches the button)  # noqa: E731
    page = lambda title, bar, text, more=(): {"type": "panel", "size": ["100%", "17%"], "min_size": ["100%", FOOT], **at("bottom_middle"), "layer": 6, "controls": [  # noqa: E731
        {"middle": {"type": "stack_panel", "orientation": "vertical", "size": ["100%", "100%c"], **at("center"), "controls": [
            {"title": beside(10, title)}, {"gap_1@haven_vanilla.gap": {}},
            {"bars": beside(6, bar)}, {"gap_2@haven_vanilla.gap": {}},
            {"text": beside(18, text)}]}}, *more]}
    label = lambda text, colour, bound=(), **more: {"type": "label", "text": text, "color": colour, "shadow": True, "layer": 2, "text_alignment": "center", "size": ["default", "default"], "max_size": ["100%", 18], **at("top_middle"), "bindings": list(bound), **more}  # noqa: E731
    once = lambda name: [{"binding_name": name, "binding_condition": "once"}]  # noqa: E731
    behind = {"$screen_bg_content": "haven_vanilla.loading"}
    runs = [{"moving@haven_vanilla.run": {}}]
    # (saving a purchase, asking a service)
    simple = {"namespace": "simple_inprogress", "simple_inprogress_screen": behind, "main_panel": page(
        [{"title": label("#in_progress_title", WHITE3, [{"binding_name": "#in_progress_title"}])}], runs,
        [{"main_content": {**label("$in_progress_text_binding", DIM, once("$in_progress_text_binding")), "$in_progress_text_binding": "#in_progress_text_binding"}}])}
    adhoc = {"namespace": "adhoc_inprogress", "adhoc_inprogress_screen": behind, "main_panel": page(
        [{"title": label("#adhoc_title", WHITE3, [{"binding_name": "#adhoc_title"}])}], runs, [{"main_content": label("thirdPartyConsole.adhoc.inprogress", DIM)}])}
    # (a world goes up to a realm or comes down from one)
    over_foot = {"layer": 7, "anchor_from": "top_middle", "anchor_to": "bottom_middle", "offset": [0, -8]}
    seen_as = lambda name: [shown(name)]  # noqa: E731
    upload = {"namespace": "file_upload", "file_transmission_screen": behind, "common_label": {"shadow": True},
              "single_title_panel": {"controls": [{"center@file_upload.common_label": {"layer": 1, "$label_binding_name": "#single_title_label", "color": WHITE3}}]},
              "dual_title_panel": {"controls": [{f"{side}@file_upload.common_label": {"layer": 1, **at(f"top_{side}"), "$label_binding_name": f"#dual_title_{side}_label", "color": WHITE3}} for side in ("left", "right")]},
              "progress_text_panel": {"size": ["100%", 10]}, "message_text_panel": {"size": ["100%", 10]},
              "warning_content_panel": {"controls": [{"message": label("progressScreen.noWifi.mobileDataWarning", DIM, font_scale_factor=0.65)}]},
              "file_upload_content": {"controls": [{"content": page(
                  [{"title@file_upload.upload_title_panel": {"layer": 2, "size": ["100%", 10]}}],
                  [{"bar": gauge("#progress_visible", "#progress_percentage")}],
                  [{"going": {"type": "panel", "size": ["100%", "100%"], "bindings": seen_as("#upload_content_visible"), "controls": [
                      {"message@file_upload.message_text_panel": {"layer": 1, **at("top_middle")}}, {"description@file_upload.progress_text_panel": {"layer": 1, **at("top_middle")}}]}},
                   {"warning@file_upload.warning_content_panel": {"bindings": seen_as("#warning_content_visible")}}],
                  [{"buttons": {"type": "panel", "size": [66, 26], "layer": 3, **at("right_middle", offset=["-3.9%", 0]), "controls": [
                      {"cancel@file_upload.cancel_button": {"bindings": seen_as("#cancel_button_visible")}}]}},
                   {"play@file_upload.lets_go_button": {"size": [150, 26], **over_foot, "bindings": seen_as("#play_button_visible")}},
                   {"both@file_upload.continue_or_cancel_button": {"size": [220, 26], **over_foot, "bindings": seen_as("#warning_button2_visible")}}])}]}}
    # (something from the shop is fetched)
    shop = {"namespace": "store_progress", "store_progress_screen": {"$screen_background_control": "haven_vanilla.loading"}, "screen_content": {"controls": [{"content": page(
        [{"title": label("store.progress.dialog.title", WHITE3)}], [{"bar": gauge("", "#progress_percentage", binding_type="global", binding_condition="always_when_visible")}],
        [{"tooltip_text": label("#tooltip_text", DIM, [{"binding_name": "#tooltip_text"}])}])}]}}
    # the small moving pictures in lists and pop-ups: ours are in colour, so nothing is laid over them
    plain = {"color": [1.0, 1.0, 1.0, 1.0]}
    squares = {"texture": HV + "wait", "uv": "@haven_vanilla.wait", "uv_size": [11, 11], "size": [11, 11]}
    progress.update(progress_loading_bars=plain, progress_loading_spinner=squares)
    waits = {
        "simple_inprogress_screen.json": simple, "adhoc_inprogess_screen.json": adhoc, "file_upload_screen.json": upload, "store_progress_screen.json": shop,
        "store_common.json": {"namespace": "common_store", "progress_loading_bars": plain, "progress_loading_spinner": squares},
        "persona_sdl.json": {"namespace": "persona_sdl", "loading_progress_bars": squares},
        "resource_packs_screen.json": {"namespace": "resource_packs", "progress_loading_bars": plain}, "play_screen.json": {"namespace": "play", "progress_loading_bars": plain},
        "auto_save_info_screen.json": {"namespace": "auto_save_info", "auto_save_info_screen": {"$screen_bg_content": "haven_vanilla.menu"}},
        "realms_stories_transition_screen.json": {"namespace": "realms_stories_transition", "realms_stories_transition_screen": behind},
    }

    # ---- the title screen and the pause menu: the layout of the launcher's own first page (ui/style.css, ../menu/pages.css). On the left a big picture, Play and
    # Settings under it, a row of small ones; on the right the dark panel, with the player's figure; the rest in the foot bar.
    # Only what a button does is Minecraft's: the names it listens to, and its word on whether something is there
    hue = lambda name: {"$default_button_texture": HV + name, "$hover_button_texture": f"{HV}{name}_over", "$pressed_button_texture": f"{HV}{name}_down"}  # noqa: E731
    green, blue = hue("green"), hue("blue")
    ours["face_icon"] = {"type": "image", "texture": "$face_icon", "size": "$face_size", "layer": 2, "keep_ratio": True}
    # the inside of a button: a little picture and a word, in the middle
    ours["face"] = {"type": "stack_panel", "orientation": "horizontal", "size": ["100%c", "100%"], "layer": 2, "$face_size|default": [9, 9.75], "$face_scale|default": 0.8, "controls": [
        {"picture": {"type": "panel", "size": ["100%c", "100%"], "controls": [{"icon@haven_vanilla.face_icon": {}}]}},
        {"space": {"type": "panel", "size": [4, "100%"]}},
        {"word": {"type": "panel", "size": ["100%c", "100%"], "controls": [{"text": {"type": "label", "text": "$face_text", "color": "$text_color", "shadow": True, "font_scale_factor": "$face_scale", "size": ["default", "default"], "layer": 2}}]}}]}
    dot = lambda when: {"dot": image("dot", [6, 6], layer=12, **at("top_right", offset=[2, -2]), bindings=[shown(when)])}  # noqa: E731
    # one button. when: Minecraft's own word on whether it is there
    push = lambda name, icon, word, does, when=None, colour=None, wide="fill", also=(), **more: {name: {"type": "panel", "size": [wide, "100%"], **({"bindings": [when if isinstance(when, dict) else shown(when)]} if when else {}), "controls": [  # noqa: E731
        {f"{name}_button@common_buttons.light_content_button": {"size": ["100%", "100%"], "$pressed_button_name": does, "$button_content": "haven_vanilla.face", "$face_icon": HV + "icon_" + icon, "$face_text": word, "$button_tts_header": word, "$focus_id": f"haven_{name}", **(colour or {}), **more}}, *also]}}
    aside = lambda n: {f"space_{n}": {"type": "panel", "size": [GAP, "100%"]}}  # noqa: E731
    def row(*all_):  # beside each other. A button that is not there takes its space with it
        out = []
        for n, one in enumerate(all_):
            (name, what), = one.items()
            gap = {f"{name}_gap": {"type": "panel", "size": [GAP, "100%"], **({"bindings": what["bindings"]} if what.get("bindings") else {})}}
            out += [gap, one] if n else [one]
        return {"type": "stack_panel", "orientation": "horizontal", "size": ["100%", "9.7%"], "min_size": [0, 19], "controls": out}
    BIG = {"$face_scale": 1.25, "$face_size": [13, 14.1], "$button_focus_precedence": 1}
    MID = {"$face_scale": 1.0, "$face_size": [10, 10.8]}
    left = {"type": "panel", "size": ["68.3%", "64%"], "layer": 1, **at("top_left", offset=["1.86%", "20.5%"])}
    right = {"type": "panel", "size": ["27.2%", "64%"], "layer": 1, **at("top_right", offset=["-1.86%", "20.5%"])}
    # the big picture: the three views of the loading screen, one after the other, in the realm's own frame
    edges = lambda how: [{"top": image(how, ["100%", 2], layer=6, **at("top_middle"))}, {"low": image(how, ["100%", 2], layer=6, **at("bottom_middle"))},  # noqa: E731
                         {"left": image(how + "_left", [2, "100%"], layer=6, **at("left_middle"))}, {"right": image(how + "_right", [2, "100%"], layer=6, **at("right_middle"))}]
    ours["hero_edge"] = {**whole, "controls": edges("edge")}
    ours["hero_edge_over"] = {**whole, "controls": edges("edge_over")}
    ours["hero"] = {**whole, "controls": [
        {"views": {"type": "panel", "size": ["100% - 4px", "100% - 4px"], "clips_children": True, "layer": 1, "controls": [{"scene@haven_vanilla.scene": {}}]}},
        {"strip": image("dark", ["100% - 4px", 33], alpha=0.85, layer=5, **at("bottom_middle", offset=[0, -2]), controls=[
            {"name": {"type": "label", "text": "HaveN clash", "color": SKY, "shadow": True, "font_scale_factor": 1.5, "layer": 2, "size": ["default", 15], **at("top_left", offset=[8, 5])}},
            {"says": {"type": "label", "text": "$hero_says", "color": DIM, "shadow": True, "font_scale_factor": 0.8, "layer": 2, "size": ["default", 8], **at("top_left", offset=[8, 21])}}])}]}
    ours["hero_button@common.button"] = {"$pressed_button_name|default": "", "$hero_says|default": "", "$button_tts_header": "HaveN clash", "$focus_id": "haven_hero", "controls": [
        {"default@haven_vanilla.hero_edge": {}}, {"hover@haven_vanilla.hero_edge_over": {}}, {"pressed@haven_vanilla.hero_edge_over": {}}, {"hero@haven_vanilla.hero": {}}]}
    # the panel with the player: the name, the figure, and the way to its clothes
    def figure(viewer, name_shown, does, when, *more):
        under = [push("clothes", "brush", "skins", does, when=when, colour=blue, wide="100%"), *more]; high = 20 * len(under) + GAP * (len(under) - 1)
        low = [{f"line_{n}": {"type": "panel", "size": ["100%", 20], **at("top_middle", offset=[0, n * (20 + GAP)]), "controls": [one]}} for n, one in enumerate(under)]
        return {**right, "type": "input_panel", "button_mappings": [{"from_button_id": "button.controller_select", "to_button_id": does, "mapping_type": "global", "scope": "controller"}], "controls": [
            {"back@haven_vanilla.panel": {"layer": 0}},
            {"head": image("head", ["100% - 2px", 20], layer=1, **at("top_middle", offset=[0, 1]), controls=[
                {"name": {"type": "label", "text": "#playername", "color": WHITE3, "shadow": True, "font_scale_factor": 0.8, "layer": 2, "size": ["default", 8], "max_size": ["100% - 8px", 8], **at("left_middle", offset=[5, 0]), "bindings": [{"binding_name": "#playername"}, *name_shown]}}])},
            {"figure": {"type": "panel", "size": ["100% - 8px", f"100% - {32 + high}px"], "layer": 2, **at("top_middle", offset=[0, 23]), "controls": [{f"viewer_panel@{viewer}": {"size": ["100%", "100%"], **at("bottom_middle"), "offset": [0, 0]}}]}},
            {"low": {"type": "panel", "size": ["100% - 12px", high], "layer": 3, **at("bottom_middle", offset=[0, -6]), "controls": low}}]}
    pause = {
        "namespace": "pause",
        "pause_screen": {"variables": [
            {"requires": "$ignore_edu_pause", "$screen_content": "pause.pause_screen_content", "$screen_bg_content": "haven_vanilla.paused"},
            {"requires": "(not $ignore_edu_pause)", "$screen_content": "edu_pause.pause_screen_content"}]},
        "skin_viewer_panel/paper_doll_name_tag": {"ignored": True},
        "quit_button": {**blue, "size": ["26%", 22], "min_size": [124, 22], "anchor_from": "left_middle", "anchor_to": "left_middle", "offset": ["1.86%", 0]},
        "top_right_panel": {"offset": ["-1.86%", 6]},
        "pause_screen_content": {"controls": [
            # (the world is seen above the buttons, as dark as our menu's picture)
            {"mine": {**left, "controls": [{"rows": {"type": "stack_panel", "orientation": "vertical", "size": ["100%", "100%"], "controls": [
                {"world": {"type": "panel", "size": ["100%", "fill"]}},
                {"first": row(push("go_on", "sparkle", "back to the game", "button.menu_continue", colour=green, wide="73.4%", **BIG), push("settings", "cog", "settings", "button.menu_settings", **MID))},
                {"between": {"type": "panel", "size": ["100%", GAP]}},
                {"second": row(
                    push("friends", "person", "friends", "button.friends_drawer", when=shown("#friends_drawer_button_visible", binding_type="global"), also=[dot("#social_notification_icon_visibility")]),
                    push("hub", "castle", "realm", "button.realms_access", when=shown("(#realms_stories_button_primary_visible or #realms_stories_button_secondary_visible)", binding_type="global")),
                    push("store", "gem", "store", "button.menu_store", when=shown("(#store_button_visible or #store_button_secondary_visible)", binding_type="global")),
                    push("awards", "sun", "awards", "button.menu_achievements", when=shown("#achievements_visible", binding_type="global")),
                    push("help", "bulb", "help", "button.menu_how_to_play"))}]}}]}},
            {"skin_panel": figure("pause.skin_viewer_panel", [shown("#playername_visible")], "button.to_profile_or_skins_screen", None)},
            {"foot@haven_vanilla.foot": {"controls": [{"quit_button@pause.quit_button": {}},
                # (only the preview of a new Minecraft and the trial have these)
                {"rest": {"type": "stack_panel", "orientation": "horizontal", "size": ["100%c", 22], **at("right_middle", offset=["-1.86%", 0]), "controls": [
                    push("picture", "film", "picture", "button.screenshot", when=shown("#screenshot_button_visible", binding_type="global"), wide=66),
                    push("tell", "pencil", "feedback", "button.feedback_button_pressed", when=shown("#feedback_button_visible", binding_type="global"), wide=74),
                    push("buy", "gem", "buy", "button.menu_buy_game", when=shown("#is_trial_version", binding_type="global"), wide=48, ignored="(not $trial or $is_secondary_client)")]}}]}},
            {"gamepad_helpers@pause.gamepad_helpers": {}}, {"keyboard_helpers@pause.keyboard_helpers": {}},
            {"debug_drawer_button_panel@pause.debug_drawer_button_panel": {"$focus_id": "debug_drawer_button", **at("top_right", offset=[-50, 3])}}]},
    }
    say = lambda text, where, down, bound=(): {"type": "label", "text": text, "color": DIM, "shadow": True, "font_scale_factor": 0.7, "layer": 2, "size": ["default", 7], **at(where, offset=[0, down]), "bindings": list(bound)}  # noqa: E731
    start = {
        "namespace": "start",
        "start_screen": {"$screen_bg_content": "haven_vanilla.menu"},
        "skin_viewer_panel/paper_doll_name_tag": {"ignored": True},
        "start_screen_content": {"controls": [
            {"mine": {**left, "bindings": [shown("(not #showing_new_player_flow_buttons)")], "controls": [{"rows": {"type": "stack_panel", "orientation": "vertical", "size": ["100%", "100%"], "controls": [
                {"hero_button@haven_vanilla.hero_button": {"size": ["100%", "fill"], "$pressed_button_name": "$play_button_target", "$hero_says": "press to see your worlds and realms"}},
                {"below": {"type": "panel", "size": ["100%", 7]}},
                {"first": row(push("play", "sparkle", "play", "$play_button_target", colour=green, wide="73.4%", **BIG), push("settings", "cog", "settings", "button.menu_settings", **MID))},
                {"between": {"type": "panel", "size": ["100%", GAP]}},
                {"second": row(
                    push("realms", "castle", "realms", "button.menu_realms"),
                    push("friends", "person", "friends", "button.friends_drawer", when="#friends_drawer_button_enabled", also=[dot("#social_notification_icon_visibility")]),
                    push("store", "gem", "store", "button.menu_store", when="(not #marketplace_disabled)", enabled="(not $store_disabled)"),
                    push("inbox", "cloud", "inbox", "button.menu_inbox", when="#inbox_enabled", also=[dot("#unread_notification_icon_visibility")]),
                    push("awards", "sun", "awards", "button.menu_achievements", when="#achievements_icon_visible"))}]}}]}},
            # (someone who opens Minecraft for the first time gets one button: it leads into their first world)
            {"new_player": {**left, "bindings": [shown("#showing_new_player_flow_buttons")], "controls": [{"flow": {"type": "panel", "size": [WIDE, "100%c"], "controls": [{"main_buttons_panel_new_player_flow@start.main_buttons_panel_new_player_flow": {}}]}}]}},
            {"skin_panel": figure("start.skin_viewer_panel", [], "button.to_profile_screen", None, push("profile", "page", "profile", "button.menu_profile", wide="100%"))},
            {"foot@haven_vanilla.foot": {"controls": [
                {"online": {"type": "stack_panel", "orientation": "horizontal", "size": ["100%c", 22], "layer": 2, **at("left_middle", offset=["1.86%", 0]), "controls": [
                    push("sign_in", "person", "sign in", "button.signin", when="#sign_in_visible", colour=green, wide=100),
                    # (what is on in Minecraft itself, when something is: its own name for it, on our button)
                    {"event": {"type": "panel", "size": [150, "100%"], "bindings": [shown("#gathering_enabled")], "controls": [{"event_button@common_buttons.light_text_button": {
                        "size": ["100%", "100%"], **blue, "$pressed_button_name": "button.gathering", "$button_text": "#gathering_button_text", "$button_text_binding_type": "global", "$focus_id": "haven_event", "bindings": [{"binding_name": "#gathering_button_enabled", "binding_name_override": "#enabled"}]}}]}}]}},
                {"signing_in": {"type": "label", "text": "#signingin_text", "color": DIM, "shadow": True, "layer": 2, "size": ["default", 10], **at("left_middle", offset=["1.86%", 0]), "bindings": [{"binding_name": "#signingin_text"}, shown("#signingin_visible")]}},
                {"made_by": {"type": "panel", "size": [140, 18], "layer": 2, **at("right_middle", offset=["-1.86%", 0]), "controls": [
                    {"who": say("menu.copyright", "top_right", 0)}, {"version": say("#version", "bottom_right", 0, [{"binding_name": "#version"}])}]}}]}},
            {"gamepad_helpers@start.gamepad_helpers": {"layer": 9, **at("top_left", offset=["1.86%", 6])}},
            {"edu_external_link_popup_factory@start.edu_external_link_popup_factory": {}}]},
    }
    # ---- "you were disconnected", from a world, a server or a realm: in the middle of our menu's frame, on its dark panel
    whole_text = lambda n: f"(('%.{n}s' * #disconnect_text) = #disconnect_text)"  # noqa: E731
    why = lambda name, scale, when: {f"{name}@disconnect.disconnect_text": {"size": ["100%", "default"], "max_size": ["100%", 64], "offset": [0, 0], "text_alignment": "center", "color": DIM, "font_scale_factor": scale, "bindings": [  # noqa: E731
        {"binding_name": "#disconnect_text"}, {"binding_name": "#tts_dialog_body", "binding_condition": "once"}, {"binding_type": "view", "source_property_name": when, "target_property_name": "#visible"}]}}
    foot_of_panel = {"size": ["100%", "100%c"], "anchor_from": "bottom_middle", "anchor_to": "bottom_middle", "offset": [0, -8]}
    lost = {"namespace": "disconnect",
            "title_panel": {"size": ["100%", "100%"], "layer": 2, "controls": [{"words": {"type": "stack_panel", "orientation": "vertical", "size": ["100% - 20px", "100%c"], **at("top_middle", offset=[0, 9]), "controls": [
                {"disconnect_title_text@disconnect.disconnect_title_text": {"size": ["100%", "default"], "max_size": ["100%", 20], "offset": [0, 0], "text_alignment": "center", "color": WHITE3}},
                {"gap": {"type": "panel", "size": ["100%", 6]}}, why("disconnect_text", 1.0, whole_text(LONG)), why("disconnect_text_long", 0.8, f"((not {whole_text(LONG)}) and {whole_text(LONGER)})"), why("disconnect_text_longest", 0.65, f"(not {whole_text(LONGER)})")]}}]},
            "disconnect_screen_content": {"size": ["84%", "66%"], "max_size": ["100%", 156], **at("center", offset=[0, "2.5%"]), "modifications": [{"array_name": "controls", "operation": "insert_front", "value": [
                {"haven_panel@haven_vanilla.panel": {"layer": 0}}]}]},
            "menu_button_template": {"size": [128, 24]}, "cancel_button": {"size": [261, 24]}, "gamepad_helpers": {"offset": [0, "62%"]},
            "button_panel": foot_of_panel, "realms_disconnect_button_panel": foot_of_panel, "realms_warning_button_panel": foot_of_panel}
    for name in ("disconnect_screen", "realms_disconnect_screen", "realms_warning_screen"):
        lost[name] = {"$screen_bg_content": "haven_vanilla.menu"}
    # ---- all hearts lost: the world behind our menu's frame, and what happened on the dark panel. Minecraft shows the buttons a moment later
    choice = lambda name, word, does, there, able, **more: {name: {"type": "panel", "size": ["fill", "100%"], "bindings": [shown(there)], "controls": [{f"{name}_button@common_buttons.light_text_button": {  # noqa: E731
        "size": ["100%", "100%"], "$button_text": word, "$pressed_button_name": does, "bindings": [{"binding_name": able, "binding_name_override": "#enabled"}], **more}}]}}
    out = {
        "namespace": "death",
        "death_screen": {"$screen_bg_content": "haven_vanilla.paused"},
        "death_screen_content": {"controls": [
            {"told": {"type": "panel", "size": ["62%", "46%"], "min_size": [270, 96], "max_size": ["100%", 150], **at("center", offset=[0, "2.5%"]), "bindings": [shown("#buttons_and_deathmessage_visible")], "controls": [
                {"back@haven_vanilla.panel": {"layer": 0}},
                {"head": image("head", ["100% - 2px", 20], layer=1, **at("top_middle", offset=[0, 1]), controls=[{"name": {"type": "label", "text": "out of hearts", "color": WHITE3, "shadow": True, "layer": 2, "size": ["default", 10]}}])},
                {"why": {"type": "panel", "size": ["100% - 20px", "100% - 60px"], **at("top_middle", offset=[0, 24]), "layer": 2, "controls": [
                    {"reason": {"type": "label", "text": "#death_reason_text", "color": DIM, "shadow": True, "enable_profanity_filter": True, "text_alignment": "center", "size": ["default", "default"], "max_size": ["100%", "100%"], "bindings": [{"binding_name": "#death_reason_text"}]}}]}},
                {"low": {"type": "stack_panel", "orientation": "horizontal", "size": ["100% - 16px", 24], "layer": 2, **at("bottom_middle", offset=[0, -8]), "controls": [
                    choice("again", "deathScreen.respawn", "button.respawn_button", "#respawn_visible", "#respawn_enabled", **green), aside(1),
                    choice("menu", "deathScreen.quit", "button.main_menu_button", "#quit_visible", "#quit_enabled", variables=[{"requires": "$is_secondary_client", "$button_text": "deathScreen.quit.secondaryClient"}])]}}]}},
            {"foot@haven_vanilla.foot": {"controls": [
                {"loading_label": {"type": "label", "color": DIM, "shadow": True, "text": "progressScreen.generating", "bindings": [shown("#loading_message_visible")]}},
                {"select_button@death.a_button_panel": {"size": [100, 26], **at("left_middle", offset=["1.86%", 0])}}]}}]},
    }
    # ---- the game's chat, opened: one wide panel in the middle of the window. Everything keeps its own bindings.
    # Its size and place are set on "chat_screen_content" itself, so what another pack puts into the chat (HaveN Clash does) is in the panel too.
    # Pop-ups and the list of commands need more room than the panel has: they are taken out of it and lie over the whole window.
    # (its lines are never narrower than those shown while playing, 49 percent and at most 256, for which HaveN Clash's faces, plates and names are made)
    head, CHAT = 23, ["76%", "100% - 14px"]
    ours["chat_sides"] = {**whole, "controls": [
        {"chat_screen_content@chat.chat_screen_content": {}},
        {"autocomplete_commands_panel@chat.commands_panel": {"layer": 20, "size": [CHAT[0], "100% - 60px"], "min_size": [300, 0], "max_size": ["100% - 14px", "100%"], **at("bottom_middle"), "offset": [0, -35]}},
        {"host_main_panel@host_options.host_panel": {"layer": 25, "offset": [7, -7]}},
        {"popup_factory@chat_settings.popup_factory": {"layer": 30}}]}
    chat = {
        "namespace": "chat",
        "chat_screen": {"$screen_content": "haven_vanilla.chat_sides"},
        "chat_background": {"alpha": 0.3, "keep_ratio": False},
        "chat_screen_content": {"size": CHAT, "min_size": [300, 0], "max_size": ["100% - 14px", "100%"], **at("center"), "offset": [0, 0], "controls": [
            {"haven_panel@haven_vanilla.panel": {"layer": 0}},
            {"messages_panel@chat.messages_scrolling_panel": {}}, {"chat_bottom_panel@chat.chat_bottom_panel": {"layer": 2}},
            {"chat_top_panel@chat.chat_header": {"layer": 2}}, {"new_messages_button@chat.new_messages_button": {"layer": 3}}]},
        "messages_scrolling_panel": {"size": ["100% - 7px", "100% - 54px"], "offset": [4, -29], "layer": 1},
        "chat_bottom_panel": {"size": ["100% - 2px", 27], "min_size": [0, 27], "offset": [0, -1], "controls": [
            {"keyboard_button@chat.keyboard_button": {}}, {"host_main_button@host_options.host_main_button": {"ignored": "$is_pregame", "$focus_override_up": "coordinate_dropdown_focus_id"}},
            {"chat_settings@chat.chat_settings_button": {}}, {"text_box@chat.text_edit_box": {}}, {"send_button@chat.send_button": {}}]},
        "send_button": green,
        "new_messages_button": {"offset": [0, -34]},
        "messages_text/text": {"text_alignment": "left", **at("top_left")},  # always from the left edge, whatever its length
        "title_text/title_panel": {"color": WHITE3, "offset": [0, 0]},
        # the head: back, the title; below it, only where Minecraft offers coordinates, their row
        "chat_header": {"texture": HV + "dark", "keep_ratio": False, "size": ["100% - 2px", head], "offset": [1, 1], "controls": [
            {"line": image("line", ["100%", 1], layer=1, **at("bottom_middle"))},
            {"title_panel": {"type": "panel", "size": ["100%", 20], "controls": [
                {"back_button_content_panel@chat.back_content_panel": {"offset": [4, 0]}},
                {"title@chat.title_text": {"bindings": [shown("#chat_title_visible")]}},
                {"popup_dialog_factory": {"type": "factory", "control_ids": {"toast_message": "@chat.popup_toast"}}}]}},
            {"options_button_panel": {"visible": "$chat_options_enabled", "type": "panel", "size": [head, head - 3], **at("top_right"), "controls": [{"options_button@chat.chat_options_button": at("center")}]}},
            {"coordinates_row": {"type": "panel", "size": ["100%", 20], "layer": 3, **at("top_left", offset=[0, head]), "bindings": [shown("#chat_coordinate_dropdown_visible", binding_type="global")], "controls": [
                {"back": image("dark", ["100%", "100%"], layer=0)},
                {"chat_header_content_area": {"type": "stack_panel", "orientation": "horizontal", "size": ["100% - 6px", 60], "layer": 1, **at("top_left", offset=[3, 0]), "controls": [
                    {"coordinate_dropdown@chat.coordinate_dropdown": {"size": ["47%", 20], **at("top_left", offset=[0, 2])}},
                    {"coordinates_panel": {"type": "panel", "size": ["fill", 20], **at("top_left"), "controls": [
                        {"coordinates_text": {"type": "label", "size": ["100% - 6px", 10], "text": "#text", "color": WHITE3, "text_alignment": "center", "font_scale_factor": 0.8, "layer": 2, **at("center"), "bindings": [{"binding_name": "#coordinates_text", "binding_name_override": "#text"}]}}]}},
                    {"copy_coordinate_button@chat.copy_coordinate_button": {"size": [18, 18], **at("top_left", offset=[0, 1])}},
                    {"icon@common.gamepad_helper_y": {"$gamepad_helper_size": [16, 16], "$gamepad_helper_icon_size": [16, 16], "$gamepad_helper_icon_image_size": [26, 26], "$icon_description_bind_type": "none", "$gamepad_helper_visible_binding_name": "#is_using_gamepad", **at("top_left", offset=[0, 2])}},
                    {"paste_button@chat.paste_button": {"size": [18, 18], **at("top_left", offset=[0, 1])}}]}}]}}]},
        # the list of commands: on its own dark strip, so it can be read over the chat. (Only where there is one: the empty lines of the list are there as well)
        "auto_complete_panel_contents_with_item": {"modifications": [{"array_name": "controls", "operation": "insert_front", "value": [{"strip": image("night", ["100%", "100%"], alpha=0.85, layer=-1, bindings=[{"binding_type": "collection", "binding_name": "#is_autocomplete_suggestion", "binding_name_override": "#visible", "binding_collection_name": "auto_complete"}])}]}]},
    }
    # ---- the chat while playing: in every world where HaveN Clash has it (gen_hud.py, chat_talk.py there). On the left, the newest line a good two thirds down, never on the
    # crosshair; a line slides in and fades. The black behind it thins out to the right
    come = {"easing": "out_quad", "duration": 0.2}
    hud = {
        "namespace": "hud",
        "root_panel/chat_stack": {"size": ["49%", "70%"]},
        "chat_panel": {"size": ["100%", "fill"], "max_size": [256, "100%"], "clips_children": True},
        "chat_label": {"text_alignment": "left"},
        "haven_text_stays": {"anim_type": "wait", "duration": "$chat_item_lifetime", "next": "@hud.anim_chat_txt_alpha"},
        "anim_chat_txt_wait": {"anim_type": "alpha", **come, "from": 0, "to": 1, "next": "@hud.haven_text_stays"},
        "haven_back_stays": {"anim_type": "wait", "duration": "$chat_item_lifetime", "next": "@hud.anim_chat_bg_alpha"},
        "anim_chat_bg_wait": {"anim_type": "alpha", **come, "from": 0, "to": "$chat_background_opacity", "next": "@hud.haven_back_stays"},
        "haven_line_comes": {"anim_type": "offset", **come, "from": [-14, 0], "to": [0, 0]},
        "chat_grid_item/chat_background": {"texture": HV + "shade", "keep_ratio": False, "color": [0, 0, 0], "anims": ["@hud.anim_chat_bg_wait", "@hud.haven_line_comes"]},
    }
    return {
        "chat_screen.json": chat,
        "hud_screen.json": hud,
        "haven_vanilla.json": ours,
        "_ui_defs.json": {"ui_defs": ["ui/haven_vanilla.json"]},
        "_global_variables.json": {
            "$light_button_default_text_color": WHITE3, "$light_button_locked_text_color": [0.6, 0.61, 0.65], "$dark_button_locked_text_color": [0.6, 0.61, 0.65],
            "$light_toggle_default_text_color": WHITE3, "$light_toggle_checked_default_text_color": WHITE3, "$title_text_color": [0.251, 0.251, 0.251],
        },
        "ui_common.json": {"namespace": "common", "dirt_background": {"texture": HV + "back", "tiled": False, "keep_ratio": False, "bilinear": True}},
        "ui_template_buttons.json": {"namespace": "common_buttons", "new_ui_binding_button_label": {"shadow": True}, "light_button_assets": {
            "$default_button_texture|default": HV + "gray", "$hover_button_texture|default": HV + "gray_over", "$pressed_button_texture|default": HV + "gray_down"}},
        "progress_screen.json": progress,
        "pause_screen.json": pause,
        "start_screen.json": start,
        "disconnect_screen.json": lost,
        "death_screen.json": out,
        **waits,
        "ui_art_assets_common.json": {"namespace": "common_art", **{f"title_panel_{k}": {"size": ["213.9%y", "18%"], "offset": [0, "0.8%"], "controls": [{"title_image@common_art.title_image": {}}]} for k in ("win10", "osx", "pocket")}},
    }


def main():
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir()
    pictures()
    (OUT / "ui").mkdir()
    for name, what in screens().items():
        (OUT / "ui" / name).write_text(json.dumps(what, indent=1) + "\n")
    (OUT / "manifest.json").write_text(json.dumps({
        "format_version": 2,
        "header": {"name": "HaveN Vanilla", "description": "Minecraft's menus and loading screens in the look of HaveN. Not an official Minecraft product.", "uuid": HEADER, "version": VERSION, "min_engine_version": [1, 21, 100]},
        "modules": [{"type": "resources", "uuid": MODULE, "version": VERSION}],
    }, indent=1) + "\n")
    # the same as one file, for players without the launcher
    pack = HERE / "HaveN Vanilla.mcpack"
    with zipfile.ZipFile(pack, "w", zipfile.ZIP_DEFLATED) as z:
        for f in sorted(OUT.rglob("*")):
            if f.is_file():
                z.writestr(zipfile.ZipInfo(str(f.relative_to(OUT)), (2026, 1, 1, 0, 0, 0)), f.read_bytes(), zipfile.ZIP_DEFLATED)
    print(len(list(OUT.rglob("*"))), "files,", round(pack.stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    main()
