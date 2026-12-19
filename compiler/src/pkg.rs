// SPDX-License-Identifier: Apache-2.0
//! Package manager slice 1 (Phase E): local-only, offline.
//! `nirmal new DIR` scaffolds a package; `nirmal pkg check`
//! validates `nirmal.toml`, resolves transitive local path
//! dependencies, and writes a deterministic `nirmal.lock`.
//! There is no registry and no network: git/http/registry
//! dependencies are rejected explicitly, never fetched.
//! Zero new dependencies: the manifest parser is a strict
//! TOML subset and SHA-256 is hand-written below.
//! Honest limits: docs/PACKAGE.md.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

const MAX_DEPTH: usize = 128;
const MAIN_SOURCE: &str = "// ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ — nirmal new ਨਾਲ ਬਣਿਆ ਪਹਿਲਾ ਪ੍ਰੋਗਰਾਮ।\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ ਲਿਖਿਆ = ਲਿਖੋ(\"ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ\\n\");\n    ਜੇ ਲਿਖਿਆ < 0 { ਵਾਪਸ 42; }\n    ਵਾਪਸ 42;\n}\n";
const GITIGNORE: &str = "/target/\n*.o\n";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Dependency {
    name: String,
    path: String,
    version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Manifest {
    name: String,
    version: String,
    entry: Option<String>,
    dependencies: Vec<Dependency>,
}

#[derive(Clone, Debug)]
struct Resolved {
    name: String,
    version: String,
    dir: PathBuf,
    checksum: String,
    dependencies: Vec<String>,
}

#[derive(Debug)]
pub struct PkgReport {
    pub name: String,
    pub packages: usize,
    pub lockfile: PathBuf,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(['-', '_'])
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

fn valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Scaffold a new package in `dir` (created if absent; an
/// existing directory must be empty — nothing is overwritten).
/// Returns the package name, taken from the directory name.
pub fn new_package(dir: &Path) -> Result<String, String> {
    let absolute = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(dir)
    };
    let name = absolute
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid package directory {dir:?}"))?
        .to_owned();
    if !valid_name(&name) {
        return Err(format!(
            "invalid package name {name:?}: use letters, digits, '-' or '_', starting with a letter or digit"
        ));
    }
    if let Ok(metadata) = fs::symlink_metadata(dir) {
        if !metadata.is_dir() {
            return Err(format!("{dir:?} exists and is not a directory"));
        }
        let mut entries = fs::read_dir(dir).map_err(|e| format!("{dir:?}: {e}"))?;
        if entries.next().is_some() {
            return Err(format!(
                "refusing to scaffold into non-empty directory {dir:?}: nothing was overwritten"
            ));
        }
    }
    fs::create_dir_all(dir.join("src")).map_err(|e| format!("{dir:?}: {e}"))?;
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nentry = \"src/main.nirmal\"\n\n[dependencies]\n"
    );
    for (path, contents) in [
        (dir.join("nirmal.toml"), manifest.as_str()),
        (dir.join("src/main.nirmal"), MAIN_SOURCE),
        (dir.join(".gitignore"), GITIGNORE),
    ] {
        fs::write(&path, contents).map_err(|e| format!("{path:?}: {e}"))?;
    }
    Ok(name)
}

/// Validate the package at `root` (a directory holding
/// `nirmal.toml`, or the manifest path itself), resolve its
/// transitive local path dependencies, and write the
/// deterministic lockfile `nirmal.lock` beside the manifest.
pub fn check_package(root: &Path) -> Result<PkgReport, String> {
    let root_dir = if root.is_file() {
        root.parent()
            .ok_or_else(|| format!("invalid manifest path {root:?}"))?
            .to_path_buf()
    } else {
        root.to_path_buf()
    };
    if !root_dir.join("nirmal.toml").is_file() {
        return Err(format!(
            "missing manifest {:?}: run `nirmal new DIR` to scaffold a package, or point `nirmal pkg check` at a package directory",
            root_dir.join("nirmal.toml")
        ));
    }
    let canonical = root_dir
        .canonicalize()
        .map_err(|e| format!("{root_dir:?}: {e}"))?;
    let mut resolver = Resolver {
        resolved: BTreeMap::new(),
        stack: Vec::new(),
    };
    let name = resolver.visit(&canonical, None, None)?;
    let lockfile = canonical.join("nirmal.lock");
    let lock = render_lock(&canonical, &resolver.resolved);
    fs::write(&lockfile, lock).map_err(|e| format!("{lockfile:?}: {e}"))?;
    Ok(PkgReport {
        name,
        packages: resolver.resolved.len(),
        lockfile,
    })
}

struct Resolver {
    resolved: BTreeMap<String, Resolved>,
    stack: Vec<(String, PathBuf)>,
}

impl Resolver {
    fn visit(
        &mut self,
        dir: &Path,
        expected: Option<&str>,
        requirer: Option<&str>,
    ) -> Result<String, String> {
        if self.stack.len() > MAX_DEPTH {
            return Err(format!(
                "dependency chain deeper than {MAX_DEPTH} packages: refusing to resolve further"
            ));
        }
        let canonical = dir.canonicalize().map_err(|_| match (expected, requirer) {
            (Some(name), Some(by)) => format!(
                "missing dependency '{name}' required by '{by}': local path {dir:?} does not exist"
            ),
            _ => format!("missing package directory {dir:?}"),
        })?;
        let manifest_path = canonical.join("nirmal.toml");
        let text = fs::read_to_string(&manifest_path).map_err(|_| match (expected, requirer) {
            (Some(name), Some(by)) => format!(
                "missing dependency '{name}' required by '{by}': no manifest at {manifest_path:?}"
            ),
            _ => format!("missing manifest {manifest_path:?}"),
        })?;
        let manifest = parse_manifest(&text, &manifest_path)?;
        if let Some(name) = expected {
            if manifest.name != name {
                return Err(format!(
                    "dependency '{name}'{} points at package '{}' in {canonical:?}: the dependency key must match the package name in its nirmal.toml",
                    requirer.map_or(String::new(), |by| format!(" required by '{by}'")),
                    manifest.name
                ));
            }
        }
        if self.stack.iter().any(|(_, d)| *d == canonical) {
            let mut chain: Vec<&str> = self.stack.iter().map(|(n, _)| n.as_str()).collect();
            chain.push(&manifest.name);
            return Err(format!(
                "dependency cycle detected: {} — local packages must form a tree, break the cycle",
                chain.join(" -> ")
            ));
        }
        if let Some(prior) = self.resolved.get(&manifest.name) {
            if prior.dir != canonical || prior.version != manifest.version {
                return Err(format!(
                    "dependency '{}' conflicts: version {} at {:?} and version {} at {:?} — one name must resolve to one local package",
                    manifest.name, prior.version, prior.dir, manifest.version, canonical
                ));
            }
            return Ok(manifest.name);
        }
        match &manifest.entry {
            Some(entry) => {
                if !canonical.join(entry).is_file() {
                    return Err(format!(
                        "package '{}': entry file {entry:?} named in nirmal.toml does not exist in {canonical:?}",
                        manifest.name
                    ));
                }
            }
            None => {
                if !canonical.join("src/main.nirmal").is_file()
                    && !canonical.join("src/lib.nirmal").is_file()
                {
                    return Err(format!(
                        "package '{}' in {canonical:?} has no entry: add entry = \"src/...\" to nirmal.toml, or create src/main.nirmal or src/lib.nirmal",
                        manifest.name
                    ));
                }
            }
        }
        self.stack.push((manifest.name.clone(), canonical.clone()));
        let mut names = Vec::new();
        for dep in &manifest.dependencies {
            let dep_dir = canonical.join(&dep.path);
            let resolved_name = self.visit(&dep_dir, Some(&dep.name), Some(&manifest.name))?;
            if let Some(want) = &dep.version {
                let got = &self.resolved[&resolved_name].version;
                if got != want {
                    return Err(format!(
                        "dependency '{}' conflicts: '{}' requires exact version {want} but the local package at {dep_dir:?} is version {got}",
                        dep.name, manifest.name
                    ));
                }
            }
            names.push(resolved_name);
        }
        self.stack.pop();
        names.sort();
        names.dedup();
        let checksum = package_checksum(&canonical)?;
        self.resolved.insert(
            manifest.name.clone(),
            Resolved {
                name: manifest.name.clone(),
                version: manifest.version.clone(),
                dir: canonical,
                checksum,
                dependencies: names,
            },
        );
        Ok(manifest.name)
    }
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Path of `to` relative to `from` (both canonical), with
/// forward slashes; "." when they are the same directory.
fn relative_path(from: &Path, to: &Path) -> String {
    let from_parts: Vec<_> = from.components().collect();
    let to_parts: Vec<_> = to.components().collect();
    let mut common = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = vec!["..".to_owned(); from_parts.len() - common];
    for part in &to_parts[common..] {
        parts.push(part.as_os_str().to_string_lossy().into_owned());
    }
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// Deterministic lockfile: packages sorted by name (BTreeMap
/// order), dependencies sorted, no timestamps or host paths —
/// the same tree always produces byte-identical output.
fn render_lock(root: &Path, resolved: &BTreeMap<String, Resolved>) -> String {
    let mut out = String::from(
        "# nirmal.lock — generated by `nirmal pkg check`; do not edit.\n# Local path dependencies only; no registry, no network.\nversion = 1\n",
    );
    for package in resolved.values() {
        out.push_str("\n[[package]]\n");
        out.push_str(&format!("name = \"{}\"\n", escape(&package.name)));
        out.push_str(&format!("version = \"{}\"\n", escape(&package.version)));
        out.push_str(&format!(
            "source = \"path+{}\"\n",
            escape(&relative_path(root, &package.dir))
        ));
        out.push_str(&format!("checksum = \"sha256:{}\"\n", package.checksum));
        let deps: Vec<String> = package
            .dependencies
            .iter()
            .map(|d| format!("\"{}\"", escape(d)))
            .collect();
        out.push_str(&format!("dependencies = [{}]\n", deps.join(", ")));
    }
    out
}

/// SHA-256 over the package's files in sorted relative-path
/// order (path, length, bytes), excluding `.git/`, `target/`
/// and the lockfile itself. Symlinks fail closed: a package
/// must not silently pull content from outside its directory.
fn package_checksum(dir: &Path) -> Result<String, String> {
    let mut files = Vec::new();
    collect_files(dir, dir, &mut files)?;
    files.sort();
    let mut hash = Sha256::new();
    for (relative, path) in &files {
        let bytes = fs::read(path).map_err(|e| format!("{path:?}: {e}"))?;
        hash.update(relative.as_bytes());
        hash.update(&[0]);
        hash.update(bytes.len().to_string().as_bytes());
        hash.update(&[0]);
        hash.update(&bytes);
        hash.update(&[0]);
    }
    Ok(hex(&hash.finalize()))
}

fn collect_files(
    base: &Path,
    dir: &Path,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{dir:?}: {e}"))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{dir:?}: {e}"))?;
    entries.sort();
    for path in entries {
        let metadata = fs::symlink_metadata(&path).map_err(|e| format!("{path:?}: {e}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "symlink {path:?} inside a package is not allowed: package contents must live in the package directory"
            ));
        }
        if metadata.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name != ".git" && name != "target" {
                collect_files(base, &path, out)?;
            }
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(base)
                .map_err(|_| format!("{path:?} escapes its package directory"))?;
            if relative == Path::new("nirmal.lock") {
                continue;
            }
            let mut parts = Vec::new();
            for component in relative.components() {
                match component {
                    Component::Normal(part) => parts.push(
                        part.to_str()
                            .ok_or_else(|| format!("non-UTF-8 file name {path:?}"))?
                            .to_owned(),
                    ),
                    _ => return Err(format!("unexpected path {path:?} in package")),
                }
            }
            out.push((parts.join("/"), path));
        }
    }
    Ok(())
}

fn remote_error(name: &str, what: &str) -> String {
    format!(
        "dependency '{name}' uses {what}: remote dependencies are not supported — nirmal pkg is offline and local-path-only, with no registry and no network fetch"
    )
}

/// Strip a `#` comment that is outside a quoted string.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '#' if !in_string => return line[..i].trim_end(),
            _ => {}
        }
    }
    line.trim_end()
}

/// Parse one quoted TOML-subset string; only \" \\ \n \t
/// escapes, no raw control characters.
fn parse_string(value: &str) -> Result<String, String> {
    let inner = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .ok_or_else(|| format!("expected a quoted string, got {value:?}"))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(match chars.next() {
                Some('"') => '"',
                Some('\\') => '\\',
                Some('n') => '\n',
                Some('t') => '\t',
                _ => return Err(format!("unsupported escape in string {value:?}")),
            }),
            '"' => return Err(format!("unescaped quote in string {value:?}")),
            c if c.is_control() => {
                return Err(format!("control character in string {value:?}"))
            }
            c => out.push(c),
        }
    }
    Ok(out)
}

/// Split an inline table body on top-level commas.
fn split_table(body: &str) -> Result<Vec<&str>, String> {
    let mut parts = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0;
    for (i, c) in body.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '{' | '}' if !in_string => {
                return Err("nested inline tables are not supported in nirmal.toml".into())
            }
            ',' if !in_string => {
                parts.push(body[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = body[start..].trim();
    if !last.is_empty() {
        parts.push(last);
    }
    Ok(parts)
}

fn parse_dependency(name: &str, value: &str) -> Result<Dependency, String> {
    if !valid_name(name) {
        return Err(format!("invalid dependency name {name:?}"));
    }
    if value.starts_with('"') {
        // `dep = "1.0.0"` can only mean a registry lookup.
        return Err(remote_error(name, "a bare version with no local path"));
    }
    let body = value
        .strip_prefix('{')
        .and_then(|v| v.strip_suffix('}'))
        .ok_or_else(|| {
            format!("dependency '{name}': expected {{ path = \"...\" }}, got {value:?}")
        })?;
    let mut path = None;
    let mut version = None;
    for part in split_table(body)? {
        let (key, raw) = part
            .split_once('=')
            .ok_or_else(|| format!("dependency '{name}': expected key = value, got {part:?}"))?;
        let (key, raw) = (key.trim(), raw.trim());
        match key {
            "git" | "url" | "registry" | "branch" | "tag" | "rev" => {
                return Err(remote_error(name, &format!("a remote '{key}' source")));
            }
            "path" if path.is_none() => path = Some(parse_string(raw)?),
            "version" if version.is_none() => version = Some(parse_string(raw)?),
            "path" | "version" => {
                return Err(format!("dependency '{name}': repeated key '{key}'"))
            }
            _ => {
                return Err(format!(
                    "dependency '{name}': unknown key '{key}' (supported: path, version)"
                ))
            }
        }
    }
    let path = match path {
        Some(path) => path,
        None => return Err(remote_error(name, "a version with no local path")),
    };
    if path.contains("://") || path.starts_with("git@") || path.starts_with("git+") {
        return Err(remote_error(name, &format!("a remote path {path:?}")));
    }
    if path.is_empty() {
        return Err(format!("dependency '{name}': path must not be empty"));
    }
    if let Some(version) = &version {
        if !valid_version(version) {
            return Err(format!(
                "dependency '{name}': invalid version {version:?} (expected MAJOR.MINOR.PATCH)"
            ));
        }
    }
    Ok(Dependency {
        name: name.to_owned(),
        path,
        version,
    })
}

/// Strict TOML subset: `[package]` with name/version/entry
/// strings and `[dependencies]` with inline path tables.
/// Unknown sections, keys, duplicates and unquoted values
/// are errors with file and line — never silently ignored.
fn parse_manifest(text: &str, path: &Path) -> Result<Manifest, String> {
    let at = |line: usize, message: String| format!("{path:?} line {}: {message}", line + 1);
    let mut section = "";
    let mut seen_sections: Vec<&str> = Vec::new();
    let mut name = None;
    let mut version = None;
    let mut entry = None;
    let mut dependencies: Vec<Dependency> = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            section = line
                .strip_prefix('[')
                .and_then(|v| v.strip_suffix(']'))
                .map(str::trim)
                .ok_or_else(|| at(index, format!("malformed section header {line:?}")))?;
            if !matches!(section, "package" | "dependencies") {
                return Err(at(
                    index,
                    format!("unknown section [{section}] (supported: [package], [dependencies])"),
                ));
            }
            if seen_sections.contains(&section) {
                return Err(at(index, format!("repeated section [{section}]")));
            }
            seen_sections.push(section);
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| at(index, format!("expected key = value, got {line:?}")))?;
        let (key, value) = (key.trim(), value.trim());
        match section {
            "package" => {
                let slot = match key {
                    "name" => &mut name,
                    "version" => &mut version,
                    "entry" => &mut entry,
                    _ => {
                        return Err(at(
                            index,
                            format!(
                                "unknown key '{key}' in [package] (supported: name, version, entry)"
                            ),
                        ))
                    }
                };
                if slot.is_some() {
                    return Err(at(index, format!("repeated key '{key}' in [package]")));
                }
                *slot = Some(parse_string(value).map_err(|e| at(index, e))?);
            }
            "dependencies" => {
                if dependencies.iter().any(|d| d.name == key) {
                    return Err(at(index, format!("repeated dependency '{key}'")));
                }
                dependencies.push(
                    parse_dependency(key, value).map_err(|e| at(index, e))?,
                );
            }
            _ => {
                return Err(at(
                    index,
                    format!("key '{key}' appears before any [package] or [dependencies] section"),
                ))
            }
        }
    }
    let name = name.ok_or_else(|| format!("{path:?}: [package] is missing name"))?;
    let version = version.ok_or_else(|| format!("{path:?}: [package] is missing version"))?;
    if !valid_name(&name) {
        return Err(format!(
            "{path:?}: invalid package name {name:?}: use letters, digits, '-' or '_'"
        ));
    }
    if !valid_version(&version) {
        return Err(format!(
            "{path:?}: invalid version {version:?} (expected MAJOR.MINOR.PATCH)"
        ));
    }
    if let Some(entry) = &entry {
        let entry_path = Path::new(entry);
        if entry.is_empty()
            || entry_path.is_absolute()
            || entry_path
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::RootDir))
        {
            return Err(format!(
                "{path:?}: entry {entry:?} must be a relative path inside the package"
            ));
        }
    }
    dependencies.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Manifest {
        name,
        version,
        entry,
        dependencies,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hand-written SHA-256 (FIPS 180-4); the compiler has zero
/// dependencies, so the lockfile checksum cannot come from a
/// crate. Verified against the standard test vectors below.
struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffered: usize,
    total: u64,
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                0x1f83d9ab, 0x5be0cd19,
            ],
            buffer: [0; 64],
            buffered: 0,
            total: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        while !data.is_empty() {
            let take = (64 - self.buffered).min(data.len());
            self.buffer[self.buffered..self.buffered + take].copy_from_slice(&data[..take]);
            self.buffered += take;
            data = &data[take..];
            if self.buffered == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffered = 0;
            }
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(sum1)
                .wrapping_add(choose)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = sum0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let bit_length = self.total.wrapping_mul(8);
        let mut padding = vec![0x80u8];
        while (self.total + padding.len() as u64) % 64 != 56 {
            padding.push(0);
        }
        padding.extend_from_slice(&bit_length.to_be_bytes());
        self.update(&padding);
        debug_assert_eq!(self.buffered, 0);
        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_root(tag: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nirmal-pkg-test-{}-{tag}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_package(dir: &Path, name: &str, version: &str, dependencies: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("nirmal.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"{version}\"\nentry = \"src/main.nirmal\"\n\n[dependencies]\n{dependencies}"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("src/main.nirmal"),
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n",
        )
        .unwrap();
    }

    #[test]
    fn sha256_matches_standard_vectors() {
        let digest = |data: &[u8]| {
            let mut hash = Sha256::new();
            hash.update(data);
            hex(&hash.finalize())
        };
        assert_eq!(
            digest(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Multi-block input, fed in uneven chunks.
        let long = vec![b'a'; 1000];
        let mut hash = Sha256::new();
        for chunk in long.chunks(37) {
            hash.update(chunk);
        }
        assert_eq!(
            hex(&hash.finalize()),
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
        );
    }

    #[test]
    fn scaffold_contents_and_refusals() {
        let root = temp_root("scaffold");
        let dir = root.join("my-app");
        assert_eq!(new_package(&dir).unwrap(), "my-app");
        let manifest = fs::read_to_string(dir.join("nirmal.toml")).unwrap();
        assert!(manifest.contains("name = \"my-app\""), "{manifest}");
        assert!(manifest.contains("version = \"0.1.0\""), "{manifest}");
        assert!(manifest.contains("[dependencies]"), "{manifest}");
        let main = fs::read_to_string(dir.join("src/main.nirmal")).unwrap();
        assert!(main.contains("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨"), "{main}");
        assert!(main.contains("ਵਾਪਸ 42;"), "{main}");
        assert_eq!(
            fs::read_to_string(dir.join(".gitignore")).unwrap(),
            "/target/\n*.o\n"
        );
        // The scaffold passes its own check and locks itself.
        let report = check_package(&dir).unwrap();
        assert_eq!((report.name.as_str(), report.packages), ("my-app", 1));
        let lock = fs::read_to_string(dir.join("nirmal.lock")).unwrap();
        assert!(lock.contains("name = \"my-app\""), "{lock}");
        assert!(lock.contains("source = \"path+.\""), "{lock}");
        assert!(lock.contains("checksum = \"sha256:"), "{lock}");
        // Re-scaffolding never overwrites; bad names are refused.
        assert!(new_package(&dir).unwrap_err().contains("non-empty"));
        assert!(new_package(&root.join("bad name!"))
            .unwrap_err()
            .contains("invalid package name"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lockfile_is_deterministic_sorted_and_transitive() {
        let root = temp_root("lock");
        write_package(&root.join("libb"), "libb", "0.2.0", "");
        write_package(
            &root.join("liba"),
            "liba",
            "0.1.0",
            "libb = { path = \"../libb\", version = \"0.2.0\" }\n",
        );
        // Declared in reverse order; the lock must still sort.
        write_package(
            &root.join("app"),
            "app",
            "1.0.0",
            "libb = { path = \"../libb\" }\nliba = { path = \"../liba\" }\n",
        );
        let report = check_package(&root.join("app")).unwrap();
        assert_eq!(report.packages, 3);
        let first = fs::read(root.join("app/nirmal.lock")).unwrap();
        check_package(&root.join("app")).unwrap();
        let second = fs::read(root.join("app/nirmal.lock")).unwrap();
        assert_eq!(first, second, "lockfile must be byte-identical");
        let lock = String::from_utf8(first).unwrap();
        let at = |needle: &str| lock.find(needle).unwrap();
        assert!(at("name = \"app\"") < at("name = \"liba\""), "{lock}");
        assert!(at("name = \"liba\"") < at("name = \"libb\""), "{lock}");
        assert!(lock.contains("dependencies = [\"liba\", \"libb\"]"), "{lock}");
        assert!(lock.contains("source = \"path+../liba\""), "{lock}");
        // Changing a dependency's contents changes its checksum.
        fs::write(root.join("libb/src/main.nirmal"), "// changed\n").unwrap();
        check_package(&root.join("app")).unwrap();
        assert_ne!(fs::read(root.join("app/nirmal.lock")).unwrap(), second);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cycle_missing_and_conflict_are_clear_errors() {
        let root = temp_root("errors");
        write_package(&root.join("a"), "a", "0.1.0", "b = { path = \"../b\" }\n");
        write_package(&root.join("b"), "b", "0.1.0", "a = { path = \"../a\" }\n");
        write_package(&root.join("app"), "app", "0.1.0", "a = { path = \"../a\" }\n");
        let err = check_package(&root.join("app")).unwrap_err();
        assert!(err.contains("cycle") && err.contains("a -> b -> a"), "{err}");
        assert!(!root.join("app/nirmal.lock").exists());

        write_package(
            &root.join("app"),
            "app",
            "0.1.0",
            "nope = { path = \"../nope\" }\n",
        );
        let err = check_package(&root.join("app")).unwrap_err();
        assert!(
            err.contains("missing dependency 'nope'") && err.contains("'app'"),
            "{err}"
        );
        let err = check_package(&root.join("nowhere")).unwrap_err();
        assert!(err.contains("missing manifest"), "{err}");

        // Same name, two different local packages: conflict.
        write_package(&root.join("one"), "dup", "0.1.0", "");
        write_package(&root.join("two"), "dup", "0.2.0", "");
        write_package(
            &root.join("mid"),
            "mid",
            "0.1.0",
            "dup = { path = \"../two\" }\n",
        );
        write_package(
            &root.join("app"),
            "app",
            "0.1.0",
            "dup = { path = \"../one\" }\nmid = { path = \"../mid\" }\n",
        );
        let err = check_package(&root.join("app")).unwrap_err();
        assert!(err.contains("'dup' conflicts"), "{err}");

        // Exact-version requirement the local package misses.
        write_package(
            &root.join("app"),
            "app",
            "0.1.0",
            "dup = { path = \"../one\", version = \"9.9.9\" }\n",
        );
        let err = check_package(&root.join("app")).unwrap_err();
        assert!(
            err.contains("'dup' conflicts") && err.contains("9.9.9"),
            "{err}"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn remote_dependencies_are_rejected_offline() {
        let root = temp_root("remote");
        for dependencies in [
            "x = { git = \"https://example.com/x.git\" }\n",
            "x = { url = \"https://example.com/x\" }\n",
            "x = { path = \"https://example.com/x\" }\n",
            "x = { path = \"git@example.com:x.git\" }\n",
            "x = \"1.0.0\"\n",
            "x = { version = \"1.0.0\" }\n",
        ] {
            write_package(&root.join("app"), "app", "0.1.0", dependencies);
            let err = check_package(&root.join("app")).unwrap_err();
            assert!(
                err.contains("offline") && err.contains("no registry"),
                "{dependencies}: {err}"
            );
        }
        // Manifest strictness: unknown keys are never ignored.
        write_package(&root.join("app"), "app", "0.1.0", "x = { path = \"../x\", wat = \"1\" }\n");
        assert!(check_package(&root.join("app"))
            .unwrap_err()
            .contains("unknown key 'wat'"));
        fs::remove_dir_all(root).unwrap();
    }
}
