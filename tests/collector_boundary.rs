//! Only the collector reads a file (`AGENTS.md`, section 1). This test fails when any other
//! code under `src/` names a file API.

use std::{fs, path::Path};

const FILE_APIS: [&str; 3] = ["fs", "File", "OpenOptions"];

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
                let code = line.split("//").next().unwrap_or(line);
                for word in code.split(|c: char| !c.is_alphanumeric() && c != '_') {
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
