use std::io::Write;
use std::process::{Command, Output, Stdio};

fn mat_with_env(args: &[&str], input: &str, envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mat"));
    cmd.args(args)
        .env_remove("NO_COLOR")
        .env_remove("MAT_THEME")
        .env_remove("COLORFGBG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in envs {
        cmd.env(key, value);
    }
    let mut child = cmd.spawn().expect("start mat");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write input");
    child.wait_with_output().expect("wait for mat")
}

fn mat(args: &[&str], input: &str) -> Output {
    mat_with_env(args, input, &[])
}

#[test]
fn stdin_renders_markdown_without_escapes_when_output_is_piped() {
    let output = mat(&[], "# Heading\n\nA **bold** statement.\n");
    assert!(output.status.success(), "{:?}", output);
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.contains("Heading"));
    assert!(text.contains("A bold statement."));
    assert!(!text.contains('\x1b'));
}

#[test]
fn file_input_and_explicit_stdin_produce_the_same_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("sample.md");
    let markdown = "# Sample\n\n- one\n- two\n";
    std::fs::write(&path, markdown).expect("write sample");
    let from_file = mat(&[path.to_str().expect("path")], "");
    let from_stdin = mat(&["-"], markdown);
    assert!(from_file.status.success(), "{:?}", from_file);
    assert_eq!(from_file.stdout, from_stdin.stdout);
    assert!(!from_file.stdout.is_empty());
}

#[test]
fn forced_color_keeps_styles_but_removes_input_terminal_controls() {
    let output = mat(
        &["--color", "always"],
        "# Heading\n\nSafe \x1b]52;c;bad-secret\x07text\x1b[2J.\n",
    );
    assert!(output.status.success(), "{:?}", output);
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.contains("\x1b["));
    assert!(!text.contains("\x1b]52"));
    assert!(!text.contains("bad-secret"));
    assert!(!text.contains("\x1b[2J"));
    assert!(text.contains("Safe text."));
}

#[test]
fn code_block_keeps_text_when_color_is_disabled() {
    let output = mat(&["--color", "never"], "```rust\nfn main() {}\n```");
    assert!(output.status.success(), "{:?}", output);
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.contains("rust"));
    assert!(text.contains("fn main() {}"));
    assert!(!text.contains('\x1b'));
}

#[test]
fn image_is_a_readable_fallback_without_fetching_when_output_is_piped() {
    let output = mat(
        &[],
        "Before\n\n![Diagram](http://127.0.0.1:1/never-fetch.png)\n\nAfter\n",
    );
    assert!(output.status.success(), "{:?}", output);
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.contains("Before"));
    assert!(text.contains("Diagram"));
    assert!(text.contains("http://127.0.0.1:1/never-fetch.png"));
    assert!(text.contains("After"));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert!(!text.contains('\x1b'));
}

#[test]
fn unreadable_input_has_nonzero_exit_and_no_document_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("missing.md");
    let output = mat(&[missing.to_str().expect("path")], "");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn zero_width_is_rejected() {
    let output = mat(&["--width", "0"], "text");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn requested_width_wraps_unicode_text_by_terminal_cells() {
    let output = mat(&["--width", "12"], "日本語の文章を狭い端末でも折り返す。\n");
    assert!(output.status.success(), "{:?}", output);
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.lines().count() > 1);
    for line in text.lines() {
        assert!(unicode_width::UnicodeWidthStr::width(line) <= 12, "{line}");
    }
}

#[test]
fn broken_stdout_pipe_exits_without_diagnostics() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mat"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start mat");
    drop(child.stdout.take());
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"# Heading\n\nText that must be written.\n")
        .expect("write input");
    let output = child.wait_with_output().expect("wait for mat");
    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn theme_light_and_env_select_light_palette_without_code_block_bg() {
    let md = "# Heading\n\n```rust\nfn main() {}\n```\n\n```mermaid\ngraph LR\nA --> B\n```\n";
    let light = mat(&["--color", "always", "--theme", "light"], md);
    assert!(light.status.success(), "{:?}", light);
    let light_text = String::from_utf8(light.stdout.clone()).expect("UTF-8");
    // Light H1 ink (31, 35, 40) and no opaque dark code block background (22, 27, 34).
    assert!(light_text.contains("38;2;31;35;40"), "{light_text:?}");
    assert!(!light_text.contains("48;2;22;27;34"), "{light_text:?}");

    let via_env = mat_with_env(&["--color", "always"], md, &[("MAT_THEME", "light")]);
    assert_eq!(via_env.stdout, light.stdout);

    let via_colorfgbg = mat_with_env(&["--color", "always"], md, &[("COLORFGBG", "0;15")]);
    assert_eq!(via_colorfgbg.stdout, light.stdout);

    let dark = mat_with_env(
        &["--color", "always", "--theme", "dark"],
        md,
        &[("MAT_THEME", "light")],
    );
    assert!(dark.status.success(), "{:?}", dark);
    let dark_text = String::from_utf8(dark.stdout).expect("UTF-8");
    assert!(dark_text.contains("38;2;255;255;255"), "{dark_text:?}");
    assert!(!dark_text.contains("48;2;22;27;34"), "{dark_text:?}");
}
