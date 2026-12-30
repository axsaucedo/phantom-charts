// The program: a page as JSON on standard input, a picture or letters out.
use charts::{Page, json::quoted, letters};
use std::io::{IsTerminal, Read, Write};
#[cfg(target_os = "macos")]
mod live;
#[cfg(target_os = "macos")]
mod paint;

const HELP: &str = "charts < PAGE.json                                   a picture in Ghostty and in ph, letters elsewhere and into a file
charts --letters [--colour] [--size 65x47] < PAGE.json   letters, for so many columns and rows
charts --png FILE [--size 1040x1551] < PAGE.json     a picture of so many pixels, with a clear ground, and on standard output
                                                     where each mark is, as JSON. A cell counts as 16 by 33 pixels.
                                                     With --ground #0d0718 it has a ground of that colour
charts --picture [--size 65x47] < PAGE.json          the picture for a terminal, also into a file, which cat shows
charts --live PAGE.json                              the page in this terminal, with the numbers under the pointer.
                                                     It changes when the file does. l is letters, q ends
What a page can hold is in docs/PAGE.md";

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) {
        eprintln!("charts: {}", e.replace('\n', " "));
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut mode, mut to, mut size, mut colour, mut ground) = ("", String::new(), None, false, None);
    let mut args = args.iter();
    while let Some(a) = args.next() {
        let mut next = |what: &str| args.next().ok_or(format!("{a} needs {what}"));
        match a.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--letters" => mode = "letters",
            "--picture" => mode = "picture",
            "--colour" => colour = true,
            "--live" => (mode, to) = ("live", next("a file")?.clone()),
            "--png" => (mode, to) = ("png", next("a file")?.clone()),
            "--ground" => ground = Some(charts::colour(next("a colour")?)?),
            "--size" => {
                let s = next("a size as 65x47")?;
                let two = s.split_once('x').and_then(|(w, h)| Some((w.parse::<usize>().ok()?, h.parse::<usize>().ok()?)));
                size = Some(two.filter(|(w, h)| (1..=20000).contains(w) && (1..=20000).contains(h)).ok_or(format!("\"{s}\" is not a size as 65x47"))?);
            }
            f if !f.starts_with('-') => return Err(format!("a page comes on standard input: charts < {f}, or live: charts --live {f}")),
            _ => return Err(format!("\"{a}\" is unknown, see charts --help")),
        }
    }
    let mut out = std::io::stdout();
    let shows = out.is_terminal() && cfg!(target_os = "macos") && (std::env::var("TERM_PROGRAM").is_ok_and(|t| t == "ghostty") || std::env::var_os("PH_PANE").is_some());
    let mode = match mode {
        "" if shows => "picture",
        "" => "letters",
        m => m,
    };
    if mode == "live" {
        #[cfg(target_os = "macos")]
        return live::run(to.into());
        #[cfg(not(target_os = "macos"))]
        return Err("--live needs a Mac so far".into());
    }
    if std::io::stdin().is_terminal() {
        return Err("a page comes on standard input: charts < PAGE.json, see charts --help".into());
    }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| format!("standard input: {e}"))?;
    let page = Page::read(&text)?;
    let give = |out: &mut std::io::Stdout, b: &[u8]| match out.write_all(b).and_then(|_| out.flush()) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.to_string()),
        _ => Ok(()),
    };
    if mode == "letters" {
        let (cols, rows) = cells(size, mode)?;
        let g = letters::draw(&page, cols, rows);
        let s = if colour || out.is_terminal() { g.coloured() } else { g.plain() };
        return give(&mut out, s.as_bytes());
    }
    if mode == "png" {
        let (w, h) = size.unwrap_or((1040, 1551));
        let (png, d) = picture(&page, w, h, ground)?;
        std::fs::write(&to, png).map_err(|e| format!("{to}: {e}"))?;
        return give(&mut out, areas(&page, &d, w, h).as_bytes());
    }
    let (cols, rows) = cells(size, mode)?;
    let (png, _) = picture(&page, cols * 16, rows * 33, ground)?;
    give(&mut out, printed(&png, &letters::draw(&page, cols, rows).plain(), cols, rows).as_bytes())
}

fn cells(size: Option<(usize, usize)>, mode: &str) -> Result<(usize, usize), String> {
    let (c, r) = size.unwrap_or((65, 47));
    // A row beyond the marks that the terminal knows could not say which it is.
    let most = if mode == "picture" { (300, MARKS.len()) } else { (1000, 1000) };
    if c < 10 || r < 3 || c > most.0 || r > most.1 { Err(format!("the size is {c}x{r}, and can be 10x3 to {}x{} cells", most.0, most.1)) } else { Ok((c, r)) }
}

#[cfg(target_os = "macos")]
fn picture(page: &Page, w: usize, h: usize, ground: Option<charts::Colour>) -> Result<(Vec<u8>, charts::shapes::Drawing), String> {
    if w < 160 || h < 99 {
        return Err(format!("the size is {w}x{h}, and a picture has at least 160x99 pixels"));
    }
    let fonts = paint::Fonts::default();
    let d = charts::shapes::draw(page, w as f64, h as f64, &|t, s, b| fonts.wide(t, s, b));
    let clear = ground.unwrap_or([0; 4]).repeat(w * h);
    let png = paint::paint(&d.shapes, &fonts, clear, w, h, 1.0).and_then(|px| paint::png(px, w, h)).ok_or("the Mac gave no picture")?;
    Ok((png, d))
}

#[cfg(not(target_os = "macos"))]
fn picture(_: &Page, _: usize, _: usize, _: Option<charts::Colour>) -> Result<(Vec<u8>, charts::shapes::Drawing), String> {
    Err("pictures need a Mac so far, --letters works everywhere".into())
}

/// Where each mark is and what it says, for whoever has the pointer.
fn areas(page: &Page, d: &charts::shapes::Drawing, w: usize, h: usize) -> String {
    let r = |v: f64| format!("{}", (v * 10.0).round() / 10.0);
    let four = |a: &charts::shapes::Rect| format!("\"x\":{},\"y\":{},\"width\":{},\"height\":{}", r(a.x), r(a.y), r(a.w), r(a.h));
    let all: Vec<String> = d
        .areas
        .iter()
        .map(|a| {
            let c = &page.charts[a.chart];
            let says = if c.values.is_empty() && c.rows.is_empty() { Vec::new() } else { c.says(a.index) };
            let values: Vec<String> = says.iter().map(|(n, v)| format!("{{\"name\":{},\"value\":{}}}", quoted(n), v.map_or("null".into(), |v| v.to_string()))).collect();
            let label = if says.is_empty() { c.title.clone() } else { c.name(a.index) };
            format!("{{\"chart\":{},\"index\":{},{},\"mark\":{{{}}},\"label\":{},\"values\":[{}]}}", a.chart, a.index, four(&a.at), four(&a.mark), quoted(&label), values.join(","))
        })
        .collect();
    let cards: Vec<String> = d.cards.iter().map(|c| c.as_ref().map_or("null".into(), |c| format!("{{{}}}", four(c)))).collect();
    format!("{{\"width\":{w},\"height\":{h},\"charts\":[{}],\"areas\":[{}]}}\n", cards.join(","), all.join(","))
}

/// How the kitty protocol writes the number of a row, in its order: the first 60.
pub const MARKS: [u32; 60] = [
    0x305, 0x30d, 0x30e, 0x310, 0x312, 0x33d, 0x33e, 0x33f, 0x346, 0x34a, 0x34b, 0x34c, 0x350, 0x351, 0x352, 0x357, 0x35b, 0x363, 0x364, 0x365, 0x366, 0x367, 0x368, 0x369, 0x36a, 0x36b, 0x36c, 0x36d, 0x36e, 0x36f, 0x483, 0x484,
    0x485, 0x486, 0x487, 0x592, 0x593, 0x594, 0x595, 0x597, 0x598, 0x599, 0x59c, 0x59d, 0x59e, 0x59f, 0x5a0, 0x5a1, 0x5a8, 0x5a9, 0x5ab, 0x5ac, 0x5af, 0x5c4, 0x610, 0x611, 0x612, 0x613, 0x614, 0x615,
];

/// A picture that stands in the text, by characters that name it. So it scrolls as text does and stays.
fn printed(png: &[u8], words: &str, cols: usize, rows: usize) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    // Its number is the colour of its cells.
    let id = ((now / 1000) as u32 ^ std::process::id() << 8) & 0xff_ffff | 0x10_0000;
    let data = b64(png);
    let parts: Vec<&str> = data.as_bytes().chunks(4096).filter_map(|c| std::str::from_utf8(c).ok()).collect();
    let mut s = String::new();
    for (i, p) in parts.iter().enumerate() {
        let head = if i == 0 { format!("a=T,U=1,q=2,f=100,i={id},c={cols},r={rows},") } else { String::new() };
        s += &format!("\x1b_G{head}m={};{p}\x1b\\", (i + 1 < parts.len()) as u8);
    }
    // ph shows and copies these words where the picture has no room. Other terminals pass over them.
    s += &format!("\x1b_ph;{id};{}\x1b\\", b64(words.as_bytes()));
    for m in &MARKS[..rows] {
        s += &format!("\x1b[38;2;{};{};{}m\u{10eeee}", id >> 16 & 255, id >> 8 & 255, id & 255);
        s.extend([*m, MARKS[0]].into_iter().filter_map(char::from_u32));
        s.extend(std::iter::repeat_n('\u{10eeee}', cols - 1));
        s += "\x1b[0m\n";
    }
    s
}

pub fn b64(b: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len() / 3 * 4 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { L[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}
