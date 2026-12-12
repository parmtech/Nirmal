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
        &["ਖੋਲ੍ਹ", "ਖੋਲ੍ਹੋ", "ਖੋਲ", "ਓਪਨ", "khol", "kholo", "open", "کھول", "کھولو"],
    ),
    (
        Intent::Show,
        &[
            "ਵਿਖਾ", "ਦਿਖਾ", "ਵਿਖਾਓ", "ਦਿਖਾਓ", "ਵਖਾ", "vikha", "dikha", "show", "وکھا",
            "دکھا",
        ],
    ),
    (
        Intent::Delete,
        &[
            "ਡਿਲੀਟ", "ਮਿਟਾ", "ਮਿਟਾਓ", "ਹਟਾ", "ਹਟਾਓ", "delete", "mita", "hata", "ڈیلیٹ",
            "مٹا", "ہٹا",
        ],
    ),
];

const NEGATION: &[&str] = &["ਨਾ", "ਨਹੀਂ", "ਨਈਂ", "na", "nahi", "نہ", "نہیں"];

/// Pronouns that need a unique context referent (v0.10-04:
/// ਇਹਨੂੰ/ਏਹਨੂੰ forms do not change intent or arguments).
const PRONOUNS: &[&str] = &[
    "ਇਹਨੂੰ", "ਏਹਨੂੰ", "ਇਹਨੂ", "ਉਹਨੂੰ", "ਓਹਨੂੰ", "ehnu", "ohnu", "ایہنوں", "اوہنوں",
    "ਇਹ", "ਓਹ", "ਉਹ",
];

fn tokens(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|t| t.trim_matches(|c: char| ".,!?;:\"'()[]{}".contains(c)))
        .filter(|t| !t.is_empty())
        .collect()
}

/// Resolve one natural request against the known referents
/// (byte-exact names; linguistic equivalence never renames a file,
/// v0.10-11). Deterministic: no scores, no guessing.
pub fn resolve(text: &str, referents: &[&str]) -> Resolution {
    let words = tokens(text);
    let mut intents: Vec<Intent> = Vec::new();
    for word in &words {
        for (intent, aliases) in VERBS {
            if aliases.contains(word) && !intents.contains(intent) {
                intents.push(*intent);
            }
        }
    }
    let question = "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?".to_string();
    let intent = match intents.as_slice() {
        [] => {
                return Resolution::Abstain {
                    question,
                    candidates: vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()],
                }
            }
        [one] => *one,
        _ => {
            return Resolution::Clarify {
                question,
                candidates: intents.iter().map(|i| format!("{i:?}")).collect(),
            }
        }
    };
    if words.iter().any(|w| NEGATION.contains(w)) {
        return Resolution::Blocked { intent };
    }
    // Explicit referent: byte-exact token match only.
    let explicit: Vec<&str> = referents
        .iter()
        .copied()
        .filter(|r| words.contains(r))
        .collect();
    let referent = match explicit.as_slice() {
        [one] => one.to_string(),
        [] if referents.len() == 1 => referents[0].to_string(),
        _ => {
            return Resolution::Clarify {
                question,
                candidates: referents.iter().map(|r| r.to_string()).collect(),
            }
        }
    };
    let _ = PRONOUNS; // pronoun presence never changes the result:
                      // unique context resolves, else clarify above.
    if intent == Intent::Delete {
        Resolution::Confirm {
            intent,
            question: format!("{referent} ਮਿਟਾਵਾਂ? {question}"),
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
        for text in ["ਓਹ ਵਾਲੀ ਫਾਇਲ ਵਿਖਾ", "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ"] {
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
        for text in ["ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ", "delete ਨਾ ਕਰੀਂ", "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ"] {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Blocked { .. }),
                "{text}"
            );
        }
        // v0.10-15: unknown word, never guess.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਝੂਮਰ ਕਰ ਦੇ", &["a.txt"]),
            Resolution::Abstain { .. }
        ));
    }
}
