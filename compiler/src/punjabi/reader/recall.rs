// SPDX-License-Identifier: Apache-2.0
//! Distinguish time ("the one before that") from an ordinal in a list.
use super::files;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Recall {
    List,
    Again,
    Before,
    TwoBack,
}

fn time(w: &str) -> bool {
    matches!(
        w,
        "ਪਹਿਲਾਂ" | "ਪਹਿਲੋਂ" | "ਹੁਣੇ" | "pehlan" | "pehla" | "پہلاں" | "पहलां"
    )
}

fn speaker(w: &str) -> bool {
    matches!(w, "ਮੈਂ" | "ਆਪਾਂ" | "ਅਸੀਂ" | "main" | "apan" | "میں" | "मैं")
}

fn list(words: &[&str]) -> bool {
    let words = match words {
        ["ਮੈਨੂੰ" | "ਮੈਨੂ" | "mainu" | "menu" | "مینوں" | "मैनूं", rest @ ..] => {
            rest
        }
        _ => words,
    };
    match words {
        ["history" | "ਹਿਸਟਰੀ" | "ہسٹری" | "हिस्ट्री", tail @ ..] | ["recent", "files", tail @ ..] => {
            return files::imperative(tail)
        }
        ["ਪੜ੍ਹੀਆਂ", "ਹੋਈਆਂ", noun, tail @ ..] | ["ਪੜ੍ਹੀਆਂ", noun, tail @ ..] => {
            return files::plural_noun(noun) && files::imperative(tail)
        }
        _ => {}
    }
    // Punjabi allows either time or speaker to come first.
    let words = match words {
        [a, b, rest @ ..] if (time(a) && speaker(b)) || (speaker(a) && time(b)) => rest,
        [a, rest @ ..] if time(a) || speaker(a) => rest,
        _ => words,
    };
    let words = match words {
        ["ਕਿਹੜੀਆਂ", "ਕਿਹੜੀਆਂ", ..] => &words[1..],
        _ => words,
    };
    matches!(words, ["ਕਿਹੜੀਆਂ" | "ਕਿਹੜੀਆਂ-ਕਿਹੜੀਆਂ" | "ਕੇਹੜੀਆਂ" | "kehriyan" | "kehriyaan" | "کیہڑیاں" | "केहड़ियां",
        noun, "ਪੜ੍ਹੀਆਂ" | "ਖੋਲ੍ਹੀਆਂ" | "ਪੜੀਆਂ" | "parhiyan" | "padhiyan" | "kholiyan" | "پڑھیاں" | "पढ़ियां",
        "ਨੇ" | "ਸੀ" | "ਸਨ" | "ਆ" | "ਸੀਆਂ" | "si" | "ne" | "سن" | "سی" | "सी" | "ने"] if files::plural_noun(noun))
}

pub(super) fn parse(line: &str, confirming: bool) -> Option<Recall> {
    if line.contains('"') {
        return None;
    }
    let stem = line.strip_suffix(['?', '؟']);
    let lowered = stem.unwrap_or(line).to_ascii_lowercase();
    let words: Vec<_> = lowered.split_whitespace().collect();
    let words = match words.as_slice() {
        [rest @ .., "ਜੀ" | "ji" | "جی" | "जी"] => rest,
        rest => rest,
    };
    if list(words) {
        return Some(Recall::List);
    }
    if stem.is_some() {
        return None;
    }
    let original = words;
    let words = match words {
        ["ਨਹੀਂ," | "ਨਹੀਂ" | "ਨਾ," | "nahi," | "نہیں،" | "नहीं,", tail @ ..] => {
            tail
        }
        _ => words,
    };
    let correcting = words.len() != original.len();
    if correcting && !confirming {
        return None;
    }
    let (meaning, tail) = match words {
        ["ਫੇਰ" | "ਫਿਰ" | "ਦੁਬਾਰਾ" | "ਦੋਬਾਰਾ" | "ਮੁੜ" | "fer" | "phir" | "dubara" | "فیر" | "دوبارہ"
        | "फेर" | "फिर", tail @ ..]
        | ["ਓਹੀ" | "ਉਹੀ" | "ਓਹੋ" | "ohi" | "اوہی" | "ओही", "ਫਿਰ" | "ਫੇਰ" | "ਦੁਬਾਰਾ" | "fer" | "dubara" | "فیر" | "फेर", tail @ ..]
        | ["ਇੱਕ" | "ਇਕ" | "ik", "ਵਾਰ" | "ਵਾਰੀ" | "vaar", "ਫੇਰ" | "ਫਿਰ" | "fer" | "ਹੋਰ" | "hor", tail @ ..]
        | ["ਜਿਹੜੀ" | "ਜੋ", "ਹੁਣੇ" | "ਹਾਲੇ", "ਪੜ੍ਹੀ" | "ਖੋਲ੍ਹੀ", "ਸੀ" | "ਸੀ," | "ਏ" | "ਏ,", "ਓਹ" | "ਉਹ" | "ਓਹੀ" | "ਉਹੀ", tail @ ..] => {
            (Recall::Again, tail)
        }
        ["ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "پچھلی" | "पिछली", "ਤੋਂ" | "ਤੋ" | "ton" | "توں" | "तों", "ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "پچھلی" | "पिछली", tail @ ..]
        | ["ਦੋ" | "do" | "دو" | "दो", "ਫ਼ਾਈਲਾਂ" | "ਫਾਈਲਾਂ" | "files" | "فائلاں" | "फाइलां", "ਪਹਿਲਾਂ" | "pehlan" | "پہلاں" | "पहलां", tail @ ..] => {
            (Recall::TwoBack, tail)
        }
        ["ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "پچھلی" | "पिछली", "ਵਾਲੀ" | "wali" | "والی" | "वाली"]
            if confirming =>
        {
            (Recall::Before, &words[2..])
        }
        ["ਉਸਤੋਂ" | "ਓਸਤੋਂ" | "ਇਸਤੋਂ" | "ਉਹਤੋਂ" | "ਓਹਤੋਂ" | "ਓਦੋਂ" | "ਉਦੋਂ", rest @ ..]
        | ["ਉਸ" | "ਓਸ" | "ਉਹਦੇ" | "ਓਹਦੇ" | "ਇਸ" | "ਇਹਦੇ" | "ਏਹਦੇ" | "ohde" | "os" | "us" | "اوہدے"
        | "اوس" | "ओहदे" | "ओस", "ਤੋਂ" | "ਤੋ" | "ton" | "to" | "توں" | "तों", rest @ ..] =>
        {
            let rest = match rest {
                ["ਵੀ" | "vi" | "v" | "وی" | "वी", r @ ..] => r,
                _ => rest,
            };
            match rest {
                ["ਪਹਿਲਾਂ" | "ਪਹਿਲੋਂ" | "ਪਹਿਲਾ" | "pehlan" | "pehla" | "پہلاں" | "पहलां", tail @ ..] => {
                    (Recall::Before, tail)
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    if correcting && meaning == Recall::Again {
        return None;
    }
    let tail = match tail {
        ["ਵਾਲੀ" | "wali" | "والی" | "वाली", rest @ ..] if meaning != Recall::Again => {
            rest
        }
        ["ਫੇਰ" | "ਫਿਰ", rest @ ..] if meaning == Recall::Again => rest,
        _ => tail,
    };
    if (!correcting && files::imperative(tail)) || (tail.is_empty() && meaning != Recall::Again) {
        Some(meaning)
    } else {
        None
    }
}
