use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

impl DiffStats {
    pub fn net(self) -> isize {
        self.added as isize - self.removed as isize
    }

    pub fn total(self) -> usize {
        self.added + self.removed + self.unchanged
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Compare {
        old_path: PathBuf,
        new_path: PathBuf,
        json: bool,
    },
}

pub fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut json = false;
    let mut paths = Vec::new();
    let mut options_done = false;

    for arg in args {
        if !options_done {
            match arg.as_str() {
                "-h" | "--help" => return Ok(Command::Help),
                "--json" => {
                    json = true;
                    continue;
                }
                "--" => {
                    options_done = true;
                    continue;
                }
                value if value.starts_with('-') && value != "-" => {
                    return Err(format!("unknown option: {value}"));
                }
                _ => {}
            }
        }
        paths.push(PathBuf::from(arg));
    }

    if paths.len() != 2 {
        return Err(format!("expected 2 file paths, got {}", paths.len()));
    }

    let new_path = paths.pop().expect("length checked");
    let old_path = paths.pop().expect("length checked");
    Ok(Command::Compare {
        old_path,
        new_path,
        json,
    })
}

pub fn diff_stats(old: &str, new: &str) -> DiffStats {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let unchanged = lcs_len(&old_lines, &new_lines);

    DiffStats {
        added: new_lines.len() - unchanged,
        removed: old_lines.len() - unchanged,
        unchanged,
    }
}

fn lcs_len(left: &[&str], right: &[&str]) -> usize {
    if left.is_empty() || right.is_empty() {
        return 0;
    }

    let (rows, cols) = if left.len() >= right.len() {
        (left, right)
    } else {
        (right, left)
    };

    let mut previous = vec![0usize; cols.len() + 1];
    let mut current = vec![0usize; cols.len() + 1];

    for row in rows {
        for (index, col) in cols.iter().enumerate() {
            current[index + 1] = if *row == *col {
                previous[index] + 1
            } else {
                previous[index + 1].max(current[index])
            };
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[cols.len()]
}
