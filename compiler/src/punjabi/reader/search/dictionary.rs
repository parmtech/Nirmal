// SPDX-License-Identifier: Apache-2.0
//! Small curated lexical concept groups. These are related search terms,
//! not unrestricted semantic equivalence or evidence of dialect coverage.
//! Never use these rules to rewrite paths, quoted payloads or edit commands.
const GROUPS: &[(&str, &[&str])] = &[
    ("greeting", &["ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ ਜੀ", "ਸਲਾਮ", "ਨਮਸਤੇ", "hello", "greeting", "sat sri akaal", "sat sri akal", "salaam", "سلام", "ست سری اکال", "नमस्ते", "सत श्री अकाल"]),
    ("correspondence", &["ਚਿੱਠੀ", "ਚਿਠੀ", "ਚਿੱਠੀਆਂ", "ਪੱਤਰ", "ਪੱਤਰਾਂ", "ਖ਼ਤ", "ਖ਼ਤ", "ਖਤ", "chithi", "chitthi", "patra", "khat", "letter", "letters", "correspondence", "چٹھی", "خط", "चिट्ठी", "पत्र"]),
    ("water", &["ਪਾਣੀ", "ਪਾਨੀ", "ਜਲ", "paani", "pani", "water", "پانی", "جل", "पानी", "जल"]),
    ("book", &["ਕਿਤਾਬ", "ਕਿਤਾਬਾਂ", "ਪੁਸਤਕ", "ਪੁਸਤਕਾਂ", "kitab", "kitaab", "book", "books", "کتاب", "کتاباں", "किताब", "पुस्तक"]),
    ("file", &["ਫ਼ਾਈਲ", "ਫ਼ਾਈਲ", "ਫਾਈਲ", "ਫਾਇਲ", "ਫ਼ਾਇਲ", "ਫ਼ਾਈਲਾਂ", "ਫਾਈਲਾਂ", "file", "files", "فائل", "فائلاں", "फ़ाइल", "फाइल", "फाइलां"]),
    ("tea", &["ਚਾਹ", "ਚਾਹਾਂ", "chaah", "chai", "tea", "چائے", "چاہ", "चाय"]),
    ("cup", &["ਕੱਪ", "ਕਪ", "kapp", "cup", "کپ", "कप"]),
    ("work", &["ਕੰਮ", "ਕਾਰਜ", "kamm", "kam", "work", "کم", "کام", "कम्म", "काम", "कार्य"]),
    ("language-punjabi", &["ਪੰਜਾਬੀ", "punjabi", "panjabi", "پنجابی", "पंजाबी"]),
    ("necklace", &["ਗਲ ਦਾ ਹਾਰ", "ਗਲੇ ਦਾ ਹਾਰ", "ਮਾਲਾ", "necklace", "garland", "gale da haar", "گلے دا ہار", "गले का हार"]),
    ("defeat", &["ਹਾਰ ਜਾਣਾ", "ਹਾਰ ਹੋਈ", "ਹਾਰ ਗਏ", "ਹਾਰ ਗਿਆ", "ਹਾਰ ਗਈ", "ਸ਼ਿਕਸਤ", "ਸ਼ਿਕਸਤ", "defeat", "lost the match", "شکست", "हार जाना", "पराजय"]),
    ("financial-bank", &["ਵਿੱਤੀ ਬੈਂਕ", "ਬੈਂਕ ਖਾਤਾ", "ਬੈਂਕ ਵਿੱਚ ਪੈਸੇ", "financial bank", "bank account", "بینک کھاتہ", "बैंक खाता"]),
    ("river-bank", &["ਦਰਿਆ ਦਾ ਕੰਢਾ", "ਨਦੀ ਦਾ ਕੰਢਾ", "ਦਰਿਆ ਕਿਨਾਰਾ", "river bank", "riverbank", "دریا دا کنارا", "नदी का किनारा"]),
    ("yesterday", &["ਬੀਤਿਆ ਕੱਲ੍ਹ", "ਲੰਘਿਆ ਕੱਲ੍ਹ", "yesterday", "beeteya kall", "گزرا کل", "बीता कल"]),
    ("tomorrow", &["ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ", "ਅਗਲਾ ਦਿਨ", "tomorrow", "aun wala kall", "آنے والا کل", "आने वाला कल"]),
];

// Known underspecified surface forms. Do not silently expand one of these
// into multiple meanings. Explicit senses above omit the ambiguous bare
// forms, so an ambiguous word in a document alone is not evidence either.
const AMBIGUOUS: &[(&[&str], &[&str])] = &[
    (&["ਹਾਰ", "haar", "har", "ہار", "हार"], &["ਗਲ ਦਾ ਹਾਰ", "ਹਾਰ ਜਾਣਾ"]),
    (&["bank", "ਬੈਂਕ", "بینک", "बैंक"], &["ਵਿੱਤੀ ਬੈਂਕ", "ਦਰਿਆ ਦਾ ਕੰਢਾ"]),
    (&["ਕੱਲ੍ਹ", "ਕੱਲ", "ਕਲ੍ਹ", "ਕਲ", "kall", "kal", "کل", "कल"], &["ਬੀਤਿਆ ਕੱਲ੍ਹ", "ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ"]),
];

pub(super) fn ambiguity(query: &str) -> Option<&'static [&'static str]> {
    let query = words(query);
    AMBIGUOUS.iter().find_map(|(forms, options)| {
        forms.iter().any(|form| same(&query, &words(form))).then_some(*options)
    })
}

// These are answer-only cues, not aliases for document search. A word such
// as "ਪੈਸੇ" in a document does not by itself prove a bank is mentioned.
const CUES: &[(&str, &[&str])] = &[
    ("ਗਲ ਦਾ ਹਾਰ", &["ਗਲ ਵਾਲਾ", "ਗਲੇ ਵਾਲਾ", "ਗਹਿਣੇ ਵਾਲਾ", "gal wala", "gale wala", "گلے والا", "गले वाला"]),
    ("ਹਾਰ ਜਾਣਾ", &["ਮੈਚ ਵਾਲੀ", "ਹਾਰਨ ਵਾਲੀ", "ਖੇਡ ਵਾਲੀ", "match wali", "ہارنے والی", "हारने वाली"]),
    ("ਵਿੱਤੀ ਬੈਂਕ", &["ਪੈਸਿਆਂ ਵਾਲਾ", "ਪੈਸੇ ਵਾਲਾ", "ਖਾਤੇ ਵਾਲਾ", "paise wala", "paiseyan wala", "پیسے والا", "पैसे वाला"]),
    ("ਦਰਿਆ ਦਾ ਕੰਢਾ", &["ਦਰਿਆ ਵਾਲਾ", "ਨਦੀ ਵਾਲਾ", "darya wala", "river wala", "دریا والا", "नदी वाला"]),
    ("ਬੀਤਿਆ ਕੱਲ੍ਹ", &["ਲੰਘਿਆ ਹੋਇਆ", "ਲੰਘਿਆ ਵਾਲਾ", "ਬੀਤਿਆ ਹੋਇਆ", "langheya hoya", "گزرا ہوا", "बीता हुआ"]),
    ("ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ", &["ਆਉਣ ਵਾਲਾ", "ਅਗਲਾ ਵਾਲਾ", "aun wala", "آنے والا", "आने वाला"]),
];

fn answer_eq(a: &str, b: &str) -> bool {
    same(&a.split_whitespace().collect::<Vec<_>>(), &b.split_whitespace().collect::<Vec<_>>())
}

pub(super) fn choose_sense(line: &str, options: &'static [&'static str]) -> Option<&'static str> {
    // Require the whole answer, not an embedded cue. No question marks,
    // negated answers, ordinal, yes, or extra action is interpreted.
    let line = line.trim();
    let line = if let Some(quoted) = line.strip_prefix('"') {
        quoted.strip_suffix('"')?
    } else { line };
    if line.is_empty() || line.contains('"') {
        return None;
    }
    let mut found = options.iter().copied().filter(|sense| {
        answer_eq(line, sense)
            || GROUPS.iter().any(|(_, aliases)| aliases.contains(sense)
                && aliases.iter().any(|alias| answer_eq(line, alias)))
            || CUES.iter().any(|(key, cues)| key == sense
                && cues.iter().any(|cue| answer_eq(line, cue)))
    });
    match (found.next(), found.next()) {
        (Some(sense), None) => Some(sense),
        _ => None,
    }
}

// Keep combining marks, nukta and other word-internal scalars intact.
// Only explicit punctuation and whitespace delimit a word. This does not
// claim Unicode grapheme segmentation or general morphological analysis.
fn boundary(c: char) -> bool {
    c.is_whitespace() || matches!(c, '.' | ',' | ':' | ';' | '!' | '?' |
        '"' | '(' | ')' | '[' | ']' | '{' | '}' | '।' | '॥' | '،' | '؛' |
        '؟' | '۔' | '“' | '”' | '‘' | '’' | '…')
}

fn words(s: &str) -> Vec<&str> {
    s.split(boundary).filter(|s| !s.is_empty()).collect()
}

fn same(a: &[&str], b: &[&str]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a,b)| a.eq_ignore_ascii_case(b))
}

/// Compare complete query terms, never document substrings or bare
/// ambiguous senses. Used only to identify a unique term to replace.
pub(super) fn same_concept(a: &str, b: &str) -> bool {
    if ambiguity(a).is_some() || ambiguity(b).is_some() { return false; }
    let a = words(a);
    let b = words(b);
    if a.is_empty() || b.is_empty() { return false; }
    if same(&a, &b) { return true; }
    GROUPS.iter().any(|(_, aliases)| {
        aliases.iter().any(|x| same(&a, &words(x)))
            && aliases.iter().any(|x| same(&b, &words(x)))
    })
}

fn includes(haystack: &[&str], needle: &[&str]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| same(w, needle))
}

pub(super) fn related(query: &str, text: &str) -> bool {
    if ambiguity(query).is_some() { return false; }
    let query = words(query);
    if query.is_empty() { return false; }
    let text = words(text);
    if includes(&text, &query) { return true; }
    // Expand only a complete query belonging to exactly one known group.
    // Unknown or conflicting queries fall back to whole-word/phrase match.
    let mut groups = GROUPS.iter().filter(|(_, aliases)| {
        aliases.iter().any(|alias| same(&query, &words(alias)))
    });
    match (groups.next(), groups.next()) {
        (Some((_, aliases)), None) => aliases.iter().any(|alias| includes(&text, &words(alias))),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn related_groups_cross_scripts_and_preserve_phrase_boundaries() {
        for (q, t) in [
            ("hello", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ!"),
            ("ਪੱਤਰ", "ਅੱਜ ਚਿੱਠੀ ਆਈ।"),
            ("خط", "ਮੇਰੀ ਚਿੱਠੀ"),
            ("पानी", "ਮੈਨੂੰ ਪਾਣੀ ਦਿਓ"),
            ("book", "ਮੇਰੀ ਪੁਸਤਕ"),
            ("ਫ਼ਾਈਲ", "ਇਹ ਫ਼ਾਈਲ ਹੈ"),
            ("punjabi", "ਪੰਜਾਬੀ ੧੨੩"),
            ("cup", "ਕੱਪ"),
            ("SAT SRI AKAL", "سلام"),
            ("ਚਾਹ", "chai, please"),
            ("ਖ਼ਤ", "ਖ਼ਤ ਆਇਆ"),
            ("new term", "A NEW TERM."),
        ] { assert!(related(q,t), "{q} / {t}"); }
        for (q,t) in [
            ("tea", "ਕੱਪ"), ("cup", "ਚਾਹ"), ("book", "notebook"),
            ("file", "profile"), ("letter", "letterhead"), ("ਚਾਹ", "ਚਾਹਵਾਨ"),
            ("ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ", "ਸਤਿ ਅਕਾਲ"), ("ਖਤ", "ਖਤਰਨਾਕ"),
            ("new term", "new other term"), ("...", "ਪਾਣੀ"), ("", "ਚਿੱਠੀ"),
        ] { assert!(!related(q,t), "{q} / {t}"); }
    }
    #[test]
    fn known_ambiguity_never_expands_without_an_explicit_sense() {
        for (term, choices) in [
            ("ਹਾਰ", ["ਗਲ ਦਾ ਹਾਰ","ਹਾਰ ਜਾਣਾ"]),
            ("BANK", ["ਵਿੱਤੀ ਬੈਂਕ","ਦਰਿਆ ਦਾ ਕੰਢਾ"]),
            ("कल", ["ਬੀਤਿਆ ਕੱਲ੍ਹ","ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ"]),
        ] {
            assert_eq!(ambiguity(term), Some(choices.as_slice()));
            assert!(!related(term, term));
            for option in choices { assert!(ambiguity(option).is_none()); }
        }
        for (q,t) in [
            ("ਗਲ ਦਾ ਹਾਰ","necklace"), ("ਹਾਰ ਜਾਣਾ","defeat"),
            ("ਵਿੱਤੀ ਬੈਂਕ","bank account"), ("ਦਰਿਆ ਦਾ ਕੰਢਾ","river bank"),
            ("ਬੀਤਿਆ ਕੱਲ੍ਹ","yesterday"), ("ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ","tomorrow"),
        ] { assert!(related(q,t), "{q} / {t}"); }
        for (q,t) in [
            ("ਗਲ ਦਾ ਹਾਰ","ਹਾਰ ਗਿਆ"), ("ਹਾਰ ਜਾਣਾ","ਮਾਲਾ"),
            ("ਗਲ ਦਾ ਹਾਰ","ਹਾਰ"), ("ਵਿੱਤੀ ਬੈਂਕ","river bank"),
            ("ਦਰਿਆ ਦਾ ਕੰਢਾ","bank account"), ("ਦਰਿਆ ਦਾ ਕੰਢਾ","bank"),
            ("ਬੀਤਿਆ ਕੱਲ੍ਹ","tomorrow"), ("ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ","ਕੱਲ੍ਹ"),
        ] { assert!(!related(q,t), "{q} / {t}"); }
        for (forms,options) in AMBIGUOUS {
            for form in *forms {
                assert_eq!(ambiguity(form),Some(*options));
                assert!(!GROUPS.iter().any(|(_,aliases)| aliases.iter().any(|alias|same(&words(form),&words(alias)))));
            }
            for option in *options {
                assert!(GROUPS.iter().any(|(_,aliases)|aliases.contains(option)));
            }
        }
    }

    #[test]
    fn dictionary_has_nonempty_distinct_groups_and_aliases() {
        for (i, (id, aliases)) in GROUPS.iter().enumerate() {
            assert!(!id.is_empty() && !aliases.is_empty());
            assert!(!GROUPS[..i].iter().any(|(old,_)| old==id));
            for (j,alias) in aliases.iter().enumerate() {
                assert!(!words(alias).is_empty());
                assert!(!aliases[..j].iter().any(|old| same(&words(old),&words(alias))), "{id}: {alias}");
                assert!(!GROUPS[..i].iter().any(|(_,old)| old.iter().any(|other| same(&words(other),&words(alias)))), "{id}: {alias}");
            }
        }
    }
}
