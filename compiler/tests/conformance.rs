// SPDX-License-Identifier: Apache-2.0
//! Guards docs/CONFORMANCE.tsv against drift: unique ids, honest coverage
//! labels, evidence present exactly when claimed, and STATUS.md counts
//! matching the table. A deferred case must not carry evidence and a
//! covered/partial case must — no silent claim upgrades.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

fn repo_file(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn conformance_table_is_honest_and_matches_status() {
    let tsv = repo_file("docs/CONFORMANCE.tsv");
    let mut lines = tsv.lines();
    assert_eq!(
        lines.next(),
        Some("id\tdraft\tcase\tcoverage\tevidence_or_limit")
    );
    let mut ids = HashSet::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut total = 0usize;
    for line in lines {
        assert!(!line.trim().is_empty(), "blank row in CONFORMANCE.tsv");
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 5, "five columns: {line}");
        let [id, draft, case, coverage, evidence] = fields[..] else {
            unreachable!()
        };
        assert!(ids.insert(id), "duplicate id {id}");
        // id shape v<major>.<minor>-<nn>, e.g. v0.10-01
        let (version, num) = id.rsplit_once('-').unwrap_or_else(|| panic!("bad id {id}"));
        assert!(
            version.starts_with('v')
                && version[1..].split('.').count() == 2
                && version[1..]
                    .split('.')
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
                && num.len() == 2
                && num.chars().all(|c| c.is_ascii_digit()),
            "bad id {id}"
        );
        assert!(!draft.is_empty() && !case.is_empty(), "empty field: {line}");
        match coverage {
            "covered" | "partial" => assert!(
                evidence != "-" && !evidence.is_empty(),
                "{id}: {coverage} needs evidence"
            ),
            "deferred" => assert_eq!(evidence, "-", "{id}: deferred must not claim evidence"),
            other => panic!("{id}: unknown coverage {other}"),
        }
        *counts.entry(coverage).or_default() += 1;
        total += 1;
    }
    let status = repo_file("STATUS.md");
    let score = status
        .lines()
        .find(|l| l.starts_with("Conformance"))
        .expect("STATUS.md conformance score line");
    for (label, count) in [
        ("cases", total),
        ("covered", counts.get("covered").copied().unwrap_or(0)),
        ("partial", counts.get("partial").copied().unwrap_or(0)),
        ("deferred", counts.get("deferred").copied().unwrap_or(0)),
    ] {
        assert!(
            score.contains(&format!("{count} {label}")),
            "STATUS.md says {score:?}, table has {count} {label}"
        );
    }
}

fn rows() -> Vec<Vec<String>> {
    repo_file("docs/CONFORMANCE.tsv")
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Collect file names (and, for .rs, contents) under the repo, skipping
/// build output and VCS internals.
fn walk(dir: &PathBuf, names: &mut HashSet<String>, rs_src: &mut String) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "target" && name != ".git" {
                walk(&p, names, rs_src);
            }
        } else {
            if name.ends_with(".rs") {
                if let Ok(s) = fs::read_to_string(&p) {
                    rs_src.push_str(&s);
                }
            }
            names.insert(name);
        }
    }
}

#[test]
fn conformance_ids_are_contiguous_and_drafts_exist() {
    let mut by_version: HashMap<String, Vec<usize>> = HashMap::new();
    for r in rows() {
        let (version, num) = r[0].rsplit_once('-').unwrap();
        by_version
            .entry(version.to_string())
            .or_default()
            .push(num.parse().unwrap());
        let draft = repo_root().join("docs").join(&r[1]);
        assert!(draft.exists(), "{}: draft {} missing", r[0], r[1]);
    }
    for (version, mut nums) in by_version {
        nums.sort_unstable();
        let want: Vec<usize> = (1..=nums.len()).collect();
        assert_eq!(nums, want, "{version}: ids must run 01..=N with no gaps");
    }
}

#[test]
fn conformance_evidence_references_resolve() {
    // A covered/partial claim must point at evidence that actually exists:
    // every `*.nirmal` fixture named must be in the repo, and every
    // `a::b::test_name` path must resolve to a real `fn test_name`.
    let (mut names, mut rs_src) = (HashSet::new(), String::new());
    walk(&repo_root(), &mut names, &mut rs_src);
    for r in rows() {
        if r[3] == "deferred" {
            continue;
        }
        for tok in r[4].split(|c: char| !(c.is_ascii_alphanumeric() || "_-.:".contains(c))) {
            if let Some(file) = tok.strip_suffix(".nirmal").map(|_| tok) {
                assert!(names.contains(file), "{}: evidence fixture {file} not in repo", r[0]);
            }
            if tok.contains("::") {
                let last = tok.rsplit("::").next().unwrap();
                assert!(
                    rs_src.contains(&format!("fn {last}")),
                    "{}: evidence test {tok} has no fn {last}",
                    r[0]
                );
            }
        }
    }
}

#[test]
fn conformance_cases_unique_and_every_spec_accounted() {
    let rows = rows();
    let mut cases = HashSet::new();
    for r in &rows {
        assert!(cases.insert(&r[2]), "{}: duplicate case text", r[0]);
    }
    // Every spec/examples draft must either carry conformance rows or be
    // named here as a known gap — a new spec cannot silently escape the
    // table. v0.9 natural-Punjabi has no rows yet (dialect track, C19);
    // remove it from this list when its cases land.
    const KNOWN_GAPS: &[&str] = &["spec/NATURAL-PUNJABI-v0.9.md"];
    let with_rows: HashSet<&str> = rows.iter().map(|r| r[1].as_str()).collect();
    for sub in ["spec", "examples"] {
        let dir = repo_root().join("docs").join(sub);
        for e in fs::read_dir(&dir).unwrap().flatten() {
            let rel = format!("{sub}/{}", e.file_name().to_string_lossy());
            assert!(
                with_rows.contains(rel.as_str()) || KNOWN_GAPS.contains(&rel.as_str()),
                "{rel}: spec draft has no conformance rows and is not a known gap"
            );
        }
    }
    for gap in KNOWN_GAPS {
        assert!(
            !with_rows.contains(gap),
            "{gap}: now has rows — remove it from KNOWN_GAPS"
        );
    }
}
