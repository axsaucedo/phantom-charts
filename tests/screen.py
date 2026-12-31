"""A terminal that is played, for charts --live: it answers as Ghostty does, moves the pointer, and puts the picture together from what was sent.
Needs Pillow."""
import base64, fcntl, json, os, pathlib, pty, re, select, struct, subprocess, termios, time
from PIL import Image

CHARTS = pathlib.Path(__file__).resolve().parents[1] / "target/release/charts"
CELL, GROUND, END = (16, 33), "#0d0718", b"\x1b[?2026l"


class Screen:
    def __init__(self, page, cols, rows, *words):
        self.page, self.cols, self.rows = page, cols, rows
        self.pictures, self.places, self.raw = {}, {}, b""
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            time.sleep(0.3)
            os.execv(CHARTS, ["charts", "--live", str(page), *words])
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * CELL[0], rows * CELL[1]))
        self.first = self.take(5, b"\x1b[c")
        self.write(b"\x1b[6;33;16t\x1b_Gi=1;OK\x1b\\\x1b[?62c")
        self.first += self.take(5, END) + self.take(0.3)

    def write(self, b): os.write(self.fd, b)

    def take(self, seconds, until=None):
        """Reads for so long, or until this has come. Gives what came."""
        got, end = b"", time.perf_counter() + seconds
        while time.perf_counter() < end:
            if select.select([self.fd], [], [], 0.005)[0]:
                try: b = os.read(self.fd, 1 << 20)
                except OSError: break
                got += b
                if until and until in got: break
        self.raw += got
        for m in re.finditer(rb"\x1b_G([^;\x1b]*a=T[^;\x1b]*);([^\x1b]+)\x1b\\", got):
            k = dict(x.split("=") for x in m[1].decode().split(","))
            self.pictures[int(k["i"])] = Image.frombytes("RGBA", (int(k["s"]), int(k["v"])), open(base64.b64decode(m[2]), "rb").read())
        for m in re.finditer(r"\x1b\[(\d+);1H\x1b\[0;38;2;(\d+);(\d+);(\d+)m\U0010eeee(.)", got.decode(errors="replace")):
            self.places[int(m[1])] = (int(m[2]) << 16 | int(m[3]) << 8 | int(m[4]), [0x305, 0x30D, 0x30E, 0x310].index(ord(m[5])))
        return got

    def look(self):
        """What a person would see, without the row at the foot."""
        im = Image.new("RGBA", (self.cols * CELL[0], (self.rows - 1) * CELL[1]), GROUND)
        for y, (i, r) in self.places.items():
            im.alpha_composite(self.pictures[i].crop((0, r * CELL[1], self.cols * CELL[0], (r + 1) * CELL[1])), (0, (y - 1) * CELL[1]))
        return im.convert("RGB")

    def at(self, kind, index):
        """The middle of a mark, which the program itself says for a picture of this size."""
        size = f"{self.cols * CELL[0]}x{(self.rows - 1) * CELL[1]}"
        marks = json.loads(subprocess.run([CHARTS, "--png", self.page.with_suffix(".png"), "--size", size], stdin=self.page.open(), capture_output=True).stdout)["areas"]
        kinds = [c["kind"] for c in json.loads(self.page.read_text())["charts"]]
        a = next(a for a in marks if kinds[a["chart"]] == kind and a["index"] == index)
        return int(a["x"] + a["width"] / 2), int(a["y"] + a["height"] / 2)

    def point(self, x, y, button=35): self.write(b"\x1b[<%d;%d;%dM" % (button, x, y))
