// SPDX-License-Identifier: Apache-2.0
//! Recognize one complete request. A name is an opaque catalogue key.
use super::{FileRef, Intent};

fn file(word: &str) -> bool {
    matches!(
        word,
        "ਫਾਈਲ"
            | "ਫ਼ਾਈਲ"
            | "ਫ਼ਾਈਲ"
            | "ਫਾਇਲ"
            | "ਫ਼ਾਇਲ"
            | "ਫ਼ਾਇਲ"
            | "file"
            | "فائل"
    )
}

fn polite<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["ਜ਼ਰਾ" | "ਜ਼ਰਾ" | "ਜਰਾ" | "ਰਤਾ" | "zara" | "ذرا" | "please" | "ਪਲੀਜ਼", rest @ ..]
        | ["ਕਿਰਪਾ", "ਕਰਕੇ", rest @ ..] => rest,
        _ => words,
    }
}

fn postposition<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["ਨੂੰ" | "nu" | "نوں", rest @ ..] => rest,
        _ => words,
    }
}

fn subject<'a>(words: &'a [&'a str]) -> (FileRef, &'a [&'a str]) {
    let (reference, rest) = match words {
        ["ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "pichhli" | "previous" | "پچھلی", "ਵਾਲੀ" | "wali" | "والی", rest @ ..] => {
            (FileRef::Previous, rest)
        }
        ["ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "pichhli" | "previous" | "پچھلی", f, rest @ ..]
            if file(f) =>
        {
            return (FileRef::Previous, postposition(rest))
        }
        ["ਇਹਨੂੰ" | "ਇਸਨੂੰ" | "ਏਹਨੂੰ" | "ਐਹਨੂੰ" | "ਐਨੂੰ" | "ehnu" | "ehnuu" | "ihnu" | "isnu" | "ایہنوں", rest @ ..] => {
            return (FileRef::Current, rest)
        }
        ["ਉਹਨੂੰ" | "ਓਹਨੂੰ" | "ਉਸਨੂੰ" | "ohnu" | "usnu" | "اوہنوں", rest @ ..] => {
            return (FileRef::Unspecified, rest)
        }
        ["ਇਹ" | "ਏਹ" | "ਇਸ" | "eh" | "is" | "ایہ" | "ایس", rest @ ..] => {
            (FileRef::Current, rest)
        }
        ["ਓਹ" | "ਉਹ" | "ਉਸ" | "oh" | "اوہ", rest @ ..] => {
            (FileRef::Unspecified, rest)
        }
        [f, rest @ ..] if file(f) => return (FileRef::Unspecified, postposition(rest)),
        _ => return (FileRef::Unspecified, words),
    };
    let rest = match rest {
        ["ਵਾਲੀ" | "wali" | "والی", tail @ ..] if reference != FileRef::Previous => tail,
        _ => rest,
    };
    let rest = match rest {
        [f, tail @ ..] if file(f) => tail,
        _ => rest,
    };
    (reference, postposition(rest))
}

fn action(words: &[&str]) -> Option<Intent> {
    let words = match words {
        [rest @ .., "ਜੀ" | "ji" | "جی" | "please"] => rest,
        _ => words,
    };
    match polite(words) {
        ["ਖੋਲ੍ਹ" | "ਖੋਲ" | "khol" | "کھول" | "ਪੜ੍ਹ" | "parh" | "ਪੜ" | "پڑھ", "ਦੇ" | "ਦਿਓ" | "ਦਿਉ" | "ਦੇਵੋ" | "ਦੇਈਂ" | "de" | "deo" | "diyo" | "دے" | "دیو"]
        | ["ਓਪਨ" | "open" | "اوپن" | "ਰੀਡ" | "read", "ਕਰ" | "kar" | "کر", "ਦੇ" | "ਦਿਓ" | "ਦਿਉ" | "de" | "deo" | "دے" | "دیو"]
        | ["ਖੋਲ੍ਹੋ" | "ਖੋਲੋ" | "ਵਿਖਾ" | "ਵਿਖਾਓ" | "ਦਿਖਾ" | "ਦਿਖਾਓ" | "ਵਿਖਾਈਂ" | "ਦਿਖਾਈਂ" | "ਪੜ੍ਹੋ"
        | "kholo" | "vikha" | "dikha" | "وکھا" | "کھولو"]
        | ["ਖੋਲ੍ਹੀਂ", "ਭਲਾ"]
        | ["ਵਿਖਾਈਂ" | "ਦਿਖਾਈਂ" | "ਵਿਖਾ", "ਖੋਲ੍ਹ" | "ਖੋਲ", "ਕੇ"]
        | ["ਖੋਲ੍ਹ" | "ਖੋਲ", "ਕੇ", "ਵਿਖਾਈਂ" | "ਦਿਖਾਈਂ" | "ਵਿਖਾ" | "ਦਿਖਾ" | "ਵਿਖਾਓ"]
        | ["ਪੜ੍ਹ", "ਕੇ", "ਸੁਣਾ" | "ਸੁਣਾਓ"]
        | ["ਅੰਦਰ", "ਕੀ", "ਆ," | "ਏ," | "ਹੈ,", "ਵਿਖਾਈਂ" | "ਵਿਖਾ" | "ਦਿਖਾਈਂ"] => {
            Some(Intent::Open)
        }
        ["ਨਾ" | "na" | "نہ", "ਮਿਟਾਈਂ" | "ਮਿਟਾਓ" | "ਮਿਟਾ" | "mitayin" | "مٹائیں"]
        | ["ਡਿਲੀਟ" | "ਡਲੀਟ" | "delete" | "ڈیلیٹ", "ਨਾ" | "na" | "نہ", "ਕਰੀਂ" | "ਕਰੋ" | "ਕਰ" | "karin" | "kar" | "کریں" | "کر"] => {
            Some(Intent::ProhibitDelete)
        }
        _ => None,
    }
}

pub(super) fn parse(input: &str) -> Option<(Intent, FileRef)> {
    // Split off the quoted slot *before* case folding or whitespace changes.
    // A quotation around a whole request cannot act as the verb.
    if input.contains(['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}']) {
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
        let intent = action(postposition(&suffix))?;
        return Some((intent, FileRef::Named(name.to_owned())));
    }
    let (reference, words) = subject(prefix);
    Some((action(words)?, reference))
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
}
