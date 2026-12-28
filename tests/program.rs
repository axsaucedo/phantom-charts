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
    assert!(charts::json::parse(&marks).is_ok());
    assert!(marks.contains(r#""label":"15:00 to 16:00","values":[{"name":"commits","value":96},{"name":"of them fixes","value":16},{"name":"target 60","value":60},{"name":"the day before","value":58}]"#));
}

#[cfg(target_os = "macos")]
#[test]
fn wrong_input_gives_one_line_and_no_picture() {
    let to = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("none.png");
    for page in ["", "{\"charts\":[{\"kind\":\"bars\"}]}"] {
        let o = charts(&["--png", to.to_str().unwrap()], page);
        assert!(!o.status.success() && o.stdout.is_empty() && !to.exists());
        assert_eq!(String::from_utf8(o.stderr).unwrap().lines().count(), 1);
    }
}

#[test]
fn a_pipe_gets_plain_letters() {
    let o = charts(&["--letters", "--size", "65x47"], DAY);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("735 of 800") && !s.contains('\x1b'));
}
