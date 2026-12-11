// SPDX-License-Identifier: Apache-2.0
//! Offline research baseline; interpretation only, never executes commands.
#[derive(Debug, PartialEq, Eq)]
pub enum Intent { Open, OwnershipClaim, ProhibitDelete }
#[derive(Debug, PartialEq, Eq)]
pub enum Claimant { Speaker(String), Group(String), Other(String) }
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome { Resolved(Intent, String), Clarify, Unsupported, Claim { object: String, claimant: Claimant } }
#[derive(Default)]
pub struct Context { pub files: Vec<String>, pub objects: Vec<String>, pub focused_file: Option<String>, pub previous_file: Option<String>, pub speaker: Option<String>, pub group: Option<String>, pub das_is_self: bool, pub other_das: Option<String>, pub focused_object: Option<String>, pub own_refers_to_group: Option<bool> }
fn referenced_file(c: &Context, reference: Option<&str>) -> Outcome {
    let selected = match reference { Some("previous") => &c.previous_file, Some("focus") => &c.focused_file, _ => return resolve(Intent::Open, &c.files) };
    match selected { Some(id) if c.files.iter().filter(|x| *x == id).count() == 1 => Outcome::Resolved(Intent::Open, id.clone()), Some(_) => Outcome::Clarify, None if reference == Some("focus") => resolve(Intent::Open, &c.files), None => Outcome::Clarify }
}
fn ownership(c: &Context, who: &str) -> Outcome {
    let object = match &c.focused_object {
        Some(id) if c.objects.iter().filter(|x| *x == id).count() == 1 => id,
        Some(_) => return Outcome::Clarify,
        None => match c.objects.as_slice() { [id] => id, _ => return Outcome::Clarify }
    };
    let personal = || c.speaker.as_ref().filter(|id| !id.is_empty()).map(|id| Claimant::Speaker(id.clone()));
    let collective = || c.group.as_ref().filter(|id| !id.is_empty()).map(|id| Claimant::Group(id.clone()));
    let claimant = match who {
        "personal" => personal(),
        "group" => collective(),
        "own" => match c.own_refers_to_group { Some(true) => collective(), Some(false) => personal(), None => None },
        "das" => match (c.das_is_self, &c.other_das) {
            (true, None) => personal(),
            (false, Some(id)) if !id.is_empty() => Some(Claimant::Other(id.clone())),
            _ => None
        },
        _ => None
    };
    match claimant { Some(claimant) => Outcome::Claim { object: object.clone(), claimant }, None => Outcome::Clarify }
}
fn normalize(s: &str) -> String {
    s.trim().trim_end_matches(['.', '।', '۔', '!']).split_whitespace()
        .collect::<Vec<_>>().join(" ").to_lowercase()
}
fn resolve(intent: Intent, candidates: &[String]) -> Outcome {
    match candidates { [one] => Outcome::Resolved(intent, one.clone()), _ => Outcome::Clarify }
}
fn open_phrase(tokens: &[&str]) -> bool {
    // Consume a complete bounded grammar, not a keyword search.
    let mut t = tokens;
    if matches!(t.first(), Some(&"ਜ਼ਰਾ" | &"ਜਰਾ" | &"zara" | &"ذرا")) { t = &t[1..]; }
    if matches!(t.first(), Some(&"ਇਹਨੂੰ" | &"ਇਸਨੂੰ" | &"ਉਹਨੂੰ" | &"ਓਹਨੂੰ" | &"ehnu" | &"ohnu" | &"ایہنوں" | &"اوہنوں")) { t = &t[1..]; }
    else if matches!(t, ["ਓਹ" | "ਉਹ" | "ਇਹ", "ਵਾਲੀ", "ਫਾਇਲ" | "ਫਾਈਲ" | "ਫ਼ਾਈਲ", ..]) { t = &t[3..]; }
    matches!(t,
        ["ਖੋਲ੍ਹ" | "ਖੋਲ" | "khol" | "کھول", "ਦੇ" | "ਦਿਓ" | "ਦਿਉ" | "de" | "deo" | "دے"] |
        ["ਓਪਨ" | "open", "ਕਰ" | "kar" | "کر", "ਦੇ" | "ਦਿਓ" | "de" | "دے"] |
        ["ਖੋਲ੍ਹੋ" | "ਖੋਲੋ" | "ਵਿਖਾ" | "ਦਿਖਾ" | "ਵਿਖਾਓ" | "ਦਿਖਾਓ"] |
        ["ਖੋਲ੍ਹੀਂ", "ਭਲਾ"] | ["ਵਿਖਾਈਂ", "ਖੋਲ੍ਹ", "ਕੇ"])
}
pub fn interpret(input: &str, context: &Context) -> Outcome {
    if input.len() > 4096 { return Outcome::Unsupported; }
    let text = normalize(input);
    let tokens: Vec<_> = text.split_whitespace().collect();
    match text.as_str() {
        "ਮੇਰਾ ਏ" | "ਮੇਰਾ ਹੈ" | "ਇਹ ਮੇਰਾ ਹੈ" | "ਇਹ ਮੇਰਾ ਏ" |
        "ਮੇਰੀ ਆ" | "ਮੇਰੀ ਏ" | "ਮੇਰਾ ਆ" | "mera ae" | "میرا اے" =>
            ownership(context, "personal"),
        "ਸਾਡਾ ਏ" | "ਸਾਡੀ ਆ" | "ਇਹ ਸਾਡਾ ਹੈ" | "ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ" | "sada ae" | "ساڈا اے" => ownership(context, "group"),
        "ਇਹ ਆਪਣੀ ਆ" | "ਆਪਣਾ ਹੀ ਆ" | "ਇਹ ਆਪਣਾ ਹੈ" => ownership(context, "own"),
        "ਇਹ ਦਾਸ ਦਾ ਹੈ" | "ਦਾਸ ਦਾ ਏ" => ownership(context, "das"),
        "ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ" | "delete ਨਾ ਕਰੀਂ" | "ਇਹ ਨਾ ਮਿਟਾਈਂ" =>
            resolve(Intent::ProhibitDelete, &context.files),
        "ਪਿਛਲੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ" | "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ" | "ਪਿਛਲੀ ਫਾਈਲ ਖੋਲ੍ਹੋ" | "previous wali khol de" => referenced_file(context, Some("previous")),
        _ if open_phrase(&tokens) => {
            let reference = if tokens.iter().any(|t| matches!(*t, "ਇਹਨੂੰ" | "ਇਸਨੂੰ" | "ehnu" | "ایہنوں")) { Some("focus") } else { None };
            referenced_file(context, reference)
        },
        _ => Outcome::Unsupported
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn context() -> Context { Context { files: vec!["file-1".into()], objects: vec!["cup-1".into()], speaker: Some("speaker-1".into()), ..Context::default() } }
    #[test] fn compositional_paraphrases() {
        for subject in ["ਇਹਨੂੰ", "ਇਸਨੂੰ", "ਉਹਨੂੰ", "ਓਹਨੂੰ"] {
            for verb in ["ਖੋਲ੍ਹ", "ਖੋਲ"] {
                for ending in ["ਦੇ", "ਦਿਓ", "ਦਿਉ"] {
                    for prefix in ["", "ਜ਼ਰਾ "] {
                        assert_eq!(interpret(&format!("{prefix}{subject} {verb} {ending}"), &context()), Outcome::Resolved(Intent::Open, "file-1".into()));
                    }
                }
            }
        }
    }
    #[test] fn scripts_and_mixed_language() {
        for phrase in ["ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ", "EHNU  KHOL DE", "ایہنوں کھول دے۔", "ਖੋਲ੍ਹੀਂ ਭਲਾ", "zara ohnu open kar de", "ਓਹ ਵਾਲੀ ਫ਼ਾਈਲ ਵਿਖਾ"] {
            assert_eq!(interpret(phrase, &context()), Outcome::Resolved(Intent::Open, "file-1".into()));
        }
    }
    #[test] fn ownership_is_only_a_claim() {
        for phrase in ["ਮੇਰਾ ਏ", "ਇਹ ਮੇਰਾ ਹੈ", "mera ae", "میرا اے", "ਮੇਰੀ ਆ"] {
            assert_eq!(interpret(phrase, &context()), Outcome::Claim { object: "cup-1".into(), claimant: Claimant::Speaker("speaker-1".into()) });
        }
    }
    #[test] fn unresolved_references() {
        assert_eq!(interpret("ਮੇਰਾ ਏ", &Context::default()), Outcome::Clarify);
        let mut c = context(); c.files.push("file-2".into());
        assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
    }
    #[test] fn focused_and_previous_references() {
        let mut c = Context { files: vec!["a".into(), "b".into()], focused_file: Some("b".into()), previous_file: Some("a".into()), ..Context::default() };
        assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Resolved(Intent::Open, "b".into()));
        assert_eq!(interpret("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", &c), Outcome::Resolved(Intent::Open, "a".into()));
        assert_eq!(interpret("ਓਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
        c.files.remove(1);
        assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
        c.previous_file = None;
        assert_eq!(interpret("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", &c), Outcome::Clarify);
    }
    #[test] fn speaker_and_group_claims() {
        let mut c = context();
        assert_eq!(interpret("ਇਹ ਆਪਣੀ ਆ", &c), Outcome::Clarify);
        assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Clarify);
        assert_eq!(interpret("ਸਾਡਾ ਏ", &c), Outcome::Clarify);
        c.group = Some("group-1".into());
        c.own_refers_to_group = Some(true);
        for phrase in ["ਸਾਡਾ ਏ", "ਇਹ ਆਪਣੀ ਆ", "ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ"] {
            assert_eq!(interpret(phrase, &c), Outcome::Claim { object: "cup-1".into(), claimant: Claimant::Group("group-1".into()) });
        }
        c.das_is_self = true;
        assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Claim { object: "cup-1".into(), claimant: Claimant::Speaker("speaker-1".into()) });
        c.other_das = Some("person-2".into());
        assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Clarify);
        c.das_is_self = false;
        assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Claim { object: "cup-1".into(), claimant: Claimant::Other("person-2".into()) });
        c.objects.push("tea-1".into());
        assert_eq!(interpret("ਮੇਰਾ ਏ", &c), Outcome::Clarify);
        c.focused_object = Some("tea-1".into());
        assert_eq!(interpret("ਮੇਰਾ ਏ", &c), Outcome::Claim { object: "tea-1".into(), claimant: Claimant::Speaker("speaker-1".into()) });
        c.objects.pop();
        assert_eq!(interpret("ਮੇਰਾ ਏ", &c), Outcome::Clarify);
    }
    #[test] fn prohibition() {
        assert_eq!(interpret("delete ਨਾ ਕਰੀਂ", &context()), Outcome::Resolved(Intent::ProhibitDelete, "file-1".into()));
    }
    #[test] fn unsupported_is_not_execution() {
        for s in ["ਮੇਰਾ ਏ?", "ਉਹ ਕਹਿੰਦਾ ਮੇਰਾ ਏ", "ਇਹ ਮੇਰਾ ਨਹੀਂ", "ਮਿਟਾ ਦੇ", "ਉਹ ਕਹਿੰਦਾ ਸੀ ਮਿਟਾ ਦੇ", "ਚੱਲ ਇਹਦਾ ਭੋਗ ਪਾ ਦੇ", "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ ਤੇ ਮਿਟਾ ਦੇ", "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ ਦੇ", "ਖੋਲ੍ਹ ਦੇ?", "ਉਹ ਕਹਿੰਦਾ ਖੋਲ੍ਹ ਦੇ", ""] {
            assert_eq!(interpret(s, &context()), Outcome::Unsupported);
        }
    }
}
