use dstat::diff_stats;

fn lines(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        out.push_str(part);
        out.push(char::from(10));
    }
    out
}

fn crlf_lines(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        out.push_str(part);
        out.push(char::from(13));
        out.push(char::from(10));
    }
    out
}

#[test]
fn identical_files_have_no_changes() {
    let stats = diff_stats(&lines(&["a", "b"]), &lines(&["a", "b"]));
    assert_eq!(stats.added, 0);
    assert_eq!(stats.removed, 0);
    assert_eq!(stats.unchanged, 2);
}

#[test]
fn changed_lines_are_counted() {
    let old = lines(&["alpha", "beta", "gamma"]);
    let new = lines(&["alpha", "delta", "gamma"]);
    let stats = diff_stats(&old, &new);
    assert_eq!(stats.added, 1);
    assert_eq!(stats.removed, 1);
    assert_eq!(stats.unchanged, 2);
}

#[test]
fn trailing_newline_does_not_add_a_phantom_line() {
    let with_newline = lines(&["a"]);
    let without_newline = with_newline.trim_end();
    let stats = diff_stats(&with_newline, without_newline);
    assert_eq!(stats.total(), 1);
    assert_eq!(stats.added, 0);
    assert_eq!(stats.removed, 0);
}

#[test]
fn crlf_and_lf_compare_as_the_same_line() {
    let stats = diff_stats(&crlf_lines(&["a", "b"]), &lines(&["a", "b"]));
    assert_eq!(stats.added, 0);
    assert_eq!(stats.removed, 0);
    assert_eq!(stats.unchanged, 2);
}

#[test]
fn empty_inputs_are_safe() {
    let stats = diff_stats("", "");
    assert_eq!(stats.added, 0);
    assert_eq!(stats.removed, 0);
    assert_eq!(stats.unchanged, 0);
}

#[test]
fn repeated_lines_use_longest_common_subsequence() {
    let old = lines(&["a", "b", "a"]);
    let new = lines(&["a", "a", "b"]);
    let stats = diff_stats(&old, &new);
    assert_eq!(stats.added, 1);
    assert_eq!(stats.removed, 1);
    assert_eq!(stats.unchanged, 2);
}
