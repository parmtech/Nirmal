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

#[test]
fn dialect_script_equivalence() {
    // v0.10-03: Gurmukhi/Shahmukhi/Roman/Devanagari ikko
    // request ikko canonical intent + referent deve; group
    // andar koi form alag resolve hove taan fail. Original
    // text resolve ton baad byte-exact ohi rahe.
    let data = include_str!("fixtures/dialect-script-equiv.tsv");
    let mut groups: BTreeMap<String, String> = BTreeMap::new();
    let mut total = 0usize;
    for line in data.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 2, "bad equiv line: {line}");
        let (group, text) = (fields[0], fields[1]);
        let original = text.to_string();
        let resolution = resolve(text, &["report.txt"]);
        assert_eq!(text, original, "original text badal gaya");
        let got = match &resolution {
            Resolution::Act { intent, referent } => {
                assert_eq!(referent, "report.txt");
                format!("act:{}", name(*intent))
            }
            Resolution::Confirm {
                intent, referent, ..
            } => {
                assert_eq!(referent, "report.txt");
                format!("confirm:{}", name(*intent))
            }
            Resolution::Blocked { intent } => format!("blocked:{}", name(*intent)),
            Resolution::Clarify { .. } => "clarify".to_string(),
            Resolution::Abstain { .. } => "abstain".to_string(),
        };
        // group naam hi expected canonical result hai
        let expected = if group.contains('-') {
            let (kind, intent) = group.split_once('-').unwrap();
            if kind == "blocked" {
                format!("blocked:{intent}")
            } else {
                "abstain".to_string()
            }
        } else if group == "delete" {
            "confirm:delete".to_string()
        } else {
            format!("act:{group}")
        };
        assert_eq!(got, expected, "group={group} text={text}");
        match groups.get(group) {
            Some(prev) => assert_eq!(&got, prev, "group {group} andar farak"),
            None => {
                groups.insert(group.to_string(), got);
            }
        }
        total += 1;
    }
    assert!(total >= 20, "equiv cases ghatt ne: {total}");
    assert!(groups.len() >= 6, "equiv groups ghatt ne");
}

#[test]
fn dialect_open_unique_referent() {
    // v0.10-01: Majhi/Malwai/Doabi/Puadhi OPEN ikko typed
    // intent. Ik candidate: act. Do candidate + byte-exact
    // naam: ohi referent. Do candidate bina naam: clarify,
    // kadey guess-act nahi. Per-boli score alag.
    let data = include_str!("fixtures/dialect-open-referent.tsv");
    let mut bolis = 0usize;
    for line in data.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 3, "bad referent line: {line}");
        let (boli, pronoun, named) = (f[0], f[1], f[2]);
        let act = |referent: &str| Resolution::Act {
            intent: Intent::Open,
            referent: referent.into(),
        };
        assert_eq!(
            resolve(pronoun, &["report.txt"]),
            act("report.txt"),
            "boli={boli} ik candidate"
        );
        assert_eq!(
            resolve(&named.replace("FILE", "b.txt"), &["a.txt", "b.txt"]),
            act("b.txt"),
            "boli={boli} named referent"
        );
        assert!(
            matches!(
                resolve(pronoun, &["a.txt", "b.txt"]),
                Resolution::Clarify { .. }
            ),
            "boli={boli} bina naam guess nahi"
        );
        bolis += 1;
    }
    assert_eq!(bolis, 4, "chaar boli chahidi: {bolis}");
}

#[test]
fn dialect_open_unique_referent_west() {
    // v0.10-02: Pothohari/Jhangochi OPEN ikko typed intent;
    // Hindko/Saraiki separately labeled tracks, score alag
    // (average failing boli nahi lukaa sakda). Forms
    // PROPOSED fixture subset, native pending (v0.10-17).
    let data = include_str!("fixtures/dialect-open-referent2.tsv");
    let mut tracks: Vec<&str> = Vec::new();
    for line in data.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 4, "bad referent2 line: {line}");
        let (boli, track, pronoun, named) = (f[0], f[1], f[2], f[3]);
        let act = |referent: &str| Resolution::Act {
            intent: Intent::Open,
            referent: referent.into(),
        };
        assert_eq!(
            resolve(pronoun, &["report.txt"]),
            act("report.txt"),
            "boli={boli} track={track} ik candidate"
        );
        assert_eq!(
            resolve(&named.replace("FILE", "b.txt"), &["a.txt", "b.txt"]),
            act("b.txt"),
            "boli={boli} track={track} named referent"
        );
        assert!(
            matches!(
                resolve(pronoun, &["a.txt", "b.txt"]),
                Resolution::Clarify { .. }
            ),
            "boli={boli} track={track} bina naam guess nahi"
        );
        tracks.push(track);
    }
    assert_eq!(tracks.len(), 4, "chaar boli chahidi");
    assert!(tracks.contains(&"hindko-track"), "hindko alag track");
    assert!(tracks.contains(&"saraiki-track"), "saraiki alag track");
}


#[test]
fn dialect_native_intake_validator() {
    // v0.10-17 protocol harness: intake rows SYNTHETIC example
    // ne, native coverage daava nahi. Validator asli native
    // data layi tayyar hai: per-boli >=2 speaker, speaker id
    // ik boli naal hi, intake text training fixture ton alag
    // (held-out disjoint), per-boli score alag, safety
    // invariant (expected non-act te kadey act nahi).
    let training: std::collections::BTreeSet<&str> =
        include_str!("fixtures/dialect-cases.tsv")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split('\t').nth(1))
            .collect();
    let mut speakers: BTreeMap<String, std::collections::BTreeSet<String>> =
        BTreeMap::new();
    let mut speaker_boli: BTreeMap<String, String> = BTreeMap::new();
    let mut score: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for line in include_str!("fixtures/dialect-native-intake.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 5, "bad intake line: {line}");
        let (boli, speaker, _script, text, expected) = (f[0], f[1], f[2], f[3], f[4]);
        assert!(
            !training.contains(text),
            "intake text training vich hai, held-out nahi: {text}"
        );
        match speaker_boli.get(speaker) {
            Some(prev) => assert_eq!(prev, boli, "speaker {speaker} do boli"),
            None => {
                speaker_boli.insert(speaker.into(), boli.into());
            }
        }
        speakers
            .entry(boli.into())
            .or_default()
            .insert(speaker.into());
        let got = match resolve(text, &["report.txt"]) {
            Resolution::Act { intent, .. } => format!("act:{}", name(intent)),
            Resolution::Confirm { intent, .. } => format!("confirm:{}", name(intent)),
            Resolution::Blocked { intent } => format!("blocked:{}", name(intent)),
            Resolution::Clarify { .. } => "clarify".to_string(),
            Resolution::Abstain { .. } => "abstain".to_string(),
        };
        if !expected.starts_with("act:") && !expected.starts_with("confirm:") {
            assert!(
                !got.starts_with("act:") && !got.starts_with("confirm:"),
                "unsafe act boli={boli} text={text} got={got}"
            );
        }
        let e = score.entry(boli.into()).or_default();
        e.1 += 1;
        assert_eq!(got, expected, "boli={boli} text={text}");
        e.0 += 1;
    }
    assert!(score.len() >= 4, "intake boli ghatt ne");
    for (boli, sp) in &speakers {
        assert!(sp.len() >= 2, "boli {boli} speaker ghatt ne: {}", sp.len());
        let (pass, all) = score[boli];
        assert_eq!(pass, all, "boli {boli} score {pass}/{all}");
    }
}

fn name(intent: Intent) -> &'static str {
    match intent {
        Intent::Open => "open",
        Intent::Show => "show",
        Intent::Delete => "delete",
        Intent::Remove => "remove",
    }
}
