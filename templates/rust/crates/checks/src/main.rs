use std::env;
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

fn extract_quoted_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(after_eq) = rest.strip_prefix('=') {
                let val = after_eq.trim().trim_matches('"');
                return Some(val.to_owned());
            }
        }
    }
    None
}

fn extract_toml_array(block: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in block.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix(key) else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(after_eq) = rest.strip_prefix('=') else {
            continue;
        };
        let mut inside = false;
        let mut cur = String::new();
        for ch in after_eq.chars() {
            if ch == '"' {
                if inside {
                    out.push(cur.clone());
                    cur.clear();
                }
                inside = !inside;
            } else if inside {
                cur.push(ch);
            }
        }
    }
    out
}

struct AmbientAuthority {
    paths: Vec<String>,
    types: Vec<String>,
    granted: Vec<String>,
}

fn parse_ambient(root: &Path) -> Vec<AmbientAuthority> {
    let Ok(content) = fs::read_to_string(root.join("foundations/ambient.toml")) else {
        return Vec::new();
    };
    content
        .split("[[authority]]")
        .skip(1)
        .map(|block| AmbientAuthority {
            paths: extract_toml_array(block, "paths"),
            types: extract_toml_array(block, "types"),
            granted: extract_toml_array(block, "granted"),
        })
        .collect()
}

fn render_ambient_section(crate_name: &str, authorities: &[AmbientAuthority]) -> String {
    let mut methods = Vec::new();
    let mut types = Vec::new();
    for auth in authorities {
        if auth.granted.iter().any(|g| g == crate_name) {
            continue;
        }
        methods.extend(auth.paths.iter().cloned());
        types.extend(auth.types.iter().cloned());
    }
    let mut out = String::from("# BEGIN GENERATED AMBIENT (F5.3)\n");
    out.push_str("disallowed-methods = [\n");
    for m in methods {
        out.push_str(&format!("    \"{m}\",\n"));
    }
    out.push_str("]\ndisallowed-types = [\n");
    for t in types {
        out.push_str(&format!("    \"{t}\",\n"));
    }
    out.push_str("]\n# END GENERATED AMBIENT (F5.3)\n");
    out
}

fn is_ambient_scoped(role: &str) -> bool {
    matches!(
        role,
        "kit"
            | "kit-ports"
            | "api"
            | "domain"
            | "ports"
            | "app"
            | "adapter-driven"
            | "adapter-driving"
    )
}

fn run_ambient(root: &Path) -> ExitCode {
    let authorities = parse_ambient(root);
    let mut manifests = Vec::new();
    collect_files(&root.join("crates"), "Cargo.toml", &mut manifests);
    for manifest in manifests {
        let Ok(content) = fs::read_to_string(&manifest) else {
            continue;
        };
        let Some(role) = extract_quoted_value(&content, "role") else {
            continue;
        };
        if !is_ambient_scoped(&role) {
            continue;
        }
        let Some(name) = extract_quoted_value(&content, "name") else {
            continue;
        };
        let Some(crate_dir) = manifest.parent() else {
            continue;
        };
        let clippy_path = crate_dir.join("clippy.toml");
        let existing = fs::read_to_string(&clippy_path).unwrap_or_default();
        let prefix = match existing.find("# BEGIN GENERATED AMBIENT (F5.3)") {
            Some(idx) => existing[..idx].trim_end().to_owned(),
            None => existing.trim_end().to_owned(),
        };
        let generated = render_ambient_section(&name, &authorities);
        let next = if prefix.is_empty() {
            generated
        } else {
            format!("{prefix}\n\n{generated}")
        };
        if fs::write(&clippy_path, next).is_err() {
            eprintln!("F5.3 {}: Failed to write clippy.toml.", clippy_path.display());
            return ExitCode::FAILURE;
        }
    }
    println!("ambient clippy.toml files updated");
    ExitCode::SUCCESS
}

fn check_suppression_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with("//") {
        return false;
    }
    let has_attr = trimmed.contains("#[allow(")
        || trimmed.contains("#![allow(")
        || trimmed.contains("#[expect(")
        || trimmed.contains("#![expect(");
    if !has_attr {
        return false;
    }
    !(trimmed.contains("expect(deprecated") && trimmed.contains("F11.1: until "))
}

fn check_crates(root: &Path, findings: &mut Vec<String>) {
    let authorities = parse_ambient(root);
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
        let role = extract_quoted_value(&content, "role").unwrap_or_default();
        let name = extract_quoted_value(&content, "name").unwrap_or_default();

        if role == "adapter-driven" && extract_quoted_value(&content, "port").is_none() {
            findings.push(format!(
                "F4.6 {rel}: Declare `port = \"<ctx>::<Trait>\"` under `[package.metadata.arch]`."
            ));
        }

        let Some(crate_dir) = manifest.parent() else {
            continue;
        };

        if !authorities.is_empty() && is_ambient_scoped(&role) {
            let clippy_path = crate_dir.join("clippy.toml");
            let expected = render_ambient_section(&name, &authorities);
            let actual = fs::read_to_string(&clippy_path).unwrap_or_default();
            if !actual.contains(&expected) {
                findings.push(format!(
                    "F5.3 {}: Run `just ambient` to sync ambient-authority disallow lists.",
                    clippy_path.strip_prefix(root).unwrap_or(&clippy_path).display()
                ));
            }
        }

        let is_domain_or_api = matches!(role.as_str(), "domain" | "api" | "kit");
        if is_domain_or_api {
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
                let Ok(src) = fs::read_to_string(&rs) else {
                    continue;
                };
                let rs_rel = rs.strip_prefix(root).unwrap_or(&rs).display();
                if matches!(role.as_str(), "domain" | "kit") && src.contains("#[cfg(test)]") {
                    findings.push(format!(
                        "F2.12 {rs_rel}: Move domain tests out of `src/` into `tests/`."
                    ));
                }
                for (idx, line) in src.lines().enumerate() {
                    if check_suppression_line(line) {
                        findings.push(format!(
                            "F3.1 {rs_rel}:{}: Remove lint suppression from domain/api src/.",
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
}

fn check_adrs(root: &Path, findings: &mut Vec<String>) {
    let mut adrs = Vec::new();
    collect_files(&root.join("docs/adr"), ".md", &mut adrs);
    for adr in adrs {
        let Ok(text) = fs::read_to_string(&adr) else {
            continue;
        };
        if !text.contains("## Trade-offs") || !text.contains("| Characteristic | Effect | Why |") {
            let rel = adr.strip_prefix(root).unwrap_or(&adr).display();
            findings.push(format!(
                "F7.6 {rel}: Add a `## Trade-offs` table with `| Characteristic | Effect | Why |`."
            ));
        }
    }
}

fn print_rules() {
    let rules = [
        ("F1.1", "Domain/api/kit crates declare `#![no_std]` without `extern crate std`"),
        ("F1.5", "Crates declare `[package.metadata.arch]` and `[lints] workspace = true`"),
        ("F2.12", "Domain/kit tests live outside `src/` (no inline `#[cfg(test)]`)"),
        ("F3.1", "No silent lint suppressions in domain/api/kit `src/`"),
        ("F4.6", "Driven adapters declare `port = \"<ctx>::<Trait>\"`"),
        ("F5.3", "Scoped crates sync ambient-authority disallow lists in `clippy.toml`"),
        ("F7.6", "ADRs under `docs/adr/` include a `## Trade-offs` table"),
    ];
    for (id, desc) in rules {
        println!("{id}\t{desc}");
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map_or("check", String::as_str);
    let root = args.get(2).map_or_else(|| PathBuf::from("."), PathBuf::from);

    if cmd == "list" || cmd == "--list" {
        print_rules();
        return ExitCode::SUCCESS;
    }

    if cmd == "ambient" {
        return run_ambient(&root);
    }

    let mut findings = Vec::new();
    check_crates(&root, &mut findings);
    check_adrs(&root, &mut findings);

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
