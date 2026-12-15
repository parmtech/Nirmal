use std::convert::TryInto;
use std::{env, fs, io::{self, Write}, process::ExitCode};

fn solve() -> Result<(), ()> {
    let path = env::args_os().nth(1).ok_or(())?;
    let bytes = fs::read(path).map_err(|_| ())?;
    let payload = bytes.strip_prefix(b"DRMF\x01\x02\0\0").ok_or(())?;
    if payload.is_empty() || payload.len() % 8 != 0 { return Err(()); }
    let mut out = io::BufWriter::new(io::stdout().lock());
    out.write_all(b"DRMR\x01\x02\0\0").map_err(|_| ())?;
    for row in payload.chunks_exact(8) {
        let x = i32::from_le_bytes(row[..4].try_into().unwrap());
        let d = i32::from_le_bytes(row[4..].try_into().unwrap());
        let end = i64::from(x) + 60 * i64::from(d);
        let (value, status) = if end<i64::from(i32::MIN) || end>i64::from(i32::MAX) {
            (0_i32,3_i32)
        } else { (end as i32,0_i32) };
        out.write_all(&value.to_le_bytes()).map_err(|_| ())?;
        out.write_all(&status.to_le_bytes()).map_err(|_| ())?;
    }
    out.flush().map_err(|_| ())
}

fn main() -> ExitCode { ExitCode::from(if solve().is_ok() {0} else {2}) }
