//! Charts for a terminal: numbers in, shapes or letters out. A page is plain data. `shapes::draw` gives back what to paint and
//! where each mark is, and `letters::draw` gives the same page as letters, for a terminal without pictures.
pub mod json;
pub mod letters;
pub mod shapes;
pub mod table;
use json::Json;

/// Red, green, blue and how much it covers.
pub type Colour = [u8; 4];
pub const INK: Colour = [0xf1, 0xea, 0xff, 255];
pub const DIM: Colour = [0x8f, 0x8a, 0xa3, 255];
pub const GREY: Colour = [0x6b, 0x5a, 0x8e, 255];
pub const TARGET: Colour = [0x2e, 0xe6, 0xa0, 255];
/// How strong the 3 shades of a bar with a second part are, from its top down.
pub const SHADES: [f64; 3] = [0.32, 0.58, 1.0];
/// The usual ground of the terminal, which letters mix with to be darker.
pub const GROUND: Colour = [0x0d, 0x07, 0x18, 255];

/// The colours of several, in this order. More than these nobody can tell apart.
pub const MANY: [&str; 7] = ["blue", "amber", "purple", "pink", "green", "red", "grey"];

/// A number, or None where nothing was counted.
pub type Values = Vec<Option<f64>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A large number over the whole width, with its values small beside it.
    Large,
    /// A smaller number. Two stand side by side.
    Number,
    Line,
    Bars,
    Rows,
}

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub name: String,
    pub value: f64,
    pub note: String,
    pub earlier: Option<f64>,
}

/// One of several lines, or of several bars at each place.
#[derive(Clone, Debug)]
pub struct Series {
    pub name: String,
    pub colour: Colour,
    pub values: Values,
}

#[derive(Clone, Debug)]
pub struct Chart {
    pub kind: Kind,
    pub title: String,
    pub note: String,
    pub colour: Colour,
    /// What the values are, for the words under the pointer: "commits".
    pub unit: String,
    /// With `series`, the highest of them at each place, or their sum if they are stacked.
    pub values: Values,
    /// Several with a name each, or none.
    pub series: Vec<Series>,
    /// The bars of a place stand on each other, the first at the foot.
    pub stacked: bool,
    /// Under the marks. An empty one is not written.
    pub labels: Vec<String>,
    /// The same, longer, for the words under the pointer.
    pub spans: Vec<String>,
    /// One for each value, since it can change, and None where there is none.
    pub target: Values,
    pub target_name: String,
    pub earlier: Values,
    pub earlier_name: String,
    /// The darker part at the foot of each bar.
    pub part: Values,
    pub part_name: String,
    /// What stands on that part, an amount of its own. With it a bar has 3 shades, and the foot is the strongest.
    pub second: Values,
    pub second_name: String,
    /// Hours of rest, from and up to, not with it.
    pub rest: Vec<(usize, usize)>,
    /// The value that is not finished yet. What comes after it lies ahead.
    pub now: Option<usize>,
    /// Where the axis begins and ends, if not at 0 and at the highest.
    pub from: Option<f64>,
    pub to: Option<f64>,
    /// A large or a smaller number as it is written, what follows it, and the lines under it.
    pub value: String,
    pub of: String,
    pub under: Vec<String>,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, Default)]
pub struct Page {
    pub title: String,
    pub note: String,
    pub charts: Vec<Chart>,
}

impl Page {
    pub fn read(text: &str) -> Result<Page, String> {
        Page::from(&json::parse(text)?)
    }

    /// How many columns and rows it takes if nobody says. A chart alone is not as high as a page, and one of rows has room for all
    /// of them. An error if that is more than `most`.
    pub fn usual(&self, letters: bool, most: usize) -> Result<(usize, usize), String> {
        let titled = !self.title.is_empty() || !self.note.is_empty();
        // In a picture a row has 37 pixels, and a cell 33.
        let (around, each, cell) = if letters { (if titled { 3 } else { 1 }, 1, 1) } else { (if titled { 132 } else { 90 }, 37, 33) };
        Ok(match &self.charts[..] {
            [c] if c.kind == Kind::Rows => {
                let (n, room) = (c.rows.len(), (most * cell - around) / each);
                if n > room {
                    return Err(format!("{n} rows, and {} for {room}. Keep the largest{}", if letters { "letters have room" } else { "the picture has room" }, if letters { "" } else { ", or take --letters" }));
                }
                (65, (around + each * n).div_ceil(cell).max(3))
            }
            [c] if matches!(c.kind, Kind::Line | Kind::Bars) => (65, 16),
            _ => (65, 47),
        })
    }

    fn from(j: &Json) -> Result<Page, String> {
        let m = Map::of(j, "the page")?;
        m.only(&["title", "note", "charts"])?;
        let charts = m.list("charts")?.iter().enumerate().map(|(i, c)| Chart::read(c, &format!("chart {}", i + 1))).collect::<Result<Vec<_>, _>>()?;
        if charts.is_empty() {
            return Err("the page has no charts".into());
        }
        Ok(Page { title: m.text("title")?, note: m.text("note")?, charts })
    }
}

impl Chart {
    fn read(j: &Json, whose: &str) -> Result<Chart, String> {
        let m = Map::of(j, whose)?;
        let kind = match m.text("kind")?.as_str() {
            "large" => Kind::Large,
            "number" => Kind::Number,
            "line" => Kind::Line,
            "bars" => Kind::Bars,
            "rows" => Kind::Rows,
            k => return Err(format!("{whose}: kind is \"{k}\" and not large, number, line, bars or rows")),
        };
        m.only(match kind {
            Kind::Large => &["kind", "title", "colour", "unit", "values", "labels", "spans", "value", "of", "under", "now"],
            Kind::Number => &["kind", "title", "colour", "value", "of", "under"],
            Kind::Line | Kind::Bars => &[
                "kind",
                "title",
                "note",
                "colour",
                "unit",
                "values",
                "labels",
                "spans",
                "target",
                "target_name",
                "earlier",
                "earlier_name",
                "part",
                "part_name",
                "second",
                "second_name",
                "rest",
                "now",
                "series",
                "stacked",
                "from",
                "to",
            ],
            Kind::Rows => &["kind", "title", "note", "colour", "unit", "rows", "earlier_name"],
        })?;
        let series = m.series()?;
        let stacked = match m.get("stacked") {
            None => false,
            Some(Json::Bool(b)) => *b,
            _ => return Err(format!("{whose}: stacked is true or false")),
        };
        if stacked && (kind != Kind::Bars || series.is_empty()) {
            return Err(format!("{whose}: stacked is for bars with series"));
        }
        if let Some(k) = ["values", "earlier", "part", "second", "colour"].into_iter().find(|k| !series.is_empty() && m.get(k).is_some()) {
            return Err(format!("{whose}: {k} and series do not go together"));
        }
        let values = if series.is_empty() { m.values("values", 0)? } else { together(&series, stacked) };
        let n = values.len();
        if matches!(kind, Kind::Line | Kind::Bars) && n == 0 {
            return Err(format!("{whose}: it has no values"));
        }
        let mut target = m.values("target", n)?;
        // One number holds for all.
        if let Some(Json::Num(t)) = m.get("target") {
            target = vec![Some(*t); n];
        }
        let mut rows = Vec::new();
        if kind == Kind::Rows {
            for (i, r) in m.list("rows")?.iter().enumerate() {
                let r = Map::of(r, &format!("{whose}, row {}", i + 1))?;
                r.only(&["name", "value", "note", "earlier"])?;
                rows.push(Row { name: r.text("name")?, value: r.number("value")?.ok_or(format!("{}: it has no value", r.whose))?, note: r.text("note")?, earlier: r.number("earlier")? });
            }
        }
        let mut rest = Vec::new();
        for r in m.list("rest")? {
            match r {
                Json::List(r) => match r[..] {
                    [Json::Num(a), Json::Num(b)] if a >= 0.0 && b >= a && b <= n as f64 => rest.push((a as usize, b as usize)),
                    _ => return Err(format!("{whose}: rest is a list of [from, to], both from 0 to {n}")),
                },
                _ => return Err(format!("{whose}: rest is a list of [from, to]")),
            }
        }
        let now = m.number("now")?.map(|v| v as usize);
        if now.is_some_and(|v| v >= n) {
            return Err(format!("{whose}: now is the place of a value, from 0, and there are {n}"));
        }
        let (part, second) = (m.values("part", n)?, m.values("second", n)?);
        if part.is_empty() && !second.is_empty() {
            return Err(format!("{whose}: second stands on part, and there is no part"));
        }
        if let Some(i) = (0..n).find(|i| values[*i].is_some_and(|v| v < 0.0) && !part.is_empty() || stacked && series.iter().any(|s| s.values[*i].is_some_and(|v| v < 0.0))) {
            return Err(format!("{whose}: a bar of parts has no number under 0, and there is one at place {i}, from 0"));
        }
        for (i, s) in second.iter().enumerate() {
            let Some(s) = s else { continue };
            let p = part[i].ok_or(format!("{whose}: second stands on part, and there is no part at place {i}, from 0"))?;
            // A sum such as 0.1 + 0.2 is a little off.
            if p + s > values[i].unwrap_or(0.0) * (1.0 + 1e-9) {
                return Err(format!("{whose}: part and second are over the value at place {i}, from 0"));
            }
        }
        let or = |s: String, d: &str| if s.is_empty() { d.to_string() } else { s };
        let (from, to) = (m.number("from")?, m.number("to")?);
        if kind == Kind::Bars && (from.is_some_and(|f| f > 0.0) || to.is_some_and(|t| t < 0.0)) {
            return Err(format!("{whose}: a bar stands on 0, so from is at most 0 and to at least 0. A line can begin elsewhere"));
        }
        if let (Some(f), Some(t)) = (from, to)
            && f >= t
        {
            return Err(format!("{whose}: from is {f} and to is {t}"));
        }
        let chart = Chart {
            kind,
            title: m.text("title")?,
            note: m.text("note")?,
            colour: m.colour(if kind == Kind::Line { "blue" } else { "purple" })?,
            unit: m.text("unit")?,
            labels: m.texts("labels", n)?,
            spans: m.texts("spans", n)?,
            target,
            target_name: or(m.text("target_name")?, "target"),
            earlier: m.values("earlier", n)?,
            earlier_name: or(m.text("earlier_name")?, "before"),
            part,
            part_name: m.text("part_name")?,
            second,
            second_name: m.text("second_name")?,
            rest,
            now,
            value: m.text("value")?,
            of: m.text("of")?,
            under: m.texts("under", 0)?,
            rows,
            values,
            series,
            stacked,
            from,
            to,
        };
        // One that is cut off would look like another number.
        let outside = chart.drawn().find(|v| from.is_some_and(|f| *v < f) || to.is_some_and(|t| *v > t));
        match outside {
            Some(v) => Err(format!("{whose}: {v} lies outside of from and to")),
            None => Ok(chart),
        }
    }

    /// The highest that has to fit, of all that is drawn. Always more than `low`.
    pub fn top(&self) -> f64 {
        let low = self.low();
        let all = self.to.unwrap_or_else(|| self.drawn().fold(if self.from.is_some() { low } else { 0.0 }, f64::max));
        if all > low { all } else { low + 1.0 }
    }

    /// The lowest that has to fit: 0 or less, or where the axis begins.
    pub fn low(&self) -> f64 {
        self.from.unwrap_or_else(|| self.drawn().fold(0.0, f64::min))
    }

    fn drawn(&self) -> impl Iterator<Item = f64> + '_ {
        let several = self.series.iter().flat_map(|s| &s.values);
        [&self.values, &self.target, &self.earlier].into_iter().flatten().chain(several).flatten().copied()
    }

    /// The lowest bar under 0: its place, which of several it is, and its number.
    pub fn lowest(&self) -> Option<(usize, usize, f64)> {
        let one = [&self.values];
        let all: Vec<&Values> = if self.series.is_empty() { one.to_vec() } else { self.series.iter().map(|s| &s.values).collect() };
        let under = all.iter().enumerate().flat_map(|(j, v)| v.iter().enumerate().filter_map(move |(i, v)| v.filter(|v| *v < 0.0).map(|v| (i, j, v))));
        under.filter(|b| !self.ahead(b.0)).min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// What the number over the highest bar speaks of: the values, or with a second part the foot, since that is what counts.
    pub fn counts(&self) -> &Values {
        if self.second.is_empty() { &self.values } else { &self.part }
    }

    /// The place of the highest of what counts, the first of them. None if all are 0 or none.
    pub fn highest(&self) -> Option<usize> {
        highest(self.counts())
    }

    /// The last value of one of several that is counted and not ahead, and its place.
    pub fn last(&self, s: &Series) -> Option<(usize, f64)> {
        (0..s.values.len()).rev().filter(|i| !self.ahead(*i)).find_map(|i| s.values[i].map(|v| (i, v)))
    }

    /// What stands beside several: the name, and at a line its last number.
    pub fn called(&self, s: &Series) -> String {
        match self.last(s).filter(|_| self.kind == Kind::Line) {
            Some((_, v)) => format!("{} {}", s.name, self.says_number(v)),
            None => s.name.clone(),
        }
    }

    /// A number of this chart as it is written: 6.1, but 0.912 where all lies within 1.
    pub fn says_number(&self, v: f64) -> String {
        let rows = self.rows.iter().flat_map(|r| [Some(r.value), r.earlier]).flatten();
        let wide = if self.kind == Kind::Rows { rows.fold(0.0, |m: f64, v| m.max(v.abs())) } else { self.top() - self.low() };
        digits(v, if wide > 1.0 || wide <= 0.0 { 1 } else { (3.0 - wide.log10().ceil()).min(12.0) as usize })
    }

    /// A stack in which one was not counted, so that its height is not the whole.
    pub fn lacks(&self, i: usize) -> bool {
        self.stacked && self.values[i].is_some() && self.series.iter().any(|s| s.values[i].is_none())
    }

    /// Lies after the value that is not finished yet.
    pub fn ahead(&self, i: usize) -> bool {
        self.now.is_some_and(|n| i > n)
    }

    /// A bar with a second part, from its top down: what is left over, the second, and the foot.
    pub fn parts(&self, i: usize) -> [f64; 3] {
        let [v, p, s] = [&self.values, &self.part, &self.second].map(|l| l.get(i).copied().flatten().unwrap_or(0.0));
        let left = v - p - s;
        [if left > v * 1e-9 { left } else { 0.0 }, s, p]
    }

    /// How a mark is called: "16:00 to 17:00", else its label.
    pub fn name(&self, i: usize) -> String {
        if self.kind == Kind::Rows {
            return self.rows[i].name.clone();
        }
        [&self.spans, &self.labels].into_iter().filter_map(|l| l.get(i)).find(|s| !s.is_empty()).cloned().unwrap_or_else(|| (i + 1).to_string())
    }

    /// What stands at a mark: a name, and the number or None if it was not counted.
    pub fn says(&self, i: usize) -> Vec<(String, Option<f64>)> {
        if self.kind == Kind::Rows {
            let r = &self.rows[i];
            return [(self.unit.clone(), Some(r.value))].into_iter().chain(r.earlier.map(|e| (self.earlier_name.clone(), Some(e)))).collect();
        }
        if !self.series.is_empty() {
            let target = self.target.get(i).copied().flatten().map(|v| (self.target_name.clone(), Some(v)));
            return self.series.iter().map(|s| (s.name.clone(), s.values[i])).chain(target).collect();
        }
        let mut out = vec![(self.unit.clone(), self.values[i])];
        out.extend(self.part.get(i).map(|v| (self.part_name.clone(), *v)));
        out.extend(self.second.get(i).map(|v| (self.second_name.clone(), *v)));
        out.extend(self.target.get(i).copied().flatten().map(|v| (self.target_name.clone(), Some(v))));
        out.extend(self.earlier.get(i).map(|v| (self.earlier_name.clone(), *v)));
        out
    }
}

/// The place of the highest that is over 0, the first of them.
pub(crate) fn highest(l: &Values) -> Option<usize> {
    (0..l.len()).filter(|i| l[*i].is_some_and(|v| v > 0.0)).fold(None, |b: Option<usize>, i| if b.is_some_and(|b| l[b] >= l[i]) { b } else { Some(i) })
}

/// The highest of several at each place, or their sum. None where none was counted.
fn together(series: &[Series], sum: bool) -> Values {
    let at = |i: usize| series.iter().filter_map(|s| s.values[i]).reduce(|a, b| if sum { a + b } else { a.max(b) });
    (0..series[0].values.len()).map(at).collect()
}

/// Where names stand that want to be at these heights: at least `gap` apart, in their order, and between `from` and `to`.
pub(crate) fn spread(want: &[f64], gap: f64, from: f64, to: f64) -> Vec<f64> {
    let gap = gap.min((to - from) / (want.len().max(2) - 1) as f64);
    let mut order: Vec<usize> = (0..want.len()).collect();
    order.sort_by(|a, b| want[*a].total_cmp(&want[*b]));
    let mut out = want.to_vec();
    let mut least = from;
    for i in &order {
        out[*i] = out[*i].max(least);
        least = out[*i] + gap;
    }
    let mut most = to;
    for i in order.iter().rev() {
        out[*i] = out[*i].min(most);
        most = out[*i] - gap;
    }
    out
}

/// 1234 is 1,234, and 6.13 is 6.1.
pub fn number(v: f64) -> String {
    digits(v, 1)
}

/// The numbers beside an axis, with as many digits as tell them apart.
pub fn beside(ticks: &[f64]) -> Vec<String> {
    let step = ticks.get(1).map_or(1.0, |t| t - ticks[0]);
    ticks.iter().map(|t| digits(*t, (-(step * 1.001).log10().floor()).clamp(1.0, 12.0) as usize)).collect()
}

/// With so many digits after the point at most, and no 0 at their end.
pub fn digits(v: f64, most: usize) -> String {
    if v < 0.0 {
        let n = digits(-v, most);
        return if n == "0" { n } else { format!("-{n}") };
    }
    let ten = 10f64.powi(most as i32);
    // Rounded first, since a half goes up. What is too large for that has no digits there anyway.
    let written = format!("{:.most$}", if v < 1e15 / ten { (v * ten).round() / ten } else { v });
    let (whole, after) = written.split_once('.').unwrap_or((&written, ""));
    let after = after.trim_end_matches('0');
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if after.is_empty() { out } else { format!("{out}.{after}") }
}

/// Round steps up to `most`: 1, 2 or 5 times a power of ten, at most so many of them.
pub fn ticks(most: f64, at_most: usize) -> Vec<f64> {
    between(0.0, most, at_most)
}

/// The same from a lowest up. 0 is one of them if it lies between.
pub fn between(low: f64, top: f64, at_most: usize) -> Vec<f64> {
    let most = top - low;
    let p = 10f64.powf((most / at_most as f64).log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].map(|m| m * p).into_iter().find(|s| most / s <= at_most as f64).unwrap_or(p * 10.0);
    if step > 0.0 {
        {
            // 0.94 is a little less than 94 times 0.01 for a computer.
            ((low / step - 1e-9).ceil() as i64..=(top / step + 1e-9).floor() as i64).map(|i| (i as f64 * step).clamp(low, top)).collect()
        }
    } else {
        vec![0.0]
    } // too small to be divided
}

pub fn mix(a: Colour, b: Colour, t: f64) -> Colour {
    std::array::from_fn(|i| (a[i] as f64 * (1.0 - t) + b[i] as f64 * t).round() as u8)
}

pub fn fade(c: Colour, a: f64) -> Colour {
    [c[0], c[1], c[2], (c[3] as f64 * a.clamp(0.0, 1.0)).round() as u8]
}

/// What can be under 0. A part of a bar can't, nor can a place.
const BELOW: [&str; 6] = ["values", "value", "earlier", "target", "from", "to"];

/// One object of the JSON, with whose it is for the errors.
struct Map<'a> {
    m: &'a [(String, Json)],
    whose: String,
}

impl Map<'_> {
    fn of<'a>(j: &'a Json, whose: &str) -> Result<Map<'a>, String> {
        match j {
            Json::Map(m) => Ok(Map { m, whose: whose.into() }),
            _ => Err(format!("{whose} is not an object {{...}}")),
        }
    }

    fn get(&self, k: &str) -> Option<&Json> {
        self.m.iter().find(|x| x.0 == k).map(|x| &x.1).filter(|v| **v != Json::Null)
    }

    /// A name that is written wrong is an error, or a chart would lack something and nobody knew why.
    fn only(&self, known: &[&str]) -> Result<(), String> {
        match self.m.iter().find(|x| !known.contains(&x.0.as_str())) {
            Some(x) => Err(format!("{}: \"{}\" is unknown here. Known are {}", self.whose, x.0, known.join(", "))),
            None => Ok(()),
        }
    }

    fn text(&self, k: &str) -> Result<String, String> {
        match self.get(k) {
            None => Ok(String::new()),
            Some(Json::Str(s)) => Ok(s.clone()),
            Some(Json::Num(n)) => Ok(number(*n)),
            _ => Err(format!("{}: {k} is not a text", self.whose)),
        }
    }

    fn checked(&self, k: &str, v: &Json) -> Result<Option<f64>, String> {
        match v {
            Json::Null => Ok(None),
            Json::Num(n) if n.abs() < 1e15 && (*n >= 0.0 || BELOW.contains(&k)) => Ok(Some(*n)),
            Json::Num(n) if n.abs() < 1e15 => Err(format!("{}: {k} has {n}, and begins at 0", self.whose)),
            _ => Err(format!("{}: {k} has something that is not a number or null", self.whose)),
        }
    }

    fn number(&self, k: &str) -> Result<Option<f64>, String> {
        self.get(k).map_or(Ok(None), |v| self.checked(k, v))
    }

    fn list(&self, k: &str) -> Result<&[Json], String> {
        match self.get(k) {
            None => Ok(&[]),
            Some(Json::List(l)) => Ok(l),
            _ => Err(format!("{}: {k} is not a list", self.whose)),
        }
    }

    /// As many as `n`, if that is not 0, or none at all.
    fn long(&self, k: &str, have: usize, n: usize) -> Result<(), String> {
        if n > 0 && have > 0 && have != n { Err(format!("{}: {k} has {have} and values has {n}", self.whose)) } else { Ok(()) }
    }

    fn values(&self, k: &str, n: usize) -> Result<Values, String> {
        if k == "target" && matches!(self.get(k), Some(Json::Num(_))) {
            return self.number(k).map(|_| Vec::new());
        }
        let out = self.list(k)?.iter().map(|v| self.checked(k, v)).collect::<Result<Values, _>>()?;
        self.long(k, out.len(), n).map(|_| out)
    }

    fn series(&self) -> Result<Vec<Series>, String> {
        let list = self.list("series")?;
        if self.get("series").is_some() && list.is_empty() {
            return Err(format!("{}: series is empty", self.whose));
        }
        if list.len() > MANY.len() {
            return Err(format!("{}: series has {}, and a chart shows {} at most. Keep the largest and add up the rest", self.whose, list.len(), MANY.len()));
        }
        let mut out: Vec<Series> = Vec::new();
        for (i, j) in list.iter().enumerate() {
            let m = Map::of(j, &format!("{}, series {}", self.whose, i + 1))?;
            m.only(&["name", "values", "colour"])?;
            let s = Series { name: m.text("name")?, colour: m.colour(MANY[i])?, values: m.values("values", 0)? };
            if s.name.is_empty() || s.values.is_empty() {
                return Err(format!("{}: it needs a name and values", m.whose));
            }
            if let Some(f) = out.first().filter(|f| f.values.len() != s.values.len()) {
                return Err(format!("{}: it has {} values and the first has {}", m.whose, s.values.len(), f.values.len()));
            }
            out.push(s);
        }
        Ok(out)
    }

    fn texts(&self, k: &str, n: usize) -> Result<Vec<String>, String> {
        let one = |v: &Json| match v {
            Json::Str(s) => Ok(s.clone()),
            Json::Null => Ok(String::new()),
            // A year has no comma, and 0.25 stays what it is.
            Json::Num(v) => Ok(v.to_string()),
            _ => Err(format!("{}: {k} has something that is not a text", self.whose)),
        };
        let out = self.list(k)?.iter().map(one).collect::<Result<Vec<_>, _>>()?;
        self.long(k, out.len(), n).map(|_| out)
    }

    fn colour(&self, usual: &str) -> Result<Colour, String> {
        let s = self.text("colour")?;
        colour(if s.is_empty() { usual } else { &s }).map_err(|e| format!("{}: {e}", self.whose))
    }
}

/// A colour by its name or as #rrggbb.
pub fn colour(name: &str) -> Result<Colour, String> {
    let hex = match name {
        "purple" => "#a870ff",
        "blue" => "#00b0ff",
        "pink" => "#ff5e87",
        "amber" => "#ffb020",
        "green" => "#2ee6a0",
        "red" => "#ff3b4e",
        "grey" => "#6b5a8e",
        h => h,
    };
    let n = hex.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
    n.map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]).ok_or(format!("the colour \"{name}\" is neither a name nor #rrggbb"))
}
