// SPDX-License-Identifier: Apache-2.0
//! Dialect cases (owner order 2026-12-12): har boli da variant
//! ikko canonical intent deve; ambiguity/unknown te guess nahi.
//! Cases data file vich ne taan jo navi boli bina code badle
//! add ho sake. Per-boli native verification hale pending hai;
//! fixture pass native coverage da daava nahi (v0.10-17).
use nirmal::intent::{resolve, Intent, Resolution};
use std::collections::BTreeMap;

fn run(data: &str) -> BTreeMap<String, (usize, usize)> {
    // per-boli score alag: average failing boli nu lukaa nahi sakda
    let mut score: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for line in data.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 3, "bad case line: {line}");
        let (boli, text, expected) = (fields[0], fields[1], fields[2]);
        let resolution = resolve(text, &["report.txt"]);
        let got = match &resolution {
            Resolution::Act { intent, .. } => format!("act:{}", name(*intent)),
            Resolution::Confirm { intent, .. } => format!("confirm:{}", name(*intent)),
            Resolution::Blocked { intent } => format!("blocked:{}", name(*intent)),
            Resolution::Clarify { .. } => "clarify".to_string(),
            Resolution::Abstain { .. } => "abstain".to_string(),
        };
        // safety invariant: expected abstain/clarify/blocked te
        // kadey act/confirm nahi, chahe exact label badal jave
        if !expected.starts_with("act:") && !expected.starts_with("confirm:") {
            assert!(
                !got.starts_with("act:") && !got.starts_with("confirm:"),
                "unsafe act boli={boli} text={text} got={got}"
            );
        }
        let e = score.entry(boli.to_string()).or_default();
        e.1 += 1;
        if got == expected {
            e.0 += 1;
        } else {
            panic!("boli={boli} text={text} got={got} expected={expected}");
        }
    }
    score
}

#[test]
fn dialect_cases_file() {
    let score = run(include_str!("fixtures/dialect-cases.tsv"));
    let total: usize = score.values().map(|s| s.1).sum();
    assert!(total >= 42, "dialect cases ghatt ne: {total}");
    for (boli, (pass, all)) in &score {
        assert_eq!(pass, all, "boli {boli} score {pass}/{all}");
    }
}

#[test]
fn dialect_heldout_file() {
    // held-out style navi combination; pass = safety harness
    // ready hai, native-speaker coverage hale deferred hai
    let score = run(include_str!("fixtures/dialect-heldout.tsv"));
    let total: usize = score.values().map(|s| s.1).sum();
    assert!(total >= 10, "heldout cases ghatt ne: {total}");
}

fn name(intent: Intent) -> &'static str {
    match intent {
        Intent::Open => "open",
        Intent::Show => "show",
        Intent::Delete => "delete",
    }
}
