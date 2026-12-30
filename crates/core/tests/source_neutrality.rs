//! Enforces the guardrail that shared crates never hardcode a source.

use std::fs;
use std::path::{Path, PathBuf};

const SOURCE_NAMES: [&str; 6] = [
    "instagram",
    "tiktok",
    "reddit",
    "youtube",
    "threads",
    "twitter",
];

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn shared_crates_do_not_hardcode_source_names() {
    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for entry in fs::read_dir(crates_dir).unwrap() {
        rust_files(&entry.unwrap().path().join("src"), &mut files);
    }
    assert!(!files.is_empty());

    for file in files {
        let code = fs::read_to_string(&file).unwrap();
        for (index, line) in code.lines().enumerate() {
            for name in SOURCE_NAMES {
                assert!(
                    !line.to_lowercase().contains(&format!("\"{name}\"")),
                    "{}:{} hardcodes the source \"{name}\"; branch on capabilities instead",
                    file.display(),
                    index + 1
                );
            }
        }
    }
}
