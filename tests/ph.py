"""A ph of our own with a window, for the checks that need one. ph is an IDE for agents that runs in the terminal, and it must be installed.
It has a socket and a folder of its own, so it never touches one that runs. PH_BIN=/path/to/ph chooses another."""
import base64, contextlib, ctypes, fcntl, os, pathlib, pty, re, shutil, struct, subprocess, tempfile, termios, threading, time

PH = os.environ.get("PH_BIN") or shutil.which("ph")
CELL = (16, 33)


def processor(pid):
    """The processor time of a process so far, in seconds."""
    b, info = (ctypes.c_uint64 * 40)(), (ctypes.c_uint32 * 2)()
    ctypes.CDLL(None).proc_pid_rusage(pid, 2, ctypes.byref(b))
    ctypes.CDLL(None).mach_timebase_info(info)
    return (b[2] + b[3]) * info[0] / info[1] / 1e9


class Terminal:
    """Plays Ghostty: answers what ph asks, and keeps all that ph sends with its moment."""
    def __init__(self, argv, env, cols, rows):
        self.all, self.text, self.took = [], b"", None
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            time.sleep(0.3)
            os.execve(argv[0], argv, env)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * CELL[0], rows * CELL[1]))
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        asked = False
        while True:
            try:
                b = os.read(self.fd, 1 << 20)
            except OSError:
                return
            if not b:
                return
            self.all.append((time.perf_counter(), b))
            self.text = self.text[-4000:] + b
            if not asked and b"\x1b[c" in self.text:
                asked = True
                os.write(self.fd, b"\x1bP>|ghostty 1.4.0\x1b\\\x1b[?0u\x1b[6;%d;%dt\x1b[?62c" % (CELL[1], CELL[0]))
            # A terminal reads the file of each picture, and a program that sends them waits for that.
            for m in re.finditer(rb"\x1b_G[^;\x1b]*t=f[^;\x1b]*;([^\x1b]+)\x1b\\", self.text):
                if m[1] != self.took:
                    self.took = m[1]
                    with contextlib.suppress(OSError), open(base64.b64decode(m[1]), "rb", 0) as f:
                        f.read(1)


@contextlib.contextmanager
def window(cols, rows):
    """The command, the window and the daemon, which is ended by its process id."""
    if not PH:
        raise SystemExit("this check needs ph")
    tmp = pathlib.Path(tempfile.mkdtemp())  # short, since the path of a socket can have 104 characters
    (tmp / "home/stores").mkdir(parents=True)
    env = {"PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "SHELL": "/bin/sh", "PH_DEFAULT_CMD": "/bin/sh", "TERM": "xterm-ghostty",
           "HOME": str(tmp / "home"), "PH_SOCK": str(tmp / "s"), "PH_DIR": str(tmp / "home"), "PH_STORES": str(tmp / "home/stores")}
    ph = lambda *a: subprocess.run([PH, *map(str, a)], env=env, capture_output=True, text=True, timeout=30).stdout.strip()
    daemon = subprocess.Popen([PH, "daemon", tmp / "s", tmp / "layout.json", tmp / "log.jsonl"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    t = None
    try:
        until = time.time() + 10
        while not (tmp / "s").exists() and time.time() < until:
            time.sleep(0.1)
        ph("new")
        t = Terminal([PH, "attach"], env, cols, rows)
        time.sleep(1.5)
        yield ph, t, daemon
    finally:
        for p in [t and t.pid, daemon.pid]:
            if p:
                with contextlib.suppress(OSError):
                    os.kill(p, 15)
                    os.waitpid(p, 0)
        shutil.rmtree(tmp, ignore_errors=True)
