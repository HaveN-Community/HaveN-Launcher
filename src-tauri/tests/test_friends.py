"""python3 tests/test_friends.py: friends' worlds out of made-up answers. No real account, nothing leaves the Mac."""
import json, os, re, sys, unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "../src"))
import friends as F

A = "3f0c1c9e-0d6e-4b0e-9a51-0c2d5a4b7e11"


def open_world(**more):
    x = {"id": A, "ownerXuid": "200", "relatedInfo": {"closed": False, "visibility": "open"}, "customProperties": {"Joinability": "joinable_by_friends", "worldName": "\u00a76My \u00a7lWorld", "version": "1.26.71", "MemberCount": 2, "MaxMemberCount": 8}}
    x["customProperties"].update(more)
    return x


class Worlds(unittest.TestCase):
    def test_an_open_world(self):
        w = F.world(open_world(), "100")
        self.assertEqual((w["name"], w["players"], w["most"], w["full"], w["who"]), ("My World", 2, 8, False, "200"))
        self.assertEqual(w["link"], "ms-xbl-multiplayer://activityHandleJoin?handle=%s&joinerXuid=100&joineeXuid=200" % A)

    def test_only_what_is_open_to_friends(self):
        self.assertTrue(F.world(open_world(Joinability="invite_only"), "100")["closed"])
        self.assertFalse(F.world(open_world(), "100")["closed"])
        self.assertIsNone(F.world(open_world(Joinability="local"), "100"))
        self.assertIsNone(F.world({**open_world(), "relatedInfo": {"closed": True}}, "100"))
        self.assertIsNone(F.world({**open_world(), "relatedInfo": {}}, "100"))
        self.assertIsNone(F.world(open_world(), "200"), "one's own world")
        self.assertIsNone(F.world({**open_world(), "id": "x&y"}, "100"))
        self.assertIsNone(F.world({**open_world(), "ownerXuid": "2 --flag"}, "100"))
        self.assertTrue(F.world(open_world(MemberCount=8), "100")["full"])
        self.assertIsNone(F.world(open_world(MemberCount="many"), "100")["players"])

    def test_the_question(self):
        seen = []

        class Answer:
            def __init__(self, raw): self.raw = raw
            def read(self, _): return self.raw
            def __enter__(self): return self
            def __exit__(self, *_): pass

        class Fake:
            def open(self, r, timeout):
                seen.append(r)
                return Answer(json.dumps({"results": [open_world(), {"id": 3}, None]}).encode())

        me = type("C", (), {"uhs": "u", "token": "t", "xuid": "100"})
        self.assertEqual(len(F.worlds(me, Fake())), 1)
        self.assertTrue(seen[0].full_url.startswith("https://sessiondirectory.xboxlive.com/"))
        self.assertEqual(json.loads(seen[0].data)["owners"]["people"]["monikerXuid"], "100")


class Links(unittest.TestCase):
    def test_the_engine_lets_exactly_these_through(self):
        with open(os.path.join(os.path.dirname(__file__), "../src/own.rs")) as f:
            rust = f.read()
        rule = re.search(r"fullmatch\(r'([^']+)', haven_join", rust).group(1).replace("\\\\", "\\")
        self.assertTrue(re.fullmatch(rule, F.join_link(A, "100", "200")))
        for bad in ("minecraft://x", F.join_link(A, "100", "200") + " --x", F.join_link(A, "1", "2") + "'", "ms-xbl-multiplayer://other?a=1"):
            self.assertIsNone(re.fullmatch(rule, bad))


if __name__ == "__main__":
    unittest.main()
