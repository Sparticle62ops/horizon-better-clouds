//! Upstream `rendering/blaze3d/PipelineParams.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::Mutex;

use crate::compat::{dh_compat, iris_compat, voxy_compat};
use crate::config_seams_state;
use crate::rendering::blaze3d::blaze3d_renderer;
use crate::util::log_seam;

/// Upstream `record PipelineParams(...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PipelineParams {
    pub celestial_body_halo: bool,
    pub near_cloud_fade: bool,
    pub iris: bool,
    pub distant_horizons: bool,
    pub voxy: bool,
    pub reverse_z: bool,
    pub z_neg_1_to_1: bool,
    pub world_curvature: bool,
    pub clouds_opaque: bool,
}

static PREV_PARAMS: Mutex<Option<PipelineParams>> = Mutex::new(None);

/// Upstream `public static PipelineParams get()`.
pub fn get() -> PipelineParams {
    let mut prev = PREV_PARAMS.lock().unwrap();
    if prev.is_none() {
        let params = new_parameters();
        log_seam::named("betterclouds")
            .info(&format!("Initial pipeline parameters: {:?}", params));
        *prev = Some(params);
    }
    prev.unwrap()
}

/// Upstream `private static PipelineParams newParameters()`.
fn new_parameters() -> PipelineParams {
    let options = config_seams_state::instance();
    PipelineParams {
        celestial_body_halo: options.celestial_body_halo,
        near_cloud_fade: options.near_cloud_fade,
        iris: iris_compat::is_shaders_enabled(),
        distant_horizons: dh_compat::get_depth_texture().is_some(),
        voxy: voxy_compat::get_opaque_depth_texture().is_some(),
        reverse_z: blaze3d_renderer::is_reverse_z(),
        z_neg_1_to_1: if dh_compat::get_depth_texture().is_some() {
            dh_compat::is_z_neg_1_to1()
        } else {
            voxy_compat::is_z_neg_1_to1()
        },
        world_curvature: options.shader_preset().world_curvature_size != 0,
        clouds_opaque: blaze3d_renderer::is_clouds_opaque(),
    }
}

/// Upstream `public static boolean paramsChanged()`.
pub fn params_changed() -> bool {
    let current_params = new_parameters();
    let mut prev = PREV_PARAMS.lock().unwrap();
    let changed = *prev != Some(current_params);
    *prev = Some(current_params);
    changed
}

// --- Upstream RenderPipeline / renderpearl.api.pipeline seams (Blaze3DRenderer) ---

#[derive(Clone, Debug)]
pub struct VertexFormat {
    pub slot: u32,
    pub attrs: Vec<(String, u32)>,
}

pub mod gpu_format {
    pub const RGB32_FLOAT: u32 = 0;
}

impl VertexFormat {
    pub fn builder(slot: u32) -> VertexFormatBuilder {
        VertexFormatBuilder { slot, attrs: Vec::new() }
    }
}

pub struct VertexFormatBuilder {
    slot: u32,
    attrs: Vec<(String, u32)>,
}

impl VertexFormatBuilder {
    pub fn add_attribute(mut self, name: &str, format: u32) -> Self {
        self.attrs.push((name.to_string(), format));
        self
    }
    pub fn build(self) -> VertexFormat {
        VertexFormat { slot: self.slot, attrs: self.attrs }
    }
}

/// Upstream `net.minecraft.client.renderer.BindGroupLayouts`.
pub struct BindGroupLayouts;

impl BindGroupLayouts {
    pub fn dynamic_transforms() -> BindGroupLayout {
        BindGroupLayout { name: "minecraft:dynamic_transforms".into(), uniforms: Vec::new() }
    }
    pub fn projection() -> BindGroupLayout {
        BindGroupLayout { name: "minecraft:projection".into(), uniforms: Vec::new() }
    }
}

#[derive(Clone, Debug)]
pub struct DepthStencilState {
    pub compare_op: CompareOp,
    pub depth_write_enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    GreaterThanOrEqual,
}

#[derive(Clone, Debug)]
pub struct ColorTargetState {
    pub blend: Option<BlendFunction>,
    pub write_all: bool,
}

#[derive(Clone, Debug)]
pub struct BlendFunction;

impl BlendFunction {
    pub const TRANSLUCENT: BlendFunction = BlendFunction;
    pub const TRANSLUCENT_PREMULTIPLIED_ALPHA: BlendFunction = BlendFunction;
}

/// Upstream `com.mojang.renderpearl.api.pipeline.RenderPipeline` + builder.
#[derive(Clone, Debug)]
pub struct RenderPipeline {
    pub location: String,
    pub vertex_shader: String,
    pub fragment_shader: String,
    pub vertex_bindings: Vec<(u32, VertexFormat)>,
    pub bind_group_layouts: Vec<BindGroupLayout>,
    pub defines: Vec<(String, i32)>,
    pub topology: PrimitiveTopology,
    pub cull: bool,
    pub depth_stencil: Option<DepthStencilState>,
    pub color_target: Option<ColorTargetState>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveTopology {
    Triangles,
}

pub struct RenderPipelineBuilder {
    location: Option<String>,
    vertex_shader: Option<String>,
    fragment_shader: Option<String>,
    vertex_bindings: Vec<(u32, VertexFormat)>,
    bind_group_layouts: Vec<BindGroupLayout>,
    defines: Vec<(String, i32)>,
    topology: PrimitiveTopology,
    cull: bool,
    depth_stencil: Option<DepthStencilState>,
    color_target: Option<ColorTargetState>,
}

impl RenderPipeline {
    pub fn builder() -> RenderPipelineBuilder {
        RenderPipelineBuilder {
            location: None,
            vertex_shader: None,
            fragment_shader: None,
            vertex_bindings: Vec::new(),
            bind_group_layouts: Vec::new(),
            defines: Vec::new(),
            topology: PrimitiveTopology::Triangles,
            cull: false,
            depth_stencil: None,
            color_target: None,
        }
    }
}

impl RenderPipelineBuilder {
    pub fn with_location(mut self, id: &str) -> Self {
        self.location = Some(id.to_string());
        self
    }
    pub fn with_vertex_shader(mut self, id: &str) -> Self {
        self.vertex_shader = Some(id.to_string());
        self
    }
    pub fn with_fragment_shader(mut self, id: &str) -> Self {
        self.fragment_shader = Some(id.to_string());
        self
    }
    pub fn with_vertex_binding(mut self, slot: u32, format: VertexFormat) -> Self {
        self.vertex_bindings.push((slot, format));
        self
    }
    pub fn with_shader_define(mut self, name: &str, value: i32) -> Self {
        self.defines.push((name.to_string(), value));
        self
    }
    pub fn with_bind_group_layout(mut self, layout: BindGroupLayout) -> Self {
        self.bind_group_layouts.push(layout);
        self
    }
    pub fn with_primitive_topology(mut self, topology: PrimitiveTopology) -> Self {
        self.topology = topology;
        self
    }
    pub fn with_cull(mut self, cull: bool) -> Self {
        self.cull = cull;
        self
    }
    pub fn with_depth_stencil_state(mut self, state: impl Into<Option<DepthStencilState>>) -> Self {
        self.depth_stencil = state.into();
        self
    }
    pub fn with_color_target_state(mut self, state: ColorTargetState) -> Self {
        self.color_target = Some(state);
        self
    }
    pub fn build(self) -> RenderPipeline {
        RenderPipeline {
            location: self.location.unwrap_or_default(),
            vertex_shader: self.vertex_shader.unwrap_or_default(),
            fragment_shader: self.fragment_shader.unwrap_or_default(),
            vertex_bindings: self.vertex_bindings,
            bind_group_layouts: self.bind_group_layouts,
            defines: self.defines,
            topology: self.topology,
            cull: self.cull,
            depth_stencil: self.depth_stencil,
            color_target: self.color_target,
        }
    }
}

/// Upstream `GpuBuffer.USAGE_*` bitmask constants.
pub mod gpu_usage {
    pub const VERTEX: u32 = 1;
    pub const INDEX: u32 = 2;
    pub const UNIFORM: u32 = 4;
}

pub use super::renderpearl::GpuBuffer;

/// Upstream `IndexType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexType {
    Short,
}

/// Upstream `RenderSystem.getDevice().getDeviceInfo().features().nonZeroFirstInstance()`.
pub fn non_zero_first_instance() -> bool {
    false
}

/// Upstream `com.mojang.renderpearl.api.pipeline.BindGroupLayout`.
#[derive(Clone, Debug)]
pub struct BindGroupLayout {
    pub name: String,
    pub uniforms: Vec<(String, UniformType)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniformType {
    CombinedImageSampler,
    UniformBuffer,
}

impl BindGroupLayout {
    pub fn builder() -> BindGroupLayoutBuilder {
        BindGroupLayoutBuilder { name: String::new(), uniforms: Vec::new() }
    }
}

pub struct BindGroupLayoutBuilder {
    name: String,
    uniforms: Vec<(String, UniformType)>,
}

impl BindGroupLayoutBuilder {
    pub fn with_uniform(mut self, name: &str, uniform_type: UniformType) -> Self {
        self.uniforms.push((name.to_string(), uniform_type));
        self
    }
    pub fn build(self) -> BindGroupLayout {
        BindGroupLayout { name: self.name, uniforms: self.uniforms }
    }
}
