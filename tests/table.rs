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
