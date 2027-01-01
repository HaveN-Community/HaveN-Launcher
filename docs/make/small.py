"""src-tauri/menus/haven.ttf: our letters (ui/art/haven.ttf), but every capital looks like its small one. The launcher writes its own words small; Minecraft's pages do not, and their
engine does not know "text-transform" everywhere. Only the table that says which sign has which picture is written anew. Run it again when ui/art/haven.ttf changes: python3 docs/make/small.py"""
import os, struct
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
font = open(os.path.join(ROOT, "ui/art/haven.ttf"), "rb").read()
n = struct.unpack(">H", font[4:6])[0]
tables = {}
for i in range(n):
    tag, _, at, size = struct.unpack(">4sIII", font[12 + 16 * i:28 + 16 * i]); tables[tag] = font[at:at + size]
c = tables[b"cmap"][struct.unpack(">I", tables[b"cmap"][8:12])[0]:]
k = struct.unpack(">H", c[6:8])[0] // 2
part = lambda j, s=">H": struct.unpack(f">{k}{s[1:]}", c[j:j + 2 * k])
ends, starts, deltas, ranges = part(14), part(16 + 2 * k), part(16 + 4 * k), part(16 + 6 * k)
signs = {}
for i, (a, b, d, r) in enumerate(zip(starts, ends, deltas, ranges)):
    for s in range(a, b + 1):
        if s == 0xffff: continue
        g = (s + d) & 0xffff if not r else struct.unpack(">H", c[16 + 6 * k + 2 * i + r + 2 * (s - a):][:2])[0]
        if g: signs[s] = g
for a in range(65, 91): signs[a] = signs[a + 32]
# one part a run in which sign and picture count on together
runs = []
for s in sorted(signs):
    if runs and runs[-1][1] == s - 1 and signs[s] - s == runs[-1][2]: runs[-1][1] = s
    else: runs.append([s, s, signs[s] - s])
runs.append([0xffff, 0xffff, 1]); k = len(runs); p = 1
while p * 2 <= k: p *= 2
half = lambda all: b"".join(struct.pack(">H", v & 0xffff) for v in all)
body = struct.pack(">HHHH", 2 * k, 2 * p, p.bit_length() - 1, 2 * (k - p)) + half(r[1] for r in runs) + b"\0\0" + half(r[0] for r in runs) + half(r[2] for r in runs) + half([0] * k)
tables[b"cmap"] = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + struct.pack(">HHH", 4, 6 + len(body), 0) + body
head = bytearray(tables[b"head"]); head[8:12] = b"\0" * 4; tables[b"head"] = bytes(head)
full = lambda b: b + b"\0" * (-len(b) % 4)
total = lambda b: sum(struct.unpack(f">{len(full(b)) // 4}I", full(b))) & 0xffffffff
at, index, data = 12 + 16 * n, b"", b""
for tag in sorted(tables):
    index += struct.pack(">4sIII", tag, total(tables[tag]), at + len(data), len(tables[tag])); data += full(tables[tag])
new = bytearray(font[:12] + index + data)
where = next(struct.unpack(">I", index[i + 8:i + 12])[0] for i in range(0, len(index), 16) if index[i:i + 4] == b"head")
new[where + 8:where + 12] = struct.pack(">I", (0xb1b0afba - total(bytes(new))) & 0xffffffff)
out = os.path.join(ROOT, "src-tauri/menus/haven.ttf"); open(out, "wb").write(new); print(len(signs), "signs,", len(new), "bytes")
