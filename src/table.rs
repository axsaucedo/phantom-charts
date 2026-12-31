//! A table as a CSV file has it, and the page that a program asks for in one line of words.
use crate::*;

/// Which columns to draw, and how.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    /// Line, bars or rows.
    pub kind: Kind,
    /// The column of the places, or of the names of rows.
    pub x: String,
    /// The columns with the numbers. Several give a line or a bar each.
    pub y: Vec<String>,
    /// The column whose names give a line or a bar each.
    pub by: Option<String>,
    pub stacked: bool,
    pub title: Option<String>,
    /// Where the axis begins and ends, if not at 0 and at the highest.
    pub from: Option<f64>,
    pub to: Option<f64>,
}

impl Ask {
    pub fn page(&self, text: &str) -> Result<Page, String> {
        let (head, lines) = cells(text)?;
        let column = |name: &String| match head.iter().filter(|h| *h == name).count() {
            1 => Ok(head.iter().position(|h| h == name).unwrap_or(0)),
            0 => Err(format!("there is no column \"{name}\". There are {}", head.join(", "))),
            n => Err(format!("there are {n} columns \"{name}\". Give each a name of its own")),
        };
        let x = column(&self.x)?;
        let y = self.y.iter().map(column).collect::<Result<Vec<_>, _>>()?;
        let by = self.by.as_ref().map(column).transpose()?;
        if by.is_some() && y.len() > 1 {
            return Err("--by takes one column of numbers".into());
        }
        if self.kind == Kind::Rows && (by.is_some() || y.len() > 1) {
            return Err("--rows takes a column of names and one of numbers".into());
        }
        if self.kind == Kind::Rows && (self.from.is_some() || self.to.is_some()) {
            return Err("--from and --to are for --line and --bars".into());
        }
        if self.stacked && (self.kind != Kind::Bars || by.is_none() && y.len() < 2) {
            return Err("--stacked is for --bars with --by or several columns".into());
        }
        if lines.is_empty() {
            return Err("the table has no lines under its names".into());
        }
        // Places and names stand in the order in which they come.
        let mut places: Vec<&str> = Vec::new();
        let mut series: Vec<(&str, Values)> = if by.is_some() { Vec::new() } else { self.y.iter().map(|n| (n.as_str(), Vec::new())).collect() };
        let mut seen = std::collections::HashSet::new();
        let mut at = std::collections::HashMap::new();
        for (line, l) in &lines {
            let place = *at.entry(l[x].as_str()).or_insert_with(|| {
                places.push(&l[x]);
                places.len() - 1
            });
            for (i, y) in y.iter().enumerate() {
                let i = match by {
                    None => i,
                    Some(b) => series.iter().position(|s| s.0 == l[b]).unwrap_or_else(|| {
                        series.push((&l[b], Vec::new()));
                        series.len() - 1
                    }),
                };
                // Which of the two is right, or whether they are to be added, only the one who asks knows.
                if !seen.insert((place, i)) {
                    let whose = by.map_or(String::new(), |b| format!(" with {}", l[b]));
                    return Err(format!("line {line}: {}{whose} is there for the second time. Add them up first", l[x]));
                }
                let values = &mut series[i].1;
                values.resize(values.len().max(place + 1), None);
                values[place] = value(&l[*y]).ok_or(format!("line {line}: {} is \"{}\" and not a number", head[*y], l[*y]))?;
            }
        }
        for s in &mut series {
            s.1.resize(places.len(), None);
        }
        // Times and numbers go up from left to right, whatever the order of the file.
        let mut spans = Vec::new();
        let mut labels: Vec<String> = places.iter().map(|p| p.to_string()).collect();
        if self.kind != Kind::Rows {
            let order = match times(&places).map_err(|(i, e)| {
                let line = i.and_then(|i| lines.iter().find(|(_, l)| l[x] == places[i])).map_or(String::new(), |(n, _)| format!("line {n}: "));
                format!("{line}{}: {e}", self.x)
            })? {
                Some(t) => {
                    (labels, spans) = (t.labels, t.spans);
                    t.order
                }
                None => match places.iter().map(|p| p.parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<Vec<f64>>>() {
                    Some(v) => {
                        let mut order: Vec<usize> = (0..v.len()).collect();
                        order.sort_by(|a, b| v[*a].total_cmp(&v[*b]));
                        labels = order.iter().map(|i| places[*i].to_string()).collect();
                        order.into_iter().map(Some).collect()
                    }
                    None => (0..places.len()).map(Some).collect(),
                },
            };
            for s in &mut series {
                s.1 = order.iter().map(|i| i.and_then(|i| s.1[i])).collect();
            }
        }
        // From here on it is a page as any other, with the same checks.
        let list = |v: Vec<Json>| Json::List(v);
        let word = |s: &str| Json::Str(s.into());
        let numbers = |v: &Values| list(v.iter().map(|v| v.map_or(Json::Null, Json::Num)).collect());
        // Those of the table have none already, and none reaches the terminal.
        let title = self.title.as_ref().map(|t| t.replace(char::is_control, " ")).unwrap_or_else(|| self.y.join(", ") + &self.by.as_ref().map_or(String::new(), |b| format!(" by {b}")));
        let mut chart = vec![("title".to_string(), Json::Str(title))];
        let mut put = |k: &str, v: Json| chart.push((k.into(), v));
        put(
            "kind",
            word(match self.kind {
                Kind::Line => "line",
                Kind::Bars => "bars",
                _ => "rows",
            }),
        );
        if self.y.len() == 1 {
            put("unit", word(&self.y[0]));
        }
        if self.kind == Kind::Rows {
            let row = |(name, v): (&&str, &Option<f64>)| v.map(|v| Json::Map(vec![("name".into(), word(name)), ("value".into(), Json::Num(v))])).ok_or(format!("{name} has no number"));
            put("rows", list(places.iter().zip(&series[0].1).map(row).collect::<Result<_, _>>()?));
        } else {
            put("labels", list(labels.iter().map(|p| word(p)).collect()));
            put("spans", list(spans.iter().map(|p| word(p)).collect()));
            if by.is_none() && y.len() == 1 {
                put("values", numbers(&series[0].1));
            } else {
                put("series", list(series.iter().map(|(n, v)| Json::Map(vec![("name".into(), word(if n.is_empty() { "without a name" } else { n })), ("values".into(), numbers(v))])).collect()));
            }
            for (k, v) in [("from", self.from), ("to", self.to)] {
                if let Some(v) = v {
                    put(k, Json::Num(v));
                }
            }
            if self.stacked {
                put("stacked", Json::Bool(true));
            }
        }
        Page::from(&Json::Map(vec![("charts".into(), list(vec![Json::Map(chart)]))]))
    }
}

/// Places that are times: each step from the first to the last, with the place in the file that it has, or none.
struct Times {
    order: Vec<Option<usize>>,
    labels: Vec<String>,
    spans: Vec<String>,
}

/// More steps than this are no chart, and most often times that were not rounded.
const STEPS: i64 = 2000;
const DAY: i64 = 86_400;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// None if the places are no times. The step is the largest that meets all of them. An error can name its place.
fn times(places: &[&str]) -> Result<Option<Times>, (Option<usize>, String)> {
    let all: Vec<Option<i64>> = places.iter().map(|p| time(p)).collect();
    if let Some(i) = all.iter().position(|t| t.is_none()) {
        // A day with an hour after it that is written in another way, or a word among times, would turn them all to words.
        let near = |p: &str| p.get(..10).is_some_and(|d| time(d).is_some()) && matches!(p.as_bytes()[10..], [b'T' | b' ', b'0'..=b'9', b'0'..=b'9', b':', ..]);
        if let Some(i) = places.iter().position(|p| time(p).is_none() && near(p)) {
            return Err((Some(i), format!("\"{}\" is a time in a form that is not known. Write it as 2026-12-31T10:00", places[i])));
        }
        if all.iter().flatten().count() * 2 > all.len() {
            return Err((Some(i), format!("\"{}\" is no time, and most of the others are", places[i])));
        }
        return Ok(None);
    }
    let at: Vec<i64> = all.into_iter().flatten().collect();
    // Months have no even length, so what falls on the same day of each is counted in months. Where a month is too short for it,
    // that is its last day.
    let month = |t: i64| {
        let (y, m, d) = date(t.div_euclid(DAY));
        (y * 12 + m - 1, d)
    };
    let the = at.iter().map(|t| month(*t).1).max().unwrap_or(1);
    let day_in = |v: i64| {
        let first = |v: i64| days(v.div_euclid(12), v.rem_euclid(12) + 1, 1);
        first(v) + the.min(first(v + 1) - first(v)) - 1
    };
    let monthly = at.iter().all(|t| day_in(month(*t).0) * DAY == *t) && at.len() > 1;
    let n: Vec<i64> = at.iter().map(|t| if monthly { month(*t).0 } else { *t }).collect();
    let (low, high) = n.iter().fold((n[0], n[0]), |(a, b), v| (a.min(*v), b.max(*v)));
    let step = n.iter().fold(0, |mut a, v| {
        let mut b = v - low;
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    if at.len() > 1 && step == 0 {
        return Err((Some(1), format!("{} is there in two ways", places[1])));
    }
    let steps = if step == 0 { 1 } else { (high - low) / step + 1 };
    if steps > STEPS {
        return Err((None, format!("these times have no even step, and would give {steps} places. Round them first, to the hour or the day")));
    }
    let mut order = vec![None; steps as usize];
    for (i, v) in n.iter().enumerate() {
        let to = &mut order[if step == 0 { 0 } else { (v - low) / step } as usize];
        if to.replace(i).is_some() {
            return Err((Some(i), format!("{} is there in two ways", places[i])));
        }
    }
    let whole = at.iter().all(|t| t % DAY == 0);
    // Over a year, a day and a month come again.
    let ends = [low, high].map(|v| if monthly { day_in(v) } else { v.div_euclid(DAY) });
    let long = ends[1] - ends[0] >= 365 || monthly && high - low >= 12;
    let (mut labels, mut spans) = (Vec::new(), Vec::new());
    for k in 0..steps {
        let v = low + k * step;
        let t = if monthly { day_in(v) * DAY } else { v };
        let ((y, m, d), s) = (date(t.div_euclid(DAY)), t.rem_euclid(DAY));
        let name = MONTHS[m as usize - 1];
        let clock = format!("{:02}:{:02}", s / 3600, s / 60 % 60) + &if s % 60 > 0 { format!(":{:02}", s % 60) } else { String::new() };
        labels.push(match (monthly && the == 1, whole || s == 0) {
            (true, _) if m == 1 || k == 0 || long => format!("{name} {y}"),
            (true, _) => name.into(),
            (_, true) if long => format!("{d} {name} {y}"),
            (_, true) => format!("{d} {name}"),
            _ => clock.clone(),
        });
        spans.push(if whole { format!("{d} {name} {y}") } else { format!("{d} {name} {y}, {clock}") });
    }
    Ok(Some(Times { order, labels, spans }))
}

/// 2026-12, 2026-12-31, or that with a time as in 2026-12-31T10:00 or 2026-12-31 10:00:30Z, in seconds since 1970.
fn time(s: &str) -> Option<i64> {
    let (day, clock) = match s.trim_end_matches('Z').split_once(['T', ' ']) {
        Some((d, c)) => (d, c),
        None => (s, "00:00"),
    };
    let numbers = |s: &str, between: char, long: &[usize]| -> Option<Vec<i64>> {
        let parts: Vec<&str> = s.split(between).collect();
        let fits = parts.len() <= long.len() && parts.iter().zip(long).all(|(p, n)| p.len() == *n && p.bytes().all(|b| b.is_ascii_digit()));
        if fits { parts.iter().map(|p| p.parse().ok()).collect() } else { None }
    };
    let (y, m, d) = match numbers(day, '-', &[4, 2, 2])?[..] {
        [y, m] => (y, m, 1),
        [y, m, d] => (y, m, d),
        _ => return None,
    };
    let (h, min, sec) = match numbers(clock, ':', &[2, 2, 2])?[..] {
        [h, min] => (h, min, 0),
        [h, min, sec] => (h, min, sec),
        _ => return None,
    };
    let n = days(y, m, d);
    // The 31st of April is no day.
    (date(n) == (y, m, d) && h < 24 && min < 60 && sec < 60).then_some(n * DAY + h * 3600 + min * 60 + sec)
}

/// Days since 1970, and back. The year begins in March here, so that the day of the leap year is its last.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m < 3 { y - 1 } else { y };
    y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}

fn date(n: i64) -> (i64, i64, i64) {
    let n = n + 719_468;
    // 400 years always have as many days. In them: the days, the years, and the day of the year.
    let (era, e) = (n.div_euclid(146_097), n.rem_euclid(146_097));
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let of = e - (365 * y + y / 4 - y / 100);
    let m = (5 * of + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    (era * 400 + y + (month < 3) as i64, month, of - (153 * m + 2) / 5 + 1)
}

/// The names of the columns.
pub fn columns(text: &str) -> Result<Vec<String>, String> {
    cells(text).map(|c| c.0)
}

/// A number, or nothing where the cell says that there is none. None if it is neither.
fn value(s: &str) -> Option<Option<f64>> {
    match s.to_ascii_lowercase().as_str() {
        "" | "null" | "none" | "na" | "n/a" | "nan" => Some(None),
        s => s.parse::<f64>().ok().filter(|v| v.is_finite()).map(Some),
    }
}

type Lines = Vec<(usize, Vec<String>)>;

/// The names in the first line, and each line after it with its number in the file. Commas, tabs or semicolons are between them,
/// whichever the first line has the most of. An empty line is passed over.
fn cells(text: &str) -> Result<(Vec<String>, Lines), String> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let between = [',', '\t', ';'].into_iter().rev().max_by_key(|b| first.matches(*b).count()).unwrap_or(',');
    let mut all: Lines = Vec::new();
    let (mut line, mut from, mut row, mut cell, mut quoted, mut was) = (1, 1, Vec::new(), String::new(), false, false);
    let mut letters = text.chars().peekable();
    loop {
        let c = letters.next();
        line += (c == Some('\n')) as usize;
        match c {
            None if quoted => return Err(format!("line {from}: a \" has no end")),
            Some('"') if quoted && letters.peek() == Some(&'"') => cell.push(letters.next().unwrap_or('"')),
            Some('"') if quoted => quoted = false,
            Some(c) if quoted => cell.push(c),
            Some('"') if cell.trim().is_empty() && !was => {
                cell.clear();
                (quoted, was) = (true, true);
            }
            Some(c) if c != between && c != '\n' => cell.push(c),
            // The end of a cell, and of the line with it unless something follows. No control character reaches the terminal.
            end => {
                row.push(cell.trim().replace(char::is_control, " "));
                (cell, was) = (String::new(), false);
                if end != Some(between) {
                    let done = std::mem::take(&mut row);
                    if done.len() > 1 || !done[0].is_empty() {
                        all.push((from, done));
                    }
                    from = line;
                }
                if end.is_none() {
                    break;
                }
            }
        }
    }
    if all.is_empty() {
        return Err("the table is empty".into());
    }
    let head = all.remove(0).1;
    if let Some((line, l)) = all.iter().find(|(_, l)| l.len() != head.len()) {
        return Err(format!("line {line} has {} cells and the first has {}", l.len(), head.len()));
    }
    Ok((head, all))
}
