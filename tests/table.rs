// A CSV file and one line of words become a page. The numbers are made up.
use charts::{Kind, Page, table::Ask};

const TIMES: &str = include_str!("../examples/times.csv");

fn ask(kind: Kind, x: &str, y: &[&str]) -> Ask {
    Ask { kind, x: x.into(), y: y.iter().map(|y| y.to_string()).collect(), by: None, stacked: false, title: None, from: None, to: None }
}

fn wrong(a: &Ask, text: &str, says: &str) {
    let e = a.page(text).unwrap_err();
    assert!(e.contains(says) && !e.contains('\n'), "{e}");
}

#[test]
fn a_line_for_each_name() {
    let a = Ask { by: Some("service".into()), ..ask(Kind::Line, "day", &["ms"]) };
    let p = a.page(TIMES).unwrap();
    let c = &p.charts[0];
    assert_eq!((c.title.as_str(), c.unit.as_str(), c.labels.join(" ").as_str()), ("ms by service", "ms", "Mon Tue Wed Thu Fri Sat Sun"));
    assert_eq!(c.series.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["search", "checkout", "login"]);
    assert_eq!(c.series[0].values, [212.0, 218.0, 241.0, 305.0, 388.0, 402.0, 396.0].map(Some));
    // The same as a page that was written by hand.
    let by_hand = Page::read(include_str!("../examples/named.json")).unwrap();
    assert!(c.series.iter().zip(&by_hand.charts[0].series).all(|(a, b)| a.values == b.values));
}

#[test]
fn one_column_or_several() {
    let text = "day;a;b\n1;3;\n2;4;NA\n3;5;7\n";
    let c = ask(Kind::Bars, "day", &["a"]).page(text).unwrap().charts.remove(0);
    assert!(c.series.is_empty() && c.values == [3.0, 4.0, 5.0].map(Some) && c.title == "a");
    let c = Ask { stacked: true, title: Some("Both".into()), ..ask(Kind::Bars, "day", &["a", "b"]) }.page(text).unwrap().charts.remove(0);
    assert!(c.stacked && c.title == "Both" && c.values == [3.0, 4.0, 12.0].map(Some));
    assert_eq!(c.series[1].values, [None, None, Some(7.0)], "an empty cell was not counted");
    let c = Ask { from: Some(-2.0), to: Some(9.0), ..ask(Kind::Line, "day", &["a"]) }.page(text).unwrap().charts.remove(0);
    assert_eq!((c.low(), c.top()), (-2.0, 9.0));
    let c = ask(Kind::Rows, "day", &["a"]).page(text).unwrap().charts.remove(0);
    assert_eq!(c.rows.iter().map(|r| (r.name.as_str(), r.value)).collect::<Vec<_>>(), [("1", 3.0), ("2", 4.0), ("3", 5.0)]);
}

#[test]
fn a_place_that_one_name_lacks_is_a_gap() {
    let a = Ask { by: Some("who".into()), ..ask(Kind::Line, "day", &["n"]) };
    let c = a.page("day,who,n\nMon,a,1\nTue,b,2\nWed,a,3\nWed,b,4\n").unwrap().charts.remove(0);
    assert_eq!(c.series[0].values, [Some(1.0), None, Some(3.0)]);
    assert_eq!(c.series[1].values, [None, Some(2.0), Some(4.0)]);
}

#[test]
fn cells_are_read_as_other_programs_write_them() {
    // Quotes with a comma, a quote and a new line in them, a mark at the start, the line ends of Windows, and no end at the end.
    let text = "\u{feff}\"name\",\"size, kB\"\r\n\"a, \"\"b\"\"\nc\", 1.5e1\r\n\r\nd\u{1b}[2J,2";
    let c = ask(Kind::Rows, "name", &["size, kB"]).page(text).unwrap().charts.remove(0);
    assert_eq!(c.rows.iter().map(|r| (r.name.as_str(), r.value)).collect::<Vec<_>>(), [("a, \"b\" c", 15.0), ("d [2J", 2.0)]);
    // Tabs, and a comma in a name.
    let c = ask(Kind::Bars, "a,b", &["n"]).page("a,b\tx\tn\nk\t\t3\n").unwrap().charts.remove(0);
    assert_eq!(c.values, [Some(3.0)]);
}

#[test]
fn a_wrong_table_is_named_with_its_line() {
    let a = ask(Kind::Line, "day", &["ms"]);
    wrong(&a, "", "the table is empty");
    wrong(&a, "day,ms\n", "no lines under its names");
    wrong(&a, TIMES, "Mon is there for the second time");
    wrong(&ask(Kind::Line, "Day", &["ms"]), TIMES, "there is no column \"Day\". There are day, service, ms");
    wrong(&a, "day,ms\nMon,1\nTue,12%\n", "line 3: ms is \"12%\" and not a number");
    wrong(&a, "day,ms\n\"Mon\n\",1\nTue\n", "line 4 has 1 cells and the first has 2");
    wrong(&a, "day,ms\n\"Mon,1\n", "line 2: a \" has no end");
    let by = Ask { by: Some("service".into()), ..a.clone() };
    wrong(&by, &(TIMES.to_string() + "Sun,login,121\n"), "line 23: Sun with login is there for the second time");
    wrong(&Ask { y: vec!["ms".into(), "day".into()], ..by.clone() }, TIMES, "--by takes one column");
    wrong(&Ask { kind: Kind::Rows, ..by }, TIMES, "--rows takes");
    wrong(&Ask { stacked: true, ..a.clone() }, TIMES, "--stacked is for");
    wrong(&ask(Kind::Rows, "day", &["ms"]), "day,ms\nMon,\n", "Mon has no number");
    let many: String = (0..8).map(|i| format!("Mon,n{i},1\n")).collect();
    wrong(&Ask { by: Some("who".into()), ..a }, &format!("day,who,ms\n{many}"), "a chart shows 7 at most");
}

/// The labels, the names for the pointer, and the numbers of a line.
fn line(places: &[&str]) -> (String, Vec<String>, charts::Values) {
    let text: String = places.iter().enumerate().map(|(i, p)| format!("{p},{i}\n")).collect();
    let c = ask(Kind::Line, "t", &["n"]).page(&format!("t,n\n{text}")).unwrap().charts.remove(0);
    (c.labels.join("|"), c.spans, c.values)
}

#[test]
fn a_day_that_is_not_there_is_a_gap() {
    // Over the end of a year with a leap day after it, and in no order.
    let (labels, spans, values) = line(&["2027-12-31", "2027-12-30", "2028-01-02"]);
    assert_eq!((labels.as_str(), values), ("30 Dec|31 Dec|1 Jan|2 Jan", vec![Some(1.0), Some(0.0), None, Some(2.0)]));
    assert_eq!(spans[2], "1 Jan 2028");
    assert_eq!(line(&["2028-02-28", "2028-03-01", "2028-03-02"]).0, "28 Feb|29 Feb|1 Mar|2 Mar");
    assert_eq!(line(&["1969-12-31", "1970-01-01"]).0, "31 Dec|1 Jan");
    // Weeks have a place each and not seven.
    assert_eq!(line(&["2026-12-07", "2026-12-14", "2026-12-28"]).0, "7 Dec|14 Dec|21 Dec|28 Dec");
    // Months are not of one length.
    let (labels, _, values) = line(&["2026-11", "2026-12", "2027-01", "2027-03"]);
    assert_eq!((labels.as_str(), values[3]), ("Nov 2026|Dec|Jan 2027|Feb|Mar", None));
    assert_eq!(line(&["2026-01-15", "2026-02-15", "2026-03-15"]).0, "15 Jan|15 Feb|15 Mar");
    let (labels, spans, values) = line(&["2026-12-30T22:00", "2026-12-30T23:00:00Z", "2026-12-31 01:00"]);
    assert_eq!((labels.as_str(), values[2], spans[3].as_str()), ("22:00|23:00|31 Dec|01:00", None, "31 Dec 2026, 01:00"));
    assert_eq!(line(&["2026-12-30"]).0, "30 Dec");
}

#[test]
fn what_is_no_time_keeps_its_words() {
    assert_eq!(line(&["2026-04-31", "2026-04-02"]).0, "2026-04-31|2026-04-02", "April has 30 days");
    assert_eq!(line(&["2026-12-30", "today"]).0, "2026-12-30|today");
    // Numbers go up, so that no line goes back.
    let a = Ask { by: Some("who".into()), ..ask(Kind::Line, "step", &["n"]) };
    let c = a.page("step,who,n\n1,a,5\n10,a,6\n2,b,7\n").unwrap().charts.remove(0);
    assert_eq!((c.labels.join("|").as_str(), &c.series[1].values), ("1|2|10", &vec![None, Some(7.0), None]));
    let a = ask(Kind::Line, "t", &["n"]);
    wrong(&a, "t,n\n2026-12-30T10:00:01,1\n2026-12-31T11:07:13,2\n2026-12-31T11:07:14,3\n", "t: these times have no even step, and would give");
    wrong(&a, "t,n\n2026-12-30,1\n2026-12-30T00:00,2\n", "line 3: t: 2026-12-30T00:00 is there in two ways");
    // One word among times, or a form that is not known, is named, since it would turn all of them to words.
    wrong(&a, "t,n\n2026-12-30,1\n,2\n2026-12-31,3\n", "line 3: t: \"\" is no time, and most of the others are");
    wrong(&a, "t,n\n2026-12-30T10:00+01:00,1\n2026-12-30T11:00+01:00,2\n", "line 2: t: \"2026-12-30T10:00+01:00\" is a time in a form that is not known");
    assert_eq!(line(&["2026-12-28 to 31", "2027-01-04 to 7"]).0, "2026-12-28 to 31|2027-01-04 to 7");
}

#[test]
fn months_end_on_different_days() {
    let (labels, _, values) = line(&["2026-01-31", "2026-02-28", "2026-03-31", "2026-05-31"]);
    assert_eq!((labels.as_str(), values.len(), values[3]), ("31 Jan|28 Feb|31 Mar|30 Apr|31 May", 5, None));
    // The 30th of each month, without February.
    assert_eq!(line(&["2026-01-30", "2026-03-30", "2026-04-30"]).0, "30 Jan|28 Feb|30 Mar|30 Apr");
}

#[test]
fn over_a_year_a_label_has_its_year() {
    assert_eq!(line(&["2025-06-30", "2025-07-01", "2026-06-29"]).0.split('|').next(), Some("30 Jun"));
    let l = line(&["2025-06-30", "2025-07-01", "2026-06-30"]).0;
    assert!(l.starts_with("30 Jun 2025|") && l.ends_with("|30 Jun 2026"));
    let l = line(&["2025-06", "2025-07", "2026-06"]).0;
    assert!(l.starts_with("Jun 2025|Jul") && !l.contains("2026-"), "{l}");
    let l = line(&["2025-06", "2025-07", "2026-07"]).0;
    assert!(l.starts_with("Jun 2025|Jul 2025|") && l.ends_with("|Jul 2026"), "{l}");
}

#[test]
fn no_control_character_comes_with_the_words() {
    let a = Ask { title: Some("a\u{1b}]0;b\u{7}".into()), ..ask(Kind::Bars, "day", &["ms"]) };
    assert_eq!(a.page("day,ms\nMon,1\n").unwrap().charts[0].title, "a ]0;b ");
    wrong(&a, "day,ms,ms\nMon,1,2\n", "there are 2 columns \"ms\"");
}
