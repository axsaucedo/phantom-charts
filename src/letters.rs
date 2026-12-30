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
                    area(&mut g, c, &c.values, left, y, cols - left, 2 + c.under.len().max(2), c.top(), c.colour);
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
                // One that has no room for four rows and its labels is left out.
                if y + 6 > rows {
                    break;
                }
                let high = high.min(rows - y - 2);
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
    let (n, top, cols) = (c.values.len(), c.top(), g.cols);
    g.put(&cut(&c.title, cols), 0, y, INK);
    if c.title.chars().count() + c.note.chars().count() + 2 <= cols {
        g.right(&c.note, cols, y, DIM);
    }
    let marks = ticks(top, 3);
    let x0 = marks.iter().map(|v| number(*v).chars().count()).max().unwrap_or(1).max(3) + 1;
    let room = cols.saturating_sub(x0).max(1);
    // Bars are all as wide as each other, so what is left stays free at the right. Thin ones spread over the whole.
    let slot = (room / n).max(1);
    let w = if c.kind == Kind::Bars && slot > 1 { slot * n } else { room };
    let bar = |k: usize| x0 + if n <= room { k * w / n } else { k };
    let row_of = |v: f64| y + 1 + (((1.0 - v / top) * high as f64) as usize).min(high - 1);
    let col_of = |k: usize| if c.kind == Kind::Bars { bar(k) } else { x0 + (k * 2 + 1) * w / (2 * n) };
    for v in &marks {
        for x in 0..w {
            g.set(x0 + x, row_of(*v), Cell { c: '·', ink: FAINT, ground: None });
        }
        g.right(&number(*v), x0 - 1, row_of(*v), DIM);
    }
    if c.kind == Kind::Line {
        dots(g, &c.earlier, x0, y + 1, w, high, top, mix(DIM, GROUND, 0.3));
        area(g, c, &c.values, x0, y + 1, w, high, top, c.colour);
        for (k, v) in c.values.iter().enumerate() {
            if v.is_none() && !c.ahead(k) {
                g.set(col_of(k), y + high, Cell { c: '·', ink: GREY, ground: None });
            }
        }
    } else {
        let bw = if slot > 1 { slot - 1 } else { 1 };
        let dark = mix(c.colour, GROUND, 0.6);
        let eighths = |v: f64| if v > 0.0 { ((v / top * (high * 8) as f64).round() as usize).max(1) } else { 0 };
        dots(g, &c.earlier, x0, y + 1, w, high, top, mix(DIM, GROUND, 0.3));
        for k in 0..n.min(room) {
            let x = bar(k);
            match c.values[k] {
                _ if c.ahead(k) => {}
                Some(v) if v > 0.0 && !c.second.is_empty() => {
                    let ink = if c.now == Some(k) { mix(c.colour, GROUND, 0.2) } else { c.colour };
                    // Each cell, from the ground line up, is of the part that fills the most of it.
                    let (e, [_, second, foot], one) = (eighths(v), c.parts(k), top / high as f64);
                    let ends = [(foot + second, v), (foot, foot + second), (0.0, foot)];
                    let fills = |r: usize, i: usize| ends[i].1.min((r + 1) as f64 * one) - ends[i].0.max(r as f64 * one);
                    let whose: Vec<usize> = (0..e.div_ceil(8)).map(|r| (0..3).max_by(|a, b| fills(r, *a).total_cmp(&fills(r, *b))).unwrap_or(2)).collect();
                    for (r, i) in whose.iter().enumerate() {
                        // The top is as fine as an eighth, where the cell under it says which part it is. Under half a cell it
                        // always is, or the bar would look higher than a larger one.
                        let fine = e < (r + 1) * 8 && (*i == 2 || e < r * 8 + 4 || r > 0 && whose[r - 1] == *i);
                        let cell = if fine { Cell { c: DOWN[e - r * 8], ink: mix(GROUND, ink, SHADES[*i]), ground: None } } else { Cell { c: ['░', '▒', '█'][*i], ink, ground: None } };
                        for b in 0..bw {
                            g.set(x + b, y + high - r, cell);
                        }
                    }
                }
                None => g.set(x + (bw - 1) / 2, y + high, Cell { c: '·', ink: GREY, ground: None }),
                Some(v) => {
                    let ink = if c.now == Some(k) { mix(c.colour, GROUND, 0.5) } else { c.colour };
                    let (e, p) = (eighths(v), eighths(c.part.get(k).copied().flatten().unwrap_or(0.0)).min(eighths(v)));
                    for b in 0..bw {
                        if e == 0 {
                            g.set(x + b, y + high, Cell { c: '▁', ink: mix(ink, GROUND, 0.5), ground: None });
                        }
                        for r in 0..e.div_ceil(8) {
                            let (all, foot) = ((e - r * 8).min(8), p.saturating_sub(r * 8).min(8));
                            // Two colours in one cell only where the bar fills it. Else the larger of both has it.
                            let cell = match (all, foot) {
                                (8, 1..=7) => Cell { c: DOWN[foot], ink: dark, ground: Some(ink) },
                                (a, f) => Cell { c: DOWN[a], ink: if f * 2 > a { dark } else { ink }, ground: None },
                            };
                            g.set(x + b, y + high - r, cell);
                        }
                    }
                }
            }
        }
        if let Some(k) = c.highest() {
            let s = number(c.counts()[k].unwrap_or(0.0));
            let r = row_of(c.values[k].unwrap_or(0.0));
            let at = col_of(k) + bw;
            let long = s.chars().count();
            // Above it, or beside its top where there is only the title above.
            if r > y + 1 {
                g.put(&s, (col_of(k) + bw / 2).saturating_sub(long / 2).max(x0), r - 1, INK);
            } else {
                g.put(&s, if at + long <= x0 + w { at } else { col_of(k).saturating_sub(long) }, r, INK);
            }
        }
    }
    let place = |k: usize| if c.kind == Kind::Bars { (bar(k), bar(k + 1)) } else { (x0 + k * w / n, x0 + (k + 1) * w / n) };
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
    let before = long(&|r| r.earlier.map_or(0, |e| number(e).chars().count()));
    let before = if before > 0 { before + 2 } else { 0 };
    let numbers = long(&|r| number(r.value).chars().count()) + 1;
    // A note has what the name, a bar of one cell and the numbers leave.
    let notes = notes.min(cols.saturating_sub(names + numbers + before + 1));
    let room = cols.saturating_sub(names + numbers + notes + before).max(1);
    let most = c.rows.iter().map(|r| r.value).fold(0.0, f64::max).max(1e-9);
    for (k, r) in c.rows.iter().enumerate() {
        g.put(&cut(&r.name, names - 1), 0, y + 1 + k, DIM);
        let n = if r.value > 0.0 { ((r.value / most * room as f64).round() as usize).max(1) } else { 0 };
        for x in 0..n {
            g.set(names + x, y + 1 + k, Cell { c: '▆', ink: c.colour, ground: None });
        }
        g.right(&number(r.value), cols.saturating_sub(notes + before), y + 1 + k, INK);
        if let Some(e) = r.earlier {
            g.right(&number(e), cols - notes, y + 1 + k, mix(DIM, GROUND, 0.2))
        }
        if notes > 2 {
            g.right(&cut(&r.note, notes - 2), cols, y + 1 + k, DIM)
        }
    }
}

/// How high each half of a cell is, in dots. Each keeps the highest value it stands for, so that no peak is lost.
fn heights(v: &Values, w: usize, high: usize, top: f64) -> Vec<Option<usize>> {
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
            inner.chain([at(a), at(b)].into_iter().flatten()).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x)))).map(|m| (m / top * (high * 4) as f64).round() as usize)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn area(g: &mut Grid, c: &Chart, v: &Values, x: usize, y: usize, w: usize, high: usize, top: f64, colour: Colour) {
    let v: Values = v.iter().enumerate().map(|(i, v)| v.filter(|_| !c.ahead(i))).collect();
    let tall = heights(&v, w, high, top);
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

/// Only the line, a dot in each half of a cell.
#[allow(clippy::too_many_arguments)]
fn dots(g: &mut Grid, v: &Values, x: usize, y: usize, w: usize, high: usize, top: f64, colour: Colour) {
    if v.is_empty() {
        return;
    }
    let tall = heights(v, w, high, top);
    for k in 0..w {
        for half in 0..2 {
            let Some(t) = tall[k * 2 + half].map(|t| t.max(1) - 1) else { continue };
            let r = (high - 1).saturating_sub(t / 4);
            let bit = [[64, 4, 2, 1], [128, 32, 16, 8]][half][t % 4];
            let had = g.rows.get(y + r).and_then(|l| l.get(x + k)).map_or(0, |c| c.c as u32);
            let had = if (0x2800..0x2900).contains(&had) { had } else { 0x2800 };
            g.set(x + k, y + r, Cell { c: char::from_u32(had | bit).unwrap_or(' '), ink: colour, ground: None });
        }
    }
}
