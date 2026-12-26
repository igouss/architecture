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

fn strip_fenced_blocks(markdown: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn is_valid_spec_id(token: &str) -> bool {
    let bytes = token.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    if !first.is_ascii_uppercase() {
        return false;
    }
    if matches!(first, b'P' | b'S' | b'D')
        && bytes.len() >= 2
        && bytes.iter().skip(1).all(u8::is_ascii_digit)
    {
        return true;
    }
    let mut parts = token.split('-');
    let Some(prefix) = parts.next() else {
        return false;
    };
    if prefix.len() < 2 || !prefix.bytes().all(|b| b.is_ascii_uppercase()) {
        return false;
    }
    let mut rest_count = 0_usize;
    for part in parts {
        if part.is_empty()
            || !part
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return false;
        }
        rest_count += 1;
    }
    rest_count >= 1
}

fn extract_backtick_spec_declaration(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let after_bullet = trimmed
        .strip_prefix("- **`")
        .or_else(|| trimmed.strip_prefix("- `"))
        .or_else(|| trimmed.strip_prefix("`"))?;
    let end = after_bullet.find('`')?;
    let candidate = &after_bullet[..end];
    if is_valid_spec_id(candidate)
        && (candidate.starts_with("REQ-")
            || candidate.starts_with("INV-")
            || (candidate.starts_with('P') && candidate.len() >= 2))
    {
        Some(candidate.to_owned())
    } else {
        None
    }
}

fn extract_covers_ids(source: &str, out: &mut std::collections::BTreeSet<String>) {
    for line in source.lines() {
        if let Some(idx) = line.find("covers:") {
            let tail = &line[idx + "covers:".len()..];
            for raw in tail.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
                if !raw.is_empty() && is_valid_spec_id(raw) {
                    out.insert(raw.to_owned());
                }
            }
        }
    }
}

fn check_spec_traceability(root: &Path, findings: &mut Vec<String>) {
    let spec_path = root.join("spec/README.md");
    let Ok(spec_text) = fs::read_to_string(&spec_path) else {
        return;
    };

    let mut declared = std::collections::BTreeSet::new();
    for line in strip_fenced_blocks(&spec_text).lines() {
        if let Some(id) = extract_backtick_spec_declaration(line)
            && !declared.insert(id.clone())
        {
            findings.push(format!(
                "F7.7 spec/README.md: Remove duplicate spec ID `{id}`."
            ));
        }
    }

    let mut covered = std::collections::BTreeSet::new();
    let mut test_files = Vec::new();
    collect_files(&root.join("crates"), ".rs", &mut test_files);
    collect_files(&root.join("tests"), ".rs", &mut test_files);
    for file in test_files {
        let rel = file.strip_prefix(root).unwrap_or(&file);
        let rel_str = rel.to_string_lossy();
        if rel_str.contains("fixtures/") || !rel_str.contains("tests/") {
            continue;
        }
        if let Ok(src) = fs::read_to_string(&file) {
            extract_covers_ids(&src, &mut covered);
        }
    }

    for id in &declared {
        if !covered.contains(id) {
            findings.push(format!(
                "F7.7 spec/README.md: Add a test referencing `covers: {id}` or retire the requirement."
            ));
        }
    }
}

fn claim_rank(raw: &str) -> Option<u8> {
    match raw {
        "benchmark" => Some(1),
        "slo" => Some(2),
        "statistical" => Some(3),
        "bounded_model" => Some(4),
        "proof" => Some(5),
        "invariant" => Some(6),
        _ => None,
    }
}

fn check_claim_lattice(root: &Path, findings: &mut Vec<String>) {
    let claims_path = root.join("foundations/claims.toml");
    let Ok(content) = fs::read_to_string(&claims_path) else {
        return;
    };
    for (idx, block) in content.split("[[claim]]").skip(1).enumerate() {
        let id = extract_quoted_value(block, "id").unwrap_or_else(|| format!("claim#{}", idx + 1));
        let claimed = extract_quoted_value(block, "claimed").unwrap_or_default();
        let evidence = extract_quoted_value(block, "evidence").unwrap_or_default();
        let (Some(claimed_rank), Some(evidence_rank)) =
            (claim_rank(&claimed), claim_rank(&evidence))
        else {
            findings.push(format!(
                "F7.8 foundations/claims.toml ({id}): Use valid claim classes (benchmark|slo|statistical|bounded_model|proof|invariant)."
            ));
            continue;
        };
        if evidence_rank < claimed_rank {
            findings.push(format!(
                "F7.8 foundations/claims.toml ({id}): Evidence class `{evidence}` cannot justify stronger claim `{claimed}`; strengthen verification or downgrade claim."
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
        ("F7.7", "Spec IDs (`REQ-*`, `INV-*`, `P<N>`) in `spec/README.md` are unique and covered by tests"),
        ("F7.8", "Declared `foundations/claims.toml` entries obey the claim-strength lattice"),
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
    check_spec_traceability(&root, &mut findings);
    check_claim_lattice(&root, &mut findings);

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
