//! Upstream `platform/ModVersion.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cmp::Ordering;
use std::fmt;

/// Upstream `ModVersion`: a version string carrying its parsed `SemVer`
/// view. The `NONE` instance and `StringVersion(null)` both carry no
/// version here; `NONE` renders `"unknown"` like its override does.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModVersion {
    /// Upstream `StringVersion.version` (absent for `NONE`).
    version: Option<String>,
}

/// Upstream `ModVersion.NONE`.
pub fn none() -> ModVersion {
    ModVersion { version: None }
}

impl ModVersion {
    /// Upstream `ModVersion.fromString(version)`.
    pub fn from_string(version: &str) -> ModVersion {
        ModVersion { version: Some(version.to_string()) }
    }

    /// Upstream `ModVersion.isPresent()`.
    pub fn is_present(&self) -> bool {
        self.version.is_some()
    }

    /// Upstream `getFriendlyString()`.
    pub fn get_friendly_string(&self) -> &str {
        self.version.as_deref().unwrap_or("unknown")
    }

    /// Upstream `ModVersion.asSemVer()` over `SEMVER_PATTERN`.
    pub fn as_sem_ver(&self) -> Option<SemVer> {
        parse_sem_ver(self.get_friendly_string())
    }
}

/// Upstream `ModVersion.SemVer`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SemVer {
    pub major: i32,
    pub minor: i32,
    pub patch: i32,
    /// Upstream `SemVer.build` (the \"+buildmetadata\" part).
    pub build: String,
    /// Upstream `SemVer.prerelease` (the \"-prerelease\" part).
    pub prerelease: String,
}

impl SemVer {
    /// Upstream convenience constructor `SemVer(major, minor, patch)`.
    pub fn new(major: i32, minor: i32, patch: i32) -> Self {
        SemVer { major, minor, patch, build: String::new(), prerelease: String::new() }
    }

    /// Upstream `SemVer.compareTo`.
    pub fn cmp_version(&self, other: &SemVer) -> Ordering {
        if self.major < other.major {
            return Ordering::Less;
        }
        if self.major > other.major {
            return Ordering::Greater;
        }
        if self.minor < other.minor {
            return Ordering::Less;
        }
        if self.minor > other.minor {
            return Ordering::Greater;
        }
        if self.patch < other.patch {
            return Ordering::Less;
        }
        if self.patch > other.patch {
            return Ordering::Greater;
        }
        Ordering::Equal
    }
}

/// Upstream `SemVer.toString()`.
impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.prerelease.is_empty() {
            write!(f, "-{}", self.prerelease)?;
        }
        if !self.build.is_empty() {
            write!(f, "+{}", self.build)?;
        }
        Ok(())
    }
}

/// Upstream `SEMVER_PATTERN`:
/// `^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$`
/// matched with `Matcher.find()` (anchored at the start, no end anchor), so
/// a trailing non-matching tail is left unconsumed exactly like upstream.
fn parse_sem_ver(s: &str) -> Option<SemVer> {
    let b = s.as_bytes();
    let mut pos = 0usize;
    let mut nums: [String; 3] = [String::new(), String::new(), String::new()];
    for i in 0..3 {
        if i > 0 {
            if b.get(pos) != Some(&b'.') {
                return None;
            }
            pos += 1;
        }
        let start = pos;
        if b.get(pos) == Some(&b'0') {
            pos += 1;
        } else if matches!(b.get(pos), Some(&c) if (b'1'..=b'9').contains(&c)) {
            while matches!(b.get(pos), Some(&c) if c.is_ascii_digit()) {
                pos += 1;
            }
        } else {
            return None;
        }
        nums[i] = s[start..pos].to_string();
    }
    // Optional prerelease: '-' identifier ('.' identifier)*. Java's ordered
    // alternation takes the numeric branch whenever the first byte is a
    // digit, so a leading '0' identifier is exactly one char and an
    // alphanumeric-with-hyphen identifier never carries leading digits.
    let mut prerelease = String::new();
    if b.get(pos) == Some(&b'-') {
        let mut cursor = pos + 1;
        if let Some(end) = prerelease_identifier(b, cursor) {
            let mut parts = vec![s[cursor..end].to_string()];
            cursor = end;
            loop {
                if b.get(cursor) == Some(&b'.') {
                    if let Some(end) = prerelease_identifier(b, cursor + 1) {
                        parts.push(s[cursor + 1..end].to_string());
                        cursor = end;
                        continue;
                    }
                }
                break;
            }
            prerelease = parts.join(".");
            pos = cursor;
        }
    }
    // Optional build: '+' identifier ('.' identifier)*.
    let mut build = String::new();
    if b.get(pos) == Some(&b'+') {
        let mut cursor = pos + 1;
        if let Some(end) = build_identifier(b, cursor) {
            let mut parts = vec![s[cursor..end].to_string()];
            cursor = end;
            loop {
                if b.get(cursor) == Some(&b'.') {
                    if let Some(end) = build_identifier(b, cursor + 1) {
                        parts.push(s[cursor + 1..end].to_string());
                        cursor = end;
                        continue;
                    }
                }
                break;
            }
            build = parts.join(".");
            pos = cursor;
        }
    }
    // Upstream parses each part with Integer.parseInt inside the try; an
    // overflow makes the whole parse return Optional.empty().
    let major: i32 = nums[0].parse().ok()?;
    let minor: i32 = nums[1].parse().ok()?;
    let patch: i32 = nums[2].parse().ok()?;
    Some(SemVer { major, minor, patch, build, prerelease })
}

/// The pattern's first identifier alternative, `0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*`
/// in its ordered alternation.
fn prerelease_identifier(b: &[u8], pos: usize) -> Option<usize> {
    match b.get(pos) {
        Some(&b'0') => Some(pos + 1),
        Some(&c) if (b'1'..=b'9').contains(&c) => {
            let mut p = pos;
            while matches!(b.get(p), Some(&c) if c.is_ascii_digit()) {
                p += 1;
            }
            Some(p)
        }
        Some(&c) if c.is_ascii_alphabetic() || c == b'-' => {
            let mut p = pos + 1;
            while matches!(b.get(p), Some(&c) if c.is_ascii_alphanumeric() || c == b'-') {
                p += 1;
            }
            Some(p)
        }
        _ => None,
    }
}

/// The pattern's build identifier, `[0-9a-zA-Z-]+`.
fn build_identifier(b: &[u8], pos: usize) -> Option<usize> {
    let mut p = pos;
    while matches!(b.get(p), Some(&c) if c.is_ascii_alphanumeric() || c == b'-') {
        p += 1;
    }
    if p == pos {
        None
    } else {
        Some(p)
    }
}
