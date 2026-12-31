// The program itself, as another one calls it.
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn charts(args: &[&str], page: &str) -> Output {
    let mut p = Command::new(env!("CARGO_BIN_EXE_charts")).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    p.stdin.take().unwrap().write_all(page.as_bytes()).ok();
    p.wait_with_output().unwrap()
}

const DAY: &str = include_str!("../examples/day.json");

#[cfg(target_os = "macos")]
#[test]
fn a_picture_and_its_marks() {
    let to = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("day.png");
    let o = charts(&["--png", to.to_str().unwrap(), "--size", "1040x1551"], DAY);
    assert!(o.status.success());
    let png = std::fs::read(&to).unwrap();
    assert_eq!(&png[..4], b"\x89PNG");
    assert_eq!((&png[16..20], &png[20..24]), (&1040u32.to_be_bytes()[..], &1551u32.to_be_bytes()[..]));
    let marks = String::from_utf8(o.stdout).unwrap();
    // The cards are where the library puts them, in tenths of a pixel.
    let d = charts::shapes::draw(&charts::Page::read(DAY).unwrap(), 1040.0, 1551.0, &|s, size, _| s.chars().count() as f64 * size * 0.56);
    let (card, tenth) = (d.cards[0].as_ref().unwrap(), |v: f64| (v * 10.0).round() / 10.0);
    assert!(marks.contains(&format!("\"charts\":[{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}", tenth(card.x), tenth(card.y), tenth(card.w), tenth(card.h))), "{card:?}");
    assert!(charts::json::parse(&marks).is_ok());
    assert!(marks.contains(r#""label":"15:00 to 16:00","values":[{"name":"commits","value":96},{"name":"of them fixes","value":16},{"name":"target 60","value":60},{"name":"the day before","value":58}]"#));
}

// By the graphics protocol of kitty: a PNG is f=100, and only the last piece has m=0.
#[cfg(target_os = "macos")]
#[test]
fn a_terminal_gets_the_whole_picture() {
    let s = String::from_utf8(charts(&["--picture", "--size", "65x47"], DAY).stdout).unwrap();
    let pieces: Vec<&str> = s.split("\x1b_G").skip(1).map(|p| p.split('\x1b').next().unwrap()).collect();
    let (last, before) = pieces.split_last().unwrap();
    assert!(before.iter().all(|p| p.contains("m=1;")) && last.contains("m=0;"));
    // The head of a PNG of 1040 by 1551 pixels, in base64.
    let (keys, data) = before[0].split_once(';').unwrap();
    assert!(keys.contains("f=100,") && data.starts_with("iVBORw0KGgoAAAANSUhEUgAABBAAAAYP"), "{keys} {}", &data[..40]);
}

#[cfg(target_os = "macos")]
#[test]
fn wrong_input_gives_one_line_and_no_picture() {
    let to = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("none.png");
    // One that a run before this left, when it was red.
    std::fs::remove_file(&to).ok();
    for page in ["", "{\"charts\":[{\"kind\":\"bars\"}]}"] {
        let o = charts(&["--png", to.to_str().unwrap()], page);
        assert!(!o.status.success() && o.stdout.is_empty() && !to.exists());
        assert_eq!(String::from_utf8(o.stderr).unwrap().lines().count(), 1);
    }
    // Too small in one of the two is too small.
    for size in ["100x1551", "1040x50"] {
        let o = charts(&["--png", to.to_str().unwrap(), "--size", size], DAY);
        assert!(!o.status.success() && o.stdout.is_empty() && !to.exists(), "{size}");
        assert_eq!(String::from_utf8(o.stderr).unwrap().lines().count(), 1);
    }
    // A file that is not there, a table without a word on what to draw, and an option that is not there.
    let times = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/times.csv");
    for (words, says) in [
        (&["none.json"][..], "charts: none.json: No such file or directory (os error 2)\n".to_string()),
        (&[times], format!("charts: say what to draw, as in charts {times} --line X Y. Its columns are day, service, ms\n")),
        (&[times, "--line", "day"], "charts: --line needs two columns, as in charts times.csv --line day ms\n".into()),
        (&[times, "--by", "service"], "charts: --by, --stacked, --title, --from and --to go with --line, --bars or --rows\n".into()),
        (&["--line", "day", "ms", times], format!("charts: {times} is a file, and has to come first: charts {times} --line X Y\n")),
        (&["a.json", "b.json"], "charts: one file at a time, and \"b.json\" is the second\n".into()),
        (&["--live"], "charts: --live needs a file, which it follows\n".into()),
        (&["--pgn"], "charts: \"--pgn\" is unknown, see charts --help\n".into()),
    ] {
        let o = charts(words, DAY);
        assert!(!o.status.success() && o.stdout.is_empty(), "{words:?}");
        assert_eq!(String::from_utf8(o.stderr).unwrap(), says);
    }
}

#[test]
fn a_pipe_gets_plain_letters() {
    let o = charts(&["--letters", "--size", "65x47"], DAY);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("735 of 800") && !s.contains('\x1b'));
}

#[test]
fn a_file_is_named_or_comes_on_standard_input() {
    let there = |f: &str| format!("{}/examples/{f}", env!("CARGO_MANIFEST_DIR"));
    let same = |named: &[&str], piped: &[&str], text: &str| {
        let (a, b) = (charts(named, ""), charts(piped, text));
        assert!(a.status.success() && a.stdout == b.stdout, "{}", String::from_utf8_lossy(&a.stderr));
        String::from_utf8(a.stdout).unwrap()
    };
    same(&[&there("day.json"), "--letters"], &["--letters"], DAY);
    // The line of the README. A chart alone is 16 rows high, and its words may stand before the file.
    let words = ["--line", "day", "ms", "--by", "service", "--title", "Response time, ms"];
    let named: Vec<&str> = words.into_iter().collect();
    let s = same(&[&[there("times.csv").as_str()], &named[..]].concat(), &named, include_str!("../examples/times.csv"));
    assert!(s.starts_with("Response time, ms\n") && s.lines().count() == 16 && !s.contains('\x1b'), "{s}");
    assert!(["search 396", "checkout 329", "login 120"].iter().all(|n| s.lines().any(|l| l.ends_with(n))), "{s}");
}

#[cfg(target_os = "macos")]
#[test]
fn a_chart_of_rows_takes_the_size_that_it_needs() {
    let to = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rows.png");
    let rows: String = (0..10).map(|i| format!("r{i},{}\n", i + 1)).collect();
    let marks = String::from_utf8(charts(&["--rows", "name", "size", "--png", to.to_str().unwrap()], &format!("name,size\n{rows}")).stdout).unwrap();
    assert_eq!(marks.matches("\"index\":").count(), 10);
}
