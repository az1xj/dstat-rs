use std::path::PathBuf;

use dstat::{parse_args, Command};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

#[test]
fn two_paths_use_text_mode() {
    let command = parse_args(args(&["old.txt", "new.txt"])).unwrap();
    assert_eq!(
        command,
        Command::Compare {
            old_path: PathBuf::from("old.txt"),
            new_path: PathBuf::from("new.txt"),
            json: false,
        }
    );
}

#[test]
fn json_flag_is_accepted_before_paths() {
    let command = parse_args(args(&["--json", "old.txt", "new.txt"])).unwrap();
    match command {
        Command::Compare { json, .. } => assert!(json),
        Command::Help => panic!("expected compare command"),
    }
}

#[test]
fn unknown_option_is_rejected() {
    let error = parse_args(args(&["--fast", "old.txt", "new.txt"])).unwrap_err();
    assert!(error.contains("unknown option"));
}

#[test]
fn help_short_circuits() {
    assert_eq!(parse_args(args(&["--help"])).unwrap(), Command::Help);
}

#[test]
fn double_dash_allows_dash_prefixed_path() {
    let command = parse_args(args(&["--", "-old.txt", "new.txt"])).unwrap();
    match command {
        Command::Compare { old_path, .. } => {
            assert_eq!(old_path, PathBuf::from("-old.txt"));
        }
        Command::Help => panic!("expected compare command"),
    }
}
