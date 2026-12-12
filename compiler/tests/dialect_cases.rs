// SPDX-License-Identifier: Apache-2.0
//! Dialect cases (owner order 2026-12-12): har boli da variant
//! ikko canonical intent deve; ambiguity/unknown te guess nahi.
//! Cases data file vich ne taan jo navi boli bina code badle
//! add ho sake. Per-boli native verification hale pending hai.
use nirmal::intent::{resolve, Intent, Resolution};

#[test]
fn dialect_cases_file() {
    let data = include_str!("fixtures/dialect-cases.tsv");
    let mut count = 0;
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
        assert_eq!(got, expected, "boli={boli} text={text}");
        count += 1;
    }
    assert!(count >= 15, "dialect cases ghatt ne: {count}");
}

fn name(intent: Intent) -> &'static str {
    match intent {
        Intent::Open => "open",
        Intent::Show => "show",
        Intent::Delete => "delete",
    }
}
