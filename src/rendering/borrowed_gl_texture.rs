//! Upstream `rendering/BorrowedGlTexture.java`: a `GlTexture` handle around
//! a GL id owned by another mod, never closed.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::better_clouds_static;
use crate::rendering::blaze3d::renderpearl::{GpuFormat, USAGE_TEXTURE_BINDING};

/// Upstream `GpuTexture.USAGE_TEXTURE_BINDING`.
pub fn borrowed_gl_texture(id: i32, width: i32, height: i32) -> BorrowedGlTexture {
    borrowed_gl_texture_full(
        USAGE_TEXTURE_BINDING,
        "voxy_opaque_depth",
        GpuFormat::D24UNormS8Uint,
        id,
        width,
        height,
    )
}

pub fn borrowed_gl_texture_full(
    usage: u32,
    label: &str,
    format: GpuFormat,
    id: i32,
    width: i32,
    height: i32,
) -> BorrowedGlTexture {
    BorrowedGlTexture {
        // Upstream super(..., samples=1, mipmaps=1, glId, null): the texture
        // is never closed, so the destroyable field stays null.
        usage,
        label: label.to_string(),
        format,
        width,
        height,
        samples: 1,
        mipmaps: 1,
        gl_id: id,
        destroyable: None,
        _modid: better_clouds_static::MODID,
    }
}

pub struct BorrowedGlTexture {
    pub usage: u32,
    pub label: String,
    pub format: GpuFormat,
    pub width: i32,
    pub height: i32,
    pub samples: i32,
    pub mipmaps: i32,
    pub gl_id: i32,
    /// Upstream passes `null` as the destroyable.
    pub destroyable: Option<()>,
    _modid: &'static str,
}

impl BorrowedGlTexture {
    /// Upstream `close()`: don't close texture owned by another mod.
    pub fn close(&self) {}
}
