// Where everything of a page stands, as shapes to paint. A cell of the terminal is 16 by 33 here; a painter scales that to its own.
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    None,
    One(Colour),
    /// From the top of the shape to its foot.
    Down(Colour, Colour),
    /// From its left to its right.
    Across(Colour, Colour),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move(f64, f64),
    Line(f64, f64),
    Curve([f64; 6]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub colour: Colour,
    pub width: f64,
    /// Drawn and left out, in turn. 0 is a whole line.
    pub dash: (f64, f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// `foot`: only its upper corners are round.
    Box {
        at: Rect,
        round: f64,
        foot: bool,
        fill: Fill,
        edge: Option<Stroke>,
    },
    /// `glow` is how far it shines, 0 not at all.
    Path {
        steps: Vec<Step>,
        fill: Fill,
        edge: Option<Stroke>,
        glow: f64,
    },
    Dot {
        x: f64,
        y: f64,
        r: f64,
        colour: Colour,
    },
    /// `y` is the top of the letters' line.
    Text {
        text: String,
        x: f64,
        y: f64,
        size: f64,
        bold: bool,
        colour: Colour,
        align: Align,
    },
}

/// A mark of a chart: a bar, a point, a row or a number.
#[derive(Clone, Debug)]
pub struct Area {
    pub chart: usize,
    pub index: usize,
    /// Where the pointer finds it.
    pub at: Rect,
    /// The mark itself. A point has no size. With several, the highest point, or all the bars of the place.
    pub mark: Rect,
    /// How high the point of each of several lines is.
    pub each: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub areas: Vec<Area>,
    /// The box of each chart, None for one that found no room.
    pub cards: Vec<Option<Rect>>,
}

impl Drawing {
    /// The mark that a pointer at this place means.
    pub fn hit(&self, x: f64, y: f64) -> Option<usize> {
        self.areas.iter().position(|a| x >= a.at.x && x < a.at.x + a.at.w && y >= a.at.y && y < a.at.y + a.at.h)
    }
}

/// How wide a text is, by its size and whether it is bold. The font of the painter knows.
pub type Measure<'a> = &'a dyn Fn(&str, f64, bool) -> f64;

const CARD: Colour = [0xa8, 0x70, 0xff, 0x12];
const EDGE: Colour = [0xa8, 0x70, 0xff, 0x26];
const GRID: Colour = [255, 255, 255, 0x12];
const BASE: Colour = [255, 255, 255, 0x2e];
const PAD: f64 = 16.0;
const GAP: f64 = 14.0;
const ROW: f64 = 37.0;
/// How far the names of several stand apart.
const NAME: f64 = 26.0;
/// The least height of a chart with axes, and what it likes.
const LEAST: f64 = 170.0;
const LIKED: f64 = 330.0;

/// What stands in one line of a column: one chart, or two small numbers side by side.
struct Block {
    charts: Vec<usize>,
    least: f64,
    liked: f64,
    grows: bool,
}

pub fn draw(page: &Page, w: f64, h: f64, measure: Measure) -> Drawing {
    let mut d = Drawer { out: Drawing { cards: vec![None; page.charts.len()], ..Default::default() }, measure, card: Rect { x: 0.0, y: 0.0, w, h } };
    let mut top = 14.0;
    if !page.title.is_empty() || !page.note.is_empty() {
        let end = d.text(&page.title, PAD + 4.0, 12.0, 26.0, true, INK, Align::Left, w - 2.0 * PAD - 8.0);
        let room = w - 2.0 * PAD - 40.0 - end;
        if measure(&page.note, 22.0, false) <= room {
            d.text(&page.note, w - PAD - 4.0, 14.0, 22.0, false, DIM, Align::Right, room);
        }
        top = 56.0;
    }
    let mut blocks: Vec<Block> = Vec::new();
    for (i, c) in page.charts.iter().enumerate() {
        let (least, liked) = match c.kind {
            Kind::Large => {
                let t = (118.0 + 29.0 * c.under.len() as f64).max(120.0);
                (t, t.max(178.0))
            }
            Kind::Number => (92.0, 92.0),
            // Several need a line of text each for their names.
            Kind::Line | Kind::Bars => (LEAST.max(108.0 + NAME * c.series.len() as f64), LIKED),
            Kind::Rows => {
                let r = |n: usize| 64.0 + ROW * n as f64;
                (r(c.rows.len().min(3)), r(c.rows.len()))
            }
        };
        if let Some(b) = blocks.last_mut().filter(|b| c.kind == Kind::Number && b.charts.len() == 1 && page.charts[b.charts[0]].kind == Kind::Number) {
            b.charts.push(i);
            continue;
        }
        blocks.push(Block { charts: vec![i], least, liked, grows: matches!(c.kind, Kind::Line | Kind::Bars) });
    }
    // Two or three columns where there is room for them, each with blocks that follow each other, as even as they get.
    let columns = ((w / 1000.0).round() as usize).clamp(1, 3).min(blocks.len());
    let sum: f64 = blocks.iter().map(|b| b.liked + GAP).sum();
    let cw = (w - 2.0 * PAD - GAP * (columns - 1) as f64) / columns as f64;
    let (mut col, mut used, mut from) = (0, 0.0, 0);
    for i in 0..blocks.len() {
        used += blocks[i].liked + GAP;
        let more = blocks.get(i + 1).map_or(0.0, |b| b.liked + GAP);
        let last = i + 1 == blocks.len();
        // The rest of the columns need a block each.
        let must = blocks.len() - i - 1 < columns - col;
        if last || (col + 1 < columns && (must || used + more / 2.0 > sum * (col + 1) as f64 / columns as f64)) {
            d.column(page, &blocks[from..=i], PAD + (cw + GAP) * col as f64, top, cw, h - top - 12.0);
            (col, from) = (col + 1, i + 1);
        }
    }
    d.out
}

/// What comes over the picture where the pointer is: the mark lit, and a box beside it with its numbers.
pub fn pointed(page: &Page, d: &Drawing, area: usize, w: f64, h: f64, measure: Measure) -> Vec<Shape> {
    let Some(a) = d.areas.get(area) else { return Vec::new() };
    let c = &page.charts[a.chart];
    if c.kind == Kind::Number {
        return Vec::new();
    }
    let mut o = Drawer { out: Drawing::default(), measure, card: a.at };
    let light = |a: f64| Fill::One(fade([255, 255, 255, 255], a));
    match c.kind {
        Kind::Bars => {
            o.fill(a.at.x, a.at.y, a.at.w, a.at.h - 42.0, 4.0, light(0.05));
            // Between bars side by side there is nothing to light.
            if c.series.is_empty() || c.stacked {
                o.out.shapes.push(Shape::Box { at: a.mark, round: if c.values[a.index].is_some_and(|v| v < 0.0) { 0.0 } else { (a.mark.w / 3.0).min(7.0).min(a.mark.h) }, foot: true, fill: light(0.22), edge: None });
            }
        }
        Kind::Rows => {
            o.fill(a.at.x, a.at.y, a.at.w, a.at.h, 8.0, light(0.05));
            o.fill(a.mark.x, a.mark.y, a.mark.w, a.mark.h, 6.0, light(0.22));
        }
        _ => {
            let foot = a.at.y + a.at.h - if c.kind == Kind::Line { 42.0 } else { 1.0 };
            o.rule(a.mark.x, a.at.y + if c.kind == Kind::Line { 0.0 } else { 8.0 }, a.mark.x, foot, fade(c.colour, 0.5), 1.5, (0.0, 0.0));
            for (s, y) in c.series.iter().zip(&a.each) {
                if let Some(y) = *y {
                    o.out.shapes.push(Shape::Dot { x: a.mark.x, y, r: 9.0, colour: fade(s.colour, 0.35) });
                    o.out.shapes.push(Shape::Dot { x: a.mark.x, y, r: 4.5, colour: INK });
                }
            }
            if c.series.is_empty() && c.values[a.index].is_some() {
                o.out.shapes.push(Shape::Dot { x: a.mark.x, y: a.mark.y, r: 11.0, colour: fade(c.colour, 0.35) });
                o.out.shapes.push(Shape::Dot { x: a.mark.x, y: a.mark.y, r: 5.5, colour: INK });
            }
        }
    }
    let lines: Vec<(Colour, String)> = c
        .says(a.index)
        .into_iter()
        .enumerate()
        .map(|(i, (name, v))| {
            let n = v.map_or("not counted".to_string(), |v| c.says_number(v));
            // With a second part, the foot and the second have the shades of the bar.
            let shade = if c.kind == Kind::Bars && !c.second.is_empty() { [2, 2, 1].get(i) } else { None };
            let colour = if let Some(s) = c.series.get(i) {
                s.colour
            } else if let Some(s) = shade {
                mix(GROUND, c.colour, SHADES[*s])
            } else if i == 0 {
                c.colour
            } else if name == c.target_name {
                TARGET
            } else if name == c.earlier_name {
                DIM
            } else {
                mix(c.colour, GROUND, 0.4)
            };
            // The first is "215 commits", the others "the day before: 53". A name such as "target 150" has its number already.
            (
                colour,
                if c.series.get(i).is_some() {
                    format!("{name}: {n} {}", if v.is_some() { &c.unit } else { "" }).trim_end().to_string()
                } else if i == 0 {
                    format!("{n} {}", c.unit).trim_end().to_string()
                } else if name.ends_with(&n) {
                    name
                } else {
                    format!("{name}: {n}")
                },
            )
        })
        .collect();
    let title = c.name(a.index);
    let wide = lines.iter().map(|l| measure(&l.1, 20.0, false) + 20.0).fold(measure(&title, 20.0, true), f64::max) + 32.0;
    let high = 46.0 + 27.0 * lines.len() as f64;
    // Beside the mark, on the side with room, so that it never lies on what it speaks of.
    let (left, right) = (a.mark.x - 16.0 - wide, a.mark.x + a.mark.w + 16.0);
    let x = if right + wide <= w - 6.0 {
        right
    } else if left >= 6.0 {
        left
    } else {
        (w - wide - 6.0).max(0.0)
    };
    let y = if c.kind == Kind::Rows { a.at.y + a.at.h / 2.0 - high / 2.0 } else { a.mark.y - high / 2.0 }.min(h - high - 6.0).max(6.0);
    o.out.shapes.push(Shape::Box { at: Rect { x, y, w: wide, h: high }, round: 10.0, foot: false, fill: Fill::One([0x1f, 0x14, 0x38, 0xf5]), edge: Some(Stroke { colour: fade(c.colour, 0.6), width: 1.5, dash: (0.0, 0.0) }) });
    o.text(&title, x + 16.0, y + 9.0, 20.0, true, INK, Align::Left, 1e6);
    for (i, (colour, s)) in lines.iter().enumerate() {
        let y = y + 36.0 + 27.0 * i as f64;
        o.out.shapes.push(Shape::Dot { x: x + 22.0, y: y + 13.0, r: 5.0, colour: *colour });
        o.text(s, x + 36.0, y, 20.0, false, mix(DIM, INK, 0.7), Align::Left, 1e6);
    }
    o.out.shapes
}

struct Drawer<'a> {
    out: Drawing,
    measure: Measure<'a>,
    card: Rect,
}

#[allow(clippy::too_many_arguments)]
impl Drawer<'_> {
    fn column(&mut self, page: &Page, blocks: &[Block], x: f64, top: f64, w: f64, room: f64) {
        // What has no room is left out from the end, and nothing gets smaller letters.
        let mut n = blocks.len();
        let need = |n: usize| blocks[..n].iter().map(|b| b.least + GAP).sum::<f64>() - GAP;
        while n > 1 && need(n) > room {
            n -= 1;
        }
        let blocks = &blocks[..n];
        // First the rows get their room, then the charts with axes share what is left.
        let mut high: Vec<f64> = blocks.iter().map(|b| b.least).collect();
        let mut left = (room - need(n)).max(0.0);
        let fair = blocks.iter().filter(|b| b.grows).count() as f64 * (240.0 - LEAST);
        for (h, b) in high.iter_mut().zip(blocks).filter(|(_, b)| !b.grows) {
            let mut more = (b.liked - b.least).min((left - fair).max(0.0));
            if page.charts[b.charts[0]].kind == Kind::Rows {
                more = (more / ROW).floor() * ROW
            }
            *h += more;
            left -= more;
        }
        let grow = blocks.iter().filter(|b| b.grows).count();
        for (h, _) in high.iter_mut().zip(blocks).filter(|(_, b)| b.grows) {
            *h += left / grow as f64;
        }
        let mut y = top;
        for (b, h) in blocks.iter().zip(high) {
            let h = h.min(room);
            let bw = (w - GAP * (b.charts.len() - 1) as f64) / b.charts.len() as f64;
            for (k, i) in b.charts.iter().enumerate() {
                self.chart(&page.charts[*i], *i, Rect { x: x + (bw + GAP) * k as f64, y, w: bw, h });
            }
            y += h + GAP;
        }
    }

    /// A text, cut with three dots if it is too wide. How wide it is then.
    fn text(&mut self, text: &str, x: f64, y: f64, size: f64, bold: bool, colour: Colour, align: Align, room: f64) -> f64 {
        let mut text = text.to_string();
        let mut wide = (self.measure)(&text, size, bold);
        if wide > room {
            // By halves first, since a long one takes too long to be measured again for each letter that goes.
            loop {
                let half: String = text.chars().take(text.chars().count() / 2).collect();
                if half.is_empty() || (self.measure)(&half, size, bold) <= room {
                    break;
                }
                text = half;
            }
            while wide > room && text.pop().is_some() {
                wide = (self.measure)(&format!("{}\u{2026}", text.trim_end()), size, bold);
            }
            text = if text.is_empty() { String::new() } else { format!("{}\u{2026}", text.trim_end()) };
        }
        if text.is_empty() {
            return 0.0;
        }
        self.out.shapes.push(Shape::Text { text, x, y, size, bold, colour, align });
        wide
    }

    fn fill(&mut self, x: f64, y: f64, w: f64, h: f64, round: f64, fill: Fill) {
        self.out.shapes.push(Shape::Box { at: Rect { x, y, w, h }, round: round.min(w / 2.0).min(h / 2.0), foot: false, fill, edge: None });
    }

    fn rule(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, colour: Colour, width: f64, dash: (f64, f64)) {
        self.out.shapes.push(Shape::Path { steps: vec![Step::Move(x1, y1), Step::Line(x2, y2)], fill: Fill::None, edge: Some(Stroke { colour, width, dash }), glow: 0.0 });
    }

    fn area(&mut self, chart: usize, index: usize, at: Rect, mark: Rect) {
        self.out.areas.push(Area { chart, index, at, mark, each: Vec::new() });
    }

    fn chart(&mut self, c: &Chart, i: usize, r: Rect) {
        self.card = r;
        self.out.cards[i] = Some(r);
        self.out.shapes.push(Shape::Box { at: r, round: 14.0, foot: false, fill: Fill::One(CARD), edge: Some(Stroke { colour: EDGE, width: 1.0, dash: (0.0, 0.0) }) });
        match c.kind {
            Kind::Large => self.large(c, i, r),
            Kind::Number => self.small(c, i, r),
            Kind::Line | Kind::Bars => self.plot(c, i, r),
            Kind::Rows => self.rows(c, i, r),
        }
    }

    fn large(&mut self, c: &Chart, i: usize, r: Rect) {
        // The words come first, and the curve has what they leave.
        let words = c.under.iter().chain([&c.title]).map(|s| (self.measure)(s, 22.0, false)).fold((self.measure)(&c.value, 66.0, true) + (self.measure)(&c.of, 22.0, false) + 12.0, f64::max) + 48.0;
        let shown = c.values.len() > 1 && words < r.w * 0.75;
        let left = if shown { words.max(r.w * 0.36) } else { r.w };
        self.text(&c.title, r.x + 18.0, r.y + 12.0, 22.0, false, DIM, Align::Left, left - 26.0);
        let wide = self.text(&c.value, r.x + 17.0, r.y + 32.0, 66.0, true, INK, Align::Left, r.w - 34.0);
        self.text(&c.of, r.x + 29.0 + wide, r.y + 75.0, 22.0, false, DIM, Align::Left, left - wide - 36.0);
        for (k, s) in c.under.iter().enumerate() {
            self.text(s, r.x + 18.0, r.y + 110.0 + 29.0 * k as f64, 22.0, false, DIM, Align::Left, left - 26.0);
        }
        if shown {
            let n = c.values.len();
            let (x0, step, top) = (r.x + left, (r.w - left - 2.0) / (n - 1) as f64, c.top());
            let py = |v: f64| r.y + r.h - 3.0 - (v - c.low()) / (top - c.low()) * (r.h - 34.0);
            let points = c.values.iter().enumerate().map(|(k, v)| v.filter(|_| !c.ahead(k)).map(|v| (x0 + step * k as f64, py(v)))).collect::<Vec<_>>();
            self.curve(&points, if c.low() < 0.0 { py(0.0) } else { r.y + r.h - 1.0 }, c.colour, 2.5, 0.34, 0.0);
            for (k, p) in points.iter().enumerate() {
                if let Some((x, y)) = p {
                    self.area(i, k, Rect { x: x - step / 2.0, y: r.y, w: step, h: r.h }, Rect { x: *x, y: *y, w: 0.0, h: 0.0 });
                }
            }
        }
    }

    fn small(&mut self, c: &Chart, i: usize, r: Rect) {
        self.text(&c.title, r.x + 18.0, r.y + 9.0, 22.0, false, DIM, Align::Left, r.w - 30.0);
        let wide = self.text(&c.value, r.x + 17.0, r.y + 34.0, 40.0, true, INK, Align::Left, r.w - 34.0);
        self.text(&c.of, r.x + 27.0 + wide, r.y + 51.0, 22.0, false, DIM, Align::Left, r.w - wide - 40.0);
        self.area(i, 0, r, r);
    }

    /// A smooth line through all points of a run, with a soft fill down to `foot`. A gap ends a run, and a point alone is a dot.
    fn curve(&mut self, points: &[Option<(f64, f64)>], foot: f64, colour: Colour, width: f64, cover: f64, glow: f64) {
        for run in points.split(|p| p.is_none()) {
            let p: Vec<(f64, f64)> = run.iter().flatten().copied().collect();
            if p.len() == 1 {
                self.out.shapes.push(Shape::Dot { x: p[0].0, y: p[0].1, r: width + 1.0, colour });
            }
            if p.len() < 2 {
                continue;
            }
            let steps = smooth(&p);
            if cover > 0.0 {
                // What goes under 0 is filled up to it, all as strong as each other.
                let fill = if p.iter().any(|p| p.1 > foot + 0.5) { Fill::One(fade(colour, cover * 0.4)) } else { Fill::Down(fade(colour, cover), fade(colour, 0.01)) };
                let mut under = steps.clone();
                under.extend([Step::Line(p[p.len() - 1].0, foot), Step::Line(p[0].0, foot)]);
                self.out.shapes.push(Shape::Path { steps: under, fill, edge: None, glow: 0.0 });
            }
            self.out.shapes.push(Shape::Path { steps, fill: Fill::None, edge: Some(Stroke { colour, width, dash: (0.0, 0.0) }), glow });
        }
    }

    fn plot(&mut self, c: &Chart, i: usize, r: Rect) {
        let n = c.values.len();
        let title = self.text(&c.title, r.x + 18.0, r.y + 12.0, 22.0, true, INK, Align::Left, r.w - 36.0);
        self.text(&c.note, r.x + r.w - 18.0, r.y + 12.0, 22.0, false, DIM, Align::Right, r.w - title - 60.0);
        let marks = between(c.low(), c.top(), if r.h > 260.0 { 5 } else { 3 });
        let says = beside(&marks);
        let scale = says.iter().map(|s| (self.measure)(s, 20.0, false)).fold(0.0, f64::max);
        // The names of several stand at the right.
        let names = c.series.iter().map(|s| (self.measure)(&c.called(s), 20.0, true)).fold(0.0, f64::max).min(r.w * 0.34);
        let (x0, x1, y0, y1) = (r.x + (scale + 28.0).max(62.0), r.x + r.w - 18.0 - if names > 0.0 { names + 12.0 } else { 0.0 }, r.y + 66.0, r.y + r.h - 42.0);
        let slot = (x1 - x0) / n as f64;
        // Above the highest there is room for its number, and under the lowest too.
        let free = if c.kind == Kind::Bars { 28.0 } else { 8.0 };
        let under = if c.low() < 0.0 { free } else { 0.0 };
        let all = (y1 - y0 - free - under).max(1.0);
        let (px, py) = (|k: usize| x0 + (k as f64 + 0.5) * slot, |v: f64| y1 - under - (v - c.low()) / (c.top() - c.low()) * all);
        // What stands on 0, or on the foot of an axis that begins elsewhere. There a fill would say how much, so a line has none.
        let zero = py(0f64.clamp(c.low(), c.top()));
        let cover = if c.low() > 0.0 || c.top() < 0.0 { 0.0 } else { 0.42 };
        for (a, b) in &c.rest {
            self.fill(x0 + *a as f64 * slot, y0, (b - a) as f64 * slot, y1 - y0, 0.0, Fill::One([0, 0, 0, 0x50]));
        }
        for (v, s) in marks.iter().zip(&says) {
            self.rule(x0, py(*v), x1, py(*v), if *v == 0.0 { BASE } else { GRID }, 1.0, (0.0, 0.0));
            self.text(s, x0 - 12.0, py(*v) - 13.0, 20.0, false, DIM, Align::Right, 1e6);
        }
        // Labels that would touch the one before are left out, all by the same rule. Empty ones are left out already.
        let given: Vec<usize> = (0..c.labels.len()).filter(|k| !c.labels[*k].is_empty()).collect();
        let widest = given.iter().map(|k| (self.measure)(&c.labels[*k], 20.0, false)).fold(0.0, f64::max) + 14.0;
        let apart = given.windows(2).map(|g| g[1] - g[0]).min().unwrap_or(1) as f64 * slot;
        let every = [1, 2, 3, 4, 6, 12].into_iter().find(|e| *e as f64 * apart >= widest).unwrap_or(24);
        for k in given.iter().step_by(every) {
            let half = (self.measure)(&c.labels[*k], 20.0, false) / 2.0;
            self.text(&c.labels[*k], px(*k).clamp(r.x + 4.0 + half, r.x + r.w - 4.0 - half), y1 + 8.0, 20.0, false, DIM, Align::Centre, 1e6);
        }
        let earlier: Vec<_> = c.earlier.iter().enumerate().map(|(k, v)| v.map(|v| (px(k), py(v)))).collect();
        // Side by side, the bars of a place fill most of its room.
        let several = !c.series.is_empty();
        let wide = if several && !c.stacked { (slot * 0.8).min(64.0 * c.series.len() as f64) } else { (slot * 0.7).min(64.0) };
        let one = if several && !c.stacked { wide / c.series.len() as f64 } else { wide };
        if several {
            let mut want = Vec::new();
            for (j, s) in c.series.iter().enumerate() {
                if c.kind == Kind::Line {
                    let points: Vec<_> = s.values.iter().enumerate().map(|(k, v)| v.filter(|_| !c.ahead(k)).map(|v| (px(k), py(v)))).collect();
                    self.curve(&points, zero, s.colour, 3.5, 0.0, 6.0);
                    if let Some((x, y)) = c.now.and_then(|k| points[k]) {
                        self.out.shapes.push(Shape::Dot { x, y, r: 5.0, colour: INK });
                    }
                    want.push(c.last(s).map_or(y1, |(_, v)| py(v)));
                } else {
                    // As they stand on each other, from the top down.
                    want.push(y0 + NAME * (0.5 + if c.stacked { c.series.len() - 1 - j } else { j } as f64));
                }
            }
            for (s, y) in c.series.iter().zip(spread(&want, NAME, y0, y1)) {
                self.text(&c.called(s), x1 + 12.0, y - 13.0, 20.0, true, s.colour, Align::Left, names + 1.0);
            }
        }
        if c.kind == Kind::Line {
            self.curve(&earlier, zero, fade(DIM, 0.55), 2.0, 0.0, 0.0);
            let points: Vec<_> = c.values.iter().enumerate().map(|(k, v)| v.filter(|_| !c.ahead(k)).map(|v| (px(k), py(v)))).collect();
            if !several {
                self.curve(&points, zero, c.colour, 3.5, cover, 10.0);
            }
            if let Some((x, y)) = c.now.and_then(|k| points[k]).filter(|_| !several) {
                self.out.shapes.push(Shape::Dot { x, y, r: 12.0, colour: fade(c.colour, 0.35) });
                self.out.shapes.push(Shape::Dot { x, y, r: 6.0, colour: INK });
            }
        } else {
            let bw = wide;
            let round = (bw / 3.0).min(7.0);
            for k in (0..n).filter(|k| several && !c.ahead(*k)) {
                let see = if c.now == Some(k) { 0.6 } else { 1.0 };
                if c.stacked && c.values[k].is_some_and(|v| v > 0.0) {
                    let parts: Vec<_> = c.series.iter().rev().map(|s| (s.values[k].unwrap_or(0.0), mix(GROUND, s.colour, see))).collect();
                    self.stack(px(k) - bw / 2.0, zero, bw, round, c.values[k].unwrap_or(0.0), &parts, &py);
                    if c.lacks(k) {
                        self.out.shapes.push(Shape::Dot { x: px(k), y: c.values[k].map_or(zero, py) - 9.0, r: 3.0, colour: GREY });
                    }
                    continue;
                }
                for (j, s) in c.series.iter().enumerate().filter(|(j, _)| !c.stacked || *j == 0) {
                    let (x, bw) = (px(k) - wide / 2.0 + one * j as f64, if one > 6.0 && !c.stacked { one - 2.0 } else { one });
                    match if c.stacked { c.values[k] } else { s.values[k] } {
                        None => self.out.shapes.push(Shape::Dot { x: x + bw / 2.0, y: zero - 9.0, r: 3.0, colour: GREY }),
                        Some(v) if v > 0.0 => {
                            let h = (zero - py(v)).max(2.0);
                            self.out.shapes.push(Shape::Box {
                                at: Rect { x, y: zero - h, w: bw, h },
                                round: (bw / 3.0).min(7.0).min(h),
                                foot: true,
                                fill: Fill::Down(fade(s.colour, 0.98 * see), fade(s.colour, 0.6 * see)),
                                edge: None,
                            });
                        }
                        Some(v) if v < 0.0 => self.fill(x, zero, bw, (py(v) - zero).max(2.0), 0.0, Fill::Down(fade(s.colour, 0.6 * see), fade(s.colour, 0.98 * see))),
                        Some(_) => self.fill(x, zero - 1.0, bw, 2.0, 0.0, Fill::One(fade(s.colour, 0.8))),
                    }
                }
            }
            for k in (0..n).filter(|_| !several) {
                let x = px(k) - bw / 2.0;
                match c.values[k] {
                    _ if c.ahead(k) => {}
                    None => self.out.shapes.push(Shape::Dot { x: px(k), y: zero - 9.0, r: 3.0, colour: GREY }),
                    Some(v) if v > 0.0 && !c.second.is_empty() => {
                        // Only a little paler, or its foot looks like the second of another bar.
                        let see = if c.now == Some(k) { 0.8 } else { 1.0 };
                        let parts: Vec<_> = c.parts(k).into_iter().zip(SHADES).map(|(much, shade)| (much, mix(GROUND, c.colour, shade * see))).collect();
                        self.stack(x, zero, bw, round, v, &parts, &py);
                    }
                    Some(v) => {
                        // 0 stands on the ground line, and the least that is more can be seen.
                        let bh = if v > 0.0 { (zero - py(v)).max(2.0) } else { 0.0 };
                        let see = if c.now == Some(k) { 0.45 } else { 1.0 };
                        let part = c.part.get(k).copied().flatten().filter(|p| *p > 0.0);
                        let foot = if part.is_some() || !c.part.is_empty() { 0.78 } else { 0.5 };
                        if v > 0.0 {
                            self.out.shapes.push(Shape::Box { at: Rect { x, y: zero - bh, w: bw, h: bh }, round: round.min(bh), foot: true, fill: Fill::Down(fade(c.colour, 0.98 * see), fade(c.colour, foot * see)), edge: None });
                        } else if v < 0.0 {
                            self.fill(x, zero, bw, (py(v) - zero).max(2.0), 0.0, Fill::Down(fade(c.colour, 0.5 * see), fade(c.colour, 0.98 * see)));
                        } else {
                            self.fill(x, zero - 1.0, bw, 2.0, 0.0, Fill::One(fade(c.colour, 0.8)));
                        }
                        if let Some(p) = part {
                            let ph = (zero - py(p)).max(2.0).min(bh);
                            self.fill(x, zero - ph, bw, ph, 0.0, Fill::One(mix(c.colour, GROUND, 0.6)));
                            self.fill(x, zero - ph - 2.0, bw, 2.0f64.min(bh - ph), 0.0, Fill::One(GROUND));
                        }
                    }
                }
            }
            self.curve(&earlier, zero, fade(DIM, 0.75), 2.0, 0.0, 0.0);
            if let Some((k, j, v)) = c.lowest() {
                let x = if several { px(k) - wide / 2.0 + one * (j as f64 + 0.5) } else { px(k) };
                self.text(&c.says_number(v), x, py(v) + 1.0, 20.0, true, INK, Align::Centre, 1e6);
            }
            if let Some(k) = c.highest() {
                let v = c.values[k].unwrap_or(0.0);
                // Side by side, it stands over the bar that is the highest.
                let which = c.series.iter().position(|s| !c.stacked && s.values[k] == Some(v));
                let x = which.map_or(px(k), |j| px(k) - wide / 2.0 + one * (j as f64 + 0.5));
                self.text(&c.says_number(c.counts()[k].unwrap_or(0.0)), x, py(v) - if c.lacks(k) { 38.0 } else { 27.0 }, 20.0, true, INK, Align::Centre, 1e6);
            }
        }
        self.target(c, slot, x0, x1, &py);
        for k in 0..n {
            if !c.ahead(k) {
                let y = c.values[k].map_or(zero, &py);
                // Side by side, all the bars of the place, from the highest to the lowest.
                let least = c.series.iter().filter_map(|s| s.values[k]).chain(c.values[k]).fold(0.0, f64::min);
                let mark = if c.kind == Kind::Bars { Rect { x: px(k) - wide / 2.0, y: y.min(zero), w: wide, h: py(least) - y.min(zero) } } else { Rect { x: px(k), y, w: 0.0, h: 0.0 } };
                self.area(i, k, Rect { x: x0 + k as f64 * slot, y: y0, w: slot, h: r.y + r.h - y0 }, mark);
                if let Some(a) = self.out.areas.last_mut().filter(|_| c.kind == Kind::Line) {
                    a.each = c.series.iter().map(|s| s.values[k].map(&py)).collect();
                }
            }
        }
    }

    /// A bar of several parts, from its top down, on the line `y1`.
    fn stack(&mut self, x: f64, y1: f64, w: f64, round: f64, v: f64, parts: &[(f64, Colour)], py: &dyn Fn(f64) -> f64) {
        let all = (y1 - py(v)).max(2.0);
        let (mut h, mut up) = (all, v);
        // Each covers the foot of the one before, and the least of it that is more than 0 can be seen.
        for (much, colour) in parts.iter().filter(|p| p.0 > 0.0) {
            let round = if h == all { round.min(h) } else { 0.0 };
            self.out.shapes.push(Shape::Box { at: Rect { x, y: y1 - h, w, h }, round, foot: true, fill: Fill::One(*colour), edge: None });
            up -= much;
            h = (y1 - py(up)).min(h - 2.0).max(2.0);
        }
    }

    /// The target, a line with a step where it changes and a gap where there is none. Its word stands where the least is in its way.
    fn target(&mut self, c: &Chart, slot: f64, x0: f64, x1: f64, py: &dyn Fn(f64) -> f64) {
        let mut steps: Vec<Step> = Vec::new();
        let mut was = None;
        for (k, t) in c.target.iter().enumerate() {
            let (a, b) = (x0 + k as f64 * slot, x0 + (k + 1) as f64 * slot);
            if let Some(t) = t {
                steps.push(if was.is_some() { Step::Line(a, py(*t)) } else { Step::Move(a, py(*t)) });
                steps.push(Step::Line(b, py(*t)));
            }
            was = *t;
        }
        if steps.is_empty() {
            return;
        }
        self.out.shapes.push(Shape::Path { steps, fill: Fill::None, edge: Some(Stroke { colour: TARGET, width: 2.0, dash: (8.0, 6.0) }), glow: 0.0 });
        let wide = (self.measure)(&c.target_name, 20.0, false);
        let slots = (((wide + 8.0) / slot).ceil() as usize).max(1);
        let mut best: Option<(f64, f64, f64)> = None;
        for k in 0..=c.target.len().saturating_sub(slots) {
            let Some(t) = c.target[k] else { continue };
            if c.target[k..(k + slots).min(c.target.len())].iter().any(|o| *o != Some(t)) {
                continue;
            }
            for y in [py(t) - 28.0, py(t) + 3.0] {
                // How far something reaches into the word's place, with one to each side since lines go on.
                let mut cost = if y < py(t) { 0.0 } else { 0.5 };
                for j in k.saturating_sub(1)..(k + slots + 1).min(c.values.len()) {
                    let v = c.values[j].filter(|_| !c.ahead(j)).map(py);
                    let e = c.earlier.get(j).copied().flatten().map(py);
                    if v.is_some_and(|v| if c.kind == Kind::Bars { v < y + 26.0 } else { v > y - 8.0 && v < y + 34.0 }) {
                        cost += 3.0
                    }
                    if e.is_some_and(|e| e > y - 8.0 && e < y + 34.0) {
                        cost += 1.0
                    }
                }
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, x0 + k as f64 * slot + 6.0, y));
                }
            }
        }
        // No run is as long as the word: above the first step, wherever that is.
        let (_, x, y) = best.unwrap_or_else(|| {
            let k = c.target.iter().position(|t| t.is_some()).unwrap_or(0);
            (0.0, x0 + k as f64 * slot + 6.0, py(c.target[k].unwrap_or(0.0)) - 28.0)
        });
        self.text(&c.target_name, x.min(x1 - wide).max(x0), y, 20.0, false, TARGET, Align::Left, 1e6);
    }

    fn rows(&mut self, c: &Chart, i: usize, r: Rect) {
        let title = self.text(&c.title, r.x + 18.0, r.y + 12.0, 22.0, true, INK, Align::Left, r.w - 36.0);
        self.text(&c.note, r.x + r.w - 18.0, r.y + 12.0, 22.0, false, DIM, Align::Right, r.w - title - 60.0);
        let wide = |s: &str, size: f64| (self.measure)(s, size, false);
        let names = (c.rows.iter().map(|r| wide(&r.name, 22.0)).fold(0.0, f64::max) + 22.0).min(r.w * 0.36);
        let notes = c.rows.iter().map(|r| wide(&r.note, 20.0)).fold(0.0, f64::max);
        let notes = if notes > 0.0 { notes + 24.0 } else { 0.0 };
        let numbers = c.rows.iter().map(|r| wide(&c.says_number(r.value), 22.0)).fold(0.0, f64::max) + 20.0;
        let x0 = r.x + 18.0 + names;
        let room = (r.x + r.w - 18.0 - notes - numbers - x0).max(10.0);
        let all = || c.rows.iter().flat_map(|r| [r.value, r.earlier.unwrap_or(0.0)]);
        // With numbers under 0, their bars go to the left from where 0 stands.
        let low = all().fold(0.0, f64::min);
        let most = (all().fold(0.0, f64::max) - low).max(1e-9);
        let zero = x0 - low / most * room;
        let fit = ((r.h - 64.0) / ROW + 0.01) as usize;
        for (k, row) in c.rows.iter().take(fit).enumerate() {
            let y = r.y + 54.0 + ROW * k as f64;
            self.text(&row.name, r.x + 18.0, y, 22.0, false, mix(DIM, INK, 0.45), Align::Left, names - 10.0);
            let long = |v: f64| if v != 0.0 { (v.abs() / most * room).max(3.0) } else { 0.0 };
            let from = |v: f64| if v < 0.0 { zero - long(v) } else { zero };
            let both = c.rows.iter().any(|r| r.earlier.is_some());
            let (top, high) = if both { (y + 3.0, 17.0) } else { (y + 5.0, 19.0) };
            self.fill(x0, top, room, high, 6.0, Fill::One([255, 255, 255, 8]));
            if row.value != 0.0 {
                let (near, far) = (fade(c.colour, 0.6), c.colour);
                self.fill(from(row.value), top, long(row.value), high, 6.0, if row.value > 0.0 { Fill::Across(near, far) } else { Fill::Across(far, near) })
            }
            if let Some(e) = row.earlier.filter(|e| *e != 0.0) {
                self.fill(from(e), top + high + 3.0, long(e), 5.0, 2.5, Fill::One(fade(DIM, 0.7)))
            }
            self.text(&c.says_number(row.value), r.x + r.w - 18.0 - notes, y, 22.0, false, INK, Align::Right, 1e6);
            self.text(&row.note, r.x + r.w - 18.0, y + 1.0, 20.0, false, DIM, Align::Right, 1e6);
            self.area(i, k, Rect { x: r.x + 8.0, y: y - 3.0, w: r.w - 16.0, h: ROW }, Rect { x: from(row.value), y: top, w: long(row.value), h: high });
        }
    }
}

/// A curve through every point that never swings above or below its neighbours, so it shows no value that was not there.
fn smooth(p: &[(f64, f64)]) -> Vec<Step> {
    let n = p.len();
    let s: Vec<f64> = p.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0)).collect();
    let m: Vec<f64> = (0..n)
        .map(|i| {
            if i == 0 {
                s[0]
            } else if i == n - 1 {
                s[n - 2]
            } else if s[i - 1] * s[i] <= 0.0 {
                0.0
            } else {
                2.0 * s[i - 1] * s[i] / (s[i - 1] + s[i])
            }
        })
        .collect();
    let mut out = vec![Step::Move(p[0].0, p[0].1)];
    for i in 0..n - 1 {
        let h = (p[i + 1].0 - p[i].0) / 3.0;
        out.push(Step::Curve([p[i].0 + h, p[i].1 + m[i] * h, p[i + 1].0 - h, p[i + 1].1 - m[i + 1] * h, p[i + 1].0, p[i + 1].1]));
    }
    out
}
