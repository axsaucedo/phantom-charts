// A page as letters, for a terminal without pictures: dots of braille for lines, blocks for bars, and every word stays a word.
use crate::*;

/// One place of the terminal. With a ground of its own a cell shows two colours, so the foot of a bar is as fine as its top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub c: char,
    pub ink: Colour,
    pub ground: Option<Colour>,
}

const EMPTY: Cell = Cell { c: ' ', ink: DIM, ground: None };
const FAINT: Colour = [0x3a, 0x30, 0x50, 255];
/// What tells several bars apart without colour.
const FILLED: [char; 7] = ['█', '▒', '░', '▓', '▚', '╳', '┃'];
const DOWN: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub struct Grid {
    pub cols: usize,
    pub rows: Vec<Vec<Cell>>,
}

impl Grid {
    fn put(&mut self, s: &str, x: usize, y: usize, ink: Colour) {
        for (i, c) in s.chars().enumerate() {
            self.set(x + i, y, Cell { c, ink, ground: None });
        }
    }

    fn right(&mut self, s: &str, end: usize, y: usize, ink: Colour) {
        self.put(s, end.saturating_sub(s.chars().count()), y, ink);
    }

    fn set(&mut self, x: usize, y: usize, c: Cell) {
        if let Some(at) = self.rows.get_mut(y).and_then(|r| r.get_mut(x)) {
            *at = c;
        }
    }

    /// Without colours, for a file or a pipe.
    pub fn plain(&self) -> String {
        self.rows.iter().map(|r| r.iter().map(|c| if c.ground.is_some() { '█' } else { c.c }).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    pub fn coloured(&self) -> String {
        let mut out = String::new();
        for r in &self.rows {
            let end = r.iter().rposition(|c| c.c != ' ' || c.ground.is_some()).map_or(0, |i| i + 1);
            let mut was = (None, None);
            for c in &r[..end] {
                let now = (Some(c.ink), c.ground);
                if now != was && (c.c != ' ' || c.ground != was.1) {
                    if c.ground != was.1 {
                        out += &c.ground.map_or("\x1b[49m".into(), |g| format!("\x1b[48;2;{};{};{}m", g[0], g[1], g[2]));
                    }
                    out += &format!("\x1b[38;2;{};{};{}m", c.ink[0], c.ink[1], c.ink[2]);
                    was = now;
                }
                out.push(c.c);
            }
            out += "\x1b[0m\n";
        }
        out
    }
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.into() } else { s.chars().take(n.saturating_sub(1)).collect::<String>() + "\u{2026}" }
}

pub fn draw(page: &Page, cols: usize, rows: usize) -> Grid {
    let mut g = Grid { cols, rows: vec![vec![EMPTY; cols]; rows] };
    let mut y = 0;
    if !page.title.is_empty() || !page.note.is_empty() {
        g.put(&cut(&page.title, cols), 0, 0, INK);
        if page.title.chars().count() + page.note.chars().count() + 2 <= cols {
            g.right(&page.note, cols, 0, DIM);
        }
        y = 2;
    }
    // What each needs with its empty line, and the charts with axes share the rest.
    let fixed = |c: &Chart| match c.kind {
        Kind::Large => 3 + c.under.len().max(2),
        Kind::Number => 1,
        Kind::Rows => c.rows.len() + 2,
        _ => 0,
    };
    let numbers = page.charts.iter().filter(|c| c.kind == Kind::Number).count();
    let plots = page.charts.iter().filter(|c| matches!(c.kind, Kind::Line | Kind::Bars)).count();
    let used: usize = page.charts.iter().map(fixed).sum::<usize>() - if cols >= 60 { numbers / 2 } else { 0 } + (numbers > 0) as usize;
    let high = (((rows + 1).saturating_sub(y + used)) / plots.max(1)).saturating_sub(3).clamp(4, 16);
    let mut i = 0;
    while i < page.charts.len() && y < rows {
        let c = &page.charts[i];
        match c.kind {
            Kind::Large => {
                g.put(&c.title, 0, y, DIM);
                g.put(&c.value, 0, y + 1, INK);
                g.put(&c.of, c.value.chars().count() + 1, y + 1, DIM);
                for (k, s) in c.under.iter().enumerate() {
                    g.put(s, 0, y + 2 + k, DIM);
                }
                let left = c.under.iter().map(|s| s.chars().count()).chain([c.title.chars().count(), c.value.chars().count() + c.of.chars().count() + 1]).max().unwrap_or(0) + 2;
                if c.values.len() > 1 && left + 10 < cols {
                    area(&mut g, c, &c.values, left, y, cols - left, 2 + c.under.len().max(2), (c.low(), c.top()), c.colour);
                }
                y += fixed(c);
            }
            Kind::Number => {
                let mut k = 0;
                let pair = cols >= 60;
                while let Some(c) = page.charts.get(i + k).filter(|c| c.kind == Kind::Number) {
                    let w = if pair { (cols - 3) / 2 } else { cols };
                    let (x, yy) = if pair { ((k % 2) * (w + 3), y + k / 2) } else { (0, y + k) };
                    g.put(&cut(&c.title, w), x, yy, DIM);
                    g.right(&format!("{} {}", c.value, c.of), x + w, yy, DIM);
                    g.put(&c.value, x + w - (c.value.chars().count() + 1 + c.of.chars().count()).min(w), yy, INK);
                    k += 1;
                }
                y += if pair { k.div_ceil(2) } else { k } + 1;
                i += k - 1;
            }
            Kind::Line | Kind::Bars => {
                // One that has no room for four rows and its labels is left out. Several need a row for each name.
                let least = c.series.len().max(4);
                if y + least + 2 > rows {
                    break;
                }
                let high = high.max(least).min(rows - y - 2);
                plot(&mut g, c, y, high);
                y += high + 3;
            }
            Kind::Rows => {
                if y + 2 > rows {
                    break;
                }
                list(&mut g, c, y);
                y += c.rows.len() + 2;
            }
        }
        i += 1;
    }
    g
}

fn plot(g: &mut Grid, c: &Chart, y: usize, high: usize) {
    let (n, cols) = (c.values.len(), g.cols);
    g.put(&cut(&c.title, cols), 0, y, INK);
    if c.title.chars().count() + c.note.chars().count() + 2 <= cols {
        g.right(&c.note, cols, y, DIM);
    }
    let marks = between(c.low(), c.top(), 3);
    let says = beside(&marks);
    let x0 = says.iter().map(|s| s.chars().count()).max().unwrap_or(1).max(3) + 1;
    // The names of several stand at the right.
    let called = |i: usize, line: bool| {
        if line {
            c.series[i].name.clone()
        } else if c.kind == Kind::Bars {
            format!("{} {}", FILLED[i], c.series[i].name)
        } else {
            c.called(&c.series[i])
        }
    };
    let names = (0..c.series.len()).map(|i| called(i, false).chars().count() + 1).max().unwrap_or(0).min(cols * 2 / 5);
    let room = cols.saturating_sub(x0 + names).max(1);
    // Bars are all as wide as each other, so what is left stays free at the right. Thin ones spread over the whole.
    let slot = (room / n).max(1);
    // Bars that have no column each are a line, or some would be left out.
    let stands = c.kind == Kind::Bars && n <= room;
    let w = if stands && slot > 1 { slot * n } else { room };
    let bar = |k: usize| x0 + k * w / n;
    // The line of 0 lies between two rows, so that bars go up and down from it. What is worth a cell is the same on both sides.
    let under = if c.low() < 0.0 { ((high as f64 * -c.low() / (c.top() - c.low())).round() as usize).clamp(1, if c.top() > 0.0 { high - 1 } else { high }) } else { 0 };
    let one = if under == 0 { c.top() / high as f64 } else { (-c.low() / under as f64).max(if c.top() > 0.0 { c.top() / (high - under) as f64 } else { 0.0 }) };
    let (low, top) = (-(under as f64) * one, if under == 0 { c.top() } else { (high - under) as f64 * one });
    // An axis that begins above 0, or ends under it, has no such line.
    let (low, top) = if c.low() > 0.0 || c.top() < 0.0 { (c.low(), c.top()) } else { (low, top) };
    let zero = y + high - under;
    // For a mark on it, which stays under the title where all numbers are under 0.
    let foot = zero.max(y + 1);
    let row_of = |v: f64| {
        let down = (1.0 - (v - low) / (top - low)) * high as f64;
        // A bar's end lies in the last cell that it fills.
        y + 1 + if v > 0.0 { down as usize } else { ((down - 1e-9).ceil() as usize).saturating_sub(1) }.min(high - 1)
    };
    let col_of = |k: usize| if stands { bar(k) } else { x0 + (k * 2 + 1) * w / (2 * n) };
    for (v, s) in marks.iter().zip(&says) {
        for x in 0..w {
            g.set(x0 + x, row_of(*v), Cell { c: '·', ink: FAINT, ground: None });
        }
        g.right(s, x0 - 1, row_of(*v), DIM);
    }
    // Side by side, each bar needs a column and each place a free one. Without that room their numbers are lines.
    let side = stands && !c.stacked && slot > c.series.len();
    let on = stands && c.stacked;
    if !c.series.is_empty() {
        let mut want = Vec::new();
        for (i, s) in c.series.iter().enumerate() {
            if !side && !on {
                let v: Values = s.values.iter().enumerate().map(|(k, v)| v.filter(|_| !c.ahead(k))).collect();
                dots(g, &v, x0, y + 1, w, high, (low, top), s.colour, true);
                want.push(c.last(s).map_or(y + high, |(_, v)| row_of(v)) as f64);
            } else {
                want.push((y + 1 + if c.stacked { c.series.len() - 1 - i } else { i }) as f64);
            }
        }
        for (i, r) in spread(&want, 1.0, (y + 1) as f64, (y + high) as f64).into_iter().enumerate() {
            g.put(&cut(&called(i, c.kind == Kind::Bars && !side && !on), names.saturating_sub(1)), cols + 1 - names, r.round() as usize, c.series[i].colour);
        }
        if side || on {
            let bw = if side { (slot - 1) / c.series.len() } else { (slot - 1).max(1) };
            for k in (0..n.min(room)).filter(|k| !c.ahead(*k)) {
                let ink = |s: &Series| if c.now == Some(k) { mix(s.colour, GROUND, 0.35) } else { s.colour };
                let part = |i: usize| (c.series[i].values[k].unwrap_or(0.0), FILLED[i], ink(&c.series[i]), ink(&c.series[i]));
                let bars: Vec<(Option<f64>, Vec<Part>)> = if side { (0..c.series.len()).map(|i| (c.series[i].values[k], vec![part(i)])).collect() } else { vec![(c.values[k], (0..c.series.len()).map(part).collect())] };
                for (i, (v, parts)) in bars.iter().enumerate() {
                    let x = bar(k) + i * bw;
                    match v {
                        None => g.set(x + (bw - 1) / 2, foot, Cell { c: '·', ink: GREY, ground: None }),
                        Some(v) if *v > 0.0 => {
                            stack(g, x, bw, zero, one, parts);
                            // One of the stack was not counted. A dot would be lost in the line of an axis number.
                            if c.lacks(k) {
                                g.set(x + (bw - 1) / 2, (row_of(*v) - 1).max(y + 1), Cell { c: '?', ink: GREY, ground: None });
                            }
                        }
                        Some(v) if *v < 0.0 => down(g, x, bw, zero, -v / one, parts[0].1, parts[0].2),
                        Some(_) => g.put(&"▁".repeat(bw), x, foot, mix(parts[0].2, GROUND, 0.5)),
                    }
                }
            }
        }
    }
    let alone = c.series.is_empty();
    if alone && !stands {
        dots(g, &c.earlier, x0, y + 1, w, high, (low, top), mix(DIM, GROUND, 0.3), false);
        area(g, c, &c.values, x0, y + 1, w, high, (low, top), c.colour);
        for (k, v) in c.values.iter().enumerate() {
            if v.is_none() && !c.ahead(k) {
                g.set(col_of(k), foot, Cell { c: '·', ink: GREY, ground: None });
            }
        }
    } else if alone {
        let bw = if slot > 1 { slot - 1 } else { 1 };
        let dark = mix(c.colour, GROUND, 0.6);
        let eighths = |v: f64| if v > 0.0 { ((v / top * ((high - under) * 8) as f64).round() as usize).max(1) } else { 0 };
        dots(g, &c.earlier, x0, y + 1, w, high, (low, top), mix(DIM, GROUND, 0.3), false);
        for k in 0..n.min(room) {
            let x = bar(k);
            match c.values[k] {
                _ if c.ahead(k) => {}
                Some(v) if v > 0.0 && !c.second.is_empty() => {
                    let ink = if c.now == Some(k) { mix(c.colour, GROUND, 0.2) } else { c.colour };
                    let [left, second, foot] = c.parts(k);
                    let parts = [(foot, '█', 2), (second, '▒', 1), (left, '░', 0)].map(|(much, c, i)| (much, c, ink, mix(GROUND, ink, SHADES[i])));
                    stack(g, x, bw, zero, one, &parts);
                }
                None => g.set(x + (bw - 1) / 2, foot, Cell { c: '·', ink: GREY, ground: None }),
                Some(v) if v < 0.0 => down(g, x, bw, zero, -v / one, '█', if c.now == Some(k) { mix(c.colour, GROUND, 0.5) } else { c.colour }),
                Some(v) => {
                    let ink = if c.now == Some(k) { mix(c.colour, GROUND, 0.5) } else { c.colour };
                    let (e, p) = (eighths(v), eighths(c.part.get(k).copied().flatten().unwrap_or(0.0)).min(eighths(v)));
                    for b in 0..bw {
                        if e == 0 {
                            g.set(x + b, foot, Cell { c: '▁', ink: mix(ink, GROUND, 0.5), ground: None });
                        }
                        for r in 0..e.div_ceil(8) {
                            let (all, foot) = ((e - r * 8).min(8), p.saturating_sub(r * 8).min(8));
                            // Two colours in one cell only where the bar fills it. Else the larger of both has it.
                            let cell = match (all, foot) {
                                (8, 1..=7) => Cell { c: DOWN[foot], ink: dark, ground: Some(ink) },
                                (a, f) => Cell { c: DOWN[a], ink: if f * 2 > a { dark } else { ink }, ground: None },
                            };
                            g.set(x + b, zero - r, cell);
                        }
                    }
                }
            }
        }
    }
    let bw = if slot > 1 { slot - 1 } else { 1 };
    let one_wide = bw / c.series.len().max(1);
    // A stack that is drawn as lines shows no sum.
    if c.kind == Kind::Bars && (stands || !c.stacked) {
        if let Some((k, j, v)) = c.lowest() {
            let (s, r) = (c.says_number(v), row_of(v));
            let (first, bw) = if side { (col_of(k) + j * one_wide, one_wide) } else { (col_of(k), bw) };
            let long = s.chars().count();
            // Under it, or beside its end where only the labels are below.
            if r < y + high {
                g.put(&s, (first + bw / 2).saturating_sub(long / 2).max(x0), r + 1, INK);
            } else {
                g.put(&s, if first + bw + long <= x0 + w { first + bw } else { first.saturating_sub(long) }, r, INK);
            }
        }
        // As a line it is the whole value that is drawn, and not its foot.
        let counts = if stands { c.counts() } else { &c.values };
        if let Some(k) = highest(counts) {
            let s = c.says_number(counts[k].unwrap_or(0.0)) + if c.lacks(k) { "?" } else { "" };
            // Side by side, it stands over the bar that is the highest.
            let (first, bw) = match c.series.iter().position(|s| side && s.values[k] == c.values[k]) {
                Some(i) => (col_of(k) + i * one_wide, one_wide),
                None => (col_of(k), bw),
            };
            let r = row_of(c.values[k].unwrap_or(0.0));
            let at = first + bw;
            let long = s.chars().count();
            // Above it, or beside its top where there is only the title above.
            if r > y + 1 {
                g.put(&s, (first + bw / 2).saturating_sub(long / 2).max(x0), r - 1, INK);
            } else {
                g.put(&s, if at + long <= x0 + w { at } else { first.saturating_sub(long) }, r, INK);
            }
        }
    }
    let place = |k: usize| if stands { (bar(k), bar(k + 1)) } else { (x0 + k * w / n, x0 + (k + 1) * w / n) };
    let free = |g: &Grid, x: usize, r: usize| matches!(g.rows.get(r).and_then(|l| l.get(x)).map(|c| c.c), Some(' ' | '·' | '╌'));
    for (k, t) in c.target.iter().enumerate() {
        let Some(t) = t else { continue };
        for x in place(k).0..place(k).1.min(cols) {
            if free(g, x, row_of(*t)) {
                g.set(x, row_of(*t), Cell { c: '╌', ink: TARGET, ground: None });
            }
        }
    }
    // Its word stands in the line, where that is free for its length.
    let long = c.target_name.chars().count();
    let runs: Vec<(usize, usize)> = c.target.iter().enumerate().filter_map(|(k, t)| t.map(|t| (place(k).0, row_of(t)))).filter(|(a, _)| a + long < x0 + w).collect();
    if let Some((x, r)) = runs.iter().find(|(a, r)| (*a..a + long + 1).all(|x| g.rows[*r][x].c == '╌')) {
        g.put(&(c.target_name.clone() + " "), *x, *r, TARGET);
    } else if let Some((x, r)) = runs.iter().map(|(a, r)| (*a, r - 1)).find(|(a, r)| *r > y && (*a..a + long).all(|x| matches!(g.rows[*r][x].c, ' ' | '·'))) {
        // Else above it.
        g.put(&c.target_name, x, r, TARGET);
    }
    let given: Vec<usize> = (0..c.labels.len()).filter(|k| !c.labels[*k].is_empty()).collect();
    let widest = given.iter().map(|k| c.labels[*k].chars().count()).max().unwrap_or(0) + 1;
    let every = [1, 2, 3, 4, 6, 12].into_iter().find(|e| given.windows(e + 1).all(|g| col_of(g[*e]) - col_of(g[0]) >= widest)).unwrap_or(24);
    for k in given.iter().step_by(every) {
        let s = &c.labels[*k];
        g.put(s, col_of(*k).min(cols.saturating_sub(s.chars().count())), y + high + 1, DIM);
    }
}

/// A bar that hangs from the line of 0, so many cells long. Its end is as fine as half a cell, since there is no finer letter.
fn down(g: &mut Grid, x: usize, w: usize, ground: usize, long: f64, c: char, ink: Colour) {
    let halves = ((long * 2.0).round() as usize).max(1);
    for r in 0..halves.div_ceil(2) {
        for b in 0..w {
            g.set(x + b, ground + 1 + r, Cell { c: if r * 2 + 1 == halves { '▀' } else { c }, ink, ground: None });
        }
    }
}

/// How much, what fills it, and its colour in a whole cell and in a finer one.
type Part = (f64, char, Colour, Colour);

/// A bar of parts, from the ground line up. A cell is worth `one`, and is of the part that fills the most of it.
fn stack(g: &mut Grid, x: usize, w: usize, ground: usize, one: f64, parts: &[Part]) {
    let mut ends = Vec::new();
    let mut v = 0.0;
    for p in parts {
        ends.push((v, v + p.0));
        v += p.0;
    }
    let e = ((v / one * 8.0).round() as usize).max(1);
    let fills = |r: usize, i: usize| ends[i].1.min((r + 1) as f64 * one) - ends[i].0.max(r as f64 * one);
    let whose: Vec<usize> = (0..e.div_ceil(8)).map(|r| (0..parts.len()).rev().max_by(|a, b| fills(r, *a).total_cmp(&fills(r, *b))).unwrap_or(0)).collect();
    for (r, i) in whose.iter().enumerate() {
        // The top is as fine as an eighth, where the cell under it says which part it is. Under half a cell it
        // always is, or the bar would look higher than a larger one.
        let fine = e < (r + 1) * 8 && (*i == 0 || e < r * 8 + 4 || r > 0 && whose[r - 1] == *i);
        let (_, c, ink, finer) = parts[*i];
        let cell = if fine { Cell { c: DOWN[e - r * 8], ink: finer, ground: None } } else { Cell { c, ink, ground: None } };
        for b in 0..w {
            g.set(x + b, ground - r, cell);
        }
    }
}

fn list(g: &mut Grid, c: &Chart, y: usize) {
    let cols = g.cols;
    g.put(&cut(&c.title, cols), 0, y, INK);
    if c.title.chars().count() + c.note.chars().count() + 2 <= cols {
        g.right(&c.note, cols, y, DIM);
    }
    let long = |f: &dyn Fn(&Row) -> usize| c.rows.iter().map(f).max().unwrap_or(0);
    let names = (long(&|r| r.name.chars().count()) + 1).min(cols * 2 / 5);
    let notes = long(&|r| r.note.chars().count());
    let notes = if notes > 0 { notes + 2 } else { 0 };
    // The number of the period before stands behind, since a row has no room for a second bar.
    let before = long(&|r| r.earlier.map_or(0, |e| c.says_number(e).chars().count()));
    let before = if before > 0 { before + 2 } else { 0 };
    let numbers = long(&|r| c.says_number(r.value).chars().count()) + 1;
    // A note has what the name, a bar of one cell and the numbers leave.
    let notes = notes.min(cols.saturating_sub(names + numbers + before + 1));
    let room = cols.saturating_sub(names + numbers + notes + before).max(1);
    let low = c.rows.iter().map(|r| r.value).fold(0.0, f64::min);
    let most = (c.rows.iter().map(|r| r.value).fold(0.0, f64::max) - low).max(1e-9);
    // With numbers under 0, their bars go to the left from where 0 stands.
    let zero = names + (-low / most * room as f64).round() as usize;
    for (k, r) in c.rows.iter().enumerate() {
        g.put(&cut(&r.name, names - 1), 0, y + 1 + k, DIM);
        let n = if r.value != 0.0 { ((r.value.abs() / most * room as f64).round() as usize).max(1) } else { 0 };
        let (from, end) = if r.value < 0.0 { (zero.saturating_sub(n).max(names), zero.max(names + 1)) } else { (zero.min(names + room - 1), (zero + n).min(names + room)) };
        for x in (from..end).take(n) {
            g.set(x, y + 1 + k, Cell { c: '▆', ink: c.colour, ground: None });
        }
        g.right(&c.says_number(r.value), cols.saturating_sub(notes + before), y + 1 + k, INK);
        if let Some(e) = r.earlier {
            g.right(&c.says_number(e), cols - notes, y + 1 + k, mix(DIM, GROUND, 0.2))
        }
        if notes > 2 {
            g.right(&cut(&r.note, notes - 2), cols, y + 1 + k, DIM)
        }
    }
}

/// How high each half of a cell is, in dots. Each keeps the value that is the farthest from 0, so that no peak is lost.
fn heights(v: &Values, w: usize, high: usize, (low, top): (f64, f64)) -> Vec<Option<usize>> {
    let n = v.len() as f64;
    let at = |q: f64| -> Option<f64> {
        let q = q.clamp(0.0, n - 1.0);
        let i = q as usize;
        match (v[i], v.get(i + 1).copied().flatten()) {
            (Some(a), Some(b)) => Some(a + (b - a) * q.fract()),
            // A gap begins half way to the next.
            (Some(a), None) => (q.fract() <= 0.5 || i + 1 == v.len()).then_some(a),
            (None, Some(b)) => (q.fract() > 0.5).then_some(b),
            _ => None,
        }
    };
    (0..w * 2)
        .map(|k| {
            let (a, b) = (k as f64 / (w * 2) as f64 * n - 0.5, (k + 1) as f64 / (w * 2) as f64 * n - 0.5);
            // The values themselves that lie in it, and its two ends.
            let inner = (a.ceil().max(0.0) as usize..=b.floor().clamp(0.0, n - 1.0) as usize).filter(|i| *i as f64 <= b).filter_map(|i| v[i]);
            inner.chain([at(a), at(b)].into_iter().flatten()).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| if x.abs() > m.abs() { x } else { m }))).map(|m| ((m - low) / (top - low) * (high * 4) as f64).round() as usize)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn area(g: &mut Grid, c: &Chart, v: &Values, x: usize, y: usize, w: usize, high: usize, (low, top): (f64, f64), colour: Colour) {
    let v: Values = v.iter().enumerate().map(|(i, v)| v.filter(|_| !c.ahead(i))).collect();
    // Without 0 at its foot there is no ground to fill it from, so it is a line.
    if low != 0.0 {
        return dots(g, &v, x, y, w, high, (low, top), colour, true);
    }
    let tall = heights(&v, w, high, (low, top));
    for r in 0..high {
        let under = (high - 1 - r) * 4;
        for k in 0..w {
            let [a, b] = [tall[k * 2], tall[k * 2 + 1]].map(|t| t.unwrap_or(0).saturating_sub(under).min(4));
            if a + b > 0 {
                let edge = tall[k * 2].max(tall[k * 2 + 1]).unwrap_or(0) <= under + 4;
                let c = char::from_u32(0x2800 + [0, 64, 68, 70, 71][a] + [0, 128, 160, 176, 184][b]).unwrap_or(' ');
                g.set(x + k, y + r, Cell { c, ink: if edge { colour } else { mix(colour, GROUND, 0.55) }, ground: None });
            }
        }
    }
}

/// Only the line, a dot in each half of a cell. `joined` fills a steep part, so that lines which cross can be followed.
#[allow(clippy::too_many_arguments)]
fn dots(g: &mut Grid, v: &Values, x: usize, y: usize, w: usize, high: usize, ends: (f64, f64), colour: Colour, joined: bool) {
    if v.is_empty() {
        return;
    }
    let tall = heights(v, w, high, ends);
    let at = |i: usize| tall.get(i).copied().flatten().map(|t| t.max(1) - 1);
    for i in 0..w * 2 {
        let (k, half) = (i / 2, i % 2);
        let Some(end) = at(i) else { continue };
        // From half way to the one before to half way to the next.
        let near = [i.checked_sub(1).and_then(at), at(i + 1)].into_iter().flatten().filter(|_| joined).map(|o| (o + end).div_ceil(2));
        let (low, up) = near.fold((end, end), |(a, b), o| (a.min(o), b.max(o)));
        for t in low..=up {
            let r = (high - 1).saturating_sub(t / 4);
            let bit = [[64, 4, 2, 1], [128, 32, 16, 8]][half][t % 4];
            let had = g.rows.get(y + r).and_then(|l| l.get(x + k)).map_or(0, |c| c.c as u32);
            let had = if (0x2800..0x2900).contains(&had) { had } else { 0x2800 };
            g.set(x + k, y + r, Cell { c: char::from_u32(had | bit).unwrap_or(' '), ink: colour, ground: None });
        }
    }
}
