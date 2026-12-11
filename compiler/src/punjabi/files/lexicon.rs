// SPDX-License-Identifier: Apache-2.0
//! Closed word classes for file requests. Match whole tokens so an inflected
//! statement or desire cannot be mistaken for an imperative by stem matching.

pub(super) fn file(word: &str) -> bool {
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

pub(super) fn plural(word: &str) -> bool {
    matches!(
        word,
        "ਫਾਈਲਾਂ"
            | "ਫ਼ਾਈਲਾਂ"
            | "ਫ਼ਾਈਲਾਂ"
            | "ਫਾਇਲਾਂ"
            | "ਫ਼ਾਇਲਾਂ"
            | "ਫ਼ਾਇਲਾਂ"
            | "files"
            | "filean"
            | "failan"
            | "فائلاں"
    )
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Verb {
    Open,
    Read,
    Show,
}

fn stem(word: &str) -> Option<Verb> {
    match word {
        "ਖੋਲ੍ਹ" | "ਖੋਲ" | "khol" | "کھول" => Some(Verb::Open),
        "ਪੜ੍ਹ" | "ਪੜ" | "parh" | "padh" | "پڑھ" => Some(Verb::Read),
        "ਵਿਖਾ" | "ਦਿਖਾ" | "vikha" | "dikha" | "وکھا" | "دکھا" => {
            Some(Verb::Show)
        }
        _ => None,
    }
}

fn imperative(word: &str) -> Option<Verb> {
    match word {
        "ਖੋਲ੍ਹੋ"
        | "ਖੋਲੋ"
        | "ਖੋਲ੍ਹੀਂ"
        | "ਖੋਲੀਂ"
        | "ਖੋਲ੍ਹਿਓ"
        | "ਖੋਲਿਓ"
        | "kholo"
        | "kholin"
        | "kholiyo"
        | "کھولو"
        | "کھولیں" => Some(Verb::Open),
        "ਪੜ੍ਹੋ" | "ਪੜ੍ਹੀਂ" | "ਪੜ੍ਹਿਓ" | "parho" | "padho" | "پڑھو" => {
            Some(Verb::Read)
        }
        "ਵਿਖਾਓ" | "ਦਿਖਾਓ" | "ਵਿਖਾਈਂ" | "ਦਿਖਾਈਂ" | "ਵਿਖਾਇਓ" | "ਦਿਖਾਇਓ" | "vikhao" | "dikhao"
        | "vikhain" | "dikhain" | "وکھاؤ" | "دکھاؤ" => Some(Verb::Show),
        _ => stem(word),
    }
}

fn ending(word: &str) -> bool {
    matches!(
        word,
        "ਦੇ" | "ਦਿਓ"
            | "ਦਿਉ"
            | "ਦੇਵੋ"
            | "ਦੇਈਂ"
            | "de"
            | "deo"
            | "diyo"
            | "deyo"
            | "دے"
            | "دیو"
    )
}

/// An imperative, a stem + light verb, or a borrowed verb + ਕਰ (+ ਦੇ).
pub(super) fn request(words: &[&str]) -> Option<Verb> {
    let loan = match words {
        [word] => return imperative(word),
        [root, end] if ending(end) => return stem(root),
        [word, "ਕਰ" | "ਕਰੋ" | "ਕਰੀਂ" | "kar" | "karo" | "کر" | "کرو"] => {
            word
        }
        [word, "ਕਰ" | "kar" | "کر", end] if ending(end) => word,
        _ => return None,
    };
    match *loan {
        "ਓਪਨ" | "open" | "اوپن" => Some(Verb::Open),
        "ਰੀਡ" | "read" | "ریڈ" => Some(Verb::Read),
        "ਸ਼ੋ" | "ਸ਼ੋ" | "show" | "شو" => Some(Verb::Show),
        _ => None,
    }
}

pub(super) fn compound(words: &[&str]) -> bool {
    match words {
        [root, "ਕੇ" | "ke" | "کے", tail @ ..] => match stem(root) {
            Some(Verb::Read) if matches!(tail, ["ਸੁਣਾ" | "ਸੁਣਾਓ" | "suna" | "sunao" | "سناؤ"]) => {
                true
            }
            Some(Verb::Read | Verb::Open) => request(tail) == Some(Verb::Show),
            _ => false,
        },
        [show, root, "ਕੇ" | "ke" | "کے"] => {
            imperative(show) == Some(Verb::Show) && stem(root) == Some(Verb::Open)
        }
        _ => false,
    }
}
