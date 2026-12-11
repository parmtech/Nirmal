// SPDX-License-Identifier: Apache-2.0
//! A complete clause is required. A missing noun remains unresolved until
//! the dialogue layer checks the focus and the speaker's context.
use super::{Clause, Mode, Owner, Topic};

fn demonstrative(words: &[&str]) -> bool {
    matches!(
        words.first().copied(),
        Some("ਇਹ" | "ਏਹ" | "ਆਹ" | "eh" | "ehh" | "aih" | "ایہ" | "ایہہ" | "यह" | "एह")
    )
}

fn honorific(words: &[&str]) -> bool {
    matches!(
        words.first().map(|s| s.trim_end_matches([',', '،'])),
        Some("ਮਹਾਰਾਜ" | "maharaj" | "مہاراج" | "महाराज")
    )
}

fn noun(word: &str) -> Option<Topic> {
    match word {
        "ਕੱਪ" | "ਕਪ" | "cup" | "kapp" | "kap" | "کپ" | "کپّ" | "कप" | "कप्प" => {
            Some(Topic::Cup)
        }
        "ਚਾਹ" | "ਚਾ" | "tea" | "cha" | "chah" | "chaah" | "chai" | "چاہ" | "چا" | "چائے"
        | "चाय" => Some(Topic::Tea),
        _ => None,
    }
}

/// The head of ਚਾਹ ਦਾ ਕੱਪ is the cup. A bare noun can also answer a
/// clarification, but only if it consumes the entire reply.
pub(super) fn named_topic(words: &[&str]) -> Option<Topic> {
    let words = if demonstrative(words) {
        &words[1..]
    } else {
        words
    };
    match words {
        [name] => noun(name),
        [liquid, "ਦਾ" | "da" | "دا" | "दा", vessel]
            if noun(liquid) == Some(Topic::Tea) && noun(vessel) == Some(Topic::Cup) =>
        {
            Some(Topic::Cup)
        }
        ["tea", "cup"] | ["cup", "of", "tea"] => Some(Topic::Cup),
        _ => None,
    }
}

fn genitive(word: &str) -> bool {
    matches!(word, "ਦਾ" | "ਦੀ" | "da" | "di" | "دا" | "دی" | "दा" | "दी")
}

pub(super) fn parse(words: &[&str], question: bool) -> Option<Clause> {
    let mut w = words;
    let greeting = honorific(w);
    if greeting {
        w = &w[1..];
        if !words[0].ends_with([',', '،']) && !demonstrative(w) {
            // A proper name can itself be a subject.
            return None;
        }
    }
    let polar = matches!(w.first().copied(), Some("ਕੀ" | "ki" | "kee" | "کی" | "की"));
    if polar {
        w = &w[1..];
    }
    if demonstrative(w) {
        w = &w[1..];
        if !greeting && honorific(w) {
            w = &w[1..];
        }
    }

    let (w, copula) = match w {
        [rest @ .., "ਏ" | "ਐ" | "ਆ" | "ਹੈ" | "ਵਾ" | "ਆਂ" | "ae" | "a" | "aa" | "e" | "hai" | "ay" | "اے"
        | "آ" | "ہے" | "ऐ" | "है" | "आ"] => (rest, true),
        _ => (w, false),
    };
    let (w, negative) = match w {
        [rest @ .., "ਨਹੀਂ" | "ਨਹੀ" | "ਨਈਂ" | "ਨੀ" | "nahi" | "nahin" | "nai" | "نہیں" | "نئیں" | "नहीं"] => {
            (rest, true)
        }
        _ => (w, false),
    };
    let w = match w {
        [rest @ .., "ਹੀ" | "ਈ" | "hi" | "hee" | "ہی" | "ही"] => rest,
        _ => w,
    };

    // Accept both ਕੱਪ ਮੇਰਾ and ਮੇਰਾ ਕੱਪ. Avoid reattaching ਮੇਰੀ to the
    // cup in ਮੇਰੀ ਚਾਹ ਦਾ ਕੱਪ, where it can instead modify the tea.
    let last = *w.last()?;
    let (topic, relation) = if let Some(head) = noun(last) {
        (Some(head), &w[..w.len() - 1])
    } else {
        let width = if genitive(last) { 2 } else { 1 };
        let (subject, relation) = w.split_at(w.len().checked_sub(width)?);
        let subject = match subject {
            [rest @ .., "ਤਾਂ" | "ਤਾ" | "taan" | "تاں"] => rest,
            _ => subject,
        };
        if demonstrative(subject) {
            return None;
        }
        let topic = if subject.is_empty() {
            None
        } else {
            Some(named_topic(subject)?)
        };
        (topic, relation)
    };
    let owner = match relation {
        ["ਮੇਰਾ" | "ਮੇਰੀ" | "mera" | "meri" | "میرا" | "میری" | "मेरा" | "मेरी"] => {
            Some(Owner::Personal)
        }
        ["ਸਾਡਾ" | "ਸਾਡੀ" | "sada" | "sadda" | "saada" | "sadi" | "saddi" | "saadi" | "ساڈا"
        | "ساڈی" | "साडा" | "साडी"] => Some(Owner::Group),
        ["ਆਪਣਾ" | "ਆਪਣੀ" | "apna" | "apni" | "aapna" | "aapni" | "اپنا" | "اپنی" | "अपणा"
        | "अपणी"] => Some(Owner::Own),
        ["ਦਾਸ" | "das" | "daas" | "داس" | "दास", link] if genitive(link) => {
            Some(Owner::Das)
        }
        ["ਕਿਹਦਾ" | "ਕਿਹਦੀ" | "ਕੀਹਦਾ" | "ਕੀਹਦੀ" | "ਕਿਸਦਾ" | "ਕਿਸਦੀ" | "kihda" | "kihdi" | "kisda"
        | "kisdi" | "کیہدا" | "کیہدی" | "किहदा" | "किहदी"] => None,
        ["ਕਿਸ" | "kis" | "کس" | "किस", link] if genitive(link) => None,
        _ => return None,
    };

    let mode = match (owner, negative, question || polar) {
        // Negative questions need a representation of both forms.
        (None, true, _) | (_, true, true) => return None,
        (None, false, _) => Mode::AskWho,
        (_, false, true) => Mode::Ask,
        (_, true, false) => Mode::Deny,
        (_, false, false) if copula => Mode::Assert,
        _ => return None,
    };
    Some(Clause { topic, owner, mode })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<Clause> {
        let words: Vec<_> = text
            .trim_end_matches(['?', '؟'])
            .split_whitespace()
            .collect();
        parse(&words, text.ends_with(['?', '؟']))
    }

    #[test]
    fn compound_head_and_elliptical_replies() {
        for noun in [
            "ਚਾਹ ਦਾ ਕੱਪ",
            "ਕੱਪ",
            "cup",
            "tea cup",
            "cup of tea",
            "cha da cup",
            "چاہ دا کپ",
        ] {
            let phrase = format!("ਇਹ {noun} ਤਾਂ ਮੇਰਾ ਹੀ ਏ");
            assert_eq!(
                read(&phrase),
                Some(Clause {
                    topic: Some(Topic::Cup),
                    owner: Some(Owner::Personal),
                    mode: Mode::Assert
                }),
                "{phrase}"
            );
        }
        for (phrase, topic) in [
            ("ਇਹ ਚਾਹ ਦਾ ਕੱਪ ਮੇਰਾ ਹੈ", Some(Topic::Cup)),
            ("ਇਹ ਮੇਰਾ ਕੱਪ ਹੈ", Some(Topic::Cup)),
            ("ਇਹ ਚਾਹ ਮੇਰੀ ਆ", Some(Topic::Tea)),
            ("ਚਾਹ ਮੇਰੀ ਆ", Some(Topic::Tea)),
            ("چاہ میری اے", Some(Topic::Tea)),
            ("चाय मेरी है", Some(Topic::Tea)),
            ("eh meri tea aa", Some(Topic::Tea)),
            ("ਮੇਰੀ ਆ", None),
            ("میرا اے", None),
        ] {
            assert_eq!(
                read(phrase),
                Some(Clause {
                    topic,
                    owner: Some(Owner::Personal),
                    mode: Mode::Assert
                }),
                "{phrase}"
            );
        }
    }

    #[test]
    fn discourse_roles_are_left_to_the_dialogue() {
        for (phrase, who) in [
            ("ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ", Owner::Group),
            ("ਇਹ ਮਹਾਰਾਜ ਸਾਡਾ ਹੈ", Owner::Group),
            ("ساڈا اے", Owner::Group),
            ("ਆਪਣਾ ਹੀ ਆ", Owner::Own),
            ("ਆਪਣਾ ਈ ਆ", Owner::Own),
            ("ਇਹ ਆਪਣੀ ਆ", Owner::Own),
            ("ਇਹ ਦਾਸ ਦਾ ਹੈ", Owner::Das),
            ("ਦਾਸ ਦਾ ਏ", Owner::Das),
            ("eh daas da ae", Owner::Das),
        ] {
            assert_eq!(
                read(phrase),
                Some(Clause {
                    topic: None,
                    owner: Some(who),
                    mode: Mode::Assert
                }),
                "{phrase}"
            );
        }
    }

    #[test]
    fn who_polar_and_denial_stay_distinct() {
        for (phrase, topic) in [
            ("ਇਹ ਕੱਪ ਕਿਸ ਦਾ ਹੈ?", Some(Topic::Cup)),
            ("ਚਾਹ ਕਿਹਦੀ ਆ?", Some(Topic::Tea)),
            ("چاہ کس دی اے؟", Some(Topic::Tea)),
            ("ਇਹ ਕਿਹਦਾ ਏ?", None),
            ("kis da cup ae", Some(Topic::Cup)),
        ] {
            assert_eq!(
                read(phrase),
                Some(Clause {
                    topic,
                    owner: None,
                    mode: Mode::AskWho
                }),
                "{phrase}"
            );
        }
        for phrase in ["ਕੀ ਇਹ ਮੇਰਾ ਏ", "ਮੇਰਾ ਏ?", "میرا اے؟", "ki eh mera ae?"]
        {
            assert_eq!(read(phrase).unwrap().mode, Mode::Ask, "{phrase}");
        }
        for phrase in ["ਇਹ ਮੇਰਾ ਨਹੀਂ", "ਚਾਹ ਮੇਰੀ ਨਹੀਂ ਏ", "cup mera nahi"]
        {
            assert_eq!(read(phrase).unwrap().mode, Mode::Deny, "{phrase}");
        }
    }

    #[test]
    fn abstain_on_unclear_scope_and_other_speech() {
        for phrase in [
            "",
            "ਦਾ",
            "ਕੱਪ",
            "ਕੱਪ ਮੇਰਾ",
            "ਇਹ ਇਹ ਕੱਪ ਮੇਰਾ ਏ",
            "ਮੇਰੀ ਚਾਹ ਦਾ ਕੱਪ ਏ",
            "ਚਾਅ ਮੇਰਾ ਏ",
            "चाह मेरी है",
            "ਉਹ ਕਹਿੰਦਾ ਇਹ ਮੇਰਾ ਏ",
            "“ਇਹ ਮੇਰਾ ਏ”",
            "ਕੀ ਇਹ ਮੇਰਾ ਨਹੀਂ?",
            "ਇਹ ਕੱਪ ਮੇਰੇ ਬਿਨਾਂ ਕਿਸੇ ਹੋਰ ਦਾ ਹੋ ਸਕਦਾ?",
            "ਇਹ ਮੇਰਾ ਏ ਤੇ ਮਿਟਾ ਦੇ",
            "ਮੇਰਾ ਏ ਮੇਰਾ ਏ",
            "ਚਾਹ ਤੇ ਕੱਪ ਮੇਰਾ ਏ",
            "ਮਹਾਰਾਜ ਮੇਰਾ ਏ",
        ] {
            assert_eq!(read(phrase), None, "{phrase}");
        }
        assert_eq!(named_topic(&["ਇਹ", "ਚਾਹ", "ਦਾ", "ਕੱਪ"]), Some(Topic::Cup));
        assert_eq!(named_topic(&["ਚਾਹ", "ਮਿਟਾ"]), None);
    }
}
