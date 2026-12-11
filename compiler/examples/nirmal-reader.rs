// SPDX-License-Identifier: Apache-2.0
//! Standalone read-only Punjabi front end for the dedicated K5 guest.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "reader/guest.rs"]
mod guest;
#[path = "common/input.rs"]
mod input;

use nirmal::punjabi::{ReadReply, ReadSession};
use std::io::{self, IsTerminal, Write};

const HELP: &str = r#"nirmal-reader [--disk IMAGE] [--opt O0|O2]
ਫ਼ਾਈਲਾਂ ਦੀ ਸੂਚੀ ਲਈ ‘ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ’ ਲਿਖੋ।
ਫ਼ਾਈਲ ਪੜ੍ਹਨ ਲਈ ‘ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ’ ਲਿਖੋ।
ਚੋਣ ਬਦਲਣ ਲਈ ‘ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ’ ਲਿਖੋ। ਨਾਂ ਵੇਖ ਕੇ ‘ਹਾਂ’ ਜਾਂ ‘ਨਹੀਂ’ ਲਿਖੋ।
‘ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?’ ਨਾਲ ਪਿਛਲੀਆਂ ੧੬ ਵਾਰੀਆਂ ਦੀ ਸੂਚੀ ਵੇਖੋ।
‘ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ’ ਨਾਲ ਲਿਖਤ ਵਾਲੀਆਂ ਫ਼ਾਈਲਾਂ ਲੱਭੋ।
‘ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ’ ਨਾਲ ਮੁੜ ਸ਼ੁਰੂ ਕਰੋ। ਬਾਹਰ ਜਾਣ ਲਈ /quit ਲਿਖੋ।"#;

fn render(session: &ReadSession, reply: ReadReply) -> String {
    use ReadReply::*;
    match reply {
        Listed | Which => {
            let mut n = 0;
            let mut lines: Vec<_> = session
                .entries()
                .iter()
                .map(|(p, dir)| {
                    if *dir {
                        format!("ਫੋਲਡਰ  \"{p}/\"")
                    } else {
                        n += 1;
                        format!("{n}  \"{p}\"")
                    }
                })
                .collect();
            if reply == Which {
                lines.push("ਕਿਹੜੀ ਫ਼ਾਈਲ? ਨੰਬਰ ਜਾਂ ਦੋਹਰੇ ਹਵਾਲਾ ਚਿੰਨ੍ਹਾਂ ਵਿੱਚ ਨਾਂ ਲਿਖੋ।".into());
            }
            if lines.is_empty() {
                "ਸੂਚੀ ਖਾਲੀ ਏ।".into()
            } else {
                lines.join("\n")
            }
        }
        History if session.history().is_empty() => "ਮੈਨੂੰ ਕੋਈ ਪੜ੍ਹੀ ਹੋਈ ਫ਼ਾਈਲ ਯਾਦ ਨਹੀਂ।".into(),
        History => {
            let mut names = vec!["ਪੜ੍ਹੀਆਂ ਫ਼ਾਈਲਾਂ (ਆਖ਼ਰੀ ਵਾਰ ਪੜ੍ਹੀ ਫ਼ਾਈਲ ਸਭ ਤੋਂ ਉੱਪਰ)".to_owned()];
            for (n, &index) in session.history().iter().enumerate() {
                names.push(format!("{}  \"{}\"", n + 1, session.entries()[index].0));
            }
            names.join("\n")
        }
        SearchResults(names) => {
            if names.is_empty() {
                "ਇਸ ਲਿਖਤ ਵਾਲੀ ਕੋਈ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।".into()
            } else {
                let mut rows = vec!["ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):".to_owned()];
                for (i, name) in names.iter().enumerate() {
                    rows.push(format!("{}  \"{name}\"", i + 1));
                }
                rows.join("\n")
            }
        }
        NoEarlier => "ਇਸ ਤੋਂ ਪਹਿਲਾਂ ਦੀ ਕੋਈ ਫ਼ਾਈਲ ਯਾਦ ਨਹੀਂ।".into(),
        Content { path, text } => {
            let data = text.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{path}\" → \"{data}\"")
        }
        Confirm(path) => format!("\"{path}\" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।"),
        Cancelled => "ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ।".into(),
        NotFound => "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।".into(),
        Prohibited => "ਕੁਝ ਵੀ ਨਹੀਂ ਮਿਟਾਇਆ।".into(),
        Unsupported => "ਗੱਲ ਸਾਫ਼ ਨਹੀਂ ਹੋਈ। ਫ਼ਾਈਲਾਂ ਵਿਖਾਉਣ ਜਾਂ ਪੜ੍ਹਨ ਲਈ ਕਹੋ।".into(),
        Reset => "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਗਈ ਹਾਂ।".into(),
    }
}

// The native guest maintains an independent sequence of successful reads.
// Never display a reply based on a different order than the one it observed.
fn verify_history(session: &ReadSession, native: &[usize]) -> io::Result<()> {
    if session.history() != native {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "reader history mismatch",
        ));
    }
    Ok(())
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> io::Result<()> {
    use std::{env, path::PathBuf};
    let mut disk = None;
    let mut opt = None;
    let mut args = env::args_os().skip(1);
    let usage = || io::Error::new(io::ErrorKind::InvalidInput, HELP);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help") => {
                println!("{HELP}");
                return Ok(());
            }
            Some("--disk") if disk.is_none() => {
                disk = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            Some("--opt") if opt.is_none() => {
                opt = Some(
                    match args.next().and_then(|s| s.into_string().ok()).as_deref() {
                        Some("O0") => "O0",
                        Some("O2") => "O2",
                        _ => return Err(usage()),
                    },
                )
            }
            _ => return Err(usage()),
        }
    }
    // CI artifacts keep results/ and kernel/ together. Source builds are
    // launched from the checkout root. Never use the input disk's directory.
    let exe = env::current_exe()?;
    let root = match exe.parent() {
        Some(dir) if dir.ends_with("results") => dir.parent().ok_or_else(usage)?.to_owned(),
        _ => env::current_dir()?,
    };
    let build = root.join("kernel/build");
    let disk = disk.unwrap_or_else(|| build.join("reader-demo.img"));
    let kernel = build.join(format!("console-reader-{}.elf", opt.unwrap_or("O2")));
    let mut vm = guest::Guest::boot(&kernel, &disk)?;
    let mut session = ReadSession::new(vm.list()?)?;
    verify_history(&session, &vm.history()?)?;
    if io::stdin().is_terminal() {
        println!("{HELP}");
    }
    let mut out = io::stdout().lock();
    input::lines(io::stdin().lock(), |line| {
        let reply = match session.search(line, |i| vm.scan(i))? {
            Some(reply) => reply,
            None => session.turn(line, |i| vm.read(i))?,
        };
        if reply == ReadReply::Reset {
            vm.reset()?;
        }
        if matches!(
            reply,
            ReadReply::Content { .. } | ReadReply::History | ReadReply::Reset | ReadReply::SearchResults(_)
        ) {
            verify_history(&session, &vm.history()?)?;
        }
        writeln!(out, "{}", render(&session, reply))?;
        out.flush()
    })?;
    vm.finish()
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    eprintln!("nirmal-reader requires Linux x86-64");
    std::process::exit(2);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_whole_invalid_lines_before_the_next_answer() {
        let mut session = ReadSession::new(vec![("A".into(), false)]).unwrap();
        let mut data = "ਖੋਲ੍ਹੋ\r\n".as_bytes().to_vec();
        data.extend(b"\xffyes\nyes\n");
        data.extend("ਖੋਲ੍ਹੋ\n".as_bytes());
        data.extend(vec![b' '; nirmal::punjabi::MAX_INPUT + 2]);
        data.extend(b"yes\nyes\n/quit\n");
        let mut answers = Vec::new();
        input::lines(&data[..], |line| {
            answers.push(session.turn(line, |_| panic!("stale approval"))?);
            Ok(())
        })
        .unwrap();
        use ReadReply::*;
        assert_eq!(
            answers,
            [
                Confirm("A".into()),
                Unsupported,
                Unsupported,
                Confirm("A".into()),
                Unsupported,
                Unsupported
            ]
        );
    }

    #[test]
    fn refuse_out_of_sync_guest_before_displaying_a_reply() {
        let mut s = ReadSession::new(vec![("A".into(), false), ("B".into(), false)]).unwrap();
        for line in ["\"A\" ਪੜ੍ਹੋ", "\"B\" ਪੜ੍ਹੋ", "\"B\" ਪੜ੍ਹੋ"] {
            s.turn(line, |_| Ok("contents".into())).unwrap();
        }
        verify_history(&s, &[1, 0]).unwrap();
        for wrong in [vec![], vec![0, 1], vec![1, 0, 1], vec![1, 1, 0]] {
            assert!(verify_history(&s, &wrong).is_err());
        }
        s.turn("/reset", |_| panic!()).unwrap();
        assert!(verify_history(&s, &[1, 0]).is_err());
        verify_history(&s, &[]).unwrap();
    }

    #[test]
    fn render_text_as_one_quoted_value() {
        let s = ReadSession::new(vec![]).unwrap();
        assert_eq!(
            render(
                &s,
                ReadReply::Content {
                    path: "A".into(),
                    text: r#"rm "B"\x"#.into()
                }
            ),
            r#""A" → "rm \"B\"\\x""#
        );
    }
}
