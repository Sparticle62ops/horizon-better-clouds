//! Upstream `compat/ProfilerWrapper.java` (`Profiler.get()` -> ProfilerFiller).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `net.minecraft.util.profiling.ProfilerFiller` seam: section
/// push/pop is engine-side; the ported logic calls the same sections at the
/// same points.
pub struct ProfilerFiller;

impl ProfilerFiller {
    pub fn push(&self, _section: &str) {}
    pub fn pop(&self) {}
    /// Upstream `popPush(String)`.
    pub fn pop_push(&self, _section: &str) {}
}

/// Upstream `ProfilerWrapper.getProfiler()`.
pub fn get_profiler() -> ProfilerFiller {
    ProfilerFiller
}

/// Upstream `Profiler.get().push(String)`.
pub fn push(_section: &str) {}

/// Upstream `Profiler.get().pop()`.
pub fn pop() {}
