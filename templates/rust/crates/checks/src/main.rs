use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn collect_files(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target" || n == ".git") {
                continue;
            }
            collect_files(&path, suffix, out);
        } else if path.to_string_lossy().ends_with(suffix) {
            out.push(path);
        }
    }
}

fn check_crates(root: &Path, findings: &mut Vec<String>) {
    let mut manifests = Vec::new();
    collect_files(&root.join("crates"), "Cargo.toml", &mut manifests);

    for manifest in manifests {
        let Ok(content) = fs::read_to_string(&manifest) else {
            continue;
        };
        let rel = manifest.strip_prefix(root).unwrap_or(&manifest).display();
        if !content.contains("[package.metadata.arch]") {
            findings.push(format!(
                "F1.5 {rel}: Add `[package.metadata.arch]` declaring the crate's role."
            ));
        }
        if !content.contains("workspace = true") {
            findings.push(format!(
                "F1.5 {rel}: Add `[lints] workspace = true` to inherit workspace lints."
            ));
        }
        let is_domain_or_kit =
            content.contains("role = \"domain\"") || content.contains("role = \"kit\"");
        if is_domain_or_kit {
            let Some(crate_dir) = manifest.parent() else {
                continue;
            };
            let lib_rs = crate_dir.join("src/lib.rs");
            if let Ok(lib) = fs::read_to_string(&lib_rs)
                && (!lib.contains("#![no_std]") || lib.contains("extern crate std"))
            {
                findings.push(format!(
                    "F1.1 {}: Declare `#![no_std]` and remove any `extern crate std`.",
                    lib_rs.strip_prefix(root).unwrap_or(&lib_rs).display()
                ));
            }
            let mut rs_files = Vec::new();
            collect_files(&crate_dir.join("src"), ".rs", &mut rs_files);
            for rs in rs_files {
                if let Ok(src) = fs::read_to_string(&rs)
                    && src.contains("#[cfg(test)]")
                {
                    findings.push(format!(
                        "F2.12 {}: Move domain tests out of `src/` into `tests/`.",
                        rs.strip_prefix(root).unwrap_or(&rs).display()
                    ));
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let root = Path::new(".");
    let mut findings = Vec::new();
    check_crates(root, &mut findings);

    if findings.is_empty() {
        println!("checks ok");
        ExitCode::SUCCESS
    } else {
        for f in findings {
            eprintln!("{f}");
        }
        ExitCode::FAILURE
    }
}
