"""The sounds for a new chat message (ui/sounds): short, soft, all made here from plain waves, so nobody else's sound is in them. python3 docs/make/sounds.py"""
import math, os, struct, wave
RATE, TO = 44100, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "ui", "sounds"); TAU = 2 * math.pi
def tone(length, hz, loud=lambda t: 1, partials=((1, 1),)):
    """hz: a number, or the pitch at each moment. partials: how many times the pitch, how strong"""
    out, turn = [], [0.0] * len(partials)
    for n in range(int(length * RATE)):
        t = n / RATE; f = hz(t) if callable(hz) else hz; v = 0
        for k, (m, a) in enumerate(partials): turn[k] += TAU * f * m / RATE; v += a * math.sin(turn[k])
        out.append(v * loud(t) * min(1, t / .002))
    return out
def put(*parts):
    """(when, tone): laid over each other"""
    all_ = [0.0] * max(int(at * RATE) + len(p) for at, p in parts)
    for at, p in parts:
        for k, v in enumerate(p): all_[int(at * RATE) + k] += v
    return all_
fall = lambda speed: lambda t: math.exp(-speed * t)
PLUCK = ((1, 1), (2, .45), (3, .2), (4, .1), (6, .04))
SOUNDS = {
    "pop": put((0, tone(.11, lambda t: 430 + 5200 * t, fall(30)))),
    "bell": put((0, tone(.75, 1174.7, fall(6.5), ((1, 1), (2.01, .35), (2.76, .22), (5.4, .07))))),
    "harp": put((0, tone(.45, 659.3, fall(9), PLUCK)), (.085, tone(.5, 880, fall(8), PLUCK))),
    "bubble": put(*((at, tone(.085, lambda t, f=f: f * (1 + 7 * t), fall(26))) for at, f in ((0, 380), (.07, 520), (.15, 690)))),
    "wood": put((0, tone(.07, 1050, fall(75), ((1, 1), (2.4, .4)))), (.095, tone(.08, 790, fall(65), ((1, 1), (2.4, .4))))),
    "star": put(*((at, tone(.42, f, fall(11), ((1, 1), (2, .25), (3, .08)))) for at, f in ((0, 1568), (.07, 1975.5), (.14, 2349.3)))),
}
os.makedirs(TO, exist_ok=True)
for name, s in SOUNDS.items():
    top = max(map(abs, s)); tail = int(.012 * RATE)
    s = [v / top * .5 * min(1, (len(s) - k) / tail) for k, v in enumerate(s)]      # (all equally loud, and none ends with a click)
    with wave.open(os.path.join(TO, name + ".wav"), "wb") as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE); w.writeframes(b"".join(struct.pack("<h", round(v * 32767)) for v in s))
    print(name, f"{len(s) / RATE:.2f} s")
