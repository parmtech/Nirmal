// SPDX-License-Identifier: Apache-2.0
//! Offline text demo with two objects and two imaginary file names.
use nirmal::punjabi::{Claimant, Clarification, Context, Dialogue, Intent, Outcome, MAX_INPUT};
use std::io::{self, BufRead, IsTerminal, Read, Write};

const HELP: &str = r#"ਨਿਰਮਲ • ਪੰਜਾਬੀ ਗੱਲਬਾਤ
ਇੱਕ ਵਾਰੀ ਇੱਕ ਵਾਕ ਲਿਖੋ। ਮਿਸਾਲ ਲਈ ‘ਇਹ ਚਾਹ ਦਾ ਕੱਪ ਮੇਰਾ ਹੈ’ ਤੇ ਫਿਰ ‘ਇਹ ਕਿਹਦਾ ਏ?’
ਕੱਪ ਤੇ ਚਾਹ ਵੱਖ ਹਨ। "ਨੋਟ" ਤੇ "ਚਿੱਠੀ" ਸਿਰਫ਼ ਮਿਸਾਲਾਂ ਹਨ। ਕੋਈ ਫ਼ਾਈਲ ਨਹੀਂ ਖੁੱਲ੍ਹੇਗੀ।
‘ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ’ ਨਾਲ ਮੁੜ ਸ਼ੁਰੂ ਕਰੋ। ਬਾਹਰ ਜਾਣ ਲਈ /quit ਲਿਖੋ।
--group       ‘ਸਾਡਾ’ ਸਾਂਝੇ ਸਮੂਹ ਲਈ ਵਰਤੋ
--das-self    ‘ਦਾਸ’ ਬੋਲਣ ਵਾਲੇ ਲਈ ਵਰਤੋ
--das-other   ‘ਦਾਸ’ ਕਿਸੇ ਹੋਰ ਲਈ ਵਰਤੋ"#;

fn demo(args: &[String]) -> Dialogue {
    let has = |key| args.iter().any(|a| a == key);
    Dialogue::new(Context {
        speaker: Some("speaker".into()),
        group: has("--group").then(|| "group".into()),
        das_is_self: has("--das-self"),
        other_das: has("--das-other").then(|| "other".into()),
        files: vec!["ਨੋਟ".into(), "ਚਿੱਠੀ".into()],
        objects: vec!["ਕੱਪ".into(), "ਚਾਹ".into()],
        cup: Some("ਕੱਪ".into()),
        tea: Some("ਚਾਹ".into()),
        ..Context::default()
    })
}

fn statement(object: &str, who: &Claimant, positive: bool, recalled: bool) -> String {
    let owner = match (who, object) {
        (Claimant::Speaker(_), "ਚਾਹ") => "ਤੁਹਾਡੀ",
        (Claimant::Speaker(_), _) => "ਤੁਹਾਡਾ",
        (Claimant::Group(_), "ਚਾਹ") => "ਤੁਹਾਡੇ ਸਮੂਹ ਦੀ",
        (Claimant::Group(_), _) => "ਤੁਹਾਡੇ ਸਮੂਹ ਦਾ",
        (Claimant::Other(_), "ਚਾਹ") => "ਦਾਸ ਦੀ",
        (Claimant::Other(_), _) => "ਦਾਸ ਦਾ",
    };
    let end = if positive { "ਏ" } else { "ਨਹੀਂ" };
    let intro = if recalled {
        "ਤੁਸੀਂ ਕਿਹਾ ਸੀ ਕਿ"
    } else {
        "ਤੁਹਾਡੇ ਮੁਤਾਬਕ"
    };
    format!("{intro} {object} {owner} {end}।")
}

fn reply(session: &mut Dialogue, line: &str) -> String {
    match session.turn(line) {
        Outcome::Claim { object, claimant } => statement(&object, &claimant, true, false),
        Outcome::Denial { object, claimant } => statement(&object, &claimant, false, false),
        Outcome::Question { reports, .. } if reports.is_empty() => {
            "ਇਸ ਬਾਰੇ ਮੈਨੂੰ ਕੋਈ ਪਿਛਲੀ ਗੱਲ ਯਾਦ ਨਹੀਂ।".into()
        }
        Outcome::Question { reports, .. } => reports
            .iter()
            .map(|r| statement(&r.object, &r.claimant, r.positive, true))
            .collect::<Vec<_>>()
            .join(" "),
        Outcome::Clarify => match session.clarification() {
            Some(Clarification::Object) => "ਕਿਹੜੀ ਚੀਜ਼ ਦੀ ਗੱਲ ਕਰ ਰਹੇ ਓ, ਕੱਪ ਜਾਂ ਚਾਹ?".into(),
            Some(Clarification::File) => "ਕਿਹੜੀ ਫ਼ਾਈਲ? \"ਨੋਟ\" ਜਾਂ \"ਚਿੱਠੀ\" ਲਿਖੋ।".into(),
            _ => "ਤੁਸੀਂ ਆਪਣੇ ਲਈ ਕਹਿ ਰਹੇ ਓ ਜਾਂ ਹੋਰ ਕਿਸੇ ਲਈ? ਜੇ ਆਪਣੇ ਲਈ, ਤਾਂ ‘ਮੈਂ’ ਲਿਖੋ।".into(),
        },
        Outcome::Resolved(Intent::Open, id) => format!("ਤੁਸੀਂ ‘{id}’ ਖੋਲ੍ਹਣ ਲਈ ਕਿਹਾ ਏ।"),
        Outcome::Resolved(Intent::ProhibitDelete, id) => format!("ਤੁਸੀਂ ‘{id}’ ਮਿਟਾਉਣ ਤੋਂ ਰੋਕਿਆ ਏ।"),
        Outcome::Reset => "ਪਿਛਲੀ ਗੱਲਬਾਤ ਭੁੱਲ ਗਈ ਹਾਂ।".into(),
        Outcome::Unsupported => "ਇਹ ਗੱਲ ਸਮਝ ਨਹੀਂ ਆਈ। ਹੋਰ ਤਰੀਕੇ ਨਾਲ ਕਹੋ ਜੀ।".into(),
    }
}

// Bound input before allocating for a whole line. Drain rejected data
// through its delimiter so no suffix can become a new utterance.
fn run(mut input: impl BufRead, mut out: impl Write, session: &mut Dialogue) -> io::Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let n = (&mut input)
            .take((MAX_INPUT + 2) as u64)
            .read_until(b'\n', &mut buf)?;
        if n == 0 {
            return Ok(());
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        } else if n == MAX_INPUT + 2 {
            input.skip_until(b'\n')?;
        }
        let line = std::str::from_utf8(&buf).unwrap_or("");
        if line == "/quit" {
            return Ok(());
        }
        writeln!(out, "{}", reply(session, line))?;
        out.flush()?;
    }
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    if args
        .iter()
        .any(|a| !matches!(a.as_str(), "--group" | "--das-self" | "--das-other"))
    {
        eprintln!("{HELP}");
        std::process::exit(2);
    }
    if io::stdin().is_terminal() {
        println!("{HELP}");
    }
    run(io::stdin().lock(), io::stdout().lock(), &mut demo(&args))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remember_correct_and_ask_again() {
        let mut out = Vec::new();
        run(
            "ਕੱਪ ਮੇਰਾ ਏ\r\nਨਹੀਂ, ਚਾਹ\nਕੱਪ ਕਿਹਦਾ ਏ?\nਇਹ ਕਿਹਦੀ ਆ?\n/quit\nਕੱਪ ਮੇਰਾ ਏ\n".as_bytes(),
            &mut out,
            &mut demo(&[]),
        )
        .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "ਤੁਹਾਡੇ ਮੁਤਾਬਕ ਕੱਪ ਤੁਹਾਡਾ ਏ।\nਤੁਹਾਡੇ ਮੁਤਾਬਕ ਚਾਹ ਤੁਹਾਡੀ ਏ।\nਇਸ ਬਾਰੇ ਮੈਨੂੰ ਕੋਈ ਪਿਛਲੀ ਗੱਲ ਯਾਦ ਨਹੀਂ।\nਤੁਸੀਂ ਕਿਹਾ ਸੀ ਕਿ ਚਾਹ ਤੁਹਾਡੀ ਏ।\n");
    }
    #[test]
    fn reject_entire_invalid_line_and_expire_pending_question() {
        let mut input = "ਮੇਰਾ ਏ\n".as_bytes().to_vec();
        input.push(255);
        input.extend("ਕੱਪ\nਕੱਪ\n".as_bytes());
        input.extend(vec![b' '; MAX_INPUT + 2]);
        input.extend("ਕੱਪ ਮੇਰਾ ਏ\nਚਾਹ ਮੇਰੀ ਆ".as_bytes());
        let mut out = Vec::new();
        run(input.as_slice(), &mut out, &mut demo(&[])).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().count(), 5);
        assert_eq!(text.matches("ਸਮਝ ਨਹੀਂ ਆਈ").count(), 3);
        assert!(text.ends_with("ਚਾਹ ਤੁਹਾਡੀ ਏ।\n"));
    }
}
