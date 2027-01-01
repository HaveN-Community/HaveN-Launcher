"""A player's own Realms, for the launcher's realm page. It runs in the engine's Python, with the sign-in the player already has.

The pass for it stays in here: it goes to Microsoft's Realms and Xbox services, over https, and to nobody else; it is never printed.
Minecraft has no public way for other programs. The questions asked are those that the open source projects gophertunnel and
prismarine-realms ask; whatever Microsoft changes, the page says that it can't see the realm, and the game itself is not touched."""
import json
import re
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone

HOSTS = ["https://bedrock.frontendlegacy.realms.minecraft-services.net", "https://pocket.realms.minecraft.net"]
NAMES = "https://profile.xboxlive.com/users/batch/profile/settings"
MAY = ("VISITOR", "MEMBER", "OPERATOR")


class Wrong(Exception):
    def __init__(self, words, code=0):
        super().__init__(words)
        self.code = code


class Stay(urllib.request.HTTPRedirectHandler):
    """a pass is never sent on to another address"""

    def redirect_request(self, *_):
        return None


def number(text):
    if not re.fullmatch(r"\d{1,20}", str(text)):
        raise Wrong("There is no such realm.")
    return str(text)


def code_of(text):
    """a realm's code, also out of its whole link"""
    found = re.fullmatch(r"(?:(?:https?://)?realms\.gg/)?([A-Za-z0-9_-]{6,32})/?", text.strip())
    if not found:
        raise Wrong("That is not a realm code. It looks like realms.gg/ and some letters.")
    return found.group(1)


class Realms:
    def __init__(self, me, realms, xbox, version="0.0.0"):
        """me: the player's own Xbox number; realms and xbox: the two passes as (user hash, token)"""
        self.me, self.realms, self.xbox, self.version = me, realms, xbox, ".".join(version.split(".")[:3])
        self.net = urllib.request.build_opener(Stay())
        self.hosts = list(HOSTS)

    # ---------------------------------------------------------------- asking
    def send(self, method, address, who, body=None, more=None):
        heads = {"Authorization": "XBL3.0 x=%s;%s" % who, "Accept": "application/json", "Accept-Language": "en-US", **(more or {})}
        data = None
        if body is not None:
            data, heads["Content-Type"] = json.dumps(body).encode(), "application/json"
        elif method in ("PUT", "POST"):
            data = b""
        with self.net.open(urllib.request.Request(address, data, heads, method=method), timeout=8) as got:
            raw = got.read(4 << 20)
        try:
            return json.loads(raw) if raw.strip() else None
        except ValueError:
            return raw.decode("utf-8", "replace")

    def ask(self, method, path, body=None):
        more = lambda: {"User-Agent": "MCPE/UWP", "Client-Version": self.version}
        tries, older = 3 if method == "GET" else 1, True
        while True:
            try:
                return self.send(method, self.hosts[0] + path, self.realms, body, more())
            except urllib.error.HTTPError as e:
                said = e.read(2000).decode("utf-8", "replace")
                if older and "unknown_client_version" in said:
                    older = False
                    if self.go_older():
                        continue
                    raise Wrong("Realms does not know your Minecraft yet. Try again later.", e.code)
                tries -= 1
                if e.code >= 500 and tries > 0:
                    time.sleep(1.5)
                    continue
                raise Wrong({401: "Microsoft did not accept the saved sign-in. Sign in once more.", 403: "Only the owner of the realm may do that.", 404: "I can't find that realm.",
                             429: "Microsoft asked me to wait a moment."}.get(e.code, "Realms did not answer. Please try again."), e.code)
            except (urllib.error.URLError, OSError, ValueError):
                # (the older address, if the newer one is not there; what was read already is not asked twice elsewhere)
                if method == "GET" and len(self.hosts) > 1:
                    self.hosts.pop(0)
                    continue
                raise Wrong("Realms did not answer. Check your internet and try again.")

    def go_older(self):
        """Realms knows a new Minecraft only after some days: the newest version it accepts"""
        parts = self.version.split(".")
        for patch in range(int(parts[2]) - 1, max(-1, int(parts[2]) - 13), -1):
            version = ".".join(parts[:2] + [str(patch)])
            try:
                if str(self.send("GET", self.hosts[0] + "/mco/client/compatible", self.realms, None, {"User-Agent": "MCPE/UWP", "Client-Version": version})).strip().upper() == "COMPATIBLE":
                    self.version = version
                    return True
            except (urllib.error.URLError, OSError, ValueError):
                return False
        return False

    def maybe(self, method, path, body=None):
        """what the page can do without"""
        try:
            return self.ask(method, path, body)
        except Wrong:
            return None

    # ---------------------------------------------------------------- telling
    def short(self, r):
        return {"id": str(r.get("id")), "name": r.get("name") or "a realm", "mine": str(r.get("ownerUUID")) == self.me, "open": r.get("state") == "OPEN", "over": bool(r.get("expired")),
                "days": r.get("daysLeft"), "most": r.get("maxPlayers"), "may": r.get("defaultPermission")}

    def all(self):
        got = self.ask("GET", "/worlds")
        return [self.short(r) for r in (got or {}).get("servers") or []]

    def live(self):
        """who plays right now, realm by realm, as the service tells everybody who is in them. A realm it says nothing about is missing"""
        got = self.maybe("GET", "/activities/live/players")
        return {str(r.get("id")): [str(p.get("uuid")) for p in r.get("players") or [] if p.get("online", True)] for r in (got if isinstance(got, dict) else {}).get("servers") or []}

    def list(self):
        """the realm page's cards: every realm, and how many play in it. None: nobody says"""
        realms = self.all()
        here = self.live() if realms else {}
        return {"realms": [{**r, "count": len(here[r["id"]]) if r["id"] in here else None} for r in realms], "invites": self.invites()}

    def one(self, realm):
        realm = number(realm)
        listed = next((r for r in self.all() if r["id"] == realm), None)
        if listed is None:
            raise Wrong("This realm is not in your list any more.", 404)
        here, players = self.live().get(realm), []
        if listed["mine"]:
            whole = self.maybe("GET", "/worlds/" + realm) or {}
            players = [p for p in whole.get("players") or [] if p.get("accepted", True)]
            if players or here is not None:
                here = sorted({*(here or []), *(str(p.get("uuid")) for p in players if p.get("online"))})
            links = self.maybe("GET", "/links/v1?worldId=" + realm) or []
            listed["link"] = next((l.get("url") for l in links if str(l.get("url", "")).startswith("https://realms.gg/")), None)
            saves = ((self.maybe("GET", "/worlds/%s/backups" % realm) or {}).get("backups")) or []
            listed["saved"] = max((b.get("lastModifiedDate") or 0 for b in saves), default=0) or None
        people = {str(p.get("uuid")): {"on": False, "op": p.get("permission") == "OPERATOR" or bool(p.get("operator"))} for p in players}
        for who in here or []:
            people.setdefault(who, {"op": False})["on"] = True
        first = sorted(people, key=lambda who: not people[who]["on"])[:100]
        names = self.names(first)
        listed["count"] = None if here is None else len(here)
        listed["members"] = len(players) if listed["mine"] else None
        listed["people"] = sorted(({"name": names.get(who, "a player"), "me": who == self.me, **people[who]} for who in first), key=lambda p: (not p["on"], p["name"].lower()))
        return listed

    def packs(self, realm):
        """which packs the realm has, and which version of each. must: whether everybody has to take its looks. None: it does not say"""
        realm = number(realm)
        got = self.ask("GET", "/world/%s/content" % realm)
        got = got if isinstance(got, dict) else {}
        dots = lambda v: ".".join(map(str, v)) if isinstance(v, list) else str(v or "?")
        packs = [{"kind": kind, "id": str(p.get("packId", "")).lower(), "version": dots(p.get("version"))} for kind, part in (("bp", "behaviorPacks"), ("rp", "resourcePacks")) for p in got.get(part) or [] if isinstance(p, dict)]
        return {"packs": packs, "must": self.must(realm)}

    def must(self, realm):
        whole = self.maybe("GET", "/worlds/" + realm)
        for slot in (whole if isinstance(whole, dict) else {}).get("slots") or []:
            try:
                told = slot["options"] if isinstance(slot["options"], dict) else json.loads(slot["options"])
                if str(slot.get("slotId")) == str(whole.get("activeSlot")) and isinstance(told.get("texturePacksRequired"), bool):
                    return told["texturePacksRequired"]
            except (ValueError, TypeError, LookupError, AttributeError):
                pass
        return None

    def names(self, who):
        if not who or not self.xbox:
            return {}
        try:
            got = self.send("POST", NAMES, self.xbox, {"userIds": who, "settings": ["Gamertag"]}, {"x-xbl-contract-version": "2"})
            return {str(u["id"]): u["settings"][0]["value"] for u in got["profileUsers"]}
        except (urllib.error.URLError, OSError, ValueError, LookupError, TypeError):
            return {}

    def invites(self):
        got = self.maybe("GET", "/invites/pending")
        return [{"id": str(i.get("invitationId")), "name": i.get("worldName"), "from": i.get("worldOwnerName")} for i in (got if isinstance(got, dict) else {}).get("invites") or [] if str(i.get("invitationId", "")).isdigit()]

    def wake(self, realm, most=60, clock=time.monotonic, rest=time.sleep):
        """A realm nobody plays in is asleep, and the first who asks for its door wakes it. Chosen in the game's list, the game waits for that; started with a link, it asks once and
        gives up. So the launcher asks first, until the realm has a door, and starts the game then. The address is not told: the game gets its own"""
        realm, since, tries, older, last, lost = number(realm), clock(), 0, True, 0, 0
        while True:
            tries, last = tries + 1, 0
            try:
                if self.send("GET", self.hosts[0] + "/worlds/%s/join" % realm, self.realms, None, {"User-Agent": "MCPE/UWP", "Client-Version": self.version}):
                    return {"awake": True, "tries": tries, "seconds": round(clock() - since, 1)}
            except urllib.error.HTTPError as e:
                said, last = e.read(2000).decode("utf-8", "replace"), e.code
                if older and "unknown_client_version" in said:
                    older = False
                    if self.go_older():
                        continue
                if last < 500 and last not in (408, 429):  # (closed, or not for this player: asking again changes nothing)
                    return {"awake": False, "tries": tries, "seconds": round(clock() - since, 1), "code": last}
            except (urllib.error.URLError, OSError, ValueError):
                lost += 1
            if clock() - since > most or lost > 2:  # (no internet: the game says that better)
                return {"awake": False, "tries": tries, "seconds": round(clock() - since, 1), "code": last}
            rest(10 if last == 429 else 3)

    def way_in(self, realm, kept=""):
        """What the game needs to go right in. Given a realm's number at its start, it gives up at once: its own part for Realms is not awake yet ("Error code: 5",
        RealmsNotInitialized in its menus). Given an invite, it asks Realms first, sees that the player is a member, and goes in. So the invite is looked for: the
        owner's own, or the one the player joined with, if it still leads there. Then the realm is woken"""
        realm, code = number(realm), None
        mine = any(r["id"] == realm and r["mine"] for r in self.all())
        if mine:
            links = self.maybe("GET", "/links/v1?worldId=" + realm)
            links = [str(l.get("url", "")) for l in (links if isinstance(links, list) else []) if isinstance(l, dict)]
            code = next((code_of(l) for l in links if re.fullmatch(r"https://realms\.gg/[A-Za-z0-9_-]{6,32}", l)), None)
        elif kept:
            found = self.maybe("GET", "/worlds/v1/link/" + code_of(kept))
            code = code_of(kept) if isinstance(found, dict) and str(found.get("id")) == realm else None
        return {**(self.wake(realm) if code else {}), "mine": mine, "code": code}

    # ---------------------------------------------------------------- changing: only what the page has a button for
    def answer(self, invite, yes):
        self.ask("PUT", "/invites/%s/%s" % ("accept" if yes else "reject", number(invite)))

    def join(self, code):
        code = code_of(code)
        found = self.ask("GET", "/worlds/v1/link/" + code)
        if not (found.get("member") or str(found.get("ownerUUID")) == self.me):
            found = self.ask("POST", "/invites/v1/link/accept/" + code) or found
        return {"id": str(found.get("id")), "name": found.get("name") or "the realm", "code": code}

    def change(self, realm, what, value):
        realm = number(realm)
        if what == "open":
            self.ask("PUT", "/worlds/%s/%s" % (realm, "open" if value == "yes" else "close"))
            right = lambda r: r["open"] == (value == "yes")
        elif what == "may" and value in MAY:
            self.ask("PUT", "/world/%s/defaultPermission" % realm, {"permission": value})
            right = lambda r: r["may"] == value
        elif what == "must":
            self.ask("PUT" if value == "yes" else "DELETE", "/world/%s/content/texturePacksRequired" % realm)
            if self.must(realm) != (value == "yes"):
                raise Wrong("The realm did not take that. You can set it in Minecraft, in the realm's settings.")
            return {}
        elif what == "link":
            got = self.ask("POST", "/links/v1", {"type": "INFINITE", "worldId": int(realm)})
            if not str((got or {}).get("url", "")).startswith("https://realms.gg/"):
                raise Wrong("Realms gave me no link. Please try again.")
            return {"link": got["url"]}
        else:
            raise Wrong("There is no such choice.")
        # (it counts only when the realm itself says so)
        if not any(r["id"] == realm and right(r) for r in self.all()):
            raise Wrong("The realm did not take that. Please look on minecraft.net.")
        return {}


def fresh(when):
    try:
        return datetime.fromisoformat(re.sub(r"\.\d+", "", str(when)).replace("Z", "+00:00")) > datetime.now(timezone.utc) + timedelta(minutes=5)
    except (ValueError, TypeError):
        return False


def passes(profile):
    """the player's own passes; run out, they are made new the way the engine does it before each start of the game"""
    import fcntl

    sys.path.insert(0, "scripts")
    import launcher_accounts as accounts
    import launcher_xbox as xbox
    from launcher_profiles import DATA

    who = accounts.resolve(profile)
    if who is None:
        raise Wrong("Sign in first.")
    file = xbox.account_folder(who) / "winegdk-preauth/device.json"
    read = lambda: xbox.preauth._load_online_preauth(file)
    good = lambda p: isinstance(p, dict) and p.get("realms_token") and p.get("realms_uhs") and p.get("xbl_xuid") and fresh(p.get("realms_expiry"))
    kept = read()
    if not good(kept):
        with (DATA / "operation.lock").open("a") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError:
                raise Wrong("Minecraft is busy with your sign-in. Try again in a moment.")
            xbox._apply_title(who, "minecraft", file, accounts.store_scope(profile))
        kept = read()
    if not good(kept):
        raise Wrong("Microsoft did not accept the saved sign-in. Sign in once more.")
    known = (kept["xbl_uhs"], kept["xbl_token"]) if kept.get("xbl_token") and fresh(kept.get("xbl_token_expiry")) else None
    return str(kept["xbl_xuid"]), (kept["realms_uhs"], kept["realms_token"]), known


def main(words):
    profile, version, what, *rest = words
    said = sys.stdout
    sys.stdout = sys.stderr  # (the engine's own words are not the answer)
    try:
        r = Realms(*passes(profile), version)
        told = {"list": r.list, "packs": lambda: r.packs(*rest), "one": lambda: r.one(*rest), "join": lambda: r.join(*rest), "door": lambda: r.way_in(*rest),
                "answer": lambda: r.answer(rest[0], rest[1] == "yes"), "change": lambda: r.change(*rest)}[what]()
        out = {"told": told}
    except Wrong as e:
        out = {"wrong": str(e), "code": e.code}
    except Exception as e:  # (its name only: a message could carry something private)
        out = {"wrong": "I can't see your realms right now.", "code": 0, "kind": type(e).__name__}
    print(json.dumps(out), file=said)


if __name__ == "__main__":
    main(sys.argv[1:])
