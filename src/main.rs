use std::env;
use std::fs;
use std::path::Path;
use std::process;

use dstat::{diff_stats, parse_args, Command};

fn main() {
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("dstat: {message}");
            eprintln!("usage: dstat [--json] <old> <new>");
            process::exit(2);
        }
    };

    match command {
        Command::Help => print_help(),
        Command::Compare {
            old_path,
            new_path,
            json,
        } => {
            let old = read_file(&old_path);
            let new = read_file(&new_path);
            let stats = diff_stats(&old, &new);

            if json {
                let line = format!(
                    r#"{{"added":{},"removed":{},"unchanged":{}}}"#,
                    stats.added, stats.removed, stats.unchanged
                );
                println!("{line}");
            } else {
                println!(
                    "+{} -{} ({} unchanged, net {})",
                    stats.added,
                    stats.removed,
                    stats.unchanged,
                    stats.net()
                );
            }
        }
    }
}

fn read_file(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => {
            eprintln!("dstat: cannot read {}: {error}", path.display());
            process::exit(1);
        }
    }
}

fn print_help() {
    println!("dstat - line diff statistics");
    println!();
    println!("usage: dstat [--json] <old> <new>");
    println!();
    println!("options:");
    println!("  --json      print counts as JSON");
    println!("  -h, --help  show this help");
}
