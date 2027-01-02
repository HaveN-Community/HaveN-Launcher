"""Draws the moving download button of the front page: python3 docs/make/button.py <file.svg> [number]
Without a number it asks GitHub how often the launcher was downloaded. Only the zips count: launchers read latest.json by themselves.
GitHub runs this every hour (.github/workflows/downloads.yml) and keeps the picture in the branch "downloads"."""
import json, os, sys, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
LETTERS = json.load(open(HERE + "/letters.json"))


def asked():
    total, page = 0, 1
    while True:
        r = urllib.request.Request(f"https://api.github.com/repos/HaveN-Community/HaveN-Launcher-Mac/releases?per_page=100&page={page}", headers={"User-Agent": "downloads-button"})
        if os.environ.get("GH_TOKEN"):
            r.add_header("Authorization", "Bearer " + os.environ["GH_TOKEN"])
        found = json.load(urllib.request.urlopen(r, timeout=30))
        total += sum(a["download_count"] for f in found if not f["draft"] for a in f["assets"] if a["name"].startswith("HaveN-Launcher-") and a["name"].endswith(".zip"))
        if len(found) < 100:
            return total
        page += 1


def wide(text, k):
    return sum(LETTERS[c][0] for c in text) * k


def drawn(text, x, y, k):
    d = ""
    for c in text:
        w, runs = LETTERS[c]
        d += "".join(f"M{x + a * k} {y + b * k}h{n * k}v{k}h-{n * k}z" for a, b, n in runs)
        x += w * k
    return d


def word(text, x, y, k, color, shade):
    d = drawn(text, x, y, k)
    return f'<path d="{d}" fill="{shade}" transform="translate({k} {k})"/><path d="{d}" fill="{color}"/>'


def button(number):
    text, said = f"{number:,}", "download" if number == 1 else "downloads"
    main = wide("Download for Mac", 2)
    left = 92 + main + 26
    right = max(wide(text, 2), wide(said, 1)) + 44
    W, H = left + right, 84
    # the number rolls in, digit after digit
    roll, x, clips = "", left + (right - wide(text, 2)) // 2, ""
    for n, c in enumerate(text):
        if c == ",":
            roll += word(c, x, 13, 2, "#fff", "#1e1230")
        else:
            steps = [str((int(c) + 1 + i) % 10) for i in range(10)]  # (ends at its own digit)
            strip = "".join(word(s, x + (wide(c, 2) - wide(s, 2)) // 2, 13 - (9 - i) * 40, 2, "#fff", "#1e1230") for i, s in enumerate(steps))
            roll += f'<g class="roll" style="animation-delay:{n * 0.12:.2f}s">{strip}</g>'
        x += wide(c, 2)
    # stripes of light that rush over the button: (row, length, seconds, start, strength)
    rush = [(12, 90, .9, 0, .30), (21, 46, .65, .3, .45), (30, 130, 1.1, .55, .20), (42, 60, .7, .15, .38), (51, 100, .95, .7, .26), (60, 40, .6, .45, .45), (66, 76, .8, .05, .25)]
    lines = "".join(f'<rect class="rush" x="{-n}" y="{y}" width="{n}" height="3" fill="#d9f2c4" opacity="{o}" style="animation-duration:{s}s;animation-delay:-{b}s"/>' for y, n, s, b, o in rush)
    dark = "".join(f'<rect class="rush" x="{-n}" y="{y}" width="{n}" height="3" fill="#a384ca" opacity="{o}" style="animation-duration:{s * 1.4:.2f}s;animation-delay:-{b}s"/>' for y, n, s, b, o in rush[::2])
    arrow = "M39 21h12v18h9v3h-3v3h-3v3h-3v3h-3v3h-6v-3h-3v-3h-3v-3h-3v-3h-3v-3h9z"
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="Download for Mac, {text} {said}" shape-rendering="crispEdges">
<style>.rush{{animation:rush 1s linear infinite}}@keyframes rush{{to{{transform:translateX({W + 140}px)}}}}
.drop{{animation:drop .8s steps(8) infinite}}@keyframes drop{{0%{{transform:translateY(-42px)}}45%,70%{{transform:none}}100%{{transform:translateY(48px)}}}}
.roll{{animation:roll 1.1s cubic-bezier(.15,.8,.25,1) backwards}}@keyframes roll{{from{{transform:translateY(360px)}}}}
@media (prefers-reduced-motion:reduce){{.rush,.drop,.roll{{animation:none}}}}</style>
<clipPath id="l"><rect x="6" y="6" width="{left - 9}" height="66"/></clipPath><clipPath id="r"><rect x="{left + 3}" y="6" width="{right - 9}" height="66"/></clipPath><clipPath id="n"><rect x="{left + 3}" y="12" width="{right - 9}" height="35"/></clipPath><clipPath id="s"><rect x="21" y="15" width="48" height="48"/></clipPath>
<rect width="{W}" height="{H}" fill="#1a2c1c"/><rect x="3" y="3" width="{left - 3}" height="72" fill="#97b983"/><rect x="6" y="6" width="{left - 9}" height="66" fill="#557f45"/><rect x="3" y="75" width="{left - 3}" height="6" fill="#335632"/>
<g clip-path="url(#l)">{lines}</g>
<path fill="#373737" d="M18 12h54v54h-54z"/><path fill="#fff" d="M21 63h51v3h-51zM69 15h3v51h-3z"/><path fill="#1c1d21" d="M21 15h48v48h-48z"/>
<g clip-path="url(#s)"><path class="drop" fill="#86d858" d="{arrow}"/></g>
{word("Download for Mac", 92, 17, 2, "#fff", "#26361f")}
<rect x="{left}" width="{right}" height="{H}" fill="#1e1230"/><rect x="{left}" y="3" width="{right - 3}" height="72" fill="#a384ca"/><rect x="{left + 3}" y="6" width="{right - 9}" height="66" fill="#3c2a66"/><rect x="{left}" y="75" width="{right - 3}" height="6" fill="#664890"/>
<g clip-path="url(#r)">{dark}</g><g clip-path="url(#n)">{roll}</g>
{word(said, left + (right - wide(said, 1)) // 2, 48, 1, "#d8c8ee", "#1e1230")}
</svg>
'''


if __name__ == "__main__":
    open(sys.argv[1], "w").write(button(int(sys.argv[2]) if len(sys.argv) > 2 else asked()))
