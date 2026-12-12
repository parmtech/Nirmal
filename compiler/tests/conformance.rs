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
        ("covered", counts["covered"]),
        ("partial", counts["partial"]),
        ("deferred", counts["deferred"]),
    ] {
        assert!(
            score.contains(&format!("{count} {label}")),
            "STATUS.md says {score:?}, table has {count} {label}"
        );
    }
}
