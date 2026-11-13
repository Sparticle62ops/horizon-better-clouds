//! The Minecraft render system seam (upstream `com.mojang.blaze3d` /
//! `com.mojang.renderpearl`): the GPU objects and entry points the ported
//! classes touch. Opaque handles stand in for the engine-owned GL objects;
//! real device calls land with the engine-integration stage.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuFormat {
    D24UNormS8Uint,
}

/// Upstream `GpuTexture.USAGE_TEXTURE_BINDING`.
pub const USAGE_TEXTURE_BINDING: u32 = 1;
/// Upstream `GpuBuffer.USAGE_COPY_DST`.
pub const USAGE_COPY_DST: u32 = 1 << 3;
/// Upstream `GpuBuffer.USAGE_VERTEX`.
pub const USAGE_VERTEX: u32 = 2;
/// Upstream `GpuBuffer.USAGE_INDEX`.
pub const USAGE_INDEX: u32 = 4;
/// Upstream `GpuBuffer.USAGE_UNIFORM`.
pub const USAGE_UNIFORM: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressMode {
    ClampToEdge,
    Repeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterMode {
    Nearest,
    Linear,
}

/// Opaque engine handle for an upstream `GpuTextureView`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuTextureView(pub u64);

/// Opaque engine handle for an upstream `GpuSampler`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuSampler(pub u64);

/// Upstream `GpuBuffer`.
#[derive(Clone, Copy, Debug)]
pub struct GpuBuffer {
    pub handle: u64,
    pub size: i64,
}

impl GpuBuffer {
    pub fn slice(&self) -> GpuBufferSlice {
        GpuBufferSlice { buffer: self.clone() }
    }

    /// Upstream `close()`; the engine seam owns the real object.
    pub fn close(&self) {}
}

pub struct GpuBufferSlice {
    pub buffer: GpuBuffer,
}

/// Upstream `com.mojang.renderpearl.api.commands.RenderPass`.
pub struct RenderPass {
    uniforms: Vec<(String, Option<GpuTextureView>, Option<GpuSampler>)>,
    buffers: Vec<(String, GpuBuffer)>,
    vertex_buffers: Vec<u32>,
    index_buffer: Option<GpuBuffer>,
}

impl Default for RenderPass {
    fn default() -> Self {
        RenderPass { uniforms: Vec::new(), buffers: Vec::new(), vertex_buffers: Vec::new(), index_buffer: None }
    }
}

impl RenderPass {
    /// Upstream `setPipeline(RenderSystem.getCompiledPipeline(...))`.
    pub fn set_pipeline(&mut self, _compiled: ()) {}

    /// Upstream `setUniform(String name, GpuBuffer buffer)`.
    pub fn set_uniform_buffer(&mut self, name: &str, buffer: &GpuBuffer) {
        self.uniforms.push((name.to_string(), None, None));
        self.buffers.push((name.to_string(), *buffer));
    }

    /// Upstream `setUniform(String name, GpuBufferSlice slice)`.
    pub fn set_uniform_slice(&mut self, name: &str, _slice: GpuBufferSlice) {
        self.uniforms.push((name.to_string(), None, None));
    }

    /// Upstream `setVertexBuffer(int slot, GpuBufferSlice slice)`.
    pub fn set_vertex_buffer(&mut self, slot: u32, _slice: GpuBufferSlice) {
        self.vertex_buffers.push(slot);
    }

    /// Upstream `setIndexBuffer(GpuBuffer buffer, IndexType indexType)`.
    pub fn set_index_buffer(&mut self, buffer: GpuBuffer, _index_type: IndexType) {
        self.index_buffer = Some(buffer);
    }

    /// Upstream `drawIndexed(int count, int instances, int firstIndex, int baseVertex, int firstInstance)`.
    pub fn draw_indexed(&mut self, _count: i32, _instances: i32, _first_index: i32, _base_vertex: i32, _first_instance: i32) {}

    /// Upstream `close()` (unused existing passes are not closed).
    pub fn close(&mut self) {}

    /// Upstream `setUniform(String name, GpuTextureView view, GpuSampler sampler)`.
    pub fn set_uniform(
        &mut self,
        name: &str,
        view: Option<GpuTextureView>,
        sampler: Option<GpuSampler>,
    ) {
        self.uniforms.push((name.to_string(), view, sampler));
    }
}

/// A direct `java.nio.ByteBuffer` with the port's fill/flip semantics
/// (native byte order, clear/flip as upstream uses them).
pub struct ByteBuffer {
    data: Vec<u8>,
    position: usize,
    limit: usize,
}

impl ByteBuffer {
    pub fn allocate_direct(capacity: usize) -> ByteBuffer {
        ByteBuffer { data: vec![0; capacity], position: 0, limit: capacity }
    }

    /// Upstream `clear()`: position 0, limit capacity.
    pub fn clear(&mut self) {
        self.position = 0;
        self.limit = self.data.len();
    }

    /// Upstream `flip()`: limit position, position 0.
    pub fn flip(&mut self) {
        self.limit = self.position;
        self.position = 0;
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// The readable region after `flip()` (position..limit).
    pub fn readable(&self) -> &[u8] {
        &self.data[self.position..self.limit]
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn set_position(&mut self, p: usize) {
        self.position = p;
    }
}

fn next_handle() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Upstream `RenderSystem.getDevice().createBuffer(labelSupplier, usage, ByteBuffer)`.
pub fn create_buffer_from_data(
    label: String,
    usage: u32,
    data: &ByteBuffer,
) -> GpuBuffer {
    let _ = label;
    GpuBuffer { handle: next_handle(), size: data.readable().len() as i64 }
}

/// Upstream `RenderSystem.getDevice().createBuffer(labelSupplier, usage, int capacity)`.
pub fn create_buffer_capacity(label: String, usage: u32, capacity: i32) -> GpuBuffer {
    let _ = label;
    GpuBuffer { handle: next_handle(), size: capacity as i64 }
}

/// Upstream `RenderSystem.getDevice().createTextureView(new BorrowedGlTexture(...))`.
pub fn create_texture_view_borrowed(_tex_id: i32, _width: i32, _height: i32) -> Option<GpuTextureView> {
    Some(GpuTextureView(next_handle()))
}

/// Upstream `Minecraft.getInstance().getTextureManager().getTexture(id).getTextureView()`.
pub fn mc_texture_view(_mc_texture_id: &str) -> Option<GpuTextureView> {
    Some(GpuTextureView(next_handle()))
}

/// Upstream `RenderSystem.getSamplerCache().getSampler(u, v, fm, fm, false)`.
pub fn get_sampler(
    _u: AddressMode,
    _v: AddressMode,
    _fm: FilterMode,
    _mip: FilterMode,
    _unknown: bool,
) -> Option<GpuSampler> {
    Some(GpuSampler(next_handle()))
}

/// Upstream `RenderSystem.getDevice().createCommandEncoder().writeToBuffer(gpuBuffer.slice(), buffer)`.
pub fn write_to_buffer(_slice: GpuBufferSlice, _data: &ByteBuffer) {}

/// Upstream `GlTexture` (the base the ported wrappers sit on).
pub trait GlTexture {}

/// Upstream `RenderSystem.getDevice().createCommandEncoder().createRenderPass(label, cv, Optional.empty(), dv, OptionalDouble.empty())`.
pub fn create_render_pass(
    _label: String,
    color_view: Option<GpuTextureView>,
    depth_view: Option<GpuTextureView>,
) -> RenderPass {
    let _ = (color_view, depth_view);
    RenderPass::default()
}

/// Upstream `RenderSystem.getDynamicUniforms().writeTransform(modelView, color)`.
pub fn write_transform(_model_view: Mat4f, _color: (f32, f32, f32, f32)) -> GpuBufferSlice {
    GpuBufferSlice { buffer: GpuBuffer { handle: 0, size: 0 } }
}

/// Upstream `RenderSystem.getCompiledPipeline(pipeline)`.
pub fn get_compiled_pipeline(_pipeline: &super::pipeline_params::RenderPipeline) {}

/// Upstream `RenderSystem.bindDefaultUniforms(pass)`.
pub fn bind_default_uniforms(_pass: &mut RenderPass) {}

pub use super::pipeline_params::{IndexType, RenderPipeline};
pub type Mat4f = crate::seams_matrix::Mat4f;

impl ByteBuffer {
    /// Upstream `ByteBuffer.putFloat(float)` (native byte order).
    pub fn put_float(&mut self, v: f32) {
        let b = v.to_le_bytes();
        for byte in b { self.data.push(byte); }
        self.position = self.data.len();
    }

    /// Upstream `ByteBuffer.putShort(short)` (native byte order).
    pub fn put_short(&mut self, v: i16) {
        let b = v.to_le_bytes();
        for byte in b { self.data.push(byte); }
        self.position = self.data.len();
    }
}
