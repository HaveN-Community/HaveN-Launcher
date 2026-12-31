"""Which friends have a world open: for the launcher's friends page. It runs in the engine's Python,
with the sign-in the player already has. The pass goes to Xbox only, over https, and is never printed.
Xbox tells every friend this list, the game shows the same one. What the questions look like: Microsoft's own xbox-live-api
(sessiondirectory, "activity" handles).
Invites are not here: Xbox sends them to the game only. With this sign-in it refuses a launcher that wants to hear them
(tried on 2026-12-30: rta "no data for this resource", notify error 6, with every Minecraft title and with the player's own device)."""
import json
import sys
import urllib.parse
import urllib.request
import uuid

ASK = "https://sessiondirectory.xboxlive.com/handles/query?include=relatedInfo,customProperties"
MINECRAFT = "4fc10100-5f7a-4470-899b-280835760c07"
MOST = 4 << 20


class Stay(urllib.request.HTTPRedirectHandler):
    """a pass is never sent on to another address"""

    def redirect_request(self, *_):
        return None


def handle(text):
    """an Xbox handle, or None: only a real one may get into a link"""
    try:
        return str(uuid.UUID(text)) if isinstance(text, str) and len(text) == 36 else None
    except ValueError:
        return None


def number(text):
    return str(text) if str(text).isascii() and str(text).isdigit() and len(str(text)) <= 20 else None


def clean(text, most=40):
    """a world's name as its owner wrote it, without Minecraft's colour codes"""
    out, skip = "", False
    for c in text if isinstance(text, str) else "":
        if skip or c == "\u00a7":
            skip = not skip
        elif c.isprintable():
            out += c
    return " ".join(out.split())[:most]


def join_link(it, me, friend):
    return "ms-xbl-multiplayer://activityHandleJoin?" + urllib.parse.urlencode({"handle": it, "joinerXuid": me, "joineeXuid": friend})


def world(x, me):
    """one friend's open world. None: it is not open to friends"""
    about, more = x.get("customProperties") or {}, x.get("relatedInfo") or {}
    it, friend = handle(x.get("id")), number(x.get("ownerXuid"))
    if not it or not friend or friend == me or more.get("closed") is not False or more.get("visibility") not in (None, "open"):
        return None
    may = str(about.get("Joinability", ""))
    if may != "invite_only" and not may.startswith("joinable"):
        return None
    count = lambda name: about[name] if isinstance(about.get(name), int) and 0 <= about[name] <= 10000 else None
    players, most = count("MemberCount"), count("MaxMemberCount")
    return {"who": friend, "key": it, "link": join_link(it, me, friend), "name": clean(about.get("worldName")) or "a world", "version": clean(about.get("version"), 20),
            "players": players, "most": most, "closed": may == "invite_only", "full": bool(players is not None and most and players >= most)}


def worlds(c, opener=None):
    body = {"type": "activity", "scid": MINECRAFT, "owners": {"people": {"moniker": "people", "monikerXuid": c.xuid}}}
    heads = {"Authorization": "XBL3.0 x=%s;%s" % (c.uhs, c.token), "x-xbl-contract-version": "107", "Content-Type": "application/json", "Accept": "application/json", "Accept-Language": "en-US"}
    with (opener or urllib.request.build_opener(Stay())).open(urllib.request.Request(ASK, json.dumps(body).encode(), heads, method="POST"), timeout=8) as got:
        raw = got.read(MOST + 1)
    if len(raw) > MOST:
        return []
    found = {}
    for x in json.loads(raw).get("results") or []:
        w = world(x, c.xuid) if isinstance(x, dict) else None
        if w:
            found[w["who"]] = w
    return list(found.values())


def main(words):
    profile, what = words  # (what: "worlds")
    said = sys.stdout
    sys.stdout = sys.stderr  # (the engine's own words are not the answer)
    tell = lambda told: print(json.dumps(told), file=said, flush=True)
    sys.path.insert(0, "scripts")
    try:
        from launcher_presence import credentials

        c = credentials(profile)
        tell({"worlds": worlds(c) if what == "worlds" and c and c.usable() else []})
    except Exception as e:  # (its name only: a message could carry something private)
        tell({"worlds": [], "kind": type(e).__name__})


if __name__ == "__main__":
    main(sys.argv[1:])
