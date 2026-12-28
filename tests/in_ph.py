"""Tries the program inside a ph of its own: python3 in_ph.py
It plays Ghostty: it types the mouse as Ghostty reports it, and reads what ph sends. It cannot see the picture itself, live.py does that."""
import os, pathlib, sys, time

sys.dont_write_bytecode = True
import ph as M

ROOT = pathlib.Path(__file__).resolve().parents[1]
CHARTS = str(ROOT / "target/release/charts")
DAY = ROOT / "examples/day.json"
HOLD = "\U0010eeee".encode()


def child(daemon, name):
    import subprocess
    return int(subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", name], capture_output=True, text=True).stdout.split()[0])


with M.window(70, 51) as (ph, t, daemon):
    def phase(name, button, seconds, pids, rate=60, cell=(1, 1)):
        t.all.clear(); before = {k: M.processor(p) for k, p in pids.items()}; start = time.perf_counter()
        for i in range(int(seconds * rate)):
            time.sleep(max(0, start + i / rate - time.perf_counter()))
            if button is not None:
                os.write(t.fd, f"\x1b[<{button};{(120 + i * 11 % 900) // cell[0]};{(700 + i * 3 % 700) // cell[1]}M".encode())
        took = time.perf_counter() - start
        cpu = "  ".join(f"{k} {(M.processor(p) - before[k]) / took * 100:.1f}%" for k, p in pids.items())
        b = b"".join(x[1] for x in t.all)
        print(f"{name:42} pictures {b.count(b'a=T') / took:4.1f}/s  to the terminal {len(b) / took / 1024:6.0f} KB/s  processor: {cpu}  load {os.getloadavg()[0]:.0f}")

    pane = ph("new", "--", CHARTS, "--live", DAY); ph("focus", pane); time.sleep(3)
    asked = b"".join(x[1] for x in t.all)
    print("the program asks ph for movement (1003); ph asks the terminal for it:", b"\x1b[?1003h" in asked, "; for presses and drags (1002):", b"\x1b[?1002h" in asked, "; in pixels (1016):", b"\x1b[?1016h" in asked)
    pids = {"charts": child(daemon, "charts --live"), "ph": daemon.pid, "ph attach": t.pid}
    phase("at rest", None, 5, pids)
    phase("pointer moves, no button (as with 1003)", 35, 8, pids)
    os.write(t.fd, b"\x1b[<0;500;1000M"); phase("pointer moves, button down (works today)", 32, 8, pids); os.write(t.fd, b"\x1b[<0;500;1000m"); time.sleep(1)
    t.all.clear(); os.write(t.fd, b"\x1b[<0;700;1000M\x1b[<0;700;1000m"); time.sleep(1)
    print("a click gives new pictures:", b"".join(x[1] for x in t.all).count(b"a=T"))
    ph("send", pane, "--key", "q")
    # The same movement over a shell, which does not ask for it: what 1003 costs ph alone. There the terminal counts in cells.
    shell = ph("new"); ph("focus", shell); time.sleep(1)
    phase("pointer moves over a shell", 35, 5, {k: v for k, v in pids.items() if k != "charts"}, cell=M.CELL)

    t.all.clear()
    ph("send", shell, f"{CHARTS} --picture --size 65x47 < {DAY}; echo PRINTED", "--enter"); time.sleep(5)
    b = b"".join(x[1] for x in t.all)
    print("printed: pictures sent on", b.count(b"a=T"), " cells of it", b.count(HOLD))
    t.all.clear()
    ph("send", shell, f"{CHARTS} --picture --size 65x47 < {DAY} > ~/chart; cat ~/chart", "--enter"); time.sleep(4)
    print("cat of a file with it: pictures sent on", b"".join(x[1] for x in t.all).count(b"a=T"))
    ph("send", shell, "seq 200", "--enter"); time.sleep(1); t.all.clear(); time.sleep(0.5)
    print("after 200 more lines, cells of it", b"".join(x[1] for x in t.all).count(HOLD))
    for _ in range(190): os.write(t.fd, b"\x1b[<64;30;20M")
    time.sleep(1.5)
    print("scrolled back up, cells of it", b"".join(x[1] for x in t.all).count(HOLD))
    lines = ph("read", shell, "--history").splitlines(); i = next((i for i, l in enumerate(lines) if "Commits an hour" in l), None)
    print("ph read gives its letters:", *(lines[i : i + 4] if i else ["no"]), sep="\n   ")
