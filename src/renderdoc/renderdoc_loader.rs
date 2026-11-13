//! Seam surface for upstream `renderdoc/RenderDocLoader.java` (pending the
//! full port; only the statics the command tree uses are declared here).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `RenderDocLoader.isAvailable()`.
pub fn is_available() -> bool {
    false
}

/// Upstream `RenderDocLoader.install()`.
pub fn install() -> std::io::Result<()> {
    Ok(())
}

/// Upstream `RenderDocLoader.uninstall()`.
pub fn uninstall() -> std::io::Result<()> {
    Ok(())
}

/// Upstream `RenderDocLoader.libPath()`.
pub fn lib_path() -> std::path::PathBuf {
    std::path::PathBuf::new()
}
