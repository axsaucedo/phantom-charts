// What a page promises, checked on the shapes and the letters. The examples are made up.
use charts::shapes::{Drawing, Shape, Step, draw};
use charts::{Kind, Page, letters};

const DAY: &str = include_str!("../examples/day.json");
const MONTH: &str = include_str!("../examples/month.json");

/// Letters about as wide as the Mac's.
fn wide(s: &str, size: f64, _: bool) -> f64 {
    s.chars().count() as f64 * size * 0.56
}

fn drawn(text: &str, cols: usize, rows: usize) -> (Page, Drawing) {
    let p = Page::read(text).unwrap();
    let d = draw(&p, cols as f64 * 16.0, rows as f64 * 33.0, &wide);
    (p, d)
}

fn one(chart: &str) -> String {
    format!("{{\"charts\":[{chart}]}}")
}

#[test]
fn marks_stand_where_their_numbers_say() {
    // The numbers at the side go up in even steps to near the highest, and are not too many.
    for most in [0.7, 7.0, 60.0, 96.0, 800.0, 12345.0] {
        for at_most in [3, 5] {
            let t = charts::ticks(most, at_most);
            assert!(t[0] == 0.0 && t.len() - 1 <= at_most && t[t.len() - 1] <= most && t[t.len() - 1] * 2.0 >= most, "{most}: {t:?}");
        }
    }
    for text in [DAY, MONTH] {
        for (cols, rows) in [(65, 47), (147, 47), (80, 60)] {
            let (p, d) = drawn(text, cols, rows);
            for (i, c) in p.charts.iter().enumerate() {
                let marks: Vec<_> = d.areas.iter().filter(|a| a.chart == i).collect();
                match c.kind {
                    Kind::Bars => {
                        // Every bar is as high as its number, by one measure for all.
                        let most = marks.iter().find(|a| Some(a.index) == c.highest()).unwrap().mark.h / c.values[c.highest().unwrap()].unwrap();
                        for a in &marks {
                            assert!((a.mark.h - c.values[a.index].unwrap_or(0.0) * most).abs() < 0.01, "bar {} of {}", a.index, c.title);
                        }
                    }
                    Kind::Line => {
                        let ground = marks[0].at.y + marks[0].at.h - 42.0;
                        let k = (0..c.values.len()).find(|k| c.values[*k].is_some_and(|v| v > 0.0)).unwrap();
                        let by = (ground - marks[k].mark.y) / c.values[k].unwrap();
                        for a in &marks {
                            assert!((ground - a.mark.y - c.values[a.index].unwrap_or(0.0) * by).abs() < 0.01, "point {}", a.index);
                        }
                    }
                    Kind::Rows => {
                        let by = marks[0].mark.w / c.rows[0].value;
                        assert!(marks.iter().all(|a| c.rows[a.index].value == 0.0 || (a.mark.w - (c.rows[a.index].value * by).max(3.0)).abs() < 0.01));
                    }
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn nothing_leaves_its_card() {
    for text in [DAY, MONTH] {
        for cols in 40..=169 {
            for rows in [20, 47, 51] {
                let (_, d) = drawn(text, cols, rows);
                let (w, h) = (cols as f64 * 16.0, rows as f64 * 33.0);
                let cards: Vec<_> = d.cards.iter().flatten().collect();
                assert!(!cards.is_empty());
                for c in &cards {
                    assert!(c.x >= 0.0 && c.y >= 0.0 && c.x + c.w <= w && c.y + c.h <= h, "a card leaves {cols}x{rows}");
                }
                let inside = |x: f64, y: f64| y < 50.0 || cards.iter().any(|c| x >= c.x - 0.1 && x <= c.x + c.w + 0.1 && y >= c.y - 0.1 && y <= c.y + c.h + 0.1);
                for s in &d.shapes {
                    let at = match s {
                        Shape::Box { at, .. } => vec![(at.x, at.y), (at.x + at.w, at.y + at.h)],
                        Shape::Dot { x, y, .. } => vec![(*x, *y)],
                        Shape::Path { steps, .. } => steps.iter().map(|s| match *s { Step::Move(x, y) | Step::Line(x, y) | Step::Curve([_, _, _, _, x, y]) => (x, y) }).collect(),
                        Shape::Text { text, x, y, size, bold, align, .. } => {
                            let long = wide(text, *size, *bold);
                            let x = match align { charts::shapes::Align::Left => *x, charts::shapes::Align::Centre => x - long / 2.0, charts::shapes::Align::Right => x - long };
                            vec![(x, *y), (x + long, y + size)]
                        }
                    };
                    for (x, y) in at {
                        assert!(x.is_finite() && y.is_finite() && inside(x, y), "{s:?} leaves its card at {cols}x{rows}");
                    }
                }
            }
        }
    }
}

#[test]
fn not_counted_is_not_zero() {
    let (p, d) = drawn(&one(r#"{"kind":"bars","values":[null,0,5,3,null],"now":3}"#), 65, 15);
    let grey = d.shapes.iter().filter(|s| matches!(s, Shape::Dot { colour, .. } if *colour == charts::GREY)).count();
    assert_eq!(grey, 1, "a dot where nothing was counted, none for what lies ahead");
    let bars = d.shapes.iter().filter(|s| matches!(s, Shape::Box { foot: true, .. })).count();
    assert_eq!(bars, 2);
    assert_eq!(d.areas.len(), 4, "nothing to point at ahead");
    assert_eq!(p.charts[0].says(0)[0].1, None);
    assert_eq!(p.charts[0].says(1)[0].1, Some(0.0));
    // A gap splits a line in two.
    let (_, d) = drawn(&one(r#"{"kind":"line","values":[1,2,null,3,4]}"#), 65, 15);
    let lines = d.shapes.iter().filter(|s| matches!(s, Shape::Path { glow, .. } if *glow > 0.0)).count();
    assert_eq!(lines, 2);
}

#[test]
fn the_target_steps_and_has_gaps() {
    let (_, d) = drawn(&one(r#"{"kind":"bars","values":[1,1,1,1,1],"target":[2,2,null,3,4]}"#), 65, 15);
    let steps = d.shapes.iter().find_map(|s| match s { Shape::Path { steps, edge: Some(e), .. } if e.dash.0 > 0.0 => Some(steps), _ => None }).unwrap();
    assert_eq!(steps.iter().filter(|s| matches!(s, Step::Move(..))).count(), 2);
    let words = d.shapes.iter().filter(|s| matches!(s, Shape::Text { text, .. } if text == "target")).count();
    assert_eq!(words, 1);
}

#[test]
fn letters_say_the_same() {
    for text in [DAY, MONTH] {
        let p = Page::read(text).unwrap();
        for cols in 40..=169 {
            let g = letters::draw(&p, cols, 60).plain();
            assert!(g.lines().all(|l| l.chars().count() <= cols));
            for c in &p.charts {
                assert!(g.contains(&c.title) && g.contains(&c.value), "{} at {cols}", c.title);
                if c.kind == Kind::Bars {
                    let most = charts::number(c.values[c.highest().unwrap()].unwrap());
                    assert!(g.contains(&most), "the highest, {most}, at {cols}:\n{g}");
                }
                for r in c.rows.iter().filter(|r| r.name.len() < 12) {
                    let l = g.lines().find(|l| l.starts_with(&r.name)).unwrap();
                    assert!(l.contains(&charts::number(r.value)), "{l}");
                }
            }
        }
    }
}

#[test]
fn nothing_and_zero_are_drawn_too() {
    for values in ["[0,0,0]", "[null,null]", "[7]", "[0.001,0.002]", "[900000000000,1]", "[5e-324]"] {
        for kind in ["bars", "line"] {
            let t = one(&format!("{{\"kind\":\"{kind}\",\"values\":{values}}}"));
            let (p, d) = drawn(&t, 40, 12);
            assert!(!d.shapes.is_empty() && d.areas.iter().all(|a| a.mark.y.is_finite()), "{kind} {values}");
            letters::draw(&p, 40, 12).coloured();
            letters::draw(&p, 10, 3).coloured();
        }
    }
    drawn(&one(r#"{"kind":"rows","rows":[]}"#), 40, 12);
}

// json.dumps of Python writes every letter beyond ASCII like this.
#[test]
fn letters_by_their_number_are_read() {
    let p = Page::read(&one(r#"{"kind":"bars","title":"Caf\u00e9 \ud83d\udc7b","values":[1]}"#)).unwrap();
    assert_eq!(p.charts[0].title, "Café 👻");
}

#[test]
fn wrong_input_is_named_in_one_line() {
    for (text, says) in [
        ("", "line 1"),
        ("{\"charts\":[", "line 1"),
        ("{\n\"charts\":[\n", "line 3"),
        (&one(r#"{"kind":"rows","rows":[{"name":"a","value":1,"earler":2}]}"#), "\"earler\" is unknown"),
        ("[]", "the page is not an object"),
        ("{\"charts\":[]}", "no charts"),
        (&one(r#"{"kind":"pie"}"#), "chart 1: kind is \"pie\""),
        (&one(r#"{"kind":"bars"}"#), "no values"),
        (&one(r#"{"kind":"bars","values":[1,2],"labels":["a"]}"#), "labels has 1 and values has 2"),
        (&one(r#"{"kind":"bars","values":[1,-2]}"#), "values has something"),
        (&one(r#"{"kind":"bars","values":[1],"tarket":3}"#), "\"tarket\" is unknown"),
        (&one(r#"{"kind":"bars","values":[1],"now":1}"#), "now is the place"),
        (&one(r#"{"kind":"bars","values":[1],"rest":[[0,9]]}"#), "rest is a list"),
        (&one(r#"{"kind":"line","values":[1],"colour":"blau"}"#), "\"blau\""),
    ] {
        let e = Page::read(text).unwrap_err();
        assert!(e.contains(says) && !e.contains('\n'), "{text}: {e}");
    }
}

#[test]
fn a_text_steers_no_terminal() {
    let odd = r"a\u001b]0;b\u0007c\u009bd";
    let p = Page::read(&format!("{{\"title\":\"{odd}\",\"charts\":[{{\"kind\":\"bars\",\"title\":\"{odd}\",\"values\":[1],\"labels\":[\"{odd}\"]}}]}}")).unwrap();
    let g = letters::draw(&p, 65, 47).plain();
    assert!(g.contains("a ]0;b c d") && !g.contains(|c: char| c.is_control() && c != '\n'), "{g:?}");
    let e = Page::read(&format!("{{\"{odd}\":1}}")).unwrap_err();
    assert!(!e.contains(char::is_control), "{e:?}");
}

#[test]
fn a_long_text_is_not_measured_for_each_letter() {
    let p = Page::read(&format!("{{\"title\":\"{}\",\"charts\":[{{\"kind\":\"number\",\"title\":\"t\",\"value\":\"1\"}}]}}", "x".repeat(20_000))).unwrap();
    let letters = std::cell::Cell::new(0);
    let d = draw(&p, 1040.0, 1551.0, &|s: &str, size: f64, bold: bool| {
        letters.set(letters.get() + s.chars().count());
        wide(s, size, bold)
    });
    assert!(d.shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text.starts_with("xx") && text.ends_with('\u{2026}'))));
    assert!(letters.get() < 200_000, "{} letters are measured", letters.get());
}

#[test]
fn a_long_note_leaves_the_name_and_the_number() {
    let p = Page::read(&one(&format!("{{\"kind\":\"rows\",\"rows\":[{{\"name\":\"lamp\",\"value\":7,\"earlier\":6,\"note\":\"{}\"}}]}}", "x".repeat(200)))).unwrap();
    for cols in [40, 65, 147] {
        let g = letters::draw(&p, cols, 12).plain();
        let l = g.lines().find(|l| l.starts_with("lamp")).unwrap();
        assert!(l.contains('7') && l.contains('6') && l.ends_with("x\u{2026}"), "{cols}: {l}");
    }
    letters::draw(&p, 10, 3);
}
