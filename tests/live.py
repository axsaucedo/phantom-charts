"""Checks charts --live in a terminal that is played: python3 live.py. It leaves its pictures in tmp/live, to look at. Needs Pillow."""
import json, os, pathlib, pty, shutil, subprocess, sys, time

sys.dont_write_bytecode = True
from screen import CHARTS, END, Screen

ROOT = pathlib.Path(__file__).resolve().parents[1]
tmp = ROOT / "tmp/live"; shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir(parents=True)
page = tmp / "page.json"; shutil.copy(ROOT / "examples/day.json", page)
bad = 0


def says(what, ok):
    global bad
    print("ok  " if ok else "FAIL", what); bad += not ok


s = Screen(page, 65, 48)
def look(name): s.take(0.4); s.look().save(tmp / f"{name}.png")

says("it asks for movement (1003) in pixels (1016)", b"\x1b[?1003h" in s.first and b"\x1b[?1016h" in s.first)
says(f"the whole page is there, {len(s.places)} rows", len(s.places) == s.rows - 1); look("rest")
waits, hours = [], [s.at("bars", i) for i in range(24)]
for i in range(48):  # over each hour of the bars, twice
    t = time.perf_counter(); s.point(*hours[i % 24]); s.take(1, END); waits.append((time.perf_counter() - t) * 1000)
waits.sort(); says(f"a mark follows in {waits[24]:.0f} ms, 95 of 100 within {waits[45]:.0f} (at most 50), the longest {waits[-1]:.0f}", waits[45] < 50)
s.point(*hours[11]); look("bar")
s.point(hours[11][0] + 1, hours[11][1] + 2); says("the same mark again sends nothing", s.take(0.4) == b"")
s.point(*s.at("line", 16), button=0); look("line")
s.point(*s.at("rows", 1)); look("row")
s.point(*s.at("large", 19)); look("large")
s.write(b"\x1b[<288;0;0M"); look("left")
says("the pointer leaves the pane (256), and the box is gone", (tmp / "left.png").read_bytes() == (tmp / "rest.png").read_bytes())
new = json.loads(page.read_text()); next(c for c in new["charts"] if c["kind"] == "bars")["values"][15] = 20
page.write_text(json.dumps(new)); got = s.take(2.5); look("new")
says("new numbers in the file show by themselves", got.count(b"a=T") > 0)
page.write_text("{"); got = s.take(2.5); says("a broken file keeps the page and says why", b"line 1" in got and b"a=T" not in got)
s.write(b"l"); says("l gives letters", "Commits an hour" in s.take(1).decode(errors="replace"))
s.write(b"l"); says("l gives the picture back", s.take(1).count(b"a=T") == 12)
s.write(b"q"); s.take(0.5); says("q ends it, and the screen is as before", os.waitpid(s.pid, 0)[1] == 0 and s.raw.rstrip().endswith(b"\x1b[?1049l"))
table = tmp / "times.csv"; shutil.copy(ROOT / "examples/times.csv", table)
s = Screen(table, 65, 17, "--line", "day", "ms", "--by", "service"); look("named"); whole = len(s.places) == s.rows - 1
table.write_text(table.read_text().replace("Sun,search,396", "Sun,search,96")); got = s.take(2.5); look("named-new")
says("a CSV file is followed too, with its words", whole and got.count(b"a=T") > 0)
s.write(b"q"); s.take(0.5); os.waitpid(s.pid, 0)
try: alone = subprocess.run([CHARTS], stdin=pty.openpty()[1], capture_output=True, text=True, timeout=10)
except subprocess.TimeoutExpired: alone = None
says("without a page it says how one comes in, and does not wait for it", alone and (alone.returncode, alone.stdout) == (1, "") and "charts < PAGE.json" in alone.stderr)
sys.exit(bad > 0)
