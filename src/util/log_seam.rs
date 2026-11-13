//! Upstream `util/NamedLogger` + `BetterCloudsStatic.getLogger()`, kept as a
//! small seam: named log lines with the upstream level/method names.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `NamedLogger` (debug/info/warn/error lines with a name prefix).
pub struct NamedLogger {
    name: &'static str,
}

impl NamedLogger {
    pub fn info(&self, msg: &str) {
        // Upstream logs through the platform logger; the ported logic calls
        // the same levels at the same points.
        let _ = (self.name, msg);
    }

    pub fn debug(&self, msg: &str) {
        let _ = (self.name, msg);
    }

    pub fn warn(&self, msg: &str) {
        let _ = (self.name, msg);
    }

    pub fn error(&self, msg: &str) {
        let _ = (self.name, msg);
    }
}

/// Upstream `getLogger()`.
pub fn named(name: &'static str) -> NamedLogger {
    NamedLogger { name }
}
