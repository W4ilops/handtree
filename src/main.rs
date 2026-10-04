use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let root = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    println!("{}", root.display());
    print_tree(&root, "")
}

fn print_tree(dir: &Path, prefix: &str) -> io::Result<()> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        entries.push(entry?);
    }
    entries.sort_by_cached_key(|entry| entry.file_name());

    let entry_count = entries.len();
    for (index, entry) in entries.iter().enumerate() {
        let is_last = index + 1 == entry_count;
        let branch = if is_last {
            "\u{2514}\u{2500}\u{2500} "
        } else {
            "\u{251C}\u{2500}\u{2500} "
        };
        let name = entry.file_name();
        println!("{prefix}{branch}{}", name.to_string_lossy());

        if entry.file_type()?.is_dir() {
            let extension = if is_last { "    " } else { "\u{2502}   " };
            let child_prefix = format!("{prefix}{extension}");
            print_tree(&entry.path(), &child_prefix)?;
        }
    }
    Ok(())
}
