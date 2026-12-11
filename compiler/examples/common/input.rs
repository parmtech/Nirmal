// SPDX-License-Identifier: Apache-2.0
use nirmal::punjabi::MAX_INPUT;
use std::io::{self, BufRead, Read};

// Bound input before allocating for a whole line. Drain rejected data
// through its delimiter so no suffix can become a new utterance.
pub fn lines(
    mut input: impl BufRead,
    mut handle: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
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
        handle(line)?;
    }
}
