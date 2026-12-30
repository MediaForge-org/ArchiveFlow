use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};

use regex::bytes::Regex;
use sha2::{Digest, Sha256};

use crate::extension::{self, Mode};
use crate::{cargo, root, Result};

const FORBIDDEN_NAMES: [&str; 6] = ["map", "pem", "key", "env", "db", "log"];
const FORBIDDEN_CONTENT: &str = r"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bgh[pousr]_[A-Za-z0-9]{36}|\bgithub_pat_\w{40}|\bAKIA[0-9A-Z]{16}\b";

/// Builds the release artifacts. Only the files named here are copied. Every
/// file is then searched for things that must not be published.
pub fn build() -> Result {
    cargo(&[
        "build",
        "--release",
        "--locked",
        "-p",
        "af-desktop",
        "-p",
        "af-native-host",
    ])?;
    let extension = extension::build(Mode::Release)?;

    let artifacts = root().join("artifacts");
    if artifacts.exists() {
        fs::remove_dir_all(&artifacts)?;
    }
    let release = root().join("target/release");
    let programs =
        ["archiveflow", "archiveflow-host"].map(|name| release.join(format!("{name}{EXE_SUFFIX}")));
    collect(&artifacts, "desktop", programs.to_vec())?;
    let files: Vec<_> = fs::read_dir(extension)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    collect(&artifacts, "extension-instagram", files)
}

fn collect(artifacts: &Path, name: &str, mut files: Vec<PathBuf>) -> Result {
    let folder = artifacts.join(name);
    fs::create_dir_all(&folder)?;
    files.sort();
    let mut checksums = String::new();
    for path in files {
        let file = path.file_name().ok_or("not a file")?;
        let content = fs::read(&path)?;
        if is_forbidden(&path, &content)? {
            return Err(format!("{} must not be published", path.display()).into());
        }
        fs::copy(&path, folder.join(file))?;
        let hash = hex::encode(Sha256::digest(&content));
        checksums += &format!("{hash}  {}\n", file.to_string_lossy());
    }
    // Beside the folder, so that the extension folder stays loadable.
    fs::write(artifacts.join(format!("{name}.sha256")), &checksums)?;
    println!("{name}\n{checksums}");
    Ok(())
}

fn is_forbidden(path: &Path, content: &[u8]) -> Result<bool> {
    let forbidden_name = path
        .extension()
        .is_some_and(|extension| FORBIDDEN_NAMES.iter().any(|name| extension == *name));
    Ok(forbidden_name || Regex::new(FORBIDDEN_CONTENT)?.is_match(content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_publish_credentials() {
        let token = format!("x ghp_{} x", "a".repeat(36));
        for (name, content, forbidden) in [
            ("popup.html", "<p>ghp_short</p>", false),
            ("extension.js", token.as_str(), true),
            ("extension.js", "-----BEGIN PRIVATE KEY-----", true),
            ("extension.js.map", "{}", true),
        ] {
            let found = is_forbidden(Path::new(name), content.as_bytes()).unwrap();
            assert_eq!(found, forbidden, "{name}");
        }
    }
}
