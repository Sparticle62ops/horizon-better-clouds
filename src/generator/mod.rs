//! Upstream package com.qendolin.betterclouds.generator: the cloud field
//! sampling (`Sampler`), the moving cloud path (`RandomPath`, fed by the
//! bundled `/static/path.bin` resource) and the chunk generator wiring
//! (`ChunkedGenerator`).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod random_path;
pub mod chunked_generator;
pub mod sampler;
