"""Makes the film of the README, docs/film.webp, from the real program: python3 docs/film.py
The pictures are what charts --live sends to a terminal that is played, and the letters are what it writes there. The pointer is drawn over them.
"""
import json, os, pathlib, re, shutil, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests")); sys.dont_write_bytecode = True
from screen import CELL, CHARTS, END, GROUND, Screen

COLS, ROWS, WIDTH, BAR = 130, 36, 1200, 48
TMP = ROOT / "tmp/film"; shutil.rmtree(TMP, ignore_errors=True); TMP.mkdir(parents=True)
page = TMP / "page.json"; shutil.copy(ROOT / "examples/day.json", page)
SAYS = ImageFont.truetype("/System/Library/Fonts/SFNS.ttf", 24)
frames, times = [], []


def frame(im, says, stays, pointer=None):
    if pointer:
        x, y = pointer
        ImageDraw.Draw(im).polygon([(x + a * 1.7, y + b * 1.7) for a, b in [(0, 0), (0, 17), (4, 13), (7, 20), (10, 19), (7, 12), (12, 12)]], fill="white", outline="black")
    high = WIDTH * im.height // im.width
    out = Image.new("RGB", (WIDTH, high + BAR), "#1c1430"); out.paste(im.resize((WIDTH, high), Image.LANCZOS))
    ImageDraw.Draw(out).text((20, high + 9), says, font=SAYS, fill="#f1eaff")
    frames.append(out); times.append(stays)


def letters(text):
    """Coloured letters as Ghostty draws them: blocks and dots reach to the edge of their cell."""
    im = Image.new("RGB", (COLS * CELL[0], (ROWS - 1) * CELL[1]), GROUND); d = ImageDraw.Draw(im); mono = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 26)
    for y, line in enumerate(text.split("\n")):
        x, ink, ground = 0, "white", None
        for m in re.finditer(r"\x1b\[([\d;]*)m|(.)", line):
            if m[2] is None:
                v = [int(t or 0) for t in m[1].split(";")]
                if v[0] == 38: ink = tuple(v[2:5])
                else: ground = tuple(v[2:5]) if v[0] == 48 else None
                continue
            c, X, Y = ord(m[2]), x * CELL[0], y * CELL[1]
            if ground: d.rectangle([X, Y, X + 15, Y + 32], fill=ground)
            if 0x2800 <= c < 0x2900:
                for bit, a, b in [(1, 0, 0), (2, 0, 1), (4, 0, 2), (64, 0, 3), (8, 1, 0), (16, 1, 1), (32, 1, 2), (128, 1, 3)]:
                    if (c - 0x2800) & bit: d.ellipse([X + 1 + a * 8, Y + 1 + b * 8.25, X + 6 + a * 8, Y + 6 + b * 8.25], fill=ink)
            elif 0x2581 <= c <= 0x2588: d.rectangle([X, Y + 33 - 33 * (c - 0x2580) / 8, X + 15, Y + 32], fill=ink)
            else: d.text((X, Y + 1), m[2], font=mono, fill=ink)
            x += 1
    return im


s = Screen(page, COLS, ROWS)
frame(s.look(), "charts --live day.json   numbers go in, and charts come out", 2600)
was = None
for says, kind, marks in [("Point at a bar, and it says its numbers", "bars", range(8, 16)), ("The same for a line", "line", range(9, 17)), ("and for a row", "rows", range(0, 4))]:
    for i in marks:
        x, y = s.at(kind, i)
        for k in (range(1, 5) if was and i == marks[0] else [4]):  # it goes over to the next chart in steps
            at = (x, y) if k == 4 else (was[0] + (x - was[0]) * k // 4, was[1] + (y - was[1]) * k // 4)
            s.point(*at); s.take(0.15); frame(s.look(), says, 1900 if i == marks[-1] and k == 4 else 170, at)
        was = (x, y)
s.write(b"\x1b[<288;0;0M"); s.take(0.3)
says = "Write new numbers into the file, and the page follows"
frame(s.look(), says, 900)
d = json.loads(page.read_text()); bars = next(c for c in d["charts"] if c["kind"] == "bars")
for h, more in [(17, 30), (18, 38), (19, 41)]:
    bars["values"][h] += more; d["charts"][0]["values"][h] += more; d["charts"][0]["value"] = str(sum(bars["values"]))
    d["charts"][0]["under"][1] = f"{sum(bars['values']) - sum(bars['earlier']):+}"
    page.write_text(json.dumps(d)); s.take(3, END); s.take(0.2); frame(s.look(), says, 2000 if h == 19 else 700)
s.write(b"l"); s.take(0.6)
text = subprocess.run([CHARTS, "--letters", "--colour", "--size", f"{COLS}x{ROWS - 1}"], stdin=page.open(), capture_output=True, text=True).stdout
if text.split("\n")[3].split("\x1b[0m")[0] not in s.raw.decode(errors="replace"):
    sys.exit("the live page writes other letters than --letters")
frame(letters(text), "l   the same in letters, for a terminal without pictures", 3200)
s.write(b"q"); s.take(0.5); os.waitpid(s.pid, 0)
out = ROOT / "docs/film.webp"
frames[0].save(out, save_all=True, append_images=frames[1:], duration=times, loop=0, quality=80, method=6)
print(f"docs/film.webp: {len(frames)} pictures, {sum(times) / 1000} s, {out.stat().st_size // 1024} KB")
