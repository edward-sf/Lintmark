//! Only the collector reads a file (`AGENTS.md`, section 1). This test fails when any other
//! code under `src/` names a file API. It is a search for words, not a proof: it also fails
//! on a harmless use of one of the words, which is then worth renaming.

use std::{fs, path::Path};

/// `std::fs`, its file types, and the methods of `Path` that ask the file system a question.
/// `metadata` is left out: R008 is about a tool's metadata, and `std::fs::metadata` has `fs`.
const FILE_APIS: [&str; 12] = [
    "fs",
    "File",
    "OpenOptions",
    "read_dir",
    "read_link",
    "symlink_metadata",
    "canonicalize",
    "exists",
    "try_exists",
    "is_file",
    "is_dir",
    "is_symlink",
];

#[test]
fn only_the_collector_names_a_file_api() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut directories = vec![src.clone()];
    let mut checked = 0;
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(&directory).expect("a source directory is readable") {
            let path = entry.expect("a directory entry is readable").path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let relative = path.strip_prefix(&src).expect("the file is under src");
            // The collector is `src/collector.rs` and anything under `src/collector/`.
            if relative.with_extension("").starts_with("collector") {
                continue;
            }
            let source = fs::read_to_string(&path).expect("a source file is UTF-8");
            for (index, line) in source.lines().enumerate() {
                // Only a line that is all comment is skipped: cutting a line at `//` would
                // also cut it inside a string.
                if line.trim_start().starts_with("//") {
                    continue;
                }
                for word in line.split(|c: char| !c.is_alphanumeric() && c != '_') {
                    assert!(
                        !FILE_APIS.contains(&word),
                        "src/{}:{}: `{word}` is a file API, and only the collector reads a file",
                        relative.display(),
                        index + 1
                    );
                }
            }
            checked += 1;
        }
    }
    assert!(
        checked > 0,
        "no source file outside the collector was checked"
    );
}
