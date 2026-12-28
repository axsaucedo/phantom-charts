"""Plays a terminal for charts --live: python3 live.py [OUT.png]. It answers as Ghostty does, moves the pointer, writes new numbers, and puts
the picture together from what was sent, so that one can look at it. Needs numpy-free Python and Pillow."""
import base64, fcntl, json, os, pathlib, pty, re, select, shutil, struct, sys, termios, time
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[1]
COLS, ROWS, CELL = 65, 48, (16, 33)
tmp = ROOT / "tmp/live"; shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir(parents=True)
page = tmp / "page.json"; page.write_text((ROOT / "examples/day.json").read_text())
pid, fd = pty.fork()
if pid == 0:
    time.sleep(0.3)
    os.execv(ROOT / "target/release/charts", ["charts", "--live", str(page)])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, COLS * CELL[0], ROWS * CELL[1]))
pictures, rows, raw = {}, {}, b""


def take(seconds, until=None):
    """Reads for so long, or until this has come. Gives what came."""
    global raw
    got, end = b"", time.perf_counter() + seconds
    while time.perf_counter() < end:
        if select.select([fd], [], [], 0.005)[0]:
            try: b = os.read(fd, 1 << 20)
            except OSError: break
            got += b
            if until and until in got: break
    raw += got
    for m in re.finditer(rb"\x1b_G([^;\x1b]*a=T[^;\x1b]*);([^\x1b]+)\x1b\\", got):
        k = dict(x.split("=") for x in m[1].decode().split(","))
        pictures[int(k["i"])] = Image.frombytes("RGBA", (int(k["s"]), int(k["v"])), open(base64.b64decode(m[2]), "rb").read())
    for m in re.finditer(r"\x1b\[(\d+);1H\x1b\[0;38;2;(\d+);(\d+);(\d+)m\U0010eeee(.)", got.decode(errors="replace")):
        rows[int(m[1])] = (int(m[2]) << 16 | int(m[3]) << 8 | int(m[4]), [0x305, 0x30D, 0x30E, 0x310].index(ord(m[5])))
    return got


def look(name):
    im = Image.new("RGBA", (COLS * CELL[0], ROWS * CELL[1]), "#0d0718")
    for y, (i, r) in rows.items():
        im.alpha_composite(pictures[i].crop((0, r * CELL[1], COLS * CELL[0], (r + 1) * CELL[1])), (0, (y - 1) * CELL[1]))
    im.convert("RGB").save(tmp / name)


def says(what, ok):
    print("ok  " if ok else "FAIL", what); says.bad += not ok
says.bad = 0
END = b"\x1b[?2026l"

got = take(3, b"\x1b[c"); os.write(fd, b"\x1b[6;33;16t\x1b_Gi=1;OK\x1b\\\x1b[?62c"); got += take(3, END); take(0.3)
says("it asks for movement (1003) in pixels (1016)", b"\x1b[?1003h" in got and b"\x1b[?1016h" in got)
says(f"the whole page is there, {len(rows)} rows", len(rows) == ROWS - 1); look("rest.png")
waits = []
for i in range(48):  # over each hour of the bars, twice
    t = time.perf_counter(); os.write(fd, b"\x1b[<35;%d;%dM" % (100 + i * 38 % 912, 500)); take(1, END); waits.append((time.perf_counter() - t) * 1000)
waits.sort(); says(f"a mark follows in {waits[24]:.0f} ms, the longest {waits[-1]:.0f} (at most 50)", waits[-1] < 50)
os.write(fd, b"\x1b[<35;716;500M"); take(0.4); look("bar.png")
says("the same mark again sends nothing", (os.write(fd, b"\x1b[<35;717;502M"), take(0.4))[1] == b"")
os.write(fd, b"\x1b[<0;716;900M"); take(0.4); look("line.png")
os.write(fd, b"\x1b[<35;300;1260M"); take(0.4); look("row.png")
os.write(fd, b"\x1b[<35;900;150M"); take(0.4); look("large.png")
os.write(fd, b"\x1b[<288;0;0M"); take(0.4); look("left.png")
says("the pointer leaves the pane (256), and the box is gone", (tmp / "left.png").read_bytes() == (tmp / "rest.png").read_bytes())
new = json.loads(page.read_text()); new["charts"][1]["values"][16] = 60; page.write_text(json.dumps(new)); got = take(2.5); look("new.png")
says("new numbers in the file show by themselves", got.count(b"a=T") > 0)
page.write_text("{"); got = take(2.5); says("a broken file keeps the page and says why", b"line 1" in got and b"a=T" not in got)
os.write(fd, b"l"); got = take(1); says("l gives letters", "Commits an hour" in got.decode(errors="replace"))
os.write(fd, b"l"); got = take(1); says("l gives the picture back", got.count(b"a=T") == 12)
os.write(fd, b"q"); take(0.5); says("q ends it, and the screen is as before", os.waitpid(pid, 0)[1] == 0 and raw.rstrip().endswith(b"\x1b[?1049l"))
sys.exit(says.bad > 0)
