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
];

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

fn includes(haystack: &[&str], needle: &[&str]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| same(w, needle))
}

pub(super) fn related(query: &str, text: &str) -> bool {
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
