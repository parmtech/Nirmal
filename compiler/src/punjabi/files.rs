// SPDX-License-Identifier: Apache-2.0
//! Recognize one complete request. A name is an opaque catalogue key.
use super::{FileRef, Intent};

mod lexicon;
use lexicon::{file, request, Verb};

fn single_line(input: &str) -> bool {
    !input
        .chars()
        .any(|c| (c.is_control() && c != '\t') || matches!(c, '\u{2028}' | '\u{2029}'))
}

fn polite<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["ਜ਼ਰਾ" | "ਜ਼ਰਾ" | "ਜਰਾ" | "ਰਤਾ" | "zara" | "ذرا" | "please" | "ਪਲੀਜ਼" | "ज़रा" | "जरा"
        | "प्लीज़", rest @ ..]
        | ["ਕਿਰਪਾ" | "किरपा", "ਕਰਕੇ" | "करके", rest @ ..] => {
            rest
        }
        _ => words,
    }
}

fn closing<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        [rest @ .., "ਜੀ" | "जी" | "ji" | "جی" | "please"] => rest,
        _ => words,
    }
}

pub(super) fn list_request(input: &str) -> bool {
    if !single_line(input) || input.contains('"') {
        return false;
    }
    let text = input.to_ascii_lowercase();
    let words: Vec<_> = text.split_whitespace().collect();
    let words = match polite(closing(&words)) {
        ["ਮੈਨੂੰ" | "मैनूं" | "मेनूं" | "मैनू" | "ਮੈਨੂ" | "mainu" | "menu" | "مینوں", rest @ ..] => {
            rest
        }
        rest => rest,
    };
    let words = match words {
        ["ਸਾਰੀਆਂ"
        | "सारियां"
        | "सारियाँ"
        | "ਸਾਰੀਆ"
        | "saariyan"
        | "sariyan"
        | "saarian"
        | "ساریاں"
        | "all", rest @ ..] => rest,
        rest => rest,
    };
    matches!(words, [noun, tail @ ..] if lexicon::plural(noun) && request(polite(tail)) == Some(Verb::Show))
}

fn postposition<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["ਨੂੰ" | "नूं" | "नू" | "nu" | "نوں", rest @ ..] => rest,
        _ => words,
    }
}

fn inside(words: &[&str]) -> bool {
    matches!(
        words,
        [
            "ਅੰਦਰ"
                | "अंदर"
                | "विच"
                | "ਵਿੱਚ"
                | "ਵਿਚ"
                | "ਚ"
                | "andar"
                | "vich"
                | "اندر"
                | "وچ",
            ..
        ]
    )
}

fn subject<'a>(words: &'a [&'a str]) -> (FileRef, &'a [&'a str]) {
    let (reference, rest) = match words {
        ["ਇਹਦੇ" | "एहदे" | "इहदे" | "ਏਹਦੇ" | "ਇਸਦੇ" | "ehde" | "ihde" | "ایہدے", rest @ ..]
            if inside(rest) =>
        {
            return (FileRef::Current, rest)
        }
        ["ਉਹਦੇ" | "ओहदे" | "उहदे" | "ਓਹਦੇ" | "ਉਸਦੇ" | "ohde" | "uhde" | "اوہدے", rest @ ..]
            if inside(rest) =>
        {
            return (FileRef::Unspecified, rest)
        }
        ["ਪਿਛਲੀ" | "पिछली" | "पिछ्ली" | "ਪਿੱਛਲੀ" | "pichli" | "pichhli" | "previous" | "پچھلی", "ਵਾਲੀ" | "वाली" | "wali" | "والی", rest @ ..] => {
            (FileRef::Previous, rest)
        }
        ["ਪਿਛਲੀ" | "पिछली" | "पिछ्ली" | "ਪਿੱਛਲੀ" | "pichli" | "pichhli" | "previous" | "پچھلی", f, rest @ ..]
            if file(f) =>
        {
            return (FileRef::Previous, postposition(rest))
        }
        ["ਇਹਨੂੰ" | "एहनूं" | "एहनू" | "इहनूं" | "ਇਸਨੂੰ" | "ਏਹਨੂੰ" | "ਐਹਨੂੰ" | "ਐਨੂੰ" | "ehnu" | "ehnuu"
        | "ihnu" | "isnu" | "ایہنوں", rest @ ..] => return (FileRef::Current, rest),
        ["ਉਹਨੂੰ" | "ओहनूं" | "ओहनू" | "ਓਹਨੂੰ" | "ਉਸਨੂੰ" | "ohnu" | "usnu" | "اوہنوں", rest @ ..] => {
            return (FileRef::Unspecified, rest)
        }
        ["ਇਹ" | "एह" | "इह" | "ਏਹ" | "ਇਸ" | "eh" | "is" | "ایہ" | "ایس", rest @ ..] => {
            (FileRef::Current, rest)
        }
        ["ਓਹ" | "ओह" | "उह" | "ਉਹ" | "ਉਸ" | "oh" | "اوہ", rest @ ..] => {
            (FileRef::Unspecified, rest)
        }
        [f, rest @ ..] if file(f) => return (FileRef::Unspecified, postposition(rest)),
        _ => return (FileRef::Unspecified, words),
    };
    let rest = match rest {
        ["ਵਾਲੀ" | "वाली" | "wali" | "والی", tail @ ..] if reference != FileRef::Previous => {
            tail
        }
        _ => rest,
    };
    let rest = match rest {
        [f, tail @ ..] if file(f) => tail,
        _ => rest,
    };
    (reference, postposition(rest))
}

// Keep indirectness in the parse result. Quoted names may themselves
// contain these words and must never affect confirmation policy.
enum Action {
    Direct(Intent),
    Contents,
}

fn contents(words: &[&str]) -> bool {
    let words = match words {
        ["ਦੇ" | "दे" | "de" | "دے", rest @ ..] => rest,
        _ => words,
    };
    if !inside(words) {
        return false;
    }
    let rest = match words {
        [_, "ਕੀ" | "की" | "ki" | "کی", rest @ ..] => rest,
        _ => return false,
    };
    let rest = match rest {
        ["ਲਿਖਿਆ" | "लिखिया" | "लिख्या" | "likhia" | "likheya" | "لکھیا", rest @ ..] => {
            rest
        }
        _ => rest,
    };
    match rest {
        ["ਆ" | "आ" | "ऐ" | "ए" | "ਏ" | "ਐ" | "ਹੈ" | "aa" | "ae" | "hai" | "اے"] => {
            true
        }
        ["ਆ," | "ਏ," | "ਹੈ,", tail @ ..] => request(tail) == Some(Verb::Show),
        _ => false,
    }
}

fn action(words: &[&str]) -> Option<Action> {
    let words = polite(closing(words));
    match words {
        _ if contents(words) => Some(Action::Contents),
        ["ਖੋਲ੍ਹੀਂ", "ਭਲਾ"] => Some(Action::Direct(Intent::Open)),
        _ if request(words).is_some() || lexicon::compound(words) => {
            Some(Action::Direct(Intent::Open))
        }
        ["ਨਾ" | "ना" | "na" | "نہ", "ਮਿਟਾਈਂ" | "मिटाईं" | "मिटाओ" | "ਮਿਟਾਓ" | "ਮਿਟਾ" | "mitayin" | "مٹائیں"]
        | ["ਡਿਲੀਟ" | "ਡਲੀਟ" | "delete" | "ڈیلیٹ", "ਨਾ" | "ना" | "na" | "نہ", "ਕਰੀਂ" | "ਕਰੋ" | "ਕਰ" | "karin" | "kar" | "کریں" | "کر"] => {
            Some(Action::Direct(Intent::ProhibitDelete))
        }
        _ => None,
    }
}

pub(super) fn plural_noun(word: &str) -> bool {
    lexicon::plural(word)
}

pub(super) fn file_noun(word: &str) -> bool {
    file(word)
}

// Reuse the same imperative grammar for ordinals and recall.
pub(super) fn imperative(words: &[&str]) -> bool {
    matches!(action(words), Some(Action::Direct(Intent::Open)))
}

fn classify(input: &str) -> Option<(Action, FileRef)> {
    // Split off the quoted slot *before* case folding or whitespace changes.
    // A quotation around a whole request cannot act as the verb.
    if !single_line(input) {
        return None;
    }
    let mut parts = input.split('"');
    let before = parts.next()?.to_ascii_lowercase();
    let tokens: Vec<_> = before.split_whitespace().collect();
    let prefix = polite(&tokens);
    if let Some(name) = parts.next() {
        let tail = parts.next()?;
        if parts.next().is_some()
            || name.trim().is_empty()
            || name.chars().any(char::is_control)
            || (!before.is_empty() && !before.ends_with(char::is_whitespace))
            || !tail.starts_with(char::is_whitespace)
            || !(prefix.is_empty() || matches!(prefix, [f] if file(f)))
        {
            return None;
        }
        let after = tail.to_ascii_lowercase();
        let suffix: Vec<_> = after.split_whitespace().collect();
        let action = action(postposition(&suffix))?;
        return Some((action, FileRef::Named(name.to_owned())));
    }
    let (reference, words) = subject(prefix);
    Some((action(words)?, reference))
}

/// The final flag is true for an indirect contents request, even with a name.
pub(super) fn reader_request(input: &str) -> Option<(Intent, FileRef, bool)> {
    let (action, reference) = classify(input)?;
    Some(match action {
        Action::Contents => (Intent::Open, reference, true),
        Action::Direct(intent) => (intent, reference, false),
    })
}

pub(super) fn parse(input: &str) -> Option<(Intent, FileRef)> {
    reader_request(input).map(|(intent, reference, _)| (intent, reference))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_previous_and_unresolved_are_different() {
        for (reference, requests) in [
            (
                FileRef::Current,
                [
                    "ਇਹ ਵਾਲੀ ਫ਼ਾਈਲ ਖੋਲ੍ਹ ਕੇ ਵਿਖਾ",
                    "is file nu open kar deo",
                    "ایہنوں کھول دے",
                ],
            ),
            (
                FileRef::Previous,
                [
                    "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ",
                    "previous wali khol de",
                    "پچھلی فائل کھول دے",
                ],
            ),
            (
                FileRef::Unspecified,
                ["ਓਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", "zara ohnu open kar de", "ਜ਼ਰਾ ਅੰਦਰ ਕੀ ਆ, ਵਿਖਾਈਂ"],
            ),
        ] {
            for request in requests {
                assert_eq!(
                    parse(request),
                    Some((Intent::Open, reference.clone())),
                    "{request}"
                );
            }
        }
    }

    #[test]
    fn named_files_preserve_keys() {
        for request in [
            "ਜ਼ਰਾ ਫਾਈਲ \"A  ਫ਼ B\" ਖੋਲ੍ਹ ਦੇ",
            "FILE \"A  ਫ਼ B\" nu OPEN KAR DE",
            "\"A  ਫ਼ B\" ਵਿਖਾ",
        ] {
            assert_eq!(
                parse(request),
                Some((Intent::Open, FileRef::Named("A  ਫ਼ B".into())))
            );
        }
        assert_eq!(
            parse("ਫਾਈਲ \"ਚਿੱਠੀ\" ਨਾ ਮਿਟਾਈਂ"),
            Some((Intent::ProhibitDelete, FileRef::Named("ਚਿੱਠੀ".into())))
        );
        assert_eq!(
            parse("ਪਿਛਲੀ ਵਾਲੀ delete ਨਾ ਕਰੀਂ"),
            Some((Intent::ProhibitDelete, FileRef::Previous))
        );
    }

    #[test]
    fn reject_incomplete_quotes_and_additional_clauses() {
        for request in [
            "\"ਖੋਲ੍ਹ ਦੇ\"",
            "ਫਾਈਲ \"a\" \"b\" ਵਿਖਾ",
            "\"a ਖੋਲ੍ਹੋ",
            "\"\" ਵਿਖਾ",
            "\"a\"ਵਿਖਾ",
            "file\"a\" ਵਿਖਾ",
            "\"a\nb\" ਵਿਖਾ",
            "ਓਹ ਕਹਿੰਦਾ \"a\" ਵਿਖਾ",
            "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ ਦੇ",
            "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ ਤੇ ਮਿਟਾ ਦੇ",
            "ਫ਼ਾਈਲ ਡਿਲੀਟ ਕਰ ਦੇ",
            "ਵਿਖਾ?",
            "ਐਹਨੂੰ ਨੂੰ ਵਿਖਾ",
            "ਕਿਰਪਾ ਕਰਕੇ ਨੂੰ ਵਿਖਾ",
            "ਇਹਨੂੰ\nਖੋਲ੍ਹ ਦੇ",
            "ਪਿਛਲੀ ਵਾਲੀ ਇਸਨੂੰ ਵਿਖਾ",
            "ਜ਼ਰਾ ਪਹਿਲਾਂ ਮਿਟਾ ਦੇ ਫਿਰ ਖੋਲ੍ਹ ਦੇ",
        ] {
            assert_eq!(parse(request), None, "{request}");
        }
    }

    #[test]
    fn listing_requires_a_plural_and_a_complete_show_request() {
        for phrase in [
            "ਫਾਈਲਾਂ ਵਿਖਾਓ",
            "ਫ਼ਾਈਲਾਂ ਦਿਖਾਓ",
            "ਮੈਨੂੰ ਸਾਰੀਆਂ ਫ਼ਾਈਲਾਂ ਵਿਖਾ ਦੇ",
            "ਫਾਇਲਾਂ ਵਿਖਾ",
            "files dikhao",
            "saariyan files vikha de",
            "مینوں ساریاں فائلاں وکھا دیو",
            "ਕਿਰਪਾ ਕਰਕੇ FILES ਦਿਖਾ ਦਿਓ ਜੀ",
            "ਸਾਰੀਆਂ files show ਕਰ ਦੇ",
        ] {
            assert!(list_request(phrase), "{phrase}");
            assert_eq!(parse(phrase), None, "{phrase}");
        }
        for phrase in [
            "ਫਾਈਲ ਵਿਖਾ",
            "ਫਾਈਲਾਂ ਨਾ ਵਿਖਾਓ",
            "ਸਾਰੀਆਂ ਫਾਈਲਾਂ ਖੋਲ੍ਹ ਦੇ",
            "files dikhao?",
            "files dikhao ਤੇ ਮਿਟਾ ਦੇ",
            "ਮੈਨੂੰ ਫਾਈਲਾਂ ਵਿਖਾਈਆਂ",
            "ਉਹ ਕਹਿੰਦਾ files dikhao",
            "\"files\" dikhao",
            "\"files dikhao\"",
            "ਫਾਈਲਾਂ\nਵਿਖਾ ਦੇ",
            "files\u{2028}dikhao",
            "فائلاں وکھاؤ؟",
        ] {
            assert!(!list_request(phrase), "{phrase}");
        }
    }

    #[test]
    fn imperative_forms_compose_and_preserve_the_exact_name() {
        for phrase in [
            "ਖੋਲ੍ਹੀਂ",
            "ਖੋਲ੍ਹੀਂ ਭਲਾ",
            "ਖੋਲ੍ਹਿਓ",
            "ਪੜ੍ਹ ਦਿਓ",
            "ਪੜ੍ਹ ਕੇ ਵਿਖਾ",
            "ਵਿਖਾਈਂ",
            "ਪੜ੍ਹ ਕੇ ਦਿਖਾ ਦਿਓ",
            "kholo",
            "پڑھ کے وکھاؤ",
            "open ਕਰ ਦਿਓ",
            "padh ਕੇ vikha",
        ] {
            let line = format!("ਫਾਈਲ \"A  ਅੰਦਰ ਕੀ ਆ\" {phrase}");
            assert_eq!(
                parse(&line),
                Some((Intent::Open, FileRef::Named("A  ਅੰਦਰ ਕੀ ਆ".into()))),
                "{line}"
            );
            assert!(
                matches!(reader_request(&line), Some((_, _, false))),
                "{line}"
            );
        }
    }

    #[test]
    fn reader_keeps_direct_reference_kinds_distinct() {
        for (phrase, reference) in [
            ("ਫਾਈਲ \"ਨੋਟ\" ਪੜ੍ਹੋ", FileRef::Named("ਨੋਟ".into())),
            ("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", FileRef::Previous),
            ("ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", FileRef::Current),
        ] {
            assert_eq!(
                reader_request(phrase),
                Some((Intent::Open, reference, false)),
                "{phrase}"
            );
        }
    }

    #[test]
    fn contents_phrases_stay_indirect_even_when_named() {
        for (phrase, reference) in [
            ("ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ", FileRef::Unspecified),
            ("ਜ਼ਰਾ ਅੰਦਰ ਕੀ ਆ", FileRef::Unspecified),
            ("ਇਹਦੇ ਵਿੱਚ ਕੀ ਲਿਖਿਆ ਹੈ", FileRef::Current),
            ("ਪਿਛਲੀ ਵਾਲੀ ਦੇ ਅੰਦਰ ਕੀ ਆ", FileRef::Previous),
            ("ohde andar ki likheya ae", FileRef::Unspecified),
            ("اوہدے اندر کی لکھیا اے", FileRef::Unspecified),
            ("ਫਾਈਲ \"ਨੋਟ\" ਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ", FileRef::Named("ਨੋਟ".into())),
            ("\"A\" ਅੰਦਰ ਕੀ ਆ, ਵਿਖਾਈਂ", FileRef::Named("A".into())),
        ] {
            assert_eq!(
                reader_request(phrase),
                Some((Intent::Open, reference, true)),
                "{phrase}"
            );
        }
    }

    #[test]
    fn no_stem_or_substring_can_turn_a_statement_into_a_request() {
        for phrase in [
            "ਖੋਲ੍ਹਣਾ ਹੈ",
            "ਫਾਈਲ \"ਨੋਟ\" ਖੋਲ੍ਹੀ",
            "ਫਾਈਲ ਪੜ੍ਹ ਲਈ",
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦਿੱਤਾ",
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦਿਓਗੇ",
            "ਫਾਈਲ ਖੋਲ੍ਹਣੀ ਆ",
            "ਫਾਈਲ ਵਿਖਾਉਣੀ ਚਾਹੁੰਦਾ ਹਾਂ",
            "ਇਹਨੂੰ ਖੋਲ੍ਹੀਂ?",
            "ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?",
            "ਜ਼ਰਾ ਅੰਦਰ ਕੀ ਆ ਤੇ ਖੋਲ੍ਹ ਦੇ",
            "ਪੜ੍ਹ ਕੇ ਨਾ ਵਿਖਾ",
            "ਪੜ੍ਹ ਕੇ ਵਿਖਾ ਨਾ",
            "ਉਹ ਕਹਿੰਦਾ ਪੜ੍ਹ ਕੇ ਵਿਖਾ",
            "ਇਹਨੂੰ ਖੋਲ੍ਹਿਆ",
            "ਖੋਲ੍ਹਦਿਆਂ",
            "ਖੋਲ੍ਹਦੈ",
            "ਪੜ੍ਹਦੀ ਏ",
            "ਪੜ੍ਹ ਕੇ ਵਿਖਾਇਆ",
        ] {
            assert_eq!(parse(phrase), None, "{phrase}");
            assert_eq!(reader_request(phrase), None, "{phrase}");
        }
    }
}
