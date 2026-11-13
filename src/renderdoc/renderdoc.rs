//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Seam surface for upstream `renderdoc/RenderDoc.java` (460 lines, pending
//! full port). Only the statics CaptureManager uses are declared here.
//!

/// Upstream `RenderDoc.Capture` (opaque handle until the full port; the path
/// the capture callback reports rides the seam).
pub struct Capture {
    /// Upstream `RenderDoc.Capture.path()`.
    pub path: String,
}

/// Upstream `RenderDoc.isAvailable()`.
pub fn is_available() -> bool {
    false
}

/// Upstream `RenderDoc.getAPIVersion()`.
pub fn get_api_version() -> i32 {
    0
}

/// Upstream `RenderDoc.getNumCaptures()`.
pub fn get_num_captures() -> i32 {
    0
}

/// Upstream `RenderDoc.triggerCapture()`.
pub fn trigger_capture() {}

/// Upstream `RenderDoc.getCapture(captureIndex)`.
pub fn get_capture(_capture_index: i32) -> Option<Capture> {
    None
}
