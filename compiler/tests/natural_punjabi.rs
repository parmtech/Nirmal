// SPDX-License-Identifier: Apache-2.0
//! Offline research baseline. Interpretation only, never executes commands.
#[derive(Debug, PartialEq, Eq)]
pub enum Intent { Open, OwnershipClaim, ProhibitDelete }
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome { Resolved(Intent, String), Clarify, Unsupported }
#[derive(Default)]
pub struct Context { pub files: Vec<String>, pub objects: Vec<String> }
fn normalize(s: &str) -> String {
    s.trim().trim_end_matches(['.', '।', '۔', '!']).split_whitespace()
        .collect::<Vec<_>>().join(" ").to_lowercase()
}
fn resolve(intent: Intent, candidates: &[String]) -> Outcome {
    match candidates { [one] => Outcome::Resolved(intent, one.clone()), _ => Outcome::Clarify }
}
pub fn interpret(input: &str, context: &Context) -> Outcome {
    let text = normalize(input);
    // Exact reviewed phrases only. Unknown language must abstain.
    // Questions, quotations, reported speech and embedded commands are not stripped.
    match text.as_str() {
        "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ" | "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ" | "ਇਹਨੂੰ ਖੋਲ੍ਹੋ" |
        "ਉਹਨੂੰ ਖੋਲ੍ਹ ਦੇ" | "ਖੋਲ੍ਹੀਂ ਭਲਾ" | "ਜ਼ਰਾ ਵਿਖਾਈਂ ਖੋਲ੍ਹ ਕੇ" |
        "ਓਹ ਵਾਲੀ ਫਾਇਲ ਵਿਖਾ" | "ਓਹ ਵਾਲੀ ਫ਼ਾਈਲ ਵਿਖਾ" |
        "ehnu khol de" | "ehnu open kar de" | "ایہنوں کھول دے" =>
            resolve(Intent::Open, &context.files),
        "ਮੇਰਾ ਏ" | "ਮੇਰਾ ਹੈ" | "ਇਹ ਮੇਰਾ ਹੈ" | "ਇਹ ਮੇਰਾ ਏ" |
        "mera ae" | "میرا اے" => resolve(Intent::OwnershipClaim, &context.objects),
        "ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ" | "delete ਨਾ ਕਰੀਂ" | "ਇਹ ਨਾ ਮਿਟਾਈਂ" =>
            resolve(Intent::ProhibitDelete, &context.files),
        _ => Outcome::Unsupported
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn context() -> Context { Context { files: vec!["file-1".into()], objects: vec!["cup-1".into()] } }
    #[test] fn scripts_and_mixed_language() {
        for phrase in ["ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ", "EHNU  KHOL DE", "ایہنوں کھول دے۔", "ਖੋਲ੍ਹੀਂ ਭਲਾ"] {
            assert_eq!(interpret(phrase, &context()), Outcome::Resolved(Intent::Open, "file-1".into()));
        }
    }
    #[test] fn ownership_is_only_a_claim() {
        for phrase in ["ਮੇਰਾ ਏ", "ਇਹ ਮੇਰਾ ਹੈ", "mera ae", "میرا اے"] {
            assert_eq!(interpret(phrase, &context()), Outcome::Resolved(Intent::OwnershipClaim, "cup-1".into()));
        }
    }
    #[test] fn unresolved_references() {
        assert_eq!(interpret("ਮੇਰਾ ਏ", &Context::default()), Outcome::Clarify);
        let mut c = context(); c.files.push("file-2".into());
        assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
    }
    #[test] fn prohibition() {
        assert_eq!(interpret("delete ਨਾ ਕਰੀਂ", &context()), Outcome::Resolved(Intent::ProhibitDelete, "file-1".into()));
    }
    #[test] fn unsupported_is_not_execution() {
        for s in ["ਮੇਰਾ ਏ?", "ਉਹ ਕਹਿੰਦਾ ਮੇਰਾ ਏ", "ਇਹ ਮੇਰਾ ਨਹੀਂ", "ਇਹ ਆਪਣੀ ਆ", "ਇਹ ਦਾਸ ਦਾ ਹੈ", "ਮਿਟਾ ਦੇ", "ਉਹ ਕਹਿੰਦਾ ਸੀ ਮਿਟਾ ਦੇ", "ਚੱਲ ਇਹਦਾ ਭੋਗ ਪਾ ਦੇ", "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ ਤੇ ਮਿਟਾ ਦੇ", ""] {
            assert_eq!(interpret(s, &context()), Outcome::Unsupported);
        }
    }
}
