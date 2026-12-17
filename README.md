# dstat-rs

`dstat` compares two text files and reports how many lines were added and removed. It is a small Rust std-only tool for quick diff stats when a full patch is more than you need.

## What it does

- reads both files as UTF-8 text
- compares lines using a longest common subsequence
- reports added, removed, and unchanged counts
- keeps output short enough for scripts

## Usage

```sh
cargo run --quiet -- a.txt b.txt
cargo run --quiet -- --json a.txt b.txt
```

Sample output:

```text
+3 -2 (10 unchanged, net 1)
{"added":3,"removed":2,"unchanged":10}
```

## Edge cases

- CRLF and LF line endings compare as the same line
- a trailing newline does not create an extra line
- blank lines count as real lines and are matched like any other line
- empty files are valid inputs
- repeated lines are matched once each, not by position
- missing or non-UTF-8 files exit with status 1

## Limits

- the diff is line based, so a single changed character counts as a removed and an added line
- very large files can be slow because the matcher uses dynamic programming
- no rename or binary detection

## Tests

```sh
cargo test
```
