//! Upstream `Sampler` now lives in `generator::sampler` (1:1); this module
//! re-exports its config-facing constants so the preset loader keeps its
//! import shape.

pub use crate::generator::sampler::OCTAVE_OPTIONS;
