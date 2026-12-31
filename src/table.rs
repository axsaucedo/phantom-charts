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
        let column = |name: &String| head.iter().position(|h| h == name).ok_or(format!("there is no column \"{name}\". There are {}", head.join(", ")));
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
        // From here on it is a page as any other, with the same checks.
        let list = |v: Vec<Json>| Json::List(v);
        let word = |s: &str| Json::Str(s.into());
        let numbers = |v: &Values| list(v.iter().map(|v| v.map_or(Json::Null, Json::Num)).collect());
        let title = self.title.clone().unwrap_or_else(|| self.y.join(", ") + &self.by.as_ref().map_or(String::new(), |b| format!(" by {b}")));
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
            put("labels", list(places.iter().map(|p| word(p)).collect()));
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
