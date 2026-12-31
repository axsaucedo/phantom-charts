// The program: a page as JSON on standard input, a picture or letters out.
use charts::{Kind, Page, json::quoted, letters, table::Ask};
use std::io::{IsTerminal, Read, Write};
#[cfg(target_os = "macos")]
mod live;
#[cfg(target_os = "macos")]
mod paint;

const HELP: &str = "One chart from a CSV file, whose first line names the columns:
charts times.csv --line day ms                a line. day is the column of the places, ms that of the numbers
charts times.csv --line day ms --by service   a line for each name in the column service, 7 at most
charts times.csv --line day ms errors         a line for each column
charts times.csv --bars day ms --by service   bars side by side, and with --stacked on each other
charts sizes.csv --rows name size             a bar that lies for each line of the file
--title WORDS names it. --from 0.9 and --to 1 say where the axis begins and ends, and bars stand on 0. An empty cell was not counted, and is a gap.

A page of several charts from a JSON file, as docs/PAGE.md describes it:
charts page.json

Without a file, either comes on standard input. It is a picture in Ghostty and in ph, and letters elsewhere and into a pipe.
--letters [--colour]   letters. --size 65x47 for so many columns and rows
--png FILE             a picture, and on standard output where each mark is, as JSON. --size 1040x1551 for so many pixels.
                       A cell counts as 16 by 33. Its ground is clear and its text light, so --ground #0d0718 gives it a dark one
--picture              the picture for a terminal, also into a file, which cat shows
--live                 in this terminal, with the numbers under the pointer. It changes when the file does. l is letters, q ends";

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) {
        eprintln!("charts: {}", e.replace('\n', " "));
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut mode, mut to, mut size, mut colour, mut ground) = ("", String::new(), None, false, None);
    let (mut file, mut ask, mut by, mut stacked, mut title) = (None::<String>, None::<(Kind, Vec<String>)>, None, false, None);
    let (mut from, mut end) = (None, None);
    let mut args = args.iter().peekable();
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
            "--live" => mode = "live",
            "--line" | "--bars" | "--rows" => {
                let columns: Vec<String> = std::iter::from_fn(|| args.next_if(|n| !n.starts_with("--")).cloned()).collect();
                if columns.len() < 2 {
                    return Err(format!("{a} needs two columns, as in charts times.csv {a} day ms"));
                }
                let kind = [("--line", Kind::Line), ("--bars", Kind::Bars), ("--rows", Kind::Rows)].into_iter().find(|k| k.0 == a).map_or(Kind::Line, |k| k.1);
                if ask.replace((kind, columns)).is_some() {
                    return Err("one of --line, --bars and --rows at a time".into());
                }
            }
            "--by" => by = Some(next("a column")?.clone()),
            "--stacked" => stacked = true,
            "--from" | "--to" => {
                let n = next("a number")?;
                let v = n.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("{a} needs a number and got \"{n}\""))?;
                *(if a == "--from" { &mut from } else { &mut end }) = Some(v);
            }
            "--title" => title = Some(next("words")?.clone()),
            "--png" => (mode, to) = ("png", next("a file")?.clone()),
            "--ground" => ground = Some(charts::colour(next("a colour")?)?),
            "--size" => {
                let s = next("a size as 65x47")?;
                let two = s.split_once('x').and_then(|(w, h)| Some((w.parse::<usize>().ok()?, h.parse::<usize>().ok()?)));
                size = Some(two.filter(|(w, h)| (1..=20000).contains(w) && (1..=20000).contains(h)).ok_or(format!("\"{s}\" is not a size as 65x47"))?);
            }
            f if !f.starts_with('-') && file.is_none() => file = Some(f.into()),
            f if !f.starts_with('-') => return Err(format!("one file at a time, and \"{f}\" is the second")),
            _ => return Err(format!("\"{a}\" is unknown, see charts --help")),
        }
    }
    if ask.is_none() && (by.is_some() || stacked || title.is_some() || from.is_some() || end.is_some()) {
        return Err("--by, --stacked, --title, --from and --to go with --line, --bars or --rows".into());
    }
    let ask = ask.map(|(kind, c)| Ask { kind, x: c[0].clone(), y: c[1..].to_vec(), by, stacked, title, from, to: end });
    // A table without a word on what to draw. Its columns help whoever writes that word.
    if let Some(f) = file.as_ref().filter(|f| ask.is_none() && [".csv", ".tsv"].iter().any(|e| f.ends_with(e))) {
        let columns = charts::table::columns(&text_of(f)?)?.join(", ");
        return Err(format!("say what to draw, as in charts {f} --line X Y. Its columns are {columns}"));
    }
    // A file that comes last is taken as a column, and the program would wait for standard input without a word.
    if let Some((kind, f)) = ask.as_ref().filter(|_| file.is_none()).and_then(|a| Some((a.kind, a.y.last()?))).filter(|(_, f)| f.contains('.') && std::path::Path::new(f).is_file()) {
        let word = if kind == Kind::Rows {
            "rows"
        } else if kind == Kind::Bars {
            "bars"
        } else {
            "line"
        };
        return Err(format!("{f} is a file, and has to come first: charts {f} --{word} X Y"));
    }
    let read = move |text: &str| ask.as_ref().map_or_else(|| Page::read(text), |a| a.page(text));
    let mut out = std::io::stdout();
    let shows = out.is_terminal() && cfg!(target_os = "macos") && (std::env::var("TERM_PROGRAM").is_ok_and(|t| t == "ghostty") || std::env::var_os("PH_PANE").is_some());
    let by_itself = mode.is_empty();
    let mode = match mode {
        "" if shows => "picture",
        "" => "letters",
        m => m,
    };
    if mode == "live" {
        #[cfg(target_os = "macos")]
        return live::run(file.ok_or("--live needs a file, which it follows")?.into(), &read);
        #[cfg(not(target_os = "macos"))]
        return Err("--live needs a Mac so far".into());
    }
    let mut text = String::new();
    match &file {
        Some(f) => text = text_of(f)?,
        None if std::io::stdin().is_terminal() => return Err("it needs a page: charts PAGE.json or charts < PAGE.json, see charts --help".into()),
        None => std::io::stdin().read_to_string(&mut text).map(|_| ()).map_err(|e| format!("standard input: {e}"))?,
    }
    let page = read(&text)?;
    let give = |out: &mut std::io::Stdout, b: &[u8]| match out.write_all(b).and_then(|_| out.flush()) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.to_string()),
        _ => Ok(()),
    };
    // More rows than a picture in a terminal can have come as letters, unless a picture was asked for.
    let mode = if by_itself && mode == "picture" && size.is_none() && page.usual(false, MARKS.len()).is_err() { "letters" } else { mode };
    let most = match mode {
        "letters" => 1000,
        "picture" => MARKS.len(),
        _ => 20000 / 33,
    };
    let size = size.map_or_else(|| page.usual(mode == "letters", most).map(|(w, h)| if mode == "png" { (w * 16, h * 33) } else { (w, h) }), Ok)?;
    if mode == "letters" {
        let (cols, rows) = cells(size, mode)?;
        let g = letters::draw(&page, cols, rows);
        let s = if colour || out.is_terminal() { g.coloured() } else { g.plain() };
        return give(&mut out, s.as_bytes());
    }
    if mode == "png" {
        let (w, h) = size;
        let (png, d) = picture(&page, w, h, ground)?;
        std::fs::write(&to, png).map_err(|e| format!("{to}: {e}"))?;
        return give(&mut out, areas(&page, &d, w, h).as_bytes());
    }
    let (cols, rows) = cells(size, mode)?;
    let (png, _) = picture(&page, cols * 16, rows * 33, ground)?;
    give(&mut out, printed(&png, &letters::draw(&page, cols, rows).plain(), cols, rows).as_bytes())
}

fn text_of(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))
}

fn cells((c, r): (usize, usize), mode: &str) -> Result<(usize, usize), String> {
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
