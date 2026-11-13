//! Upstream package com.qendolin.betterclouds.compat: the optional-mod
//! compatibility layer. Base classes and `*Impl` subclasses port 1:1; the
//! third-party runtime APIs (Iris / DistantHorizons / Voxy / Serene Seasons
//! reflection) resolve through per-file seam modules that the
//! engine-integration stage wires in.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod big_globe_compat;
pub mod dh_compat;
pub mod iris_compat;
pub mod middle_earth_compat;
pub mod mod_loaded;
pub mod profiler_wrapper;
pub mod reflect_access;
pub mod serene_seasons_compat;
pub mod sodium_extra_compat;
pub mod voxy_compat;
