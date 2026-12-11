// SPDX-License-Identifier: Apache-2.0
//! Linux x86-64 transport for the K5 reader and snapshot editor.
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const IMAGE_BYTES: u64 = 1 << 20;
const SLOTS: usize = 16;
const MAX_PATH: usize = 64;
const MAX_TEXT: usize = 128;
const TIMEOUT: Duration = Duration::from_secs(15);

fn malformed() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Nirmal reader response")
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

// QEMU gets a fixed, relative filename in a new private directory. Never
// interpolate a caller's path into the comma-delimited -drive option.
struct Snapshot(PathBuf);

impl Snapshot {
    fn private_dir(parent: &Path) -> io::Result<Self> {
        let mut random = [0u8; 16];
        File::open("/dev/urandom")?.read_exact(&mut random)?;
        let name = format!("nirmal-reader-{:032x}", u128::from_ne_bytes(random));
        let dir = parent.join(name);
        DirBuilder::new().mode(0o700).create(&dir)?;
        Ok(Self(dir))
    }

    fn copy_from(path: &Path) -> io::Result<Self> {
        Self::copy_into(path, &std::env::temp_dir())
    }

    fn copy_into(path: &Path, parent: &Path) -> io::Result<Self> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a regular 1 MiB image",
            )
        };
        let before = path.symlink_metadata()?;
        if !before.is_file() || before.len() != IMAGE_BYTES {
            return Err(invalid());
        }
        // Linux x86-64 O_NOFOLLOW | O_NONBLOCK. A last-moment swap to a
        // symlink or FIFO must neither redirect the open nor block it.
        let input = OpenOptions::new()
            .read(true)
            .custom_flags(0x20000 | 0x800)
            .open(path)?;
        let after = input.metadata()?;
        if !after.is_file()
            || after.len() != IMAGE_BYTES
            || (before.dev(), before.ino()) != (after.dev(), after.ino())
        {
            return Err(invalid());
        }
        let dir = Self::private_dir(parent)?;
        let mut copy = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(dir.0.join("disk.img"))?;
        if io::copy(&mut input.take(IMAGE_BYTES + 1), &mut copy)? != IMAGE_BYTES {
            return Err(invalid());
        }
        Ok(dir)
    }

    fn publish(&self, output: &Path) -> io::Result<()> {
        let parent = output.parent().ok_or(io::ErrorKind::InvalidInput)?;
        // Stage on the output filesystem, even when TMPDIR is on a different
        // mount. link(2) publishes the complete file or fails if the name
        // already exists, including a dangling symlink. Drop removes staging.
        let staged = Self::copy_into(&self.0.join("disk.img"), parent)?;
        let image = staged.0.join("disk.img");
        let file = File::open(&image)?;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        file.sync_all()?;
        fs::hard_link(image, output)
    }
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("disk.img"));
        let _ = fs::remove_dir(&self.0);
    }
}

fn single_line(s: &str) -> bool {
    !s.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
            )
    })
}

fn valid_path(path: &str) -> bool {
    (1..=MAX_PATH).contains(&path.len())
        && single_line(path)
        && !path.contains('"')
        && path
            .split('/')
            .all(|part| !matches!(part, "" | "." | "..") && part.trim_matches(' ') == part)
}

fn edit_command(opcode: u8, first: &str, second: &str) -> io::Result<String> {
    let valid_second = match opcode {
        b'N' | b'D' => second.is_empty(),
        b'C' | b'M' => valid_path(second),
        b'W' => second.len() <= MAX_TEXT && single_line(second),
        _ => false,
    };
    if !valid_second || !valid_path(first) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // The path length is a byte count. No quoting, shell or escape syntax.
    Ok(format!(
        "{}{:02}{first}{second}\n",
        char::from(opcode),
        first.len()
    ))
}

fn decode(hex: &str, limit: usize) -> io::Result<String> {
    if hex.len() > 2 * limit
        || !hex.len().is_multiple_of(2)
        || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(malformed());
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        bytes.push(u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| malformed())?);
    }
    let s = String::from_utf8(bytes).map_err(|_| malformed())?;
    if !single_line(&s) {
        return Err(malformed());
    }
    Ok(s)
}

fn catalog(mut line: impl FnMut() -> io::Result<String>) -> io::Result<Vec<(String, bool)>> {
    let mut entries = Vec::new();
    loop {
        let s = line()?;
        if s == "END" {
            break;
        }
        let i = entries.len();
        let (tag, hex) = s.split_once(':').ok_or_else(malformed)?;
        if i >= SLOTS || (tag != format!("D{i:02}") && tag != format!("F{i:02}")) {
            return Err(malformed());
        }
        let path = decode(hex, MAX_PATH)?;
        if !valid_path(&path) || entries.iter().any(|(p, _)| p == &path) {
            return Err(malformed());
        }
        entries.push((path, tag.starts_with('D')));
    }
    // LIST follows slot order. A child can precede its directory.
    for (path, _) in &entries {
        if let Some((parent, _)) = path.rsplit_once('/') {
            if !entries.iter().any(|(p, dir)| *dir && p == parent) {
                return Err(malformed());
            }
        }
    }
    Ok(entries)
}

fn parse_history(line: &str) -> io::Result<Vec<usize>> {
    let digits = line.strip_prefix("H:").ok_or_else(malformed)?;
    let (pairs, tail) = digits.as_bytes().as_chunks::<2>();
    if pairs.len() > SLOTS || !tail.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(malformed());
    }
    let mut indices = Vec::with_capacity(pairs.len());
    for &[tens, ones] in pairs {
        let index = usize::from(10 * (tens - b'0') + (ones - b'0'));
        // Revisiting a file after another read is meaningful.
        if index >= SLOTS || indices.last() == Some(&index) {
            return Err(malformed());
        }
        indices.push(index);
    }
    Ok(indices)
}

// Each refill shares the request deadline, even if bytes arrive one at a
// time. Cap a whole line at the largest legal response, including its LF.
struct Serial(BufReader<UnixStream>);

impl Serial {
    fn fill(&mut self, deadline: Instant) -> io::Result<&[u8]> {
        self.0
            .get_ref()
            .set_read_timeout(Some(remaining(deadline)?))?;
        self.0.fill_buf().map_err(|e| {
            if e.kind() == io::ErrorKind::WouldBlock {
                io::ErrorKind::TimedOut.into()
            } else {
                e
            }
        })
    }

    fn line(&mut self, deadline: Instant) -> io::Result<String> {
        let mut bytes = Vec::new();
        loop {
            let block = self.fill(deadline)?;
            let end = block.iter().position(|&b| b == b'\n');
            let n = end.unwrap_or(block.len());
            if block.is_empty() || n + bytes.len() > 2 + 2 * MAX_TEXT {
                return Err(malformed());
            }
            bytes.extend_from_slice(&block[..n]);
            self.0.consume(n + usize::from(end.is_some()));
            if end.is_some() {
                return String::from_utf8(bytes).map_err(|_| malformed());
            }
        }
    }
}

pub struct Guest {
    child: Child,
    serial: Serial,
    lines: u32,
    disk: Snapshot,
    editor: bool,
    changes: u32,
}

impl Guest {
    pub fn boot(kernel: &Path, disk: &Path) -> io::Result<Self> {
        Self::start(kernel, disk, false)
    }

    pub fn boot_editor(kernel: &Path, disk: &Path) -> io::Result<Self> {
        Self::start(kernel, disk, true)
    }

    fn start(kernel: &Path, disk: &Path, editor: bool) -> io::Result<Self> {
        let snapshot = Snapshot::copy_from(disk)?;
        // A socket pair gives stdio bounded reads and writes without a
        // background thread or an unbounded queue.
        let (host, guest) = UnixStream::pair()?;
        host.set_write_timeout(Some(TIMEOUT))?;
        let child = Command::new("qemu-system-x86_64")
            .current_dir(&snapshot.0)
            .args([
                "-machine",
                "pc,accel=tcg",
                "-cpu",
                "qemu64",
                "-m",
                "96M",
                "-smp",
                "1",
                "-display",
                "none",
                "-monitor",
                "none",
                "-no-reboot",
                "-nic",
                "none",
                "-serial",
                "stdio",
                "-device",
                "isa-debug-exit,iobase=0xf4,iosize=0x04",
                "-kernel",
            ])
            .arg(kernel.canonicalize()?)
            .args(["-drive", "file=disk.img,format=raw,if=ide,index=0"])
            .stdin(Stdio::from(OwnedFd::from(guest.try_clone()?)))
            .stdout(Stdio::from(OwnedFd::from(guest)))
            .stderr(Stdio::null())
            .spawn()?;
        let mut session = Self {
            child,
            serial: Serial(BufReader::new(host)),
            lines: 0,
            disk: snapshot,
            editor,
            changes: 0,
        };
        let deadline = Instant::now() + TIMEOUT;
        let banner = session.serial.line(deadline)?;
        let frames = banner
            .strip_prefix("NIRMAL_MEMORY_OK frames=")
            .and_then(|s| {
                s.strip_suffix(" readonly=1 unmapped=1 recycled=1 stale_rejected=1 ticks=5")
            })
            .filter(|s| s.len() == 5 && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u32>().ok())
            .ok_or_else(malformed)?;
        // The same 96 MiB PC bounds as kernel/memory.sh.
        if !(23809..=24064).contains(&frames) {
            return Err(malformed());
        }
        match session.serial.line(deadline)?.as_str() {
            "NIRMAL_READER_V3" if !editor => Ok(session),
            "NIRMAL_EDITOR_V3" if editor => Ok(session),
            "NIRMAL_VOLUME_REJECTED" => {
                session.expect_exit(65, deadline)?;
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "NIRMAL_VOLUME_REJECTED",
                ))
            }
            _ => Err(malformed()),
        }
    }

    fn request<T>(
        &mut self,
        cmd: &[u8],
        reply: impl FnOnce(&mut Serial, Instant) -> io::Result<T>,
    ) -> io::Result<T> {
        self.lines = self.lines.checked_add(1).ok_or_else(malformed)?;
        let deadline = Instant::now() + TIMEOUT;
        let result = self
            .serial
            .0
            .get_mut()
            .write_all(cmd)
            .and_then(|()| reply(&mut self.serial, deadline));
        if result.is_err() {
            self.stop();
        }
        result
    }

    pub fn list(&mut self) -> io::Result<Vec<(String, bool)>> {
        self.request(b"L\n", |s, deadline| catalog(|| s.line(deadline)))
    }

    pub fn read(&mut self, index: usize) -> io::Result<String> {
        if index >= SLOTS {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.request(format!("R{index:02}\n").as_bytes(), |s, deadline| {
            let line = s.line(deadline)?;
            decode(line.strip_prefix("T:").ok_or_else(malformed)?, MAX_TEXT)
        })
    }

    pub fn scan(&mut self, index: usize) -> io::Result<String> {
        if index >= SLOTS {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.request(format!("S{index:02}\n").as_bytes(), |s, deadline| {
            let line = s.line(deadline)?;
            decode(line.strip_prefix("T:").ok_or_else(malformed)?, MAX_TEXT)
        })
    }

    pub fn history(&mut self) -> io::Result<Vec<usize>> {
        self.request(b"H\n", |s, deadline| parse_history(&s.line(deadline)?))
    }

    pub fn reset(&mut self) -> io::Result<()> {
        self.request(b"Z\n", |s, deadline| {
            if s.line(deadline)? != "OK" {
                return Err(malformed());
            }
            Ok(())
        })
    }

    pub fn edit(&mut self, opcode: u8, first: &str, second: &str) -> io::Result<bool> {
        if !self.editor {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let cmd = edit_command(opcode, first, second)?;
        let changed = self.request(cmd.as_bytes(), |s, deadline| {
            match s.line(deadline)?.as_str() {
                "OK" => Ok(true),
                "ERR" => Ok(false),
                _ => Err(malformed()),
            }
        })?;
        // Bounded by the checked request count. A refused edit counts as
        // a line but does not count as a successful volume change.
        self.changes += u32::from(changed);
        Ok(changed)
    }

    fn expect_exit(&mut self, status: i32, deadline: Instant) -> io::Result<()> {
        if !self.serial.fill(deadline)?.is_empty() {
            return Err(malformed());
        }
        loop {
            if let Some(code) = self.child.try_wait()? {
                return if code.code() == Some(status) {
                    Ok(())
                } else {
                    Err(malformed())
                };
            }
            std::thread::sleep(remaining(deadline)?.min(Duration::from_millis(5)));
        }
    }

    pub fn finish(mut self) -> io::Result<()> {
        self.shutdown()
    }

    pub fn save_as(mut self, output: &Path) -> io::Result<()> {
        if !self.editor {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        self.shutdown()?;
        self.disk.publish(output)
    }

    fn shutdown(&mut self) -> io::Result<()> {
        let lines = u64::from(self.lines) + 1;
        let changes = self.changes;
        let deadline = self.request(b"Q\n", |s, deadline| {
            if s.line(deadline)?
                != format!(
                    "NIRMAL_SHELL_OK lines={lines} changes={changes} apps=0 frames_restored=1"
                )
            {
                return Err(malformed());
            }
            Ok(deadline)
        })?;
        self.expect_exit(45, deadline)
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Guest {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn listing(input: &str) -> io::Result<Vec<(String, bool)>> {
        let mut lines = input.lines();
        catalog(|| lines.next().map(str::to_owned).ok_or_else(malformed))
    }

    #[test]
    fn edits_use_byte_lengths_and_keep_data_literal() {
        assert_eq!(edit_command(b'N', "ਕ", "").unwrap(), "N03ਕ\n");
        assert_eq!(edit_command(b'D', "a b", "").unwrap(), "D03a b\n");
        assert_eq!(edit_command(b'C', "a/b", "c").unwrap(), "C03a/bc\n");
        assert_eq!(edit_command(b'M', "a", "b/c").unwrap(), "M01ab/c\n");
        assert_eq!(edit_command(b'W', "a", "").unwrap(), "W01a\n");
        let data = " Q / \"a\" \\ $() ";
        assert_eq!(
            edit_command(b'W', "a", data).unwrap(),
            format!("W01a{data}\n")
        );
        let path = "a".repeat(MAX_PATH);
        let text = "ਕ".repeat(42) + "ab";
        assert_eq!(
            edit_command(b'W', &path, &text).unwrap(),
            format!("W64{path}{text}\n")
        );
        assert!(edit_command(b'W', &path, &(text + "x")).is_err());
        assert!(edit_command(b'N', &(path + "x"), "").is_err());
    }

    #[test]
    fn edits_reject_bad_operands_before_sending() {
        for op in [b'Q', b'R', b'Z', b'n', 0, 255] {
            assert!(edit_command(op, "a", "").is_err());
        }
        for &op in b"ND" {
            assert!(edit_command(op, "a", "x").is_err());
        }
        for bad in [
            "", "/a", "a/", "a//b", ".", "..", "a/../b", "a/ b", "a /b", "a\"b",
        ] {
            assert!(edit_command(b'N', bad, "").is_err());
            assert!(edit_command(b'C', "a", bad).is_err());
            assert!(edit_command(b'M', bad, "a").is_err());
        }
        for bad in [
            "a\nQ", "a\rb", "\x00", "\x1b", "\u{0085}", "\u{2028}", "\u{202e}", "\u{2066}",
        ] {
            assert!(edit_command(b'W', "a", bad).is_err());
            assert!(edit_command(b'W', bad, "a").is_err());
            assert!(edit_command(b'M', "a", bad).is_err());
        }
    }

    #[test]
    fn publication_never_replaces_a_file_or_symlink_and_cleans_staging() {
        let fixture = Snapshot::private_dir(&std::env::temp_dir()).unwrap();
        let source = fixture.0.join("disk.img");
        fs::write(&source, vec![1; IMAGE_BYTES as usize]).unwrap();
        let snapshot = Snapshot::copy_from(&source).unwrap();
        let image = snapshot.0.join("disk.img");
        let output = fixture.0.join("new.img");
        fs::write(&image, b"truncated").unwrap();
        assert!(snapshot.publish(&output).is_err());
        assert!(!output.exists());
        fs::write(&image, vec![2; IMAGE_BYTES as usize]).unwrap();
        symlink(fixture.0.join("missing"), &output).unwrap();
        assert_eq!(
            snapshot.publish(&output).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(output.is_symlink());
        fs::remove_file(&output).unwrap();
        assert_eq!(
            snapshot.publish(&source).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        snapshot.publish(&output).unwrap();
        assert_eq!(
            output.metadata().unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::read(&output).unwrap(), vec![2; IMAGE_BYTES as usize]);
        assert_eq!(fs::read(&source).unwrap(), vec![1; IMAGE_BYTES as usize]);
        fs::remove_file(output).unwrap();
        assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 1);
    }

    #[test]
    fn listing_preserves_slots_and_validates_the_whole_tree() {
        assert_eq!(listing("END").unwrap(), vec![]);
        assert_eq!(
            listing("F00:612f622f63\nD01:612f62\nD02:61\nEND").unwrap(),
            vec![
                ("a/b/c".to_owned(), false),
                ("a/b".to_owned(), true),
                ("a".to_owned(), true)
            ]
        );
        let list = (0..16)
            .map(|i| format!("F{i:02}:{:02x}\n", 97 + i))
            .collect::<String>();
        assert_eq!(listing(&(list.clone() + "END")).unwrap().len(), SLOTS);
        assert!(listing(&(list + "F16:71\nEND")).is_err());
        for bad in [
            "F00:61",
            "F01:61\nEND",
            "F0:61\nEND",
            "X00:61\nEND",
            "F00:61\nD01:61\nEND",
            "F00:612f62\nEND",
            "F00:61\nF01:612f62\nEND",
            "D00:612f\nEND",
            "F00:\nEND",
            "F00:2e\nEND",
            "F00:2e2e\nEND",
            "F00:22\nEND",
            "F00:2061\nEND",
            "F00:6120\nEND",
            "F00:2f61\nEND",
        ] {
            assert!(listing(bad).is_err(), "{bad}");
        }
        assert!(listing(&format!("F00:{}\nEND", "61".repeat(MAX_PATH))).is_ok());
        assert!(listing(&format!("F00:{}\nEND", "61".repeat(MAX_PATH + 1))).is_err());
    }

    #[test]
    fn history_preserves_order_and_revisits_within_the_limit() {
        assert_eq!(parse_history("H:").unwrap(), vec![]);
        assert_eq!(parse_history("H:020103").unwrap(), vec![2, 1, 3]);
        assert_eq!(parse_history("H:150015").unwrap(), vec![15, 0, 15]);
        let full = "H:00010203040506070809101112131415";
        assert_eq!(parse_history(full).unwrap(), (0..16).collect::<Vec<_>>());
        assert!(parse_history(&format!("{full}00")).is_err());
        for bad in [
            "", "ERR", "H", "h:01", "H:0", "H:011", "H:+1", "H:01 02", "H:01\r", "H:੧੨", "H:0a",
            "H:16", "H:99", "H:0000", "H:010202",
        ] {
            assert!(parse_history(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn text_is_exact_lowercase_hex_utf8_without_terminal_controls() {
        assert_eq!(decode("", MAX_TEXT).unwrap(), "");
        assert_eq!(decode("e0a895", MAX_TEXT).unwrap(), "ਕ");
        assert_eq!(
            decode(&"61".repeat(MAX_TEXT), MAX_TEXT).unwrap().len(),
            MAX_TEXT
        );
        assert!(decode(&"61".repeat(MAX_TEXT + 1), MAX_TEXT).is_err());
        for bad in [
            "f", "AF", "-1", "gg", "ff", "c080", "00", "1b", "0a", "7f", "c29b", "e280ae", "e280a8",
        ] {
            assert!(decode(bad, MAX_TEXT).is_err(), "{bad}");
        }
    }

    #[test]
    fn serial_is_bounded_even_without_a_newline_or_eof() {
        let (a, mut b) = UnixStream::pair().unwrap();
        let mut serial = Serial(BufReader::with_capacity(8, a));
        let deadline = Instant::now() + TIMEOUT;
        let line = format!("T:{}", "61".repeat(MAX_TEXT));
        write!(b, "{line}\nEND\n{line}a").unwrap();
        assert_eq!(serial.line(deadline).unwrap(), line);
        assert_eq!(serial.line(deadline).unwrap(), "END");
        assert!(serial.line(deadline).is_err());
        assert_eq!(
            serial
                .line(Instant::now() + Duration::from_millis(10))
                .unwrap_err()
                .kind(),
            io::ErrorKind::TimedOut
        );
        b.write_all(b"END").unwrap();
        drop(b);
        assert!(serial.line(deadline).is_err());
    }

    #[test]
    fn isolated_copy_rejects_non_regular_and_wrong_sizes_and_cleans_up() {
        let fixture = Snapshot::private_dir(&std::env::temp_dir()).unwrap();
        let source = fixture.0.join("disk.img");
        let file = File::create(&source).unwrap();
        for size in [0, IMAGE_BYTES - 1, IMAGE_BYTES + 1] {
            file.set_len(size).unwrap();
            assert!(Snapshot::copy_from(&source).is_err());
        }
        file.set_len(IMAGE_BYTES).unwrap();
        let link = fixture.0.join("alias");
        symlink(&source, &link).unwrap();
        assert!(Snapshot::copy_from(&link).is_err());
        assert!(Snapshot::copy_from(&fixture.0).is_err());
        fs::remove_file(link).unwrap();
        let snapshot = Snapshot::copy_from(&source).unwrap();
        let dir = snapshot.0.clone();
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o700);
        let image = dir.join("disk.img");
        assert_eq!(fs::read(&image).unwrap(), fs::read(&source).unwrap());
        fs::write(&image, b"only a copy").unwrap();
        assert_eq!(source.metadata().unwrap().len(), IMAGE_BYTES);
        drop(snapshot);
        assert!(!dir.exists());
    }
}
