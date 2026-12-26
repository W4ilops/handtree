use std::env;
use std::fs::{self, DirEntry};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let root = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let entries = match read_sorted(&root) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("handtree: {}: {err}", root.display());
            return ExitCode::FAILURE;
        }
    };

    let mut out = BufWriter::new(io::stdout().lock());
    let mut had_error = false;
    let result = writeln!(out, "{}", root.display())
        .and_then(|()| print_entries(&mut out, entries, "", &mut had_error))
        .and_then(|()| out.flush());

    match result {
        // Output closed early (e.g. piped into `head`): not an error.
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("handtree: {err}");
            ExitCode::FAILURE
        }
        Ok(()) if had_error => ExitCode::FAILURE,
        Ok(()) => ExitCode::SUCCESS,
    }
}

fn read_sorted(dir: &Path) -> io::Result<Vec<DirEntry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        entries.push(entry?);
    }
    entries.sort_by_cached_key(|entry| entry.file_name());
    Ok(entries)
}

// Returns Err only for output errors; unreadable directories are reported
// inline and traversal continues.
fn print_entries(
    out: &mut impl Write,
    entries: Vec<DirEntry>,
    prefix: &str,
    had_error: &mut bool,
) -> io::Result<()> {
    let entry_count = entries.len();
    for (index, entry) in entries.iter().enumerate() {
        let is_last = index + 1 == entry_count;
        let branch = if is_last {
            "\u{2514}\u{2500}\u{2500} "
        } else {
            "\u{251C}\u{2500}\u{2500} "
        };
        let name = entry.file_name();
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());

        if !is_dir {
            writeln!(out, "{prefix}{branch}{}", name.to_string_lossy())?;
            continue;
        }

        match read_sorted(&entry.path()) {
            Ok(children) => {
                writeln!(out, "{prefix}{branch}{}", name.to_string_lossy())?;
                let extension = if is_last { "    " } else { "\u{2502}   " };
                let child_prefix = format!("{prefix}{extension}");
                print_entries(out, children, &child_prefix, had_error)?;
            }
            Err(err) => {
                *had_error = true;
                writeln!(
                    out,
                    "{prefix}{branch}{}  [error opening dir: {err}]",
                    name.to_string_lossy()
                )?;
            }
        }
    }
    Ok(())
}
