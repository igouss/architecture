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

fn is_valid_hashid(raw: &str) -> bool {
    let Some((prefix, rest)) = raw.rsplit_once('-') else {
        return false;
    };
    if prefix.is_empty()
        || prefix.len() > 64
        || !prefix.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'#')
        })
    {
        return false;
    }
    let (hash, child_raw) = match rest.split_once('.') {
        Some((h, tail)) => (h, Some(tail)),
        None => (rest, None),
    };
    if hash.is_empty()
        || hash.len() > 40
        || !hash
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return false;
    }
    if let Some(tail) = child_raw {
        for seg in tail.split('.') {
            if seg.is_empty()
                || seg.len() > 10
                || !seg.bytes().all(|b| b.is_ascii_digit())
                || seg.parse::<u32>().is_err()
            {
                return false;
            }
        }
    }
    true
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

struct ReqProjection {
    path_rel: String,
    all_ids: std::collections::BTreeSet<String>,
    required_ids: std::collections::BTreeSet<String>,
    claims_by_id: std::collections::BTreeMap<String, String>,
    parent_by_criterion: std::collections::BTreeMap<String, String>,
}

fn locate_requirements_toon(root: &Path) -> Option<(PathBuf, String)> {
    for rel in ["requirements.toon", "spec/requirements.toon"] {
        let candidate = root.join(rel);
        if candidate.is_file() {
            return Some((candidate, rel.to_owned()));
        }
    }
    None
}

fn parse_table_count(header: &str, name: &str, expected_fields: &str) -> Option<usize> {
    let rest = header.strip_prefix(name)?.strip_prefix('[')?;
    let (count_str, tail) = rest.split_once("]{")?;
    let expected_tail = format!("{expected_fields}}}:");
    if tail != expected_tail {
        return None;
    }
    count_str.parse().ok()
}

fn parse_requirements_toon(root: &Path, findings: &mut Vec<String>) -> Option<ReqProjection> {
    let (toon_path, rel) = locate_requirements_toon(root)?;
    let Ok(text) = fs::read_to_string(&toon_path) else {
        findings.push(format!("F7.7 {rel}: Failed to read requirements.toon."));
        return None;
    };
    let mut lines = text.lines();
    if lines.next() != Some("format: 3") {
        findings.push(format!(
            "F7.7 {rel}: Expected `format: 3` emitted by `igouss/req`."
        ));
        return None;
    }

    let mut all_ids = std::collections::BTreeSet::new();
    let mut required_reqs = std::collections::BTreeSet::new();
    let mut reqs_with_criteria = std::collections::BTreeSet::new();
    let mut required_criteria = std::collections::BTreeSet::new();
    let mut claims_by_id = std::collections::BTreeMap::new();
    let mut parent_by_criterion = std::collections::BTreeMap::new();

    let Some(req_hdr) = lines.next() else {
        findings.push(format!("F7.7 {rel}: Missing `requirements` table header."));
        return None;
    };
    let Some(req_count) =
        parse_table_count(req_hdr, "requirements", "id,kind,verification,claim,digest")
    else {
        findings.push(format!(
            "F7.7 {rel}: Malformed `requirements` header `{req_hdr}`."
        ));
        return None;
    };
    for _ in 0..req_count {
        let Some(row) = lines.next().and_then(|l| l.strip_prefix("  ")) else {
            findings.push(format!(
                "F7.7 {rel}: `requirements` row count mismatch (expected {req_count})."
            ));
            return None;
        };
        let cols: Vec<&str> = row.split(',').collect();
        if cols.len() != 5 {
            findings.push(format!("F7.7 {rel}: Malformed requirement row `{row}`."));
            continue;
        }
        let (id, kind, ver, claim) = (cols[0], cols[1], cols[2], cols[3]);
        if !is_valid_hashid(id) {
            findings.push(format!(
                "F7.7 {rel}: Requirement ID `{id}` violates `igouss/hashid` grammar."
            ));
            continue;
        }
        if !matches!(kind, "requirement" | "invariant" | "property" | "decision") {
            findings.push(format!("F7.7 {rel}: Invalid kind `{kind}` on `{id}`."));
        }
        if !matches!(ver, "test" | "exempt") {
            findings.push(format!(
                "F7.7 {rel}: Invalid verification `{ver}` on `{id}`."
            ));
        }
        if claim != "none" && claim_rank(claim).is_none() {
            findings.push(format!(
                "F7.8 {rel}: Invalid claim class `{claim}` on `{id}`."
            ));
        } else if claim != "none" {
            claims_by_id.insert(id.to_owned(), claim.to_owned());
        }
        all_ids.insert(id.to_owned());
        if ver == "test" {
            required_reqs.insert(id.to_owned());
        }
    }

    let Some(crit_hdr) = lines.next() else {
        findings.push(format!("F7.7 {rel}: Missing `criteria` table header."));
        return None;
    };
    let Some(crit_count) = parse_table_count(crit_hdr, "criteria", "id,requirement,digest") else {
        findings.push(format!(
            "F7.7 {rel}: Malformed `criteria` header `{crit_hdr}`."
        ));
        return None;
    };
    for _ in 0..crit_count {
        let Some(row) = lines.next().and_then(|l| l.strip_prefix("  ")) else {
            findings.push(format!(
                "F7.7 {rel}: `criteria` row count mismatch (expected {crit_count})."
            ));
            return None;
        };
        let cols: Vec<&str> = row.split(',').collect();
        if cols.len() != 3 || !is_valid_hashid(cols[0]) || !is_valid_hashid(cols[1]) {
            findings.push(format!("F7.7 {rel}: Malformed criterion row `{row}`."));
            continue;
        }
        all_ids.insert(cols[0].to_owned());
        reqs_with_criteria.insert(cols[1].to_owned());
        required_criteria.insert(cols[0].to_owned());
        parent_by_criterion.insert(cols[0].to_owned(), cols[1].to_owned());
    }

    let Some(ex_hdr) = lines.next() else {
        findings.push(format!(
            "F7.7 {rel}: Missing `criteria_exempt` table header."
        ));
        return None;
    };
    let Some(ex_count) =
        parse_table_count(ex_hdr, "criteria_exempt", "id,requirement,digest,reason")
    else {
        findings.push(format!(
            "F7.7 {rel}: Malformed `criteria_exempt` header `{ex_hdr}`."
        ));
        return None;
    };
    for _ in 0..ex_count {
        let Some(row) = lines.next().and_then(|l| l.strip_prefix("  ")) else {
            findings.push(format!(
                "F7.7 {rel}: `criteria_exempt` row count mismatch (expected {ex_count})."
            ));
            return None;
        };
        let mut parts = row.splitn(4, ',');
        let (Some(id), Some(parent)) = (parts.next(), parts.next()) else {
            findings.push(format!("F7.7 {rel}: Malformed exempt row `{row}`."));
            continue;
        };
        if !is_valid_hashid(id) || !is_valid_hashid(parent) {
            findings.push(format!("F7.7 {rel}: Invalid hashid in exempt row `{row}`."));
            continue;
        }
        all_ids.insert(id.to_owned());
        reqs_with_criteria.insert(parent.to_owned());
        parent_by_criterion.insert(id.to_owned(), parent.to_owned());
    }

    let mut required_ids = required_criteria;
    for req_id in required_reqs {
        if !reqs_with_criteria.contains(&req_id) {
            required_ids.insert(req_id);
        }
    }

    Some(ReqProjection {
        path_rel: rel,
        all_ids,
        required_ids,
        claims_by_id,
        parent_by_criterion,
    })
}

fn parse_test_citations(
    source: &str,
    covers: &mut std::collections::BTreeSet<String>,
    evidences: &mut Vec<(String, String)>,
) {
    let mut last_covers: Vec<String> = Vec::new();
    for line in source.lines() {
        let mut line_covers = Vec::new();
        if let Some(idx) = line.find("covers:") {
            let tail = &line[idx + "covers:".len()..];
            for raw in tail.split(|c: char| {
                !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-' | '.' | ':' | '#')
            }) {
                if !raw.is_empty() && is_valid_hashid(raw) {
                    covers.insert(raw.to_owned());
                    line_covers.push(raw.to_owned());
                }
            }
            if !line_covers.is_empty() {
                last_covers = line_covers;
            }
        }
        if let Some(idx) = line.find("evidence:") {
            let tail = line[idx + "evidence:".len()..].trim_start();
            let ev = tail
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or_default();
            if !ev.is_empty() {
                for id in &last_covers {
                    evidences.push((id.clone(), ev.to_owned()));
                }
            }
        }
    }
}

fn check_req_traceability_and_claims(root: &Path, findings: &mut Vec<String>) {
    let Some(proj) = parse_requirements_toon(root, findings) else {
        return;
    };

    let mut covered = std::collections::BTreeSet::new();
    let mut evidences = Vec::new();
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
            parse_test_citations(&src, &mut covered, &mut evidences);
        }
    }

    for id in &proj.required_ids {
        if !covered.contains(id) {
            findings.push(format!(
                "F7.7 {}: Add a test referencing `covers: {id}` or mark its requirement exempt in `.req.md`.",
                proj.path_rel
            ));
        }
    }

    for cited in &covered {
        if !proj.all_ids.contains(cited) {
            findings.push(format!(
                "F7.7 {}: Test cites unknown hashid `{cited}` not present in `{}`.",
                proj.path_rel, proj.path_rel
            ));
        }
    }

    for (cited_id, evidence) in evidences {
        let req_id = proj
            .parent_by_criterion
            .get(&cited_id)
            .cloned()
            .unwrap_or_else(|| cited_id.clone());
        let Some(claimed) = proj.claims_by_id.get(&req_id) else {
            continue;
        };
        let (Some(c_rank), Some(e_rank)) = (claim_rank(claimed), claim_rank(&evidence)) else {
            findings.push(format!(
                "F7.8 {}: Evidence class `{evidence}` on `{cited_id}` is outside the claim lattice.",
                proj.path_rel
            ));
            continue;
        };
        if e_rank < c_rank {
            findings.push(format!(
                "F7.8 {}: Evidence class `{evidence}` on `{cited_id}` cannot justify stronger claim `{claimed}` declared on `{req_id}`.",
                proj.path_rel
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
        ("F7.7", "Projected `requirements.toon` (`format: 3`, `igouss/hashid`) IDs are covered by tests with zero dangling citations"),
        ("F7.8", "Test `evidence:` classes obey the claim-strength lattice against `requirements.toon` declared `claim`"),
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
    check_req_traceability_and_claims(&root, &mut findings);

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
