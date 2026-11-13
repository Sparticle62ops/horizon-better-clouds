//! Upstream package com.qendolin.betterclouds.rendering: the texture
//! wrapper, GL texture borrowing, the prepare result, the cloud renderer
//! and its coordinator (the renderer classes land with the rendering
//! stage), plus the `blaze3d` seam package.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod blaze3d;
pub mod borrowed_gl_texture;
pub mod prepare_result;
pub mod cloud_renderer;
pub mod texture_wrapper;
pub mod cloud_render_coordinator;
