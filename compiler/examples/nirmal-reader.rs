// SPDX-License-Identifier: Apache-2.0
//! Punjabi front end. Default to the separate read-only guest.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "reader/guest.rs"]
mod guest;
#[path = "common/input.rs"]
mod input;

use nirmal::punjabi::{
    Edit, EditBackend, EditError, EditReply, EditSession, ReadReply, ReadSession,
};
use std::io::{self, IsTerminal, Write};

const HELP: &str = r#"nirmal-reader [--disk IMAGE] [--opt O0|O2] [--edit [--save-as NEW_IMAGE]]
ਫ਼ਾਈਲਾਂ ਦੀ ਸੂਚੀ ਲਈ ‘ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ’ ਲਿਖੋ।
ਫ਼ਾਈਲ ਪੜ੍ਹਨ ਲਈ ‘ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ’ ਲਿਖੋ।
ਚੋਣ ਬਦਲਣ ਲਈ ‘ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ’ ਲਿਖੋ। ਨਾਂ ਵੇਖ ਕੇ ‘ਹਾਂ’ ਜਾਂ ‘ਨਹੀਂ’ ਲਿਖੋ।
‘ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?’ ਨਾਲ ਪਿਛਲੀਆਂ ੧੬ ਵਾਰੀਆਂ ਦੀ ਸੂਚੀ ਵੇਖੋ।
‘ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ’ ਨਾਲ ਲਿਖਤ ਵਾਲੀਆਂ ਫ਼ਾਈਲਾਂ ਲੱਭੋ।
‘ਅਰਥ ਤੋਂ "ਚਿੱਠੀ" ਲੱਭੋ’ ਨਾਲ ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਲਿਖਤ ਲੱਭੋ।
‘ਅਰਥ ਤੋਂ "ਚਾਹ" ਤੇ "ਕੱਪ" ਲੱਭੋ’ ਦੋਵੇਂ ਸ਼ਬਦਾਂ ਦੀ ਖੋਜ ਕਰਦਾ ਏ। ‘ਜਾਂ’ ਨਾਲ ਕੋਈ ਇੱਕ।
‘ਉਹੀ ਫੇਰ ਲੱਭੋ’ ਪਿਛਲੀ ਖੋਜ ਮੁੜ ਕਰਦਾ ਏ। ‘ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ’ ਨਾਲ ਇੱਕ ਸ਼ਬਦ ਬਦਲੋ।
‘ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ’ ਨਾਲ ਪਿਛਲੇ ਹਵਾਲੇ ਭੁੱਲ ਜਾਣਗੇ। ਬਾਹਰ ਜਾਣ ਲਈ /quit ਲਿਖੋ।
ਸੋਧ ਲਈ --edit ਵਰਤੋ। ਨਵੀਂ ਡਿਸਕ ਸੰਭਾਲਣ ਲਈ --save-as ਨਾਲ ਨਵਾਂ ਨਾਂ ਦਿਓ।"#;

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
        RelatedResults(names) => {
            if names.is_empty() {
                "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।".into()
            } else {
                let mut rows = vec!["ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:".to_owned()];
                for (i, name) in names.iter().enumerate() {
                    rows.push(format!("{}  \"{name}\"", i + 1));
                }
                rows.join("\n")
            }
        }
        SearchClarify { term, options } => {
            let choices = options.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(" ਜਾਂ ");
            format!("\"{term}\" ਦਾ ਕਿਹੜਾ ਅਰਥ? {choices}। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।")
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
impl EditBackend for guest::Guest {
    fn list(&mut self) -> io::Result<Vec<(String, bool)>> {
        self.list()
    }
    fn read(&mut self, index: usize) -> io::Result<String> {
        self.read(index)
    }
    fn scan(&mut self, index: usize) -> io::Result<String> {
        self.scan(index)
    }
    fn apply(&mut self, edit: &Edit) -> io::Result<bool> {
        match edit {
            Edit::Create { path } => self.edit(b'N', path, ""),
            Edit::Folder { path } => self.edit(b'D', path, ""),
            Edit::Write { path, text } => self.edit(b'W', path, text),
            Edit::Copy { path, to } => self.edit(b'C', path, to),
            Edit::Move { path, to } => self.edit(b'M', path, to),
        }
    }
}

fn edit_text(session: &ReadSession, reply: EditReply) -> String {
    match reply {
        EditReply::Read(ReadReply::Unsupported) => {
            "ਗੱਲ ਸਾਫ਼ ਨਹੀਂ ਹੋਈ। ਫ਼ਾਈਲ ਦਾ ਨਾਂ ਤੇ ਕੰਮ ਸਾਫ਼ ਦੱਸੋ ਜੀ।".into()
        }
        EditReply::Read(read) => render(session, read),
        EditReply::Preview(edit) => {
            let question = match edit {
                Edit::Create { path } => format!("ਖਾਲੀ ਫ਼ਾਈਲ \"{path}\" ਬਣਾਵਾਂ?"),
                Edit::Folder { path } => format!("ਫੋਲਡਰ \"{path}\" ਬਣਾਵਾਂ?"),
                Edit::Write { path, text } if text.is_empty() => {
                    format!("\"{path}\" ਦੀ ਸਾਰੀ ਲਿਖਤ ਹਟਾਵਾਂ?")
                }
                Edit::Write { path, text } => {
                    format!("\"{path}\" ਦੀ ਸਾਰੀ ਲਿਖਤ ਦੀ ਥਾਂ \"{text}\" ਲਿਖਾਂ?")
                }
                Edit::Copy { path, to } => format!("\"{path}\" ਦੀ ਕਾਪੀ \"{to}\" ਬਣਾਵਾਂ?"),
                Edit::Move { path, to } => format!("\"{path}\" ਦਾ ਨਵਾਂ ਨਾਂ \"{to}\" ਰੱਖਾਂ?"),
            };
            format!("{question} ਹਾਂ ਜਾਂ ਨਹੀਂ।")
        }
        EditReply::Applied(edit) => match edit {
            Edit::Create { path } => format!("ਫ਼ਾਈਲ \"{path}\" ਬਣਾ ਦਿੱਤੀ।"),
            Edit::Folder { path } => format!("ਫੋਲਡਰ \"{path}\" ਬਣਾ ਦਿੱਤਾ।"),
            Edit::Write { path, text } if text.is_empty() => format!("\"{path}\" ਖਾਲੀ ਕਰ ਦਿੱਤੀ।"),
            Edit::Write { path, .. } => format!("\"{path}\" ਵਿੱਚ ਲਿਖ ਦਿੱਤਾ।"),
            Edit::Copy { to, .. } => format!("ਕਾਪੀ \"{to}\" ਬਣਾ ਦਿੱਤੀ।"),
            Edit::Move { to, .. } => format!("ਨਵਾਂ ਨਾਂ \"{to}\" ਰੱਖ ਦਿੱਤਾ।"),
        },
        EditReply::Cancelled => "ਠੀਕ ਏ, ਕੋਈ ਤਬਦੀਲੀ ਨਹੀਂ ਕੀਤੀ।".into(),
        EditReply::Rejected(reason) => match reason {
            EditError::AlreadyExists => "ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਹੀ ਵਰਤਿਆ ਹੋਇਆ ਏ।",
            EditError::MissingFile => "ਇਸ ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।",
            EditError::MissingParent => "ਪਹਿਲਾਂ ਇਸ ਦਾ ਫੋਲਡਰ ਬਣਾਓ।",
            EditError::Full => "ਡਿਸਕ ਦੀ ਸੂਚੀ ਭਰੀ ਹੋਈ ਏ।",
            EditError::BadPath => "ਨਾਂ ਜਾਂ ਰਾਹ ਠੀਕ ਨਹੀਂ। ਵੱਧ ਤੋਂ ਵੱਧ 64 ਬਾਈਟ ਲਿਖੋ।",
            EditError::BadText => "ਇੱਕੋ ਲਾਈਨ ਵਿੱਚ ਵੱਧ ਤੋਂ ਵੱਧ 128 ਬਾਈਟ ਲਿਖੋ।",
            EditError::NeedName => "ਕਿਹੜੀ ਫ਼ਾਈਲ? ਪੂਰੇ ਹੁਕਮ ਵਿੱਚ ਨਾਂ ਵੀ ਲਿਖੋ।",
            EditError::Refused => "ਸਿਸਟਮ ਨੇ ਤਬਦੀਲੀ ਮਨਜ਼ੂਰ ਨਹੀਂ ਕੀਤੀ।",
        }
        .into(),
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
enum Session {
    Read(ReadSession),
    Edit(EditSession),
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl Session {
    fn reader(&self) -> &ReadSession {
        match self {
            Self::Read(s) => s,
            Self::Edit(s) => s.reader(),
        }
    }

    fn turn(&mut self, line: &str, vm: &mut guest::Guest) -> io::Result<String> {
        let reply = match self {
            Self::Read(s) => EditReply::Read(match s.search(line, |i| vm.scan(i))? {
                Some(reply) => reply,
                None => s.turn(line, |i| vm.read(i))?,
            }),
            Self::Edit(s) => s.turn(line, vm)?,
        };
        if matches!(reply, EditReply::Read(ReadReply::Reset)) {
            vm.reset()?;
        }
        if matches!(
            reply,
            EditReply::Applied(_)
                | EditReply::Read(
                    ReadReply::Content { .. }
                        | ReadReply::History
                        | ReadReply::Reset
                        | ReadReply::SearchResults(_)
                        | ReadReply::RelatedResults(_)
                        | ReadReply::SearchClarify { .. }
                )
        ) {
            verify_history(self.reader(), &vm.history()?)?;
        }
        Ok(match (self, reply) {
            (Self::Read(s), EditReply::Read(read)) => render(s, read),
            (Self::Edit(s), reply) => edit_text(s.reader(), reply),
            _ => unreachable!(),
        })
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> io::Result<()> {
    use std::{env, path::PathBuf};
    let mut disk = None;
    let mut opt = None;
    let mut edit = false;
    let mut output = None;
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
            Some("--edit") if !edit => edit = true,
            Some("--save-as") if output.is_none() => {
                output = Some(PathBuf::from(args.next().ok_or_else(usage)?))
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
    if let Some(path) = &output {
        if !edit || path.file_name().is_none() {
            return Err(usage());
        }
        // Fail early for convenience. The final atomic link is authoritative.
        match path.symlink_metadata() {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "choose a new image name",
                ))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            if !parent.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "missing image output directory",
                ));
            }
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
    let mode = if edit { "editor" } else { "reader" };
    let kernel = build.join(format!("console-{mode}-{}.elf", opt.unwrap_or("O2")));
    let (mut vm, mut session) = if edit {
        let mut vm = guest::Guest::boot_editor(&kernel, &disk)?;
        let session = Session::Edit(EditSession::new(vm.list()?)?);
        (vm, session)
    } else {
        let mut vm = guest::Guest::boot(&kernel, &disk)?;
        let session = Session::Read(ReadSession::new(vm.list()?)?);
        (vm, session)
    };
    verify_history(session.reader(), &vm.history()?)?;
    if io::stdin().is_terminal() {
        println!("{HELP}");
        if edit {
            println!("ਸੋਧ ਲਈ ਮਿਸਾਲ ‘ਫ਼ਾਈਲ \"ਡਾਇਰੀ\" ਬਣਾਓ’। ਹਰ ਸੋਧ ਪਹਿਲਾਂ ਵਿਖਾਵਾਂਗੀ।");
            if output.is_none() {
                println!("ਆਰਜ਼ੀ ਕਾਪੀ ਉੱਤੇ ਕੰਮ ਹੋ ਰਿਹਾ ਏ। ਬਾਹਰ ਜਾਣ ਮਗਰੋਂ ਸੋਧਾਂ ਨਹੀਂ ਰਹਿਣਗੀਆਂ।");
            } else {
                println!("ਬਾਹਰ ਜਾਣ ਵੇਲੇ ਇੱਕ ਨਵੀਂ ਡਿਸਕ ਸੰਭਾਲੀ ਜਾਵੇਗੀ।");
            }
        }
    }
    let mut out = io::stdout().lock();
    input::lines(io::stdin().lock(), |line| {
        writeln!(out, "{}", session.turn(line, &mut vm)?)?;
        out.flush()
    })?;
    if let Some(path) = output {
        vm.save_as(&path)?;
        writeln!(out, "ਡਿਸਕ ਦੀ ਨਵੀਂ ਕਾਪੀ ਸੰਭਾਲ ਲਈ।")
    } else {
        vm.finish()
    }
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
