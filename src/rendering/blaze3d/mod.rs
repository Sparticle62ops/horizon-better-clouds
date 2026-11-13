//! Upstream package com.qendolin.betterclouds.rendering.blaze3d: the
//! Minecraft render-system seam package. `renderpearl` holds the GPU
//! object/RenderSystem seams; `blaze3d_renderer` carries the pieces of
//! upstream Blaze3DRenderer already ported (NOOP_MATRIX, isCloudsOpaque,
//! isReverseZ), the full 466-line renderer lands with the rendering stage.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod blaze3d_renderer;
pub mod iris_framebuffer;
pub mod pipeline_params;
pub mod read_only_buffer;
pub mod renderpearl;
pub mod writable_buffer;
