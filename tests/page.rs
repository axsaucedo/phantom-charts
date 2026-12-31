// What a page promises, checked on the shapes and the letters. The examples are made up.
use charts::shapes::{Drawing, Fill, Rect, Shape, Step, draw};
use charts::{Kind, Page, letters};

const DAY: &str = include_str!("../examples/day.json");
const MONTH: &str = include_str!("../examples/month.json");
const WEEK: &str = include_str!("../examples/week.json");
const NAMED: &str = include_str!("../examples/named.json");
const BELOW: &str = include_str!("../examples/below.json");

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
    for text in [DAY, MONTH, WEEK, NAMED] {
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
    for text in [DAY, MONTH, WEEK, NAMED, BELOW] {
        for cols in 40..=169 {
            for rows in [20, 47, 51] {
                let (p, d) = drawn(text, cols, rows);
                let (w, h) = (cols as f64 * 16.0, rows as f64 * 33.0);
                let cards: Vec<_> = d.cards.iter().flatten().collect();
                assert!(!cards.is_empty());
                for c in &cards {
                    assert!(c.x >= 0.0 && c.y >= 0.0 && c.x + c.w <= w && c.y + c.h <= h, "a card leaves {cols}x{rows}");
                }
                for a in d.areas.iter().filter(|a| p.charts[a.chart].kind == Kind::Rows) {
                    let c = d.cards[a.chart].as_ref().unwrap();
                    assert!(a.at.x >= c.x && a.at.x + a.at.w <= c.x + c.w, "what lights up under the pointer leaves its card at {cols}x{rows}");
                }
                let inside = |x: f64, y: f64| y < 50.0 || cards.iter().any(|c| x >= c.x - 0.1 && x <= c.x + c.w + 0.1 && y >= c.y - 0.1 && y <= c.y + c.h + 0.1);
                for s in &d.shapes {
                    let at = match s {
                        Shape::Box { at, .. } => vec![(at.x, at.y), (at.x + at.w, at.y + at.h)],
                        Shape::Dot { x, y, .. } => vec![(*x, *y)],
                        Shape::Path { steps, .. } => steps
                            .iter()
                            .map(|s| match *s {
                                Step::Move(x, y) | Step::Line(x, y) | Step::Curve([_, _, _, _, x, y]) => (x, y),
                            })
                            .collect(),
                        Shape::Text { text, x, y, size, bold, align, .. } => {
                            let long = wide(text, *size, *bold);
                            let x = match align {
                                charts::shapes::Align::Left => *x,
                                charts::shapes::Align::Centre => x - long / 2.0,
                                charts::shapes::Align::Right => x - long,
                            };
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
    let steps = d
        .shapes
        .iter()
        .find_map(|s| match s {
            Shape::Path { steps, edge: Some(e), .. } if e.dash.0 > 0.0 => Some(steps),
            _ => None,
        })
        .unwrap();
    assert_eq!(steps.iter().filter(|s| matches!(s, Step::Move(..))).count(), 2);
    let words = d.shapes.iter().filter(|s| matches!(s, Shape::Text { text, .. } if text == "target")).count();
    assert_eq!(words, 1);
    // No stretch is long enough for the word, so it stands at the first one.
    let target: Vec<String> = (0..20).map(|k| if k < 10 { "null".into() } else { (k % 2 + 1).to_string() }).collect();
    let (_, d) = drawn(&one(&format!(r#"{{"kind":"bars","values":[{}],"target":[{}]}}"#, ["1"; 20].join(","), target.join(","))), 65, 15);
    let x = d.shapes.iter().find_map(|s| match s {
        Shape::Text { text, x, .. } if text == "target" => Some(*x),
        _ => None,
    });
    assert_eq!(x, Some(d.areas[10].at.x + 6.0));
}

/// The boxes of the bar at `k`, as they are painted: how high, and in which colour.
fn boxes(d: &Drawing, k: usize) -> Vec<(f64, charts::Colour)> {
    let at = d.areas.iter().find(|a| a.index == k).unwrap().at;
    let inside = |r: &Rect| r.x >= at.x && r.x + r.w <= at.x + at.w;
    d.shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Box { at, foot: true, fill: Fill::One(c), .. } if inside(at) => Some((at.h, *c)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_bar_has_a_second_part() {
    let (p, d) = drawn(&one(r#"{"kind":"bars","values":[1000,1000,null,0,1000,1000],"part":[500,1000,null,0,0,998],"part_name":"foot","second":[300,0,null,0,null,1],"second_name":"next"}"#), 65, 20);
    let (c, bar) = (&p.charts[0], |k: usize| boxes(&d, k));
    let high = d.areas[0].mark.h;
    let [rest, second, foot] = bar(0)[..] else { panic!("{:?}", bar(0)) };
    for (h, part) in [(rest.0, 1.0), (second.0, 0.8), (foot.0, 0.5)] {
        assert!((h - high * part).abs() < 0.01, "{h} is not {part} of {high}");
    }
    let bright = |c: charts::Colour| c[..3].iter().map(|v| *v as u32).sum::<u32>();
    assert_eq!(foot.1, c.colour);
    assert!(bright(foot.1) > bright(second.1) && bright(second.1) > bright(rest.1) && bright(rest.1) > bright(charts::GROUND));
    assert_eq!(bar(1), [(high, foot.1)], "all of it is the foot");
    assert!(bar(2).is_empty() && bar(3).is_empty(), "nothing on a day without a value, nor on one with 0");
    assert_eq!(bar(4), [(high, rest.1)], "neither foot nor second");
    // 1 in 1,000 is less than a pixel, and can be seen all the same.
    assert!(bar(5).len() == 3 && bar(5).windows(2).all(|b| b[0].0 - b[1].0 > 1.99), "{:?}", bar(5));
    let says = |k: usize| c.says(k)[1..].to_vec();
    assert_eq!(says(0), [("foot".to_string(), Some(500.0)), ("next".to_string(), Some(300.0))]);
    assert_eq!(says(2), [("foot".to_string(), None), ("next".to_string(), None)]);
    let over = charts::shapes::pointed(&p, &d, 0, 1040.0, 660.0, &wide);
    let dots: Vec<_> = over
        .iter()
        .filter_map(|s| match s {
            Shape::Dot { colour, .. } => Some(*colour),
            _ => None,
        })
        .collect();
    assert_eq!(dots, [c.colour, foot.1, second.1], "the words have the shades of the bar");
    // The bar that is not finished is paler, and its foot is still stronger than the second of the others.
    let (_, d) = drawn(&one(r#"{"kind":"bars","values":[9,9],"part":[3,3],"second":[3,3],"now":1}"#), 65, 20);
    let (done, now) = (boxes(&d, 0), boxes(&d, 1));
    assert!(done.iter().zip(&now).all(|(a, b)| bright(a.1) > bright(b.1)) && bright(now[2].1) > bright(done[1].1) && bright(now[1].1) > bright(done[0].1));
    // 0.1 and 0.2 are a little more than 0.3 for a computer.
    let (_, d) = drawn(&one(r#"{"kind":"bars","values":[0.3],"part":[0.1],"second":[0.2]}"#), 65, 20);
    assert_eq!(boxes(&d, 0).len(), 2, "and nothing is left over");
}

#[test]
fn the_number_over_the_bars_is_that_of_the_foot() {
    // The first bar is the highest, and the second has the highest foot.
    for (second, says, k) in [("", "900", 0), (r#","second":[400,100]"#, "700", 1)] {
        let (p, d) = drawn(&one(&format!(r#"{{"kind":"bars","values":[900,810],"part":[300,700]{second}}}"#)), 65, 20);
        let bold: Vec<_> = d
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Text { text, x, y, bold: true, .. } => Some((text.as_str(), *x, *y)),
                _ => None,
            })
            .collect();
        let m = d.areas[k].mark;
        assert_eq!(bold, [(says, m.x + m.w / 2.0, m.y - 27.0)]);
        let plain = letters::draw(&p, 65, 20).plain();
        assert!(plain.contains(says) && !plain.contains(if k == 0 { "700" } else { "900" }), "{plain}");
    }
}

#[test]
fn letters_show_the_second_part_without_colour() {
    let p = Page::read(&one(r#"{"kind":"bars","values":[16,16,null,1,15.5,16,3],"part":[8,0,null,0,8,15.8,0.3],"second":[4,0,null,1,7,0.1,0.9]}"#)).unwrap();
    let g = letters::draw(&p, 46, 30);
    // From the ground line up, in the middle of each bar.
    let bar = |k: usize| (1..=16).rev().map(|r| g.plain().lines().nth(r).unwrap().chars().nth(6 + 6 * k).unwrap_or(' ')).collect::<String>();
    assert_eq!(bar(0), "████████▒▒▒▒░░░░");
    assert_eq!(bar(1), "░".repeat(16));
    assert!(!bar(2).contains(['█', '▒', '░']), "{}", bar(2));
    assert!(bar(3).starts_with('▒') && !bar(3)[3..].contains(['█', '▒', '░']), "{}", bar(3));
    // The top stays as fine as an eighth where the cell under it says which part it is.
    assert_eq!(bar(4), "████████▒▒▒▒▒▒▒░");
    // A little on top doesn't make the foot lower, and a second that is larger than the foot isn't hidden by it.
    assert_eq!(bar(5), "█".repeat(16));
    assert!(bar(6).starts_with("▒░░"), "{}", bar(6));
    // Nor does a little on top make a bar as high as a larger one.
    let p = Page::read(&one(r#"{"kind":"bars","values":[16,14.1],"part":[16,14],"second":[0,0.04]}"#)).unwrap();
    let top = letters::draw(&p, 40, 30).rows[2][30];
    assert!(top.c == '▁' && top.ink == charts::mix(charts::GROUND, p.charts[0].colour, charts::SHADES[0]), "{top:?}");
}

#[test]
fn a_part_alone_is_painted_as_before() {
    let (p, d) = drawn(&one(r#"{"kind":"bars","values":[10],"part":[4]}"#), 65, 20);
    let (c, m) = (p.charts[0].colour, d.areas[0].mark);
    let ground = m.y + m.h;
    let seen: Vec<_> = d
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Box { at, fill, .. } if at.x == m.x => Some((at.y, at.h, *fill)),
            _ => None,
        })
        .collect();
    let foot = m.h * 0.4;
    let want = [(m.y, m.h, Fill::Down(charts::fade(c, 0.98), charts::fade(c, 0.78))), (ground - foot, foot, Fill::One(charts::mix(c, charts::GROUND, 0.6))), (ground - foot - 2.0, 2.0, Fill::One(charts::GROUND))];
    assert_eq!(seen.len(), 3);
    for (s, w) in seen.iter().zip(want) {
        assert!((s.0 - w.0).abs() < 0.01 && (s.1 - w.1).abs() < 0.01 && s.2 == w.2, "{s:?} is not {w:?}");
    }
    let plain = letters::draw(&p, 40, 30).plain();
    assert!(plain.contains('█') && !plain.contains(['▒', '░']));
}

#[test]
fn letters_say_the_same() {
    for text in [DAY, MONTH, WEEK, NAMED, BELOW] {
        let p = Page::read(text).unwrap();
        for cols in 40..=169 {
            let g = letters::draw(&p, cols, 60).plain();
            assert!(g.lines().all(|l| l.chars().count() <= cols));
            for c in &p.charts {
                assert!(g.contains(&c.title) && g.contains(&c.value), "{} at {cols}", c.title);
                if c.kind == Kind::Bars {
                    let most = charts::number(if c.second.is_empty() { &c.values } else { &c.part }[c.highest().unwrap()].unwrap());
                    assert!(g.contains(&most), "the highest, {most}, at {cols}:\n{g}");
                }
                if let Some((_, _, v)) = c.lowest().filter(|_| c.kind == Kind::Bars) {
                    assert!(g.contains(&charts::number(v)), "the lowest, {v}, at {cols}:\n{g}");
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
    for values in ["[0,0,0]", "[null,null]", "[7]", "[0.001,0.002]", "[900000000000,1]", "[5e-324]", "[-3,-1]", "[-1,0]", "[-0.001,900]", "[null,-7]"] {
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
        (&one(r#"{"kind":"bars","values":[1,"2"]}"#), "values has something"),
        (&one(r#"{"kind":"bars","values":[1],"part":[-2]}"#), "part has -2, and begins at 0"),
        (&one(r#"{"kind":"bars","values":[1,-2],"part":[1,0]}"#), "a bar of parts has no number under 0, and there is one at place 1"),
        (&one(r#"{"kind":"bars","stacked":true,"series":[{"name":"a","values":[-1]}]}"#), "a bar of parts has no number under 0"),
        (&one(r#"{"kind":"bars","values":[1],"tarket":3}"#), "\"tarket\" is unknown"),
        (&one(r#"{"kind":"bars","values":[1],"now":1}"#), "now is the place"),
        (&one(r#"{"kind":"bars","values":[1],"rest":[[0,9]]}"#), "rest is a list"),
        (&one(r#"{"kind":"line","values":[1],"colour":"blau"}"#), "\"blau\""),
        (&one(r#"{"kind":"bars","values":[9,9],"part":[4,6],"second":[5,4]}"#), "part and second are over the value at place 1"),
        (&one(r#"{"kind":"bars","values":[null],"part":[1],"second":[1]}"#), "part and second are over the value at place 0"),
        (&one(r#"{"kind":"bars","values":[9],"second":[null]}"#), "second stands on part, and there is no part"),
        (&one(r#"{"kind":"bars","values":[1],"from":0.5}"#), "a bar stands on 0"),
        (&one(r#"{"kind":"line","values":[1],"from":3,"to":2}"#), "from is 3 and to is 2"),
        (&one(r#"{"kind":"line","values":[0.8,0.95],"from":0.9}"#), "0.8 lies outside of from and to"),
        (&one(r#"{"kind":"line","series":[]}"#), "series is empty"),
        (&one(r#"{"kind":"line","series":[{"name":"a","values":[1]},{"name":"b","values":[1,2]}]}"#), "series 2: it has 2 values and the first has 1"),
        (&one(r#"{"kind":"line","series":[{"values":[1]}]}"#), "series 1: it needs a name and values"),
        (&one(r#"{"kind":"line","values":[1],"series":[{"name":"a","values":[1]}]}"#), "values and series do not go together"),
        (&one(r#"{"kind":"line","stacked":true,"series":[{"name":"a","values":[1]}]}"#), "stacked is for bars with series"),
        (&one(&format!(r#"{{"kind":"line","series":[{}]}}"#, [r#"{"name":"a","values":[1]}"#; 8].join(","))), "series has 8, and a chart shows 7 at most"),
        (&one(r#"{"kind":"bars","values":[9,9],"part":[4,null],"second":[5,4]}"#), "second stands on part, and there is no part at place 1"),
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
    // And beside the title of a chart it takes only what that leaves.
    let (_, d) = drawn(&one(&format!(r#"{{"kind":"bars","title":"lamps in the harbour","note":"{}","values":[1]}}"#, "x".repeat(200))), 65, 15);
    let ends = |first: char| {
        d.shapes.iter().find_map(|s| match s {
            Shape::Text { text, x, size, bold, align, .. } if text.starts_with(first) => Some(if *align == charts::shapes::Align::Right { x - wide(text, *size, *bold) } else { x + wide(text, *size, *bold) }),
            _ => None,
        })
    };
    assert!(ends('l').unwrap() < ends('x').unwrap(), "the note lies on the title");
}

// The left half of a cell is filled from below by the dots 7, 3, 2 and 1, and the right one by 8, 6, 5 and 4.
#[test]
fn under_a_line_each_dot_stands_on_another() {
    let p = Page::read(&one(r#"{"kind":"line","values":[0,1,2,3,5,8,13,21,34,21,13,8,5,3,2,1]}"#)).unwrap();
    let g = letters::draw(&p, 65, 20).plain();
    let cells: Vec<u32> = g.chars().map(|c| c as u32).filter(|c| (0x2801..0x2900).contains(c)).map(|c| c - 0x2800).collect();
    for (half, filled) in [(0x47, [0, 0x40, 0x44, 0x46, 0x47]), (0xb8, [0, 0x80, 0xa0, 0xb0, 0xb8])] {
        assert!(cells.iter().all(|c| filled.contains(&(c & half))), "{g}");
        assert!(filled[1..].iter().all(|f| cells.iter().any(|c| c & half == *f)), "each height is there");
    }
}

fn texts(d: &Drawing) -> Vec<(&str, f64, charts::Colour)> {
    d.shapes.iter().filter_map(|s| if let Shape::Text { text, y, colour, .. } = s { Some((text.as_str(), *y, *colour)) } else { None }).collect()
}

#[test]
fn several_lines_have_their_names_and_colours() {
    let (p, d) = drawn(&one(r#"{"kind":"line","unit":"ms","series":[{"name":"search","values":[10,20,40]},{"name":"checkout","values":[30,30,39]},{"name":"login","values":[5,null,null],"colour":"red"}]}"#), 65, 16);
    let c = &p.charts[0];
    assert_eq!(c.series.iter().map(|s| s.colour).collect::<Vec<_>>(), ["blue", "amber", "red"].map(|n| charts::colour(n).unwrap()));
    // Each point stands where its own number says, by one measure for all.
    let ground = d.areas[0].at.y + d.areas[0].at.h - 42.0;
    let by = (ground - d.areas[2].each[0].unwrap()) / 40.0;
    for a in &d.areas {
        for (s, y) in c.series.iter().zip(&a.each) {
            assert_eq!(s.values[a.index].is_some(), y.is_some());
            assert!(y.is_none_or(|y| (ground - y - s.values[a.index].unwrap() * by).abs() < 0.01));
        }
    }
    // The names stand at the right with their last number, and none on another, though two lines end close together.
    let names: Vec<_> = texts(&d).into_iter().filter(|t| ["search 40", "checkout 39", "login 5"].contains(&t.0)).collect();
    assert_eq!(names.iter().map(|t| t.2).collect::<Vec<_>>(), c.series.iter().map(|s| s.colour).collect::<Vec<_>>());
    assert!(names[1].1 - names[0].1 > 25.9 && names[2].1 > names[1].1, "{names:?}");
    // The box at the pointer names each, also the one that was not counted.
    let over = Drawing { shapes: charts::shapes::pointed(&p, &d, 1, 1040.0, 528.0, &wide), ..Default::default() };
    assert_eq!(texts(&over).iter().map(|t| t.0).collect::<Vec<_>>(), ["2", "search: 20 ms", "checkout: 30 ms", "login: not counted"]);
    let g = letters::draw(&p, 65, 16);
    let plain = g.plain();
    let row = |s: &str| plain.lines().position(|l| l.ends_with(s)).unwrap_or_else(|| panic!("{s}: {plain}"));
    assert!(row("search 40") < row("checkout 39") && row("checkout 39") < row("login 5"));
}

#[test]
fn several_bars_stand_side_by_side_or_on_each_other() {
    let page = |more: &str| one(&format!(r#"{{"kind":"bars"{more},"series":[{{"name":"a","values":[10,0,null]}},{{"name":"b","values":[30,20,null]}}]}}"#));
    let bars = |d: &Drawing| -> Vec<Rect> { d.shapes.iter().filter_map(|s| if let Shape::Box { at, foot: true, .. } = s { Some(*at) } else { None }).collect() };
    let (p, d) = drawn(&page(""), 65, 16);
    let b = bars(&d);
    assert_eq!(b.len(), 3);
    assert!((b[1].h / b[0].h - 3.0).abs() < 0.01 && b[0].x + b[0].w <= b[1].x, "{b:?}");
    let over = |d: &Drawing, n: &str| d.shapes.iter().find_map(|s| if let Shape::Text { text, x, bold: true, .. } = s { (text == n).then_some(*x) } else { None });
    assert!((over(&d, "30").unwrap() - b[1].x - b[1].w / 2.0).abs() < 1.1, "the number stands over the highest");
    assert_eq!(p.charts[0].says(0), [("a".to_string(), Some(10.0)), ("b".to_string(), Some(30.0))]);
    let plain = letters::draw(&p, 40, 12).plain();
    assert!(plain.contains("█ a") && plain.contains("▒ b") && plain.matches('▒').count() > 10 && plain.contains("30"), "{plain}");
    // On each other: the first at the foot, and the whole is as high as the sum.
    let (p, d) = drawn(&page(r#","stacked":true"#), 65, 16);
    let b = bars(&d);
    assert!((b[0].h / b[1].h - 4.0).abs() < 0.01 && b[0].x == b[1].x, "{b:?}");
    assert_eq!(p.charts[0].values, [Some(40.0), Some(20.0), None]);
    assert!(over(&d, "40").is_some());
    let plain = letters::draw(&p, 40, 12).plain();
    let column: String = plain.lines().filter_map(|l| l.chars().nth(6)).collect();
    assert!(column.contains("▒█"), "b stands on a: {plain}");
    // Without a column for each bar, letters show them as lines.
    let many = |n: usize| format!(r#"{{"name":"n{n}","values":[{}]}}"#, ["7"; 24].join(","));
    let p = Page::read(&one(&format!(r#"{{"kind":"bars","series":[{},{},{}]}}"#, many(1), many(2), many(3)))).unwrap();
    assert!(letters::draw(&p, 40, 12).plain().contains(|c: char| ('\u{2801}'..'\u{28ff}').contains(&c)));
}

#[test]
fn bars_go_down_from_zero() {
    let (p, d) = drawn(&one(r#"{"kind":"bars","values":[20,-10,0,-5]}"#), 65, 16);
    let m: Vec<Rect> = d.areas.iter().map(|a| a.mark).collect();
    let zero = m[0].y + m[0].h;
    assert!((m[1].y - zero).abs() < 0.01 && (m[1].h * 2.0 - m[0].h).abs() < 0.01 && (m[3].h * 4.0 - m[0].h).abs() < 0.01 && m[2].h == 0.0, "{m:?}");
    let t = texts(&d);
    let y = |n: &str| t.iter().filter(|t| t.0 == n).map(|t| t.1).fold(0.0, f64::max);
    assert!(y("-10") >= m[1].y + m[1].h, "the number of the lowest stands under it");
    // In letters the line of 0 lies between two rows: 20 is twice as long as -10.
    let g = letters::draw(&p, 40, 18).plain();
    let column = |k: usize| g.lines().filter(|l| l.chars().nth(5 + 9 * k) == Some('█')).count();
    assert!(column(0) == 2 * column(1) && column(0) > 6, "{g}");
    assert!(g.contains("-10") && g.contains("20"), "{g}");
    // A number under 0 keeps its sign, also a small one.
    assert_eq!(["-1,234", "-0.5", "0"].map(String::from), [-1234.0, -0.5, -0.01].map(charts::number));
    assert_eq!(charts::between(-12.0, 25.0, 4), [-10.0, 0.0, 10.0, 20.0]);
}

#[test]
fn rows_go_to_both_sides() {
    let (p, d) = drawn(&one(r#"{"kind":"rows","rows":[{"name":"up","value":30},{"name":"down","value":-10},{"name":"same","value":0}]}"#), 65, 8);
    let m: Vec<Rect> = d.areas.iter().map(|a| a.mark).collect();
    assert!((m[1].x + m[1].w - m[0].x).abs() < 0.01 && (m[0].w - 3.0 * m[1].w).abs() < 0.01 && m[2].w == 0.0, "{m:?}");
    let g = letters::draw(&p, 40, 8).plain();
    let bar = |k: usize| g.lines().nth(k).unwrap().char_indices().filter(|c| c.1 == '▆').map(|c| c.0).collect::<Vec<_>>();
    assert!(bar(1).len() > 2 * bar(2).len() && !bar(2).is_empty() && bar(3).is_empty(), "{g}");
}

#[test]
fn an_axis_begins_and_ends_where_it_is_told() {
    let (p, d) = drawn(&one(r#"{"kind":"line","values":[0.912,0.917,0.934],"from":0.9,"to":0.94}"#), 65, 16);
    let t = texts(&d);
    // The numbers at its side can be told apart, and stand where they say.
    let side: Vec<(f64, f64)> = t.iter().filter(|t| t.0.starts_with("0.9")).map(|t| (t.0.parse().unwrap(), t.1)).collect();
    assert_eq!(side.iter().map(|s| s.0).collect::<Vec<_>>(), [0.9, 0.91, 0.92, 0.93, 0.94]);
    let by = (side[0].1 - side[4].1) / 0.04;
    assert!((d.areas[0].mark.y - d.areas[2].mark.y - by * 0.022).abs() < 0.01);
    assert!(!d.shapes.iter().any(|s| matches!(s, Shape::Path { fill: Fill::Down(..) | Fill::One(_), .. })), "a fill from elsewhere than 0 would say how much");
    let (_, d) = drawn(&one(r#"{"kind":"line","values":[-20,-11],"to":-10}"#), 65, 16);
    assert!(!d.shapes.iter().any(|s| matches!(s, Shape::Path { fill: Fill::Down(..) | Fill::One(_), .. })), "nor one from -10");
    let g = letters::draw(&p, 65, 16).plain();
    assert!(g.contains("0.92") && !g.contains('⣿'), "{g}");
    let over = Drawing { shapes: charts::shapes::pointed(&p, &d, 0, 1040.0, 528.0, &wide), ..Default::default() };
    assert_eq!(texts(&over)[1].0, "0.912");
    // One that lies wholly under 0, and bars up to 100.
    let (p, d) = drawn(&one(r#"{"kind":"line","values":[-20,-11],"from":-30,"to":-10}"#), 65, 16);
    assert!(d.areas[1].mark.y < d.areas[0].mark.y && letters::draw(&p, 65, 16).plain().contains("-20"));
    let (_, d) = drawn(&one(r#"{"kind":"bars","values":[50],"to":100}"#), 65, 16);
    let (m, top) = (d.areas[0].mark, texts(&d).iter().find(|t| t.0 == "100").unwrap().1 + 13.0);
    assert!((m.y + m.h - top - 2.0 * m.h).abs() < 0.01);
}

#[test]
fn small_numbers_and_years_are_written_as_they_are() {
    for (v, most, says) in [(0.912, 3, "0.912"), (0.5, 3, "0.5"), (1234567.891, 2, "1,234,567.89"), (6.13, 1, "6.1"), (0.25, 1, "0.3"), (0.96, 1, "1"), (-0.0004, 4, "-0.0004"), (9e14, 12, "900,000,000,000,000")] {
        assert_eq!(charts::digits(v, most), says);
    }
    assert_eq!(charts::beside(&[0.0, 0.05, 0.1]), ["0", "0.05", "0.1"]);
    assert_eq!(charts::beside(&[1.2, 1.22, 1.24]), ["1.2", "1.22", "1.24"]);
    let p = Page::read(&one(r#"{"kind":"rows","rows":[{"name":"a","value":0.912},{"name":"b","value":0.917}]}"#)).unwrap();
    let g = letters::draw(&p, 40, 8).plain();
    assert!(g.contains("0.912") && g.contains("0.917"), "{g}");
    let p = Page::read(&one(r#"{"kind":"bars","values":[1,2],"labels":[2025,0.25]}"#)).unwrap();
    assert_eq!(p.charts[0].labels, ["2025", "0.25"]);
}

#[test]
fn a_stack_that_lacks_one_says_so() {
    let (p, d) = drawn(&one(r#"{"kind":"bars","stacked":true,"series":[{"name":"a","values":[3,4,null]},{"name":"b","values":[1,null,null]}]}"#), 65, 16);
    let dots: Vec<f64> = d.shapes.iter().filter_map(|s| if let Shape::Dot { x, colour, .. } = s { (*colour == charts::GREY).then_some(*x) } else { None }).collect();
    let middle = |k: usize| d.areas[k].mark.x + d.areas[k].mark.w / 2.0;
    assert_eq!(dots, [middle(1), middle(2)]);
    let p2 = Page::read(&one(r#"{"kind":"bars","stacked":true,"series":[{"name":"a","values":[8,4]},{"name":"b","values":[1,null]}]}"#)).unwrap();
    let column = |p: &Page, x: usize| letters::draw(p, 40, 14).rows.iter().map(|r| r[x].c).collect::<String>();
    // One, right over the top of the second bar, and none over the first.
    let over: Vec<usize> = (4..40).filter(|x| column(&p2, *x).contains('?')).collect();
    assert!(over.len() == 1 && over[0] > 20 && column(&p2, over[0]).contains("?▃█"), "{}", letters::draw(&p2, 40, 14).plain());
    // Where that stack is the highest, its number has the sign.
    assert!(letters::draw(&Page::read(&one(r#"{"kind":"bars","stacked":true,"series":[{"name":"a","values":[8,4]},{"name":"b","values":[null,1]}]}"#)).unwrap(), 40, 14).plain().contains("8?"));
    // Of two that are as high as each other, both have it.
    let two = Page::read(&one(r#"{"kind":"bars","stacked":true,"series":[{"name":"a","values":[8,8]},{"name":"b","values":[null,null]}]}"#)).unwrap();
    assert!((22..34).any(|x| column(&two, x).contains('?')), "{}", letters::draw(&two, 40, 14).plain());
    assert!(p.charts[0].lacks(1) && !p.charts[0].lacks(0) && !p.charts[0].lacks(2));
}

#[test]
fn a_year_of_bars_is_whole_in_letters() {
    // The highest is on the last day, where a cut would lose it.
    let days: Vec<String> = (0..365).map(|i| if i == 364 { "900".into() } else { "5".to_string() }).collect();
    let v = days.join(",");
    // With a second part too, the number is that of the line, and not of the foot.
    for chart in [
        format!(r#"{{"kind":"bars","values":[{v}]}}"#),
        format!(r#"{{"kind":"bars","values":[{v}],"part":[{p}],"second":[{p}]}}"#, p = ["2"; 365].join(",")),
        format!(r#"{{"kind":"bars","stacked":true,"series":[{{"name":"a","values":[{v}]}},{{"name":"b","values":[{v}]}}]}}"#),
    ] {
        let g = letters::draw(&Page::read(&one(&chart)).unwrap(), 65, 16).plain();
        let top = g.lines().skip(1).position(|l| l.contains(|c: char| ('\u{2801}'..='\u{28ff}').contains(&c)));
        assert!(top.is_some_and(|t| t < 9), "{g}");
        assert!(!chart.contains("stacked") && g.contains("900") || chart.contains("stacked") && !g.contains("1,800"), "{g}");
    }
}

#[test]
fn no_row_is_missing_at_the_usual_size() {
    for n in 1..=40 {
        let rows: Vec<String> = (0..n).map(|i| format!(r#"{{"name":"r{i}","value":{i}}}"#)).collect();
        for title in ["", r#""title":"All","#] {
            let text = format!(r#"{{{title}"charts":[{{"kind":"rows","title":"t","rows":[{}]}}]}}"#, rows.join(","));
            let (cols, high) = Page::read(&text).unwrap().usual(false, 60).unwrap();
            let (p, d) = drawn(&text, cols, high);
            assert_eq!(d.areas.len(), n, "of {n} rows, {title}");
            // Letters end with the last row.
            let (cols, high) = p.usual(true, 1000).unwrap();
            assert!(n < 2 || letters::draw(&p, cols, high).plain().lines().last().unwrap().starts_with(&format!("r{} ", n - 1)));
        }
    }
    let many = format!(r#"{{"charts":[{{"kind":"rows","rows":[{}]}}]}}"#, [r#"{"name":"a","value":1}"#; 1200].join(","));
    let p = Page::read(&many).unwrap();
    assert_eq!(p.usual(false, 606).unwrap_err(), "1200 rows, and the picture has room for 538. Keep the largest, or take --letters");
    assert_eq!(p.usual(true, 1000).unwrap_err(), "1200 rows, and letters have room for 999. Keep the largest");
}
