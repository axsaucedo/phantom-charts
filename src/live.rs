// The page in this terminal until q, with the numbers of a mark where the pointer is. Only what has changed is sent.
use crate::paint::{Fonts, paint};
use crate::{MARKS, b64};
use charts::{Page, letters, shapes};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime};

static RESIZED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(s: libc::c_int) {
    if s == libc::SIGWINCH { &RESIZED } else { &STOP }.store(true, Relaxed);
}

/// Another screen, no cursor, and every movement of the pointer in pixels.
const OURS: &str = "\x1b[?1049h\x1b[?25l\x1b[?1002h\x1b[?1003h\x1b[?1006h\x1b[?1016h";
const BACK: &str = "\x1b[?1016l\x1b[?1006l\x1b[?1003l\x1b[?1002l\x1b[?25h\x1b[?1049l";
/// Rows of one picture. Few, since one is made anew for each change in it.
const ROWS: usize = 4;

struct Tty {
    tty: File,
    saved: libc::termios,
    buf: Vec<u8>,
}

impl Tty {
    /// Raw until it is dropped.
    fn open() -> std::io::Result<Tty> {
        let tty = File::options().read(true).write(true).open("/dev/tty")?;
        // SAFETY: termios is plain data that tcgetattr fills before it is used.
        let saved = unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(tty.as_raw_fd(), &mut t) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let mut raw = t;
            libc::cfmakeraw(&mut raw);
            libc::tcsetattr(tty.as_raw_fd(), libc::TCSANOW, &raw);
            t
        };
        Ok(Tty { tty, saved, buf: Vec::new() })
    }

    fn write(&mut self, s: &str) {
        let _ = self.tty.write_all(s.as_bytes());
    }

    /// Waits for input this long. False when the terminal is gone.
    fn wait(&mut self, ms: i32) -> bool {
        // Not poll: on macOS that says at once that /dev/tty is ready, always.
        // SAFETY: a set with one descriptor, far below its limit.
        let ready = unsafe {
            let mut set: libc::fd_set = std::mem::zeroed();
            libc::FD_SET(self.tty.as_raw_fd(), &mut set);
            let mut t = libc::timeval { tv_sec: (ms / 1000).into(), tv_usec: ms % 1000 * 1000 };
            libc::select(self.tty.as_raw_fd() + 1, &mut set, std::ptr::null_mut(), std::ptr::null_mut(), &mut t)
        };
        if ready <= 0 {
            return true; // nothing, or a signal
        }
        let mut b = [0u8; 8192];
        match self.tty.read(&mut b) {
            Ok(n) if n > 0 => self.buf.extend_from_slice(&b[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            _ => return false,
        }
        true
    }

    /// Columns, rows and a cell in pixels, and whether the terminal shows pictures that characters stand for.
    fn ask(&mut self) -> (usize, usize, (usize, usize), bool) {
        // Every terminal answers the last, so that ends the wait.
        self.write("\x1b[16t\x1b_Ga=q,U=1,i=1,s=1,v=1,f=24;AAAA\x1b\\\x1b[c");
        let until = Instant::now() + Duration::from_millis(500);
        let done = |b: &[u8]| b.windows(3).position(|w| w == b"\x1b[?").is_some_and(|i| b[i..].contains(&b'c'));
        while !done(&self.buf) && Instant::now() < until && self.wait(50) {}
        let said = String::from_utf8_lossy(&std::mem::take(&mut self.buf)).into_owned();
        let cell = said.split_once("\x1b[6;").and_then(|s| s.1.split_once('t')).and_then(|s| s.0.split_once(';')).and_then(|(h, w)| Some((w.parse().ok()?, h.parse().ok()?)));
        // SAFETY: a winsize is plain data that the call fills.
        let w = unsafe {
            let mut w: libc::winsize = std::mem::zeroed();
            libc::ioctl(self.tty.as_raw_fd(), libc::TIOCGWINSZ, &mut w);
            w
        };
        (w.ws_col.max(10) as usize, w.ws_row.max(4) as usize, cell.filter(|c: &(usize, usize)| c.0 > 3 && c.1 > 7).unwrap_or((16, 33)), said.contains("\x1b_Gi=1;OK"))
    }
}

impl Drop for Tty {
    fn drop(&mut self) {
        self.write(BACK);
        // SAFETY: the termios read from this terminal at the start.
        unsafe { libc::tcsetattr(self.tty.as_raw_fd(), libc::TCSANOW, &self.saved) };
    }
}

struct Live {
    page: Page,
    fonts: Fonts,
    cols: usize,
    /// Without the line at the foot.
    rows: usize,
    cell: (usize, usize),
    letters: bool,
    drawing: shapes::Drawing,
    /// The page without a pointer, and what the terminal shows now.
    base: Vec<u8>,
    shown: Vec<u8>,
    /// The number of the picture of each strip, 0 for none.
    ids: Vec<u32>,
    next: u32,
    tmp: PathBuf,
    old: Vec<(Instant, PathBuf)>,
}

impl Live {
    fn wide(&self) -> usize {
        self.cols * self.cell.0
    }
    fn high(&self) -> usize {
        self.rows * self.cell.1
    }
    /// Pixels for one of the units that a page is laid out in.
    fn unit(&self) -> f64 {
        self.cell.1 as f64 / 33.0
    }

    fn lay(&mut self) -> Result<(), String> {
        let (w, h, u) = (self.wide(), self.high(), self.unit());
        self.drawing = shapes::draw(&self.page, w as f64 / u, h as f64 / u, &|t, s, b| self.fonts.wide(t, s, b));
        self.base = paint(&self.drawing.shapes, &self.fonts, vec![0; w * h * 4], w, h, u).ok_or("the Mac gave no picture")?;
        Ok(())
    }

    /// What has to go to the terminal so that it shows the page with this mark lit.
    fn draw(&mut self, lit: Option<usize>, foot: &str) -> Result<String, String> {
        let mut s = String::new();
        let mut after = String::new();
        if self.letters {
            s += "\x1b[H";
            for l in letters::draw(&self.page, self.cols, self.rows).coloured().lines() {
                s += &format!("\x1b[0m{l}\x1b[K\r\n");
            }
        } else {
            let (w, h, u) = (self.wide(), self.high(), self.unit());
            let mut px = self.base.clone();
            if let Some(a) = lit {
                let over = shapes::pointed(&self.page, &self.drawing, a, w as f64 / u, h as f64 / u, &|t, s, b| self.fonts.wide(t, s, b));
                px = paint(&over, &self.fonts, px, w, h, u).ok_or("the Mac gave no picture")?;
            }
            // The same page as letters goes along, for ph read and for a copy.
            let words = letters::draw(&self.page, self.cols, self.rows).plain();
            let words: Vec<&str> = words.lines().collect();
            let strip = w * 4 * self.cell.1 * ROWS;
            self.ids.resize(self.rows.div_ceil(ROWS), 0);
            let mut places = String::new();
            for (n, new) in px.chunks(strip).enumerate() {
                if self.ids[n] != 0 && self.shown.get(n * strip..n * strip + new.len()) == Some(new) {
                    continue;
                }
                let (id, rows) = (self.next, new.len() / (w * 4 * self.cell.1));
                self.next += 1;
                let file = self.tmp.join(format!("{id}.rgba"));
                std::fs::write(&file, straight(new)).map_err(|e| format!("{}: {e}", file.display()))?;
                s += &format!("\x1b_Ga=T,U=1,t=f,f=32,s={w},v={},i={id},c={},r={rows},q=2;{}\x1b\\", rows * self.cell.1, self.cols, b64(file.to_string_lossy().as_bytes()));
                s += &format!("\x1b_ph;{id};{}\x1b\\", b64(words[n * ROWS..(n * ROWS + rows).min(words.len())].join("\n").as_bytes()));
                for r in 0..rows {
                    // The cells after the first go on from it, and are asked for as a repeat.
                    let mark = |n: usize| char::from_u32(MARKS[n]).unwrap_or(' ');
                    places += &format!("\x1b[{};1H\x1b[0;38;2;{};{};{}m\u{10eeee}{}{}\u{10eeee}\x1b[{}b", n * ROWS + r + 1, id >> 16 & 255, id >> 8 & 255, id & 255, mark(r), mark(0), self.cols - 2);
                }
                let was = std::mem::replace(&mut self.ids[n], id);
                self.forget(was, &mut after);
            }
            self.shown = px;
            if places.is_empty() && foot.is_empty() {
                return Ok(String::new());
            }
            s += "\x1b[?2026h";
            s += &places;
        }
        if !foot.is_empty() {
            s += &format!("\x1b[{};1H\x1b[0;38;2;107;90;142m{}\x1b[K", self.rows + 1, foot.chars().take(self.cols).collect::<String>());
        }
        // The pictures from before go only when the new ones stand, so nothing flickers.
        Ok(s + "\x1b[0m\x1b[?2026l" + &after)
    }

    fn forget(&mut self, id: u32, after: &mut String) {
        if id != 0 {
            *after += &format!("\x1b_Ga=d,d=I,i={id},q=2\x1b\\");
            self.old.push((Instant::now(), self.tmp.join(format!("{id}.rgba"))));
        }
    }

    fn clear(&mut self) -> String {
        let mut s = String::new();
        for id in std::mem::take(&mut self.ids) {
            self.forget(id, &mut s);
        }
        self.shown.clear();
        s + "\x1b[0m\x1b[2J"
    }
}

/// The terminal wants colours that are not multiplied with their alpha.
fn straight(px: &[u8]) -> Vec<u8> {
    let mut out = px.to_vec();
    for p in out.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

/// How the text of the file becomes a page.
type Reads<'a> = &'a dyn Fn(&str) -> Result<Page, String>;

fn read(file: &PathBuf, how: Reads) -> Result<Page, String> {
    how(&std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?)
}

fn stamp(file: &PathBuf) -> Option<(SystemTime, u64)> {
    std::fs::metadata(file).and_then(|m| Ok((m.modified()?, m.len()))).ok()
}

pub fn run(file: PathBuf, how: Reads) -> Result<(), String> {
    let mut seen = stamp(&file);
    let page = read(&file, how)?;
    let mut tty = Tty::open().map_err(|e| format!("no terminal: {e}"))?;
    for s in [libc::SIGWINCH, libc::SIGHUP, libc::SIGTERM] {
        // SAFETY: the handler only sets a flag.
        unsafe { libc::signal(s, on_signal as *const () as libc::sighandler_t) };
    }
    let tmp = std::env::temp_dir().join(format!("charts-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    tty.write(OURS);
    let done = show(&mut tty, page, &file, how, &mut seen, tmp.clone());
    drop(tty);
    let _ = std::fs::remove_dir_all(tmp);
    done
}

fn show(tty: &mut Tty, page: Page, file: &PathBuf, how: Reads, seen: &mut Option<(SystemTime, u64)>, tmp: PathBuf) -> Result<(), String> {
    let (cols, rows, cell, shows) = tty.ask();
    let mut l = Live { page, fonts: Fonts::default(), cols, rows: rows - 1, cell, letters: !shows, drawing: Default::default(), base: vec![], shown: vec![], ids: vec![], next: 1, tmp, old: vec![] };
    let foot = if shows { "point or click   l letters   q ends" } else { "letters, since this terminal shows no pictures   q ends" };
    let mut lit: Option<usize> = None;
    l.lay()?;
    let s = l.draw(lit, foot)?;
    tty.write(&s);
    while !STOP.load(Relaxed) && tty.wait(1000) {
        let (mut again, mut words, was) = (false, String::new(), lit);
        for e in events(&mut tty.buf) {
            match e {
                In::Key('q' | '\x03') => return Ok(()),
                In::Key('\x1b') | In::Gone => lit = None,
                In::Key('l') if shows => {
                    l.letters = !l.letters;
                    let s = l.clear();
                    tty.write(&s);
                    (again, words, lit) = (true, foot.into(), None);
                }
                // Moved, pressed or dragged. Several that came together end in one picture.
                In::Mouse(x, y) if !l.letters => lit = l.drawing.hit(x / l.unit(), y / l.unit()),
                _ => {}
            }
        }
        if RESIZED.swap(false, Relaxed) {
            let (cols, rows, cell, _) = tty.ask();
            let s = l.clear();
            tty.write(&s);
            (l.cols, l.rows, l.cell) = (cols, rows - 1, cell);
            l.lay()?;
            (again, words, lit) = (true, foot.into(), None);
        }
        let now = stamp(file);
        if now != *seen {
            *seen = now;
            match read(file, how) {
                Ok(p) => {
                    l.page = p;
                    l.lay()?;
                    lit = lit.filter(|a| *a < l.drawing.areas.len());
                    (again, words) = (true, foot.into());
                }
                // The last good page stays, and its foot says why.
                Err(e) => (again, words) = (true, e),
            }
        }
        if again || lit != was {
            let s = l.draw(lit, &words)?;
            tty.write(&s);
        }
        l.old.retain(|(at, f)| {
            let keep = at.elapsed() < Duration::from_secs(2);
            if !keep {
                let _ = std::fs::remove_file(f);
            }
            keep
        });
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
enum In {
    Key(char),
    Mouse(f64, f64),
    Gone,
}

/// Keys and the pointer out of what came in. What is not whole yet stays.
fn events(buf: &mut Vec<u8>) -> Vec<In> {
    let mut out = Vec::new();
    while let Some(first) = buf.first() {
        let n = if buf.starts_with(b"\x1b[") {
            let Some(end) = buf[2..].iter().position(|c| (0x40..=0x7e).contains(c)) else { break };
            let s = String::from_utf8_lossy(&buf[2..end + 3]).into_owned();
            if let Some(m) = s.strip_prefix('<') {
                let v: Vec<f64> = m[..m.len() - 1].split(';').filter_map(|v| v.parse().ok()).collect();
                // 256: the pointer has left, and the place in the report means nothing.
                if v.first().is_some_and(|b| *b as u32 & 256 != 0) {
                    out.push(In::Gone);
                } else
                // Let go says nothing new, and the wheel has nowhere to go.
                if let ([b, x, y], true) = (&v[..], m.ends_with('M'))
                    && (*b as u32) & 64 == 0
                {
                    out.push(In::Mouse(*x, *y));
                }
            }
            end + 3
        } else if buf.starts_with(b"\x1b_") || buf.starts_with(b"\x1bP") {
            let Some(end) = buf.windows(2).position(|w| w == b"\x1b\\") else { break };
            end + 2
        } else {
            out.push(In::Key(*first as char));
            1
        };
        buf.drain(..n);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_in_two_pieces_is_one() {
        let mut b = b"l\x1b[<35;120;7".to_vec();
        assert_eq!(events(&mut b), [In::Key('l')]);
        b.extend(b"00M\x1b[<0;1;2mq");
        assert_eq!(events(&mut b), [In::Mouse(120.0, 700.0), In::Key('q')]);
        b.extend(b"\x1b[<288;0;0M");
        assert_eq!(events(&mut b), [In::Gone]);
        assert!(b.is_empty());
    }
}
