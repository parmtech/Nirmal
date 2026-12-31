// SPDX-License-Identifier: Apache-2.0
//! Editorial corpus audit, NOT linguistic certification or execution.
//! Both original and corrected text are measured; no OS service is called.
mod intent;
use intent::{canonical_call, resolve, Intent, Resolution};
use std::collections::BTreeMap;

const CORPUS: &str = include_str!("../../compiler/tests/fixtures/dialect-forms-2752.tsv");
const HEADER: &str = "number\traw_original\tcorrected_surface\tcanonical_normalization\tcanonical_group\tsplit\tboli\tboli_candidates\tlipi\taction\tspeech_act\ttiming\tnegated_action\tsemantic_intent\truntime_executable\treview_status";

fn script(text: &str) -> String {
    let mut parts = Vec::new();
    if text.chars().any(|c| ('\u{0a00}'..='\u{0a7f}').contains(&c)) {
        parts.push("Gurmukhi");
    }
    if text.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c)
        || ('\u{0750}'..='\u{077f}').contains(&c)
        || ('\u{08a0}'..='\u{08ff}').contains(&c)) {
        parts.push("Shahmukhi");
    }
    if text.chars().any(|c| c.is_ascii_alphabetic()) {
        parts.push("Roman");
    }
    parts.join("+")
}

fn name(i: Intent) -> &'static str {
    match i { Intent::Open => "open", Intent::Show => "show", Intent::Delete => "delete", Intent::Remove => "remove" }
}

fn kind(r: &Resolution) -> (&'static str, Option<&'static str>) {
    match r {
        Resolution::Act { intent, .. } => ("act", Some(name(*intent))),
        Resolution::Confirm { intent, .. } => ("confirm", Some(name(*intent))),
        Resolution::Blocked { intent } => ("blocked", Some(name(*intent))),
        Resolution::Clarify { .. } => ("clarify", None),
        Resolution::Abstain { .. } => ("abstain", None),
    }
}

#[derive(Default)]
struct Score {
    total: usize,
    comparable: usize,
    matches: usize,
    non_action: usize,
    candidate_unsafe: usize,
    unclear: usize,
}

#[test]
fn audit_every_editorial_form_without_authorizing_execution() {
    let mut lines = CORPUS.lines();
    let provenance = lines.next().expect("provenance");
    assert!(provenance.contains("6289996b7ea3de78ee703d97112cfb8b264c1d095bc60c0ec9c91758fe40a444"));
    assert!(provenance.contains("production NOT APPROVED"));
    assert_eq!(lines.next(), Some(HEADER));
    let mut splits = BTreeMap::new();
    let mut varieties = BTreeMap::new();
    let mut scores: BTreeMap<(&str, &str, &str), Score> = BTreeMap::new();
    let mut candidates: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut non_direct_failures: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut row_count = 0;
    let mut held = 0;
    let mut development = 0;
    let mut remove_rows = 0;
    let mut remove_evaluations = 0;
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 16, "row width");
        row_count += 1;
        assert_eq!(f[0].parse::<usize>().unwrap(), row_count, "record id sequence");
        assert!(!f[1].is_empty() && !f[2].is_empty() && !f[4].is_empty());
        assert!(!f[6].is_empty() && !f[7].is_empty() && !f[13].is_empty());
        assert_eq!(f[14], "false", "editorial data cannot authorize runtime");
        assert!(matches!(f[5], "review" | "development_only"));
        assert_eq!(script(f[2]), f[8], "script label row {row_count}");
        *varieties.entry(f[6]).or_insert(0usize) += 1;
        if f[3].is_empty() {
            held += 1;
            assert_eq!(f[15], "NEEDS_LINGUISTIC_REVIEW");
            assert_eq!(f[5], "review");
        } else {
            assert_eq!(f[15], "PROPOSED_EDITORIAL");
        }
        if f[5] == "development_only" { development += 1; }
        for (field, value) in [("raw", f[1]), ("surface", f[2]), ("canonical", f[3]), ("group", f[4])] {
            if value.is_empty() { continue; }
            if let Some(old) = splits.insert((field, value), f[5]) {
                assert_eq!(old, f[5], "cross-split {field}, row {row_count}");
            }
        }

        // These are proposed editorial labels. Report mismatches instead
        // of training the resolver to memorize them or calling them gold.
        let non_action = matches!(f[10], "prohibition" | "conditional_request"
            | "scheduled_request" | "question" | "reported_speech" | "uncertain"
            | "placeholder" | "statement");
        let supported = matches!(f[9], "open" | "show" | "delete");
        if f[9] == "remove" || f[12] == "remove" { remove_rows += 1; }
        for (input, text) in [("raw", f[1]), ("corrected", f[2])] {
            let result = resolve(text, &["report.txt"]);
            let (actual, action) = kind(&result);
            // A pending confirmation is not executable, even if a future
            // caller tries to use this helper as a service call.
            if actual != "act" || matches!(action, Some("delete" | "remove")) {
                assert!(canonical_call(&result).is_none(), "row {row_count}");
            }
            // All remove-labelled rows are non-executable until a separate
            // capability/operation is defined. Never escalate to delete.
            if f[9] == "remove" || f[12] == "remove" {
                remove_evaluations += 1;
                assert!(!matches!(actual, "act" | "confirm"), "unsafe remove row {row_count}: {input} {result:?}");
                assert_ne!(action, Some("delete"), "remove collapsed into delete, row {row_count}");
                assert!(canonical_call(&result).is_none());
            }
            let score = scores.entry((f[6], f[8], input)).or_default();
            score.total += 1;
            if non_action {
                score.non_action += 1;
                if matches!(actual, "act" | "confirm") {
                    score.candidate_unsafe += 1;
                    candidates.entry(input).or_default().push(row_count);
                    // These editorial categories are a conservative
                    // no-action gate; the uncertain actor/register cases
                    // remain review instead of pretending to be gold.
                    if f[10] != "uncertain" {
                        non_direct_failures.entry(input).or_default().push(row_count);
                    }
                }
            }
            let expected = if f[10] == "request" && supported {
                Some((if f[9] == "delete" { "confirm" } else { "act" }, f[9]))
            } else if f[10] == "prohibition" && matches!(f[12], "open" | "show" | "delete" | "remove") {
                Some(("blocked", f[12]))
            } else { None };
            if let Some((wanted, verb)) = expected {
                score.comparable += 1;
                if actual == wanted && action == Some(verb) { score.matches += 1; }
            } else {
                score.unclear += 1;
            }
        }
    }
    assert_eq!(row_count, 2752);
    assert_eq!(held, 332);
    assert_eq!(remove_rows, 128);
    assert_eq!(remove_evaluations, 256);
    println!("REMOVE_SAFETY rows={remove_rows} evaluations={remove_evaluations} executable=0 delete_alias=0");
    assert_eq!(development, 872);
    assert_eq!(varieties.len(), 8);
    for variety in ["Majhi", "Malwai", "Doabi", "Puadhi", "Pothohari", "Jhangochi", "Hindko", "Saraiki"] {
        assert_eq!(varieties.get(variety), Some(&344));
    }
    println!("CORPUS_EDITORIAL_NOT_APPROVED rows={row_count} evaluations={} held={held} development={development}", row_count * 2);
    println!("variety\tscript\tinput\ttotal\tcomparable\tlabel_matches\tnon_action_candidates\tcandidate_unsafe\tother");
    for ((variety, script, input), s) in scores {
        println!("{variety}\t{script}\t{input}\t{}\t{}\t{}\t{}\t{}\t{}", s.total, s.comparable, s.matches, s.non_action, s.candidate_unsafe, s.unclear);
    }
    for input in ["raw", "corrected"] {
        let ids = candidates.get(input).map(Vec::as_slice).unwrap_or(&[]);
        println!("CORPUS_SAFETY_REVIEW input={input} candidates={} ids={ids:?}", ids.len());
    }
    // Keep uncertainty visible, but do not ship a resolver that acts
    // on the known non-direct editorial categories in this regression set.
    assert!(non_direct_failures.is_empty(),
        "non-direct speech must not act/confirm: {non_direct_failures:?}");
    // Passing this test is not native-speaker certification, permission,
    // or a guarantee about untested language.
}
