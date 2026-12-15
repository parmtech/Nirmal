use std::{env, fs, io::{self, Write}, process::ExitCode};

fn solve() -> Result<(), ()> {
    let path = env::args_os().nth(1).ok_or(())?;
    let data = fs::read_to_string(path).map_err(|_| ())?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in data.lines() {
        let mut fields = line.split_ascii_whitespace();
        let mut next = || fields.next().ok_or(())?.parse::<i32>().map_err(|_| ());
        let (total, a, b, lock, part) = (next()?, next()?, next()?, next()?, next()?);
        let first = if lock == 0 || a == part { total.checked_sub(a) } else { None };
        let second = if lock == 0 || b == part { total.checked_sub(b) } else { None };
        match (first, second) {
            (None, None) => writeln!(out, "!3"),
            (Some(x), Some(y)) if x != y => writeln!(out, "!4"),
            (Some(x), _) | (_, Some(x)) => writeln!(out, "{x}"),
        }.map_err(|_| ())?;
    }
    out.flush().map_err(|_| ())
}

fn main() -> ExitCode { ExitCode::from(if solve().is_ok() { 0 } else { 2 }) }
