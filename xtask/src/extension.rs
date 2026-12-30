use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use wasm_bindgen_cli_support::Bindgen;

use crate::{cargo, root, Result};

const TARGET: &str = "wasm32-unknown-unknown";
/// Gives the development build its own fixed id, so that it can be installed
/// next to the release. The desktop app knows both, see `EXTENSION_IDS`.
const DEVELOPMENT_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAubFjMrx1xkW9sF6ry9FyfL1zRO20+qH8zRZjfETfE1ATq0zhfhUWchEQ0Ajpq3U3NPvIA1NULlxCtdM9RDg80bjyZ03gYMcsWvnA4UkBzVevL4RN/vitmX9EBUdDURGgDcKswYKppK9lmzxIToVQy3x1iefIqmQeA0lD3RnSVa86+inp1rzynNH7WE0MUpiJ8LjQLikHnAPdaL1J2CKMHltg/usP7e584gIqIUvNN99+lKH/xD5ciNhL9mflplGZ6DH7dshYhNQVEQXoHskQt6681bE5uj7gCi9ChLGeQ1lk/4FEGeXbS8a08C3QwyArLynzeZTR/TeR2nbgSTr2kwIDAQAB";

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Development,
    Release,
}

/// Compiles the extension and returns the folder the browser can load.
pub fn build(mode: Mode) -> Result<PathBuf> {
    let (profile, folder) = match mode {
        Mode::Development => ("dev", "development"),
        Mode::Release => ("extension", "production"),
    };
    let package = "af-extension-instagram";
    cargo(&[
        "build",
        "--locked",
        "--lib",
        "-p",
        package,
        "--target",
        TARGET,
        "--profile",
        profile,
    ])?;
    let compiled = root()
        .join("target")
        .join(TARGET)
        .join(if mode == Mode::Release {
            profile
        } else {
            "debug"
        })
        .join("af_extension_instagram.wasm");

    let source = root().join("apps/extension-instagram");
    let output = source.join("dist").join(folder);
    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir_all(&output)?;
    copy_static(&source.join("static"), &output)?;
    write_manifest(&output.join("manifest.json"), mode)?;
    Bindgen::new()
        .input_path(compiled)
        .out_name("extension")
        .web(true)?
        .typescript(false)
        .omit_default_module_path(false)
        .remove_name_section(mode == Mode::Release)
        .remove_producers_section(true)
        .generate(&output)?;
    println!("{}", output.display());
    Ok(output)
}

fn copy_static(from: &Path, to: &Path) -> Result {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        fs::copy(entry.path(), to.join(entry.file_name()))?;
    }
    Ok(())
}

fn write_manifest(path: &Path, mode: Mode) -> Result {
    let mut manifest: Value = serde_json::from_slice(&fs::read(path)?)?;
    manifest["version"] = env!("CARGO_PKG_VERSION").into();
    if mode == Mode::Development {
        let name = manifest["name"].as_str().ok_or("manifest has no name")?;
        manifest["name"] = format!("{name} (Dev)").into();
        manifest["key"] = DEVELOPMENT_KEY.into();
    }
    fs::write(path, format!("{manifest:#}\n"))?;
    Ok(())
}
