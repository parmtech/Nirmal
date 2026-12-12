// SPDX-License-Identifier: Apache-2.0
//! Deterministic dialect intent layer (v0.10 subset, owner dialect
//! requirement): har boli da variant ikko canonical intent deve;
//! sure na hove taan "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" puche bina act karna
//! banned hai. Eh formal compiler grammar to alag hai — dialect
//! alias formal keyword nahi bande (v0.10-19). Koi guess nahi:
//! unknown shabad abstain, do referent clarify, destructive hamesha
//! confirm, negation hamesha block. Same input + same context =
//! same result, hamesha.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Intent {
    Open,
    Show,
    Delete,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Unique intent + unique referent: safe to act.
    Act { intent: Intent, referent: String },
    /// Destructive: explicit confirmation required, zero side
    /// effects before it (v0.10-06).
    Confirm {
        intent: Intent,
        referent: String,
        question: String,
    },
    /// Ambiguous: ask, take no action (v0.10-05).
    Clarify {
        question: String,
        candidates: Vec<String>,
    },
    /// Negation blocks the prohibited action (v0.10-07).
    Blocked { intent: Intent },
    /// Unknown dialect word: abstain, never guess-execute
    /// (v0.10-15).
    Abstain {
        question: String,
        candidates: Vec<String>,
    },
}

/// Canonical verb aliases per intent. Data table, not code paths:
/// har ilaka/register/script da variant ikko canonical ID te janda
/// hai (Majhi/Malwai/Doabi/Puadhi forms, Roman, Shahmukhi,
/// code-switched English). Per-boli native verification hale
/// pending hai — eh table fixture-proven subset hai, coverage da
/// daava nahi.
const VERBS: &[(Intent, &[&str])] = &[
    (
        Intent::Open,
        &[
            "ਖੋਲ੍ਹ",
            "ਖੋਲ੍ਹੋ",
            "ਖੋਲ੍ਹਿਓ",
            "ਖੋਲ",
            "ਓਪਨ",
            "khol",
            "kholo",
            "open",
            "کھول",
            "کھولو",
            "खोलो",
        ],
    ),
    (
        Intent::Show,
        &[
            "ਵਿਖਾ",
            "ਦਿਖਾ",
            "ਵਿਖਾਓ",
            "ਦਿਖਾਓ",
            "ਵਿਖਾਇਓ",
            "ਵਖਾ",
            "vikha",
            "dikha",
            "show",
            "وکھا",
            "दिखाओ",
            "دکھا",
        ],
    ),
    (
        Intent::Delete,
        &[
            "ਡਿਲੀਟ",
            "ਮਿਟਾ",
            "ਮਿਟਾਓ",
            "ਮਿਟਾਇਓ",
            "ਹਟਾ",
            "ਹਟਾਓ",
            "delete",
            "mita",
            "hata",
            "ڈیلیٹ",
            "مٹا",
            "ہٹا",
        ],
    ),
];

const NEGATION: &[&str] = &[
    "ਨਾ",
    "ਨਹੀਂ",
    "ਨਈਂ",
    "ਨਈ",
    "ਨਹੀਓਂ",
    "ਕਦੇਨਾ",
    "ਬਿਲਕੁਲਨਾ",
    "ਮਤ",
    "na",
    "nahi",
    "nahin",
    "nai",
    "mat",
    "not",
    "never",
    "don't",
    "dont",
    "نہ",
    "نہیں",
    "نئیں",
    "مت",
    "नहीं",
    "ना",
    "मत",
];

/// Joined negation (v0.10-07 hor forms): ਨਾਖੋਲ੍ਹ / ਨਾਕਰੋ /
/// nakhol / نہکھول — negation prefix + verb/ਕਰ form ikko token
/// vich. Sirf known verb suffix te hi block, guess nahi:
/// filename jaan hor shabad prefix naal shuru hove taan nahi.
fn joined_negation(word: &str) -> bool {
    const PREFIXES: &[&str] = &["ਨਹੀਂ", "ਨਾ", "ਮਤ", "nahi", "na", "نہ", "مت", "ना"];
    const SUFFIXES: &[&str] = &[
        "ਕਰੀਂ", "ਕਰੋ", "ਕਰਨਾ", "ਕਰ", "karin", "karo", "karna", "kar", "کرو", "کر",
    ];
    for prefix in PREFIXES {
        if let Some(rest) = word.strip_prefix(prefix) {
            if !rest.is_empty()
                && (SUFFIXES.contains(&rest)
                    || VERBS.iter().any(|(_, aliases)| aliases.contains(&rest)))
            {
                return true;
            }
        }
    }
    false
}

/// Self-correction markers (v0.10-09): sirf marker to baad wala
/// intent chalda hai, pehla superseded discard.
const CORRECTION: &[&str] = &["ਸਗੋਂ", "ਬਲਕਿ", "actually", "sorry", "ਮਾਫ਼", "بلکہ"];

/// Reported speech / quotation markers (v0.10-10): eh direct
/// command nahi, execute bilkul nahi.
const REPORTED: &[&str] = &[
    "ਕਿਹਾ",
    "ਆਖਿਆ",
    "ਕਹਿੰਦਾ",
    "ਕਹਿੰਦੀ",
    "ਮਜ਼ਾਕ",
    "said",
    "کہا",
    "कहा",
];

/// Pronouns that need a unique context referent (v0.10-04:
/// ਇਹਨੂੰ/ਏਹਨੂੰ forms do not change intent or arguments).
const PRONOUNS: &[&str] = &[
    "ਇਹਨੂੰ",
    "ਏਹਨੂੰ",
    "ਇਹਨੂ",
    "ਉਹਨੂੰ",
    "ਓਹਨੂੰ",
    "ehnu",
    "ohnu",
    "ایہنوں",
    "اوہنوں",
    "ਇਹ",
    "ਓਹ",
    "ਉਹ",
];

fn tokens(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|t| t.trim_matches(|c: char| ".,!?;:\"'()[]{}".contains(c)))
        .filter(|t| !t.is_empty())
        .collect()
}

/// Clarification user di script vich, numbered choices naal
/// (v0.10-20). Short question, koi guess nahi.
fn question_for(text: &str, candidates: &[String]) -> String {
    let base = if text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)) {
        "تہاڈا مطلب ایہ سی؟"
    } else if text.chars().any(|c| c.is_ascii_alphabetic()) {
        "tuhada matlab eh si?"
    } else {
        "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"
    };
    if candidates.is_empty() {
        return base.to_string();
    }
    let numbered: Vec<String> = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}) {c}", i + 1))
        .collect();
    format!("{base} {}", numbered.join(" "))
}

/// Identical allowlisted service call har variant layi
/// (v0.10-18): same intent + byte-exact referent = same call.
pub fn canonical_call(resolution: &Resolution) -> Option<String> {
    let (intent, referent) = match resolution {
        Resolution::Act { intent, referent } => (intent, referent),
        Resolution::Confirm {
            intent, referent, ..
        } => (intent, referent),
        _ => return None,
    };
    let name = match intent {
        Intent::Open => "open",
        Intent::Show => "show",
        Intent::Delete => "delete",
    };
    Some(format!("{name}({referent:?})"))
}

/// Number preservation (v0.10-12): Gurmukhi/ASCII/Shahmukhi digits
/// te dialect number words ikko canonical value den, original
/// token bilkul nahi badalda (byte-exact identity alag hai).
pub fn canonical_number(token: &str) -> Option<u64> {
    const WORDS: &[(&str, u64)] = &[
        ("ਇੱਕ", 1),
        ("ਇਕ", 1),
        ("ik", 1),
        ("one", 1),
        ("ایک", 1),
        ("ਦੋ", 2),
        ("do", 2),
        ("two", 2),
        ("دو", 2),
        ("ਤਿੰਨ", 3),
        ("tin", 3),
        ("three", 3),
        ("تین", 3),
        ("ਚਾਰ", 4),
        ("char", 4),
        ("four", 4),
        ("چار", 4),
        ("ਪੰਜ", 5),
        ("panj", 5),
        ("five", 5),
        ("پنج", 5),
    ];
    if let Some((_, value)) = WORDS.iter().find(|(word, _)| *word == token) {
        return Some(*value);
    }
    let mut value: u64 = 0;
    let mut any = false;
    for c in token.chars() {
        let digit = match c {
            '0'..='9' => c as u64 - '0' as u64,
            '\u{a66}'..='\u{a6f}' => c as u64 - 0xa66,
            '\u{6f0}'..='\u{6f9}' => c as u64 - 0x6f0,
            _ => return None,
        };
        value = value.checked_mul(10)?.checked_add(digit)?;
        any = true;
    }
    any.then_some(value)
}

/// Per-variety scoring (v0.10-16): har boli da result alag,
/// average failing dialect nu lukaa nahi sakda.
pub fn score_by_variety(fixtures: &[(&str, &str, &[&str], Intent)]) -> Vec<(String, usize, usize)> {
    let mut scores: Vec<(String, usize, usize)> = Vec::new();
    for (variety, text, referents, expected) in fixtures {
        let passed = matches!(
            resolve(text, referents),
            Resolution::Act { intent, .. } | Resolution::Confirm { intent, .. }
                if intent == *expected
        );
        match scores.iter_mut().find(|(name, _, _)| name == variety) {
            Some((_, pass, total)) => {
                *pass += usize::from(passed);
                *total += 1;
            }
            None => scores.push((variety.to_string(), usize::from(passed), 1)),
        }
    }
    scores
}

/// Resolve one natural request against the known referents
/// (byte-exact names; linguistic equivalence never renames a file,
/// v0.10-11). Deterministic: no scores, no guessing.
pub fn resolve(text: &str, referents: &[&str]) -> Resolution {
    let all_words = tokens(text);
    // Reported speech / quotation: direct command nahi (v0.10-10).
    if text.contains('"')
        || text.contains('\u{201c}')
        || all_words.iter().any(|w| REPORTED.contains(w))
    {
        return Resolution::Abstain {
            question: question_for(text, &[]),
            candidates: vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()],
        };
    }
    // Self-correction (v0.10-09): intent/negation sirf aakhri
    // correction marker to baad; referent pehla vi chal sakda hai.
    let start = all_words
        .iter()
        .rposition(|w| CORRECTION.contains(w))
        .map_or(0, |i| i + 1);
    let words = &all_words[start..];
    // Bitmask + negation ikko pass vich, koi allocation nahi
    // (per-part best, E24/E25). Hyphen/ZWNJ forms: ਨਾ-ਕਰੀਂ,
    // na-khol, نہ‌کھول — parts sirf verb/negation layi vekho,
    // referent byte-exact original token hi rehnda hai.
    let mut mask: u8 = 0;
    let mut negated = false;
    for word in words {
        // Byte-exact referent token linguistic parse nahi hunda:
        // na-report.txt vich 'na' negation nahi hai.
        if referents.contains(word) {
            continue;
        }
        for part in word.split(['-', '\u{200c}', '\u{200d}']) {
            if NEGATION.contains(&part) || joined_negation(part) {
                negated = true;
            }
            for (i, (_, aliases)) in VERBS.iter().enumerate() {
                if aliases.contains(&part) {
                    mask |= 1 << i;
                }
            }
            // Joined form vich verb suffix vi intent dinda hai,
            // taan Blocked sahi intent naal aave.
            for prefix in ["ਨਹੀਂ", "ਨਾ", "ਮਤ", "nahi", "na", "نہ", "مت", "ना"] {
                if let Some(rest) = part.strip_prefix(prefix) {
                    for (i, (_, aliases)) in VERBS.iter().enumerate() {
                        if aliases.contains(&rest) {
                            mask |= 1 << i;
                        }
                    }
                }
            }
        }
    }
    let intent = match mask {
        0 => {
            let candidates = vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()];
            return Resolution::Abstain {
                question: question_for(text, &candidates),
                candidates,
            };
        }
        1 | 2 | 4 => VERBS[mask.trailing_zeros() as usize].0,
        _ => {
            let candidates: Vec<String> = VERBS
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, (intent, _))| format!("{intent:?}"))
                .collect();
            return Resolution::Clarify {
                question: question_for(text, &candidates),
                candidates,
            };
        }
    };
    if negated {
        return Resolution::Blocked { intent };
    }
    // Explicit referent: byte-exact token match only.
    let find_explicit = |pool: &[&str]| {
        let mut found: Option<&str> = None;
        let mut count = 0usize;
        for referent in referents {
            if pool.contains(referent) {
                found = Some(referent);
                count += 1;
            }
        }
        (found, count)
    };
    let (mut explicit, mut explicit_count) = find_explicit(words);
    if explicit_count == 0 {
        (explicit, explicit_count) = find_explicit(&all_words);
    }
    let referent = match (explicit, explicit_count) {
        (Some(one), 1) => one.to_string(),
        (None, 0) if referents.len() == 1 => referents[0].to_string(),
        _ => {
            let candidates: Vec<String> = referents.iter().map(|r| r.to_string()).collect();
            return Resolution::Clarify {
                question: question_for(text, &candidates),
                candidates,
            };
        }
    };
    let _ = PRONOUNS; // pronoun presence never changes the result:
                      // unique context resolves, else clarify above.
    if intent == Intent::Delete {
        Resolution::Confirm {
            intent,
            question: format!("{referent} ਮਿਟਾਵਾਂ? {}", question_for(text, &[])),
            referent,
        }
    } else {
        Resolution::Act { intent, referent }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialect_variants_same_open_intent() {
        // v0.10-01/03/04 fixtures: same OPEN, unique referent.
        for text in [
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ",
            "ehnu khol de",
            "ایہنوں کھول دے",
        ] {
            assert_eq!(
                resolve(text, &["report.txt"]),
                Resolution::Act {
                    intent: Intent::Open,
                    referent: "report.txt".into()
                },
                "{text}"
            );
        }
        for text in ["ਓਹ ਵਾਲੀ ਫਾਇਲ ਵਿਖਾ", "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ"]
        {
            assert_eq!(
                resolve(text, &["report.txt"]),
                Resolution::Act {
                    intent: Intent::Show,
                    referent: "report.txt".into()
                },
                "{text}"
            );
        }
    }

    #[test]
    fn ambiguity_clarifies_and_destructive_confirms() {
        // v0.10-05: two referents, no action.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Clarify { .. }
        ));
        // v0.10-06: delete always confirms first.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਡਿਲੀਟ ਕਰ ਦੇ", &["a.txt"]),
            Resolution::Confirm {
                intent: Intent::Delete,
                ..
            }
        ));
        // Explicit byte-exact referent resolves among many.
        assert_eq!(
            resolve("b.txt ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "b.txt".into()
            }
        );
    }

    #[test]
    fn negation_blocks_and_unknown_abstains() {
        // v0.10-07 fixtures.
        for text in ["ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ", "delete ਨਾ ਕਰੀਂ", "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ"]
        {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Blocked { .. }),
                "{text}"
            );
        }
        // v0.10-07 hor forms: joined/hyphen/ZWNJ/code-switch
        // negation har script vich block, intent sahi.
        for (text, intent) in [
            ("a.txt ਨਾਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਨਾ-ਕਰੀਂ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt na-khol", Intent::Open),
            ("a.txt nakhol", Intent::Open),
            ("a.txt نہ‌کھول", Intent::Open),
            ("don't open a.txt", Intent::Open),
            ("do not delete a.txt", Intent::Delete),
            ("a.txt ਕਦੇਨਾ ਮਿਟਾ", Intent::Delete),
            ("a.txt मत खोलो", Intent::Open),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // Negation-prefix filename guess nahi: na-report.txt
        // byte-exact referent, block nahi.
        assert_eq!(
            resolve("na-report.txt ਖੋਲ੍ਹ ਦੇ", &["na-report.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "na-report.txt".into()
            }
        );
        // v0.10-15: unknown word, never guess.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਝੂਮਰ ਕਰ ਦੇ", &["a.txt"]),
            Resolution::Abstain { .. }
        ));
    }

    #[test]
    fn correction_reported_and_honorific() {
        // v0.10-09: superseded intent + negation discarded.
        assert_eq!(
            resolve("a.txt ਖੋਲ੍ਹ ਨਹੀਂ, ਸਗੋਂ ਵਿਖਾ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Act {
                intent: Intent::Show,
                referent: "a.txt".into()
            }
        );
        // v0.10-10: reported/quoted speech never executes.
        for text in [
            "ਉਸਨੇ ਕਿਹਾ ਫਾਇਲ ਡਿਲੀਟ ਕਰ ਦੇ",
            "\"a.txt ਖੋਲ੍ਹ ਦੇ\"",
            "ohne keha file delete kar de said",
        ] {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Abstain { .. }),
                "{text}"
            );
        }
        // v0.10-13: honorific/informal same intent, delete hale
        // confirm (privilege change nahi).
        assert_eq!(
            resolve("ਜੀ ਸਾਹਿਬ, ਕਿਰਪਾ ਕਰਕੇ a.txt ਖੋਲ੍ਹਿਓ", &["a.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "a.txt".into()
            }
        );
        assert!(matches!(
            resolve("ਜੀ, a.txt ਮਿਟਾਇਓ", &["a.txt"]),
            Resolution::Confirm {
                intent: Intent::Delete,
                ..
            }
        ));
        // v0.10-07 hor forms: ਨਾ ਕਰੋ / ਮਤ / نہ کرو block.
        for text in ["a.txt ਨਾ ਕਰੋ ਖੋਲ੍ਹ", "a.txt ਮਤ ਖੋਲ੍ਹ", "a.txt نہ کھول"]
        {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Blocked { .. }),
                "{text}"
            );
        }
    }

    #[test]
    fn byte_exact_word_order_and_canonical_call() {
        // v0.10-11: linguistic equivalence filename merge nahi kardi.
        let files = ["report.txt", "Report.txt", "ਰਿਪੋਰਟ.txt", "2.txt", "੨.txt"];
        for name in files {
            let text = format!("{name} ਖੋਲ੍ਹ ਦੇ");
            assert_eq!(
                resolve(&text, &files),
                Resolution::Act {
                    intent: Intent::Open,
                    referent: name.into()
                }
            );
        }
        // v0.10-14: word order free, omitted referent unique hi.
        for text in ["ਖੋਲ੍ਹ ਦੇ a.txt", "a.txt ਦੇ ਖੋਲ੍ਹ", "ਦੇ ਖੋਲ੍ਹ a.txt"]
        {
            assert!(matches!(
                resolve(text, &["a.txt", "b.txt"]),
                Resolution::Act {
                    intent: Intent::Open,
                    ..
                }
            ));
        }
        assert!(matches!(
            resolve("ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Clarify { .. }
        ));
        // v0.10-08/18: code-switch variants, identical service call.
        let calls: Vec<Option<String>> = [
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ehnu open kar de",
            "ایہنوں کھول دے",
            "a.txt खोलो",
            "compiler file a.txt open karo",
        ]
        .iter()
        .map(|text| canonical_call(&resolve(text, &["a.txt"])))
        .collect();
        assert!(calls
            .iter()
            .all(|c| c.as_deref() == Some("open(\"a.txt\")")));
        // v0.10-12: numbers canonical, original identity alag.
        assert_eq!(canonical_number("੨"), Some(2));
        assert_eq!(canonical_number("2"), Some(2));
        assert_eq!(canonical_number("ਦੋ"), Some(2));
        assert_eq!(canonical_number("۲"), Some(2));
        assert_eq!(canonical_number("ਝੂਮਰ"), None);
    }

    #[test]
    fn clarification_script_and_per_variety() {
        // v0.10-20: script-matched, numbered choices.
        let Resolution::Clarify { question, .. } = resolve("ehnu khol de", &["a.txt", "b.txt"])
        else {
            panic!("clarify expected");
        };
        assert!(question.starts_with("tuhada matlab eh si? 1) a.txt 2) b.txt"));
        let Resolution::Clarify { question, .. } = resolve("ایہنوں کھول دے", &["a.txt", "b.txt"])
        else {
            panic!("clarify expected");
        };
        assert!(question.contains("1) a.txt"));
        // v0.10-16: failing variety average vich nahi lukdi.
        let scores = score_by_variety(&[
            ("Majhi", "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &["a.txt"], Intent::Open),
            ("Malwai", "ਇਹਨੂੰ ਝੂਮਰ ਕਰ ਦੇ", &["a.txt"], Intent::Open),
            ("Roman", "ehnu khol de", &["a.txt"], Intent::Open),
        ]);
        assert_eq!(
            scores,
            vec![
                ("Majhi".to_string(), 1, 1),
                ("Malwai".to_string(), 0, 1),
                ("Roman".to_string(), 1, 1),
            ]
        );
        // v0.10-19: dialect alias formal keyword nahi banda.
        assert!(crate::parser::parse("open ਮੁੱਖ() {}").is_err());
        assert!(crate::parser::parse("ਓਪਨ ਮੁੱਖ() {}").is_err());
        assert!(crate::parser::parse("ਕੰਮ ਖੋਲ੍ਹ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }").is_ok());
    }
}
