"""Whether a ph passes the pointer on to a pane that asks for it: PH_BIN=/path/to/ph python3 hover_in_ph.py
In a private ph. A small program in a pane asks for 1003 and writes down what it gets, and then charts --live is pointed at."""
import json, os, pathlib, re, sys, time
sys.dont_write_bytecode = True
import ph as M

ROOT = pathlib.Path(__file__).resolve().parents[1]
GOT = ROOT / "tmp/got"; GOT.parent.mkdir(exist_ok=True)
PROBE = ROOT / "tmp/probe.py"
PROBE.write_text(f'''import os, sys, tty, time
tty.setraw(0); os.write(1, b"\\x1b[?1003h\\x1b[?1006h\\x1b[?1016h" + b"PROBE"); f = open({str(GOT)!r}, "wb", 0)
while True: f.write(os.read(0, 65536))
''')
bad = 0


def says(what, ok):
    global bad
    print("ok  " if ok else "FAIL", what); bad += not ok


with M.window(120, 51) as (ph, t, daemon):
    sent = lambda: b"".join(x[1] for x in t.all)
    move = lambda x, y, b=35: os.write(t.fd, f"\x1b[<{b};{x};{y}M".encode())
    asks = lambda: (sent().rfind(b"\x1b[?1003h") > sent().rfind(b"\x1b[?1003l"))
    names = lambda: [p["pane"] for p in json.loads(ph("ls", "--json"))]
    # Its first shell, and the one that every ph has. More would be somebody's.
    says(f"this ph is our own: {names()}", len(names()) == 2)
    says("over a shell alone the terminal is not asked for movement", not asks())
    pane = ph("new", "--", sys.executable, PROBE); ph("focus", pane); time.sleep(1.5)
    says("with the pane on screen it is asked (1003)", asks())
    reports = lambda: [tuple(map(int, m)) for m in re.findall(rb"\x1b\[<(\d+);(-?\d+);(-?\d+)M", GOT.read_bytes())]
    # Where the pane is: from what comes back for one place in the middle.
    move(1200, 800); time.sleep(0.3); first = reports()
    says(f"a movement without a button comes as 35: {first}", len(first) == 1 and first[0][0] == 35)
    dx, dy = 1200 - first[0][1], 800 - first[0][2]
    n = len(reports()); start = time.perf_counter()
    for i in range(240):
        time.sleep(max(0, start + i / 120 - time.perf_counter())); move(1000 + i * 3, 500 + i)
    time.sleep(0.5); r = reports()[n:]
    says(f"of 120 a second {len(r) / 2:.0f} a second come, and the last one is the right one", len(r) >= 60 and r[-1][1:] == (1000 + 239 * 3 - dx, 500 + 239 - dy))
    n = len(reports()); move(1203, 801); move(1204, 801); time.sleep(0.3)
    says("in pixels, not cells", reports()[-1][1:] == (1204 - dx, 801 - dy))
    n = len(reports()); move(4, 4); time.sleep(0.3); move(6, 4); move(8, 4); time.sleep(0.4); r = reports()[n:]
    says(f"the pointer leaves for the edge of the window: once 288, and nothing after it: {r}", r == [(288, 0, 0)])
    n = len(reports()); move(1200, 800); time.sleep(0.3)
    says("back in the pane it is told again", reports()[n:] == [first[0]])
    n = len(reports()); move(1200, 800, 0); move(1210, 800, 32); os.write(t.fd, b"\x1b[<0;1210;800m"); time.sleep(0.4); r = reports()[n:]
    says(f"press and drag come as before: {r}", [x[0] for x in r] == [0, 32])
    other = ph("new"); ph("focus", other); time.sleep(1); says("in another tab: the terminal is not asked", not asks())
    ph("focus", pane); time.sleep(1); says("on screen again it is asked again", asks())
    # A shell to its right: the pointer goes over the border into it.
    beside = ph("new", "--right"); ph("focus", beside); time.sleep(1)
    says("beside a pane that has the focus it is still asked", asks())
    move(500, 800); time.sleep(0.3); n = len(reports()); move(1700, 800); time.sleep(0.4); r = reports()[n:]
    says(f"the pointer goes over to the pane beside it: 288: {r}", r == [(288, 0, 0)])
    n = len(reports()); move(500, 800); time.sleep(0.3)
    says("and is told again without the focus", len(reports()) == n + 1)
    ph("close", beside); time.sleep(0.5)
    ph("focus", other); ph("close", pane); time.sleep(1)
    says("the pane is closed: the terminal is asked no more", not asks())

    page = ph("new", "--", ROOT / "target/release/charts", "--live", ROOT / "examples/day.json"); ph("focus", page); time.sleep(2.5)
    waits = []
    for i in range(40):
        # One hour of the bars further each time.
        t.all.clear(); at = time.perf_counter(); move(900 + (i * 3 % 20) * 38 % 760, 520)
        while time.perf_counter() - at < 0.5 and not (hit := [x[0] for x in t.all if b"a=T" in x[1]]): time.sleep(0.0005)
        if hit: waits.append((hit[0] - at) * 1000)
        time.sleep(0.05)
    waits.sort()
    says(f"charts: {len(waits)} of 40 movements gave a new picture, in {waits[len(waits) // 2]:.0f} ms, 95% within {waits[int(len(waits) * 0.95) - 1]:.0f} (at most 50), the longest {waits[-1]:.0f}, load {os.getloadavg()[0]:.0f}", len(waits) > 30 and waits[int(len(waits) * 0.95) - 1] < 50)
    t.all.clear(); move(4, 4); time.sleep(0.5); says("charts: the pointer leaves, and the box goes", sent().count(b"a=T") > 0)
    t.all.clear(); time.sleep(1.5); says("charts: then nothing more is sent", sent().count(b"a=T") == 0)
sys.exit(bad > 0)
