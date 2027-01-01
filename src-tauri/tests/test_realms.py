"""python3 tests/test_realms.py: the realm page's questions against a made-up Realms service on this computer. No real account, nothing leaves the Mac."""
import json, os, sys, threading, unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "../src"))
import realms

OWN, OTHER = 77, 88


class Fake(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, code, body, kind="application/json"):
        raw = body.encode() if isinstance(body, str) else json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def any(self):
        s, path = self.server.state, self.path
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length") or 0)) or "null")
        s["seen"].append((self.command, path, self.headers.get("Authorization"), self.headers.get("Client-Version"), body))
        if s["busy"] > 0:
            s["busy"] -= 1
            return self.reply(503, "Retry again later", "text/plain")
        if s["away"]:
            self.send_response(302)
            self.send_header("Location", "http://127.0.0.1:%d/elsewhere" % self.server.server_port)
            return self.end_headers()
        if path == "/mco/client/compatible":
            return self.reply(200, "COMPATIBLE" if self.headers["Client-Version"] == s["knows"] else "OUTDATED", "text/plain")
        if s["knows"] and self.headers["Client-Version"] != s["knows"] and path != "/names":
            return self.reply(400, {"reason": "unknown_client_version"})
        world = {"id": OWN, "ownerUUID": "1", "name": "HaveN", "state": s["state"], "daysLeft": 12, "expired": False, "maxPlayers": 10, "defaultPermission": s["may"], "players": None, "member": False}
        other = {**world, "id": OTHER, "ownerUUID": "9", "name": "Theirs", "daysLeft": 0}
        people = [{"uuid": "2", "name": None, "accepted": True, "online": True, "permission": "MEMBER"}, {"uuid": "3", "name": None, "accepted": True, "online": False, "permission": "OPERATOR"}, {"uuid": "4", "accepted": False, "online": False}]
        answers = {
            ("GET", "/worlds"): lambda: {"servers": [world, other]},
            ("GET", "/worlds/77"): lambda: {**world, "players": people, "activeSlot": 2, "slots": [{"slotId": 1, "options": "{\"texturePacksRequired\": true}"}, {"slotId": 2, "options": json.dumps({"texturePacksRequired": s["must"]})}]},
            ("GET", "/world/77/content"): lambda: {"worldId": 77, "behaviorPacks": [{"packId": "ABCD-1", "version": "0.1.18"}], "resourcePacks": [{"packId": "ef-2", "version": [0, 1, 17]}]},
            ("GET", "/worlds/77/join"): lambda: {"address": "somewhere", "networkProtocol": "NETHERNET_JSONRPC"},
            ("GET", "/world/88/content"): lambda: {"worldId": 88, "behaviorPacks": None},
            ("GET", "/activities/live/players"): lambda: {"servers": s["live"]},
            ("GET", "/links/v1?worldId=77"): lambda: s.get("links", [{"linkId": "AbC123xyz", "url": "https://realms.gg/AbC123xyz"}]),
            ("GET", "/worlds/77/backups"): lambda: {"backups": [{"lastModifiedDate": 5}, {"lastModifiedDate": 9}]},
            ("GET", "/invites/pending"): lambda: {"invites": [{"invitationId": "5", "worldName": "Fort", "worldOwnerName": "Sam"}, {"invitationId": "../x"}]},
            ("GET", "/worlds/v1/link/AbC123xyz"): lambda: other,
            ("POST", "/invites/v1/link/accept/AbC123xyz"): lambda: other,
            ("POST", "/links/v1"): lambda: {"url": "https://realms.gg/NeW12345"},
            ("POST", "/names"): lambda: {"profileUsers": [{"id": "1", "settings": [{"id": "Gamertag", "value": "Me"}]}, {"id": "2", "settings": [{"id": "Gamertag", "value": "Ada"}]}]},
        }
        if self.command == "PUT":
            if path == "/worlds/77/close" and not s["stuck"]:
                s["state"] = "CLOSED"
            if path == "/world/77/defaultPermission":
                s["may"] = body["permission"]
            if path == "/world/77/content/texturePacksRequired" and not s["stuck"]:
                s["must"] = True
            return self.reply(403, {}) if "/88/" in path else self.reply(200, "true", "text/plain")
        if self.command == "DELETE" and path == "/world/77/content/texturePacksRequired":
            s["must"] = False
            return self.reply(204, "", "text/plain")
        if path == "/worlds/88/join":
            return self.reply(403, {})
        got = answers.get((self.command, path))
        self.reply(200, got()) if got else self.reply(404, {})

    do_GET = do_POST = do_PUT = do_DELETE = any


class Tests(unittest.TestCase):
    def setUp(self):
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Fake)
        self.server.state = self.s = {"seen": [], "busy": 0, "away": False, "knows": None, "state": "OPEN", "may": "MEMBER", "stuck": False, "must": False, "live": [{"id": OWN, "players": [{"uuid": "1", "online": True}]}]}
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        here = "http://127.0.0.1:%d" % self.server.server_port
        realms.HOSTS, realms.NAMES, realms.time.sleep = [here], here + "/names", lambda _: None
        self.r = realms.Realms("1", ("hash", "realmpass"), ("hash", "xboxpass"), "1.26.71.1")

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()

    def test_a_sleeping_realm_is_woken(self):
        clock = [0.0]
        rest = lambda n: clock.__setitem__(0, clock[0] + n)
        wake = lambda realm, **more: self.r.wake(realm, clock=lambda: clock[0], rest=rest, **more)
        self.s["busy"] = 6  # (503 "Retry again later", as long as it is starting)
        self.assertEqual(wake("77"), {"awake": True, "tries": 7, "seconds": 18.0})
        self.assertEqual({(m, p) for m, p, *_ in self.s["seen"]}, {("GET", "/worlds/77/join")})
        self.s["seen"].clear()
        self.assertEqual(wake("88"), {"awake": False, "tries": 1, "seconds": 0.0, "code": 403})  # (not for this player: asked once)
        self.s["busy"] = 1000
        told = wake("77", most=30)
        self.assertEqual((told["awake"], told["code"], told["tries"]), (False, 503, 12))
        self.s["busy"], self.s["knows"] = 0, "1.26.70"  # (a Minecraft Realms does not know yet)
        self.assertTrue(wake("77")["awake"])
        with self.assertRaises(realms.Wrong):
            wake("../7")
        self.r.hosts = ["http://127.0.0.1:1"]  # (no internet: not a whole minute)
        told = wake("77")
        self.assertEqual((told["awake"], told["tries"]), (False, 3))

    def test_the_way_in(self):
        way = self.r.way_in("77")  # (the owner's own invite)
        self.assertEqual((way["mine"], way["code"], way["awake"]), (True, "AbC123xyz", True))
        way = self.r.way_in("88", "AbC123xyz")  # (the one a member came in with)
        self.assertEqual((way["mine"], way["code"]), (False, "AbC123xyz"))
        self.s["seen"].clear()
        self.assertEqual(self.r.way_in("88"), {"mine": False, "code": None})  # (none is known: nothing to wake for)
        self.assertEqual([p for _, p, *_ in self.s["seen"]], ["/worlds"])
        self.assertIsNone(self.r.way_in("88", "0ther1234")["code"], "an invite that leads nowhere any more")
        self.s["links"] = []
        self.assertEqual(self.r.way_in("77"), {"mine": True, "code": None})

    def test_the_link_for_the_game(self):
        import re
        with open(os.path.join(os.path.dirname(__file__), "../src/own.rs")) as f:
            rust = f.read()
        rule = re.search(r"fullmatch\(r'([^']+)', haven_invite", rust).group(1)
        self.assertTrue(re.fullmatch(rule, "AbC123xyz"))
        for bad in ("", "short", "AbC123xyz --x", "a&b=cdefg", "https://realms.gg/AbC123xyz"):
            self.assertIsNone(re.fullmatch(rule, bad))

    def test_the_list(self):
        mine, theirs = self.r.all()
        self.assertEqual((mine["mine"], mine["open"], mine["days"], mine["most"]), (True, True, 12, 10))
        self.assertFalse(theirs["mine"])
        self.assertEqual(self.s["seen"][0][2:4], ("XBL3.0 x=hash;realmpass", "1.26.71"))

    def test_the_cards(self):
        told = self.r.list()
        self.assertEqual([(r["name"], r["count"]) for r in told["realms"]], [("HaveN", 1), ("Theirs", None)])
        self.assertEqual(told["invites"], [{"id": "5", "name": "Fort", "from": "Sam"}])

    def test_the_packs(self):
        told = self.r.packs("77")
        self.assertEqual(told["packs"], [{"kind": "bp", "id": "abcd-1", "version": "0.1.18"}, {"kind": "rp", "id": "ef-2", "version": "0.1.17"}])
        self.assertIs(told["must"], False, "of the world that is played, not of the first")
        self.assertEqual(self.r.packs("88"), {"packs": [], "must": None})
        self.r.change("77", "must", "yes")
        self.assertIs(self.r.packs("77")["must"], True)
        self.r.change("77", "must", "no")
        self.s["stuck"] = True
        with self.assertRaises(realms.Wrong):
            self.r.change("77", "must", "yes")
        with self.assertRaises(realms.Wrong):
            self.r.packs("../77")

    def test_the_dashboard(self):
        one = self.r.one("77")
        self.assertEqual((one["count"], one["members"], one["link"], one["saved"]), (2, 2, "https://realms.gg/AbC123xyz", 9))
        self.assertEqual([(p["name"], p["on"], p["op"]) for p in one["people"]], [("Ada", True, False), ("Me", True, False), ("a player", False, True)])
        # (the pass for Realms never goes to the name service, nor the other way round)
        self.assertEqual({(p == "/names", a.split(";")[1]) for _, p, a, *_ in self.s["seen"]}, {(True, "xboxpass"), (False, "realmpass")})

    def test_somebody_elses_realm(self):
        one = self.r.one("88")
        self.assertEqual((one["count"], one["members"], one["people"]), (None, None, []))
        self.assertNotIn("link", one)
        with self.assertRaises(realms.Wrong):
            self.r.one("99")

    def test_changes(self):
        self.assertEqual(self.r.change("77", "open", "no"), {})
        self.r.change("77", "may", "VISITOR")
        self.assertEqual(self.r.change("77", "link", "")["link"], "https://realms.gg/NeW12345")
        self.assertIn(("POST", "/links/v1", {"type": "INFINITE", "worldId": 77}), [(m, p, b) for m, p, _, _, b in self.s["seen"]])
        for bad in (("77", "delete", "yes"), ("77", "may", "GOD"), ("../77", "open", "yes")):
            with self.assertRaises(realms.Wrong):
                self.r.change(*bad)
        with self.assertRaises(realms.Wrong) as e:
            self.r.change("88", "open", "no")
        self.assertEqual(e.exception.code, 403)

    def test_a_change_that_did_not_happen(self):
        self.s["stuck"] = True
        with self.assertRaises(realms.Wrong):
            self.r.change("77", "open", "no")

    def test_codes_and_invites(self):
        self.assertEqual(self.r.join("https://realms.gg/AbC123xyz"), {"id": "88", "name": "Theirs", "code": "AbC123xyz"})
        self.assertIn("POST", [m for m, *_ in self.s["seen"]])
        self.assertEqual(self.r.invites(), [{"id": "5", "name": "Fort", "from": "Sam"}])
        for bad in ("", "../../worlds", "https://evil.example/AbC123xyz", "abc?x=1"):
            with self.assertRaises(realms.Wrong):
                self.r.join(bad)

    def test_a_busy_service_and_an_older_version(self):
        self.s["busy"] = 2
        self.assertEqual(len(self.r.all()), 2)
        self.s["knows"] = "1.26.70"
        self.assertEqual(len(self.r.all()), 2)
        self.assertEqual(self.r.version, "1.26.70")

    def test_the_other_address(self):
        realms.HOSTS = ["http://127.0.0.1:9"] + realms.HOSTS
        self.assertEqual(len(realms.Realms("1", ("h", "p"), None, "1.26.71").all()), 2)

    def test_a_pass_is_never_sent_on(self):
        self.s["away"] = True
        with self.assertRaises(realms.Wrong):
            self.r.all()
        self.assertNotIn("/elsewhere", [p for _, p, *_ in self.s["seen"]])

    def test_dates(self):
        self.assertTrue(realms.fresh("2099-01-01T00:00:00.1234567Z"))
        self.assertFalse(realms.fresh("2020-01-01T00:00:00Z") or realms.fresh(None) or realms.fresh(""))


if __name__ == "__main__":
    unittest.main()
