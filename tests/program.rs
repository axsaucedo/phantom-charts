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
    // A page that is named and not given, as one tries it first, and an option that is not there.
    for (word, says) in [("page.json", "charts: a page comes on standard input: charts < page.json, or live: charts --live page.json\n"), ("--pgn", "charts: \"--pgn\" is unknown, see charts --help\n")] {
        let o = charts(&[word], DAY);
        assert!(!o.status.success() && o.stdout.is_empty(), "{word}");
        assert_eq!(String::from_utf8(o.stderr).unwrap(), says);
    }
}

#[test]
fn a_pipe_gets_plain_letters() {
    let o = charts(&["--letters", "--size", "65x47"], DAY);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("735 of 800") && !s.contains('\x1b'));
}
