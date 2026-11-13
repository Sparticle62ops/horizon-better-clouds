//! Upstream `rendering/blaze3d/Blaze3DRenderer.java` (466 lines): this
//! stage carries the constants and statics already referenced by ported
//! callers (NOOP_MATRIX, isCloudsOpaque, isReverseZ); the full renderer
//! (pipelines, shaders, render passes) lands with the rendering stage.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::compat::{dh_compat, voxy_compat};
use crate::config::Config;
use crate::config_compat::ShaderPresetConfig;
use crate::config_seams_state;
use crate::generator::chunked_generator::{ChunkedGenerator, Point};
use crate::minecraft_seam::{
    ClientLevel, FogData, Frustum, Minecraft, MOON_BRIGHTNESS_PER_PHASE, Vec3,
};
use crate::rendering::cloud_renderer::{self, CloudRendererHooks, CloudRendererState};
use crate::rendering::prepare_result::PrepareResult;
use crate::rendering::texture_wrapper::TextureWrapper;
use crate::seams_matrix::{Mat4f, Vec4f};
use crate::util;
use crate::util::math_util::{interpolate_day_night_factor, map_time_of_day};
use crate::mixin::provider::effect_tint_provider::Vec3f;
use crate::util::log_seam;

/// Upstream `public static final Matrix4f NOOP_MATRIX`: three zero columns
/// and column 3 = (0, 0, -1, 1), so an unoverridden projection leaves
/// `isReverseZ()` false (z/w NaN-safe comparison).
pub const NOOP_MATRIX: Mat4f = Mat4f([
    0.0, 0.0, 0.0, 0.0, // col0
    0.0, 0.0, 0.0, 0.0, // col1
    0.0, 0.0, 0.0, 0.0, // col2
    0.0, 0.0, -1.0, 1.0, // col3
]);

/// Upstream `public static boolean isCloudsOpaque()`.
pub fn is_clouds_opaque() -> bool {
    config_seams_state::instance().shader_preset().opacity > 0.975
}

/// Upstream `public static boolean isReverseZ()`.
pub fn is_reverse_z() -> bool {
    let mut arr = [0.0f32; 16];
    NOOP_MATRIX.get(&mut arr);
    dh_compat::put_proj_mat(&mut arr);
    voxy_compat::put_proj_mat(&mut arr);

    // -z is forwards in MC, meaning z=-1 is closer than z=-2
    // also since -z is forwards, z=-1 is 1 block in front of camera, and z=-2 2 blocks front
    let proj_mat = Mat4f(arr);
    let close_mul = Vec4f::new(0.0, 0.0, -1.0, 0.5).mul(&proj_mat);
    let far_mul = Vec4f::new(0.0, 0.0, -2.0, 0.5).mul(&proj_mat);

    // Java float division: NaN (0/0) compares false either way.
    (close_mul.z / close_mul.w) > (far_mul.z / far_mul.w)
}

// --- Upstream `rendering/blaze3d/Blaze3DRenderer.java` (full class) ---

use std::sync::Arc;

/// Identity matrix (upstream `new Matrix4f()`).
const IDENTITY_MAT4F: Mat4f = Mat4f([
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
]);

/// Upstream `public static final Identifier NOISE_TEXTURE`.
pub const NOISE_TEXTURE: &str = "betterclouds:textures/environment/cloud_noise_rgb.png";
/// Upstream `public static final Identifier LIGHTING_TEXTURE`.
pub const LIGHTING_TEXTURE: &str = "betterclouds:textures/environment/cloud_light_gradient.png";

/// Upstream `public static final float[] CUBE_VERTICES` (x, y, z).
pub const CUBE_VERTICES: [f32; 24] = [
    // 0: left  bottom back
    -0.5, -0.5, -0.5,
    // 1: right bottom back
    0.5, -0.5, -0.5,
    // 2: right top    back
    0.5, 0.5, -0.5,
    // 3: left  top    back
    -0.5, 0.5, -0.5,
    // 4: left  bottom front
    -0.5, -0.5, 0.5,
    // 5: right bottom front
    0.5, -0.5, 0.5,
    // 6: right top    front
    0.5, 0.5, 0.5,
    // 7: left  top    front
    -0.5, 0.5, 0.5,
];

/// Upstream `public static final short[] CUBE_INDICES`.
pub const CUBE_INDICES: [i16; 36] = [
    // back face, z = -1
    2, 1, 0,
    0, 3, 2,
    // front face, z = +1
    4, 5, 6,
    6, 7, 4,
    // left face, x = -1
    3, 0, 4,
    4, 7, 3,
    // right face, x = +1
    6, 5, 1,
    1, 2, 6,
    // bottom face, y = -1
    1, 5, 4,
    4, 0, 1,
    // top face, y = +1
    6, 2, 3,
    3, 7, 6,
];

/// Upstream `static final VertexFormat MODEL_FORMAT` (slot 0).
fn model_format() -> super::pipeline_params::VertexFormat {
    super::pipeline_params::VertexFormat::builder(0)
        // xyz position of vertex in cube model (local)
        .add_attribute("LocalPosition", super::pipeline_params::gpu_format::RGB32_FLOAT)
        .build()
}

/// Upstream `static final VertexFormat POSITION_FORMAT` (slot 1).
fn position_format() -> super::pipeline_params::VertexFormat {
    super::pipeline_params::VertexFormat::builder(1)
        // xyz position of cube center (world)
        .add_attribute("WorldPosition", super::pipeline_params::gpu_format::RGB32_FLOAT)
        .build()
}

/// Upstream `static final BindGroupLayout SHADER_BIND_GROUP`.
fn shader_bind_group() -> super::pipeline_params::BindGroupLayout {
    use super::pipeline_params::{BindGroupLayout, UniformType};
    BindGroupLayout::builder()
        .with_uniform("NoiseTexture", UniformType::CombinedImageSampler)
        .with_uniform("LightTexture", UniformType::CombinedImageSampler)
        .with_uniform("CloudVertexData", UniformType::UniformBuffer)
        .with_uniform("CloudFragData", UniformType::UniformBuffer)
        .build()
}

/// Upstream `static final BindGroupLayout LOD_BIND_GROUP`.
fn lod_bind_group() -> super::pipeline_params::BindGroupLayout {
    use super::pipeline_params::{BindGroupLayout, UniformType};
    BindGroupLayout::builder()
        .with_uniform("LodDepthTexture", UniformType::CombinedImageSampler)
        .with_uniform("LodProjMat", UniformType::UniformBuffer)
        .build()
}

/// Upstream `public static RenderPipeline createCompositePipeline(GpuFormat destinationFormat)`.
#[allow(dead_code)]
fn create_composite_pipeline(_destination_format: u32) -> super::pipeline_params::RenderPipeline {
    use super::pipeline_params::*;
    RenderPipeline::builder()
        .with_location("betterclouds:cloud_composite")
        .with_vertex_shader("betterclouds:blaze3d/cloud_composite")
        .with_fragment_shader("betterclouds:blaze3d/cloud_composite")
        .with_bind_group_layout(BindGroupLayout::builder()
            .with_uniform("CloudAccumulation", UniformType::CombinedImageSampler)
            .build())
        .with_primitive_topology(PrimitiveTopology::Triangles)
        .with_cull(false)
        .with_depth_stencil_state(None)
        .with_color_target_state(ColorTargetState {
            blend: Some(BlendFunction::TRANSLUCENT_PREMULTIPLIED_ALPHA),
            write_all: true,
        })
        .build()
}

/// Upstream `private final ReadOnlyBuffer modelVertexBuffer` etc., the
/// `WritableBuffer` uniforms, and the pipeline state this renderer owns.
pub struct Blaze3DRenderer {
    pub state: CloudRendererState,
    // models
    model_vertex_buffer: super::read_only_buffer::ReadOnlyBuffer,
    // don't forget to close your buffers!
    model_index_buffer: super::read_only_buffer::ReadOnlyBuffer,
    // cloud position xyz, capacity can change, so must recreate every time cloud positions change
    world_cloud_pos_buffer: super::read_only_buffer::ReadOnlyBuffer,
    // uniforms
    u_cloud_vertex_data: super::writable_buffer::WritableBuffer,
    u_cloud_frag_data: super::writable_buffer::WritableBuffer,
    u_lod_proj_mat: super::writable_buffer::WritableBuffer,
    // misc
    noise_texture: Option<Arc<TextureWrapper>>,
    light_texture: Option<Arc<TextureWrapper>>,
    // things affected by resource reload
    pub cloud_renderer_pipeline: Option<super::pipeline_params::RenderPipeline>,
}

impl Blaze3DRenderer {
    /// Upstream `public Blaze3DRenderer()`.
    pub fn new() -> Blaze3DRenderer {
        let mut renderer = Blaze3DRenderer {
            state: cloud_renderer::new_state(),
            model_vertex_buffer: super::read_only_buffer::ReadOnlyBuffer::new("cloudModelVertices"),
            model_index_buffer: super::read_only_buffer::ReadOnlyBuffer::new("cloudModelIndices"),
            world_cloud_pos_buffer: super::read_only_buffer::ReadOnlyBuffer::new("cloudPositions"),
            u_cloud_vertex_data: super::writable_buffer::WritableBuffer::new(
                "uCloudVertexData",
                4 * 19,
                super::renderpearl::USAGE_UNIFORM,
            ),
            u_cloud_frag_data: super::writable_buffer::WritableBuffer::new(
                "uCloudFragData",
                4 * 19,
                super::renderpearl::USAGE_UNIFORM,
            ),
            u_lod_proj_mat: super::writable_buffer::WritableBuffer::new(
                "uLodProjMat",
                4 * 16,
                super::renderpearl::USAGE_UNIFORM,
            ),
            noise_texture: None,
            light_texture: None,
            cloud_renderer_pipeline: None,
        };
        renderer.create_model_buffers();
        renderer
    }

    /// Upstream `private static GpuDevice gpu()`.
    fn gpu() -> () {}
}

impl Blaze3DRenderer {
    /// Upstream `public void setLevel(ClientLevel level)`.
    pub fn set_level(&mut self, level: Option<ClientLevel>) {
        if level.is_none() {
            return;
        }
        self.state.level = level;
        cloud_renderer::reload_generator(&mut self.state);
    }

    /// Upstream `public void reload(ResourceManager manager)`.
    pub fn reload(&mut self, _resource_manager: Option<&str>) {
        TextureWrapper::close_all_wrappers();
        self.build_render_pipeline();
    }

    /// Upstream `public PrepareResult prepare(...)`.
    pub fn prepare(
        &mut self,
        _view_mat: &Mat4f,
        _proj_mat: &Mat4f,
        cloud_ticks: i64,
        _client_ticks: i64,
        tick_delta: f32,
        cam: Vec3,
        fog_data: &FogData,
    ) -> PrepareResult {
        crate::compat::profiler_wrapper::get_profiler().pop_push("render_setup");

        if super::pipeline_params::params_changed() {
            log_seam::named("betterclouds").info("Pipeline parameters changed, reloading pipeline");
            log_seam::named("betterclouds").info(&format!("Current: {}", format!("{:?}", super::pipeline_params::get())));
            self.reload(None);
        }

        if self.world_cloud_pos_buffer.size() <= 0 {
            return PrepareResult::NoRender;
        }

        let config = config_seams_state::instance();
        let generator_config = self.get_generator_config();
        let sp: &ShaderPresetConfig = config.shader_preset();

        let day_time = cloud_renderer::calculate_day_time(&self.state, self.state.level.clone()) as f32;
        let cloud_time_seconds = cloud_ticks as f32 / 20.0 + tick_delta / 20.0;
        let day_night_factor = interpolate_day_night_factor(
            day_time,
            sp.sunrise_start_time as f32,
            sp.sunrise_end_time as f32,
            sp.sunset_start_time as f32,
            sp.sunset_end_time as f32,
        );
        let brightness =
            (1.0 - day_night_factor) * sp.night_brightness + day_night_factor * sp.day_brightness;
        let effect_tint = crate::mixin::provider::effect_tint_provider::get_effect_tint(
            &self.state.client,
            fog_data,
            tick_delta,
            cam,
        );

        let level = self.state.level.clone();
        let sky_angle_rad = match &level {
            Some(level) => crate::mixin::provider::effect_tint_provider::get_sun_angle_radians(level, cam),
            None => 0.0,
        };
        let sun_path_angle_rad = sp.sun_path_angle * util::DEG_TO_RAD;
        let sun_axis_y = sun_path_angle_rad.sin();
        let sun_axis_z = sun_path_angle_rad.cos();
        // Upstream `new Vector3f(1, 0, 0).rotateAxis(skyAngleRad + Mth.HALF_PI, 0, sunAxisY, sunAxisZ)`
        // with a unit axis (0, sunAxisY, sunAxisZ): x' = cos, y' = az*sin, z' = -ay*sin.
        let angle = sky_angle_rad + std::f32::consts::FRAC_PI_2;
        let sun_dir = Vec3f {
            x: angle.cos(),
            y: sun_axis_z * angle.sin(),
            z: -sun_axis_y * angle.sin(),
        };
        let mapped_time = map_time_of_day(
            day_time,
            sp.sunrise_start_time as f32,
            sp.sunrise_end_time as f32,
            sp.sunset_start_time as f32,
            sp.sunset_end_time as f32,
        );

        let moon_phase = match &level {
            Some(level) => level.moon_phase_at(cam),
            None => crate::minecraft_seam::MoonPhase::Full,
        };

        // texture opens / uploads must now be outside a render pass
        self.noise_texture = Some(TextureWrapper::from_mc_texture(
            "NoiseTexture",
            NOISE_TEXTURE,
            TextureWrapper::custom_sampler(
                crate::rendering::blaze3d::renderpearl::AddressMode::Repeat,
                crate::rendering::blaze3d::renderpearl::AddressMode::Repeat,
                crate::rendering::blaze3d::renderpearl::FilterMode::Linear,
            ),
        ));
        self.light_texture = Some(TextureWrapper::from_mc_texture(
            "LightTexture",
            LIGHTING_TEXTURE,
            TextureWrapper::custom_sampler(
                crate::rendering::blaze3d::renderpearl::AddressMode::ClampToEdge,
                crate::rendering::blaze3d::renderpearl::AddressMode::Repeat,
                crate::rendering::blaze3d::renderpearl::FilterMode::Linear,
            ),
        ));

        // larger value = smaller halo size
        let halo_size = if day_time < sp.sunset_end_time as f32 {
            2.05 - config.sun_halo_size_multiplier
        } else {
            // curve fit for ideal moon halo size based on phase
            5.0 * (0.06217f32).powf(config.moon_halo_size_multiplier * MOON_BRIGHTNESS_PER_PHASE[moon_phase.index()])
        };

        let Some(generator) = self.state.generator.clone() else {
            return PrepareResult::NoRender;
        };
        let cloud_height = cloud_renderer::get_cloud_height(&self.state);

        self.u_cloud_vertex_data.write(&mut |b: &mut super::renderpearl::ByteBuffer| {
            // size and time
            b.put_float(config.size_xz);
            b.put_float(config.size_y);

            b.put_float(cloud_time_seconds);
            b.put_float(sp.color_transition_end);

            // cloud matrix origin position
            b.put_float(-generator.render_origin_x(cam.x) as f32);
            b.put_float(cam.y as f32 - cloud_height);
            b.put_float(-generator.render_origin_z(cam.z) as f32);

            // camera position (for sampling the noise texture)
            b.put_float(cam.x as f32);
            b.put_float(cam.z as f32);

            b.put_float(generator_config.block_distance() as f32 - generator_config.chunk_size as f32 / 2.0);
            b.put_float(generator_config.y_range + config.size_y);
            b.put_float(config.scale_falloff_min);

            b.put_float(config.wind_effect_factor);
            b.put_float(config.wind_speed_factor);

            b.put_float(config.fog_density_factor);
            b.put_float(config.fog_range_factor);
            b.put_float(0.0);
            b.put_float(config.block_distance() as f32 * config.fog_end_factor);

            b.put_float((2.0f32).powf(sp.world_curvature_size.abs() as f32) * (sp.world_curvature_size.signum() as f32));
        });
        self.u_cloud_frag_data.write(&mut |b: &mut super::renderpearl::ByteBuffer| {
            b.put_float(sp.opacity);
            b.put_float(sp.opacity_factor);
            b.put_float(sp.opacity_exponent);

            b.put_float(brightness);
            b.put_float(sp.gamma_value());
            b.put_float(sp.saturation);

            b.put_float(sp.top_color_red * effect_tint.x);
            b.put_float(sp.top_color_green * effect_tint.y);
            b.put_float(sp.top_color_blue * effect_tint.z);

            b.put_float(sp.bottom_color_red * effect_tint.x);
            b.put_float(sp.bottom_color_green * effect_tint.y);
            b.put_float(sp.bottom_color_blue * effect_tint.z);

            b.put_float(halo_size);
            b.put_float(mapped_time / 24000.0);

            b.put_float(sun_dir.x);
            b.put_float(sun_dir.y);
            b.put_float(sun_dir.z);

            b.put_float(sun_axis_y);
            b.put_float(sun_axis_z);
        });

        let mut temp_matrix_copy_arr = [0f32; 16];
        dh_compat::put_proj_mat(&mut temp_matrix_copy_arr);
        voxy_compat::put_proj_mat(&mut temp_matrix_copy_arr);
        self.u_lod_proj_mat.write(&mut |b: &mut super::renderpearl::ByteBuffer| {
            for f in temp_matrix_copy_arr {
                b.put_float(f);
            }
        });

        PrepareResult::Render
    }

    /// Upstream `public void render(RenderPass existingPass, ...)`.
    pub fn render(
        &mut self,
        pass: Option<&mut super::renderpearl::RenderPass>,
        _cloud_ticks: i64,
        _tick_delta: f32,
        cam: Vec3,
        frustum_pos: Vec3,
        frustum: &Frustum,
    ) {
        // Upstream `render(RenderPass existingPass, ...)`: `RenderPass pass =
        // existingPass != null ? existingPass : newRenderPass();` and
        // `if (existingPass == null) pass.close();`
        match pass {
            Some(pass) => {
                self.render_inner(pass, _cloud_ticks, _tick_delta, cam, frustum_pos, frustum)
            }
            None => match crate::rendering::cloud_renderer::new_render_pass(&self.state) {
                Some(mut pass) => {
                    self.render_inner(&mut pass, _cloud_ticks, _tick_delta, cam, frustum_pos, frustum);
                    pass.close();
                }
                // Upstream would dereference the null pass and throw; the
                // port returns instead.
                None => return,
            },
        }
    }

    fn render_inner(
        &mut self,
        pass: &mut super::renderpearl::RenderPass,
        _cloud_ticks: i64,
        _tick_delta: f32,
        cam: Vec3,
        frustum_pos: Vec3,
        frustum: &Frustum,
    ) {
        crate::compat::profiler_wrapper::get_profiler().pop_push("render_clouds");

        let config = config_seams_state::instance();
        let sp: &ShaderPresetConfig = config.shader_preset();

        let dynamic_transform = super::renderpearl::write_transform(
            self.create_cloud_model_view_matrix(cam),
            (1.0, sp.top_color_red, sp.top_color_green, sp.top_color_blue),
        );
        let dh_depth_texture = dh_compat::get_depth_texture();
        let voxy_depth_texture = voxy_compat::get_opaque_depth_texture();

        pass.set_pipeline(super::renderpearl::get_compiled_pipeline(
            self.cloud_renderer_pipeline.as_ref().unwrap(),
        ));

        super::renderpearl::bind_default_uniforms(pass);
        pass.set_uniform_buffer("CloudVertexData", self.u_cloud_vertex_data.gpu_buffer());
        pass.set_uniform_buffer("CloudFragData", self.u_cloud_frag_data.gpu_buffer());
        pass.set_uniform_slice("DynamicTransforms", dynamic_transform);
        pass.set_uniform_buffer("LodProjMat", self.u_lod_proj_mat.gpu_buffer());

        if let Some(noise) = &self.noise_texture {
            noise.bind_to(pass);
        }
        if let Some(light) = &self.light_texture {
            light.bind_to(pass);
        }
        if let Some(depth) = dh_depth_texture.or(voxy_depth_texture) {
            depth.bind_to(pass);
        }

        let Some(generator) = self.state.generator.clone() else {
            return;
        };
        pass.set_vertex_buffer(0, model_vertex_buffer_slice(&self.model_vertex_buffer));
        pass.set_vertex_buffer(1, model_vertex_buffer_slice(&self.world_cloud_pos_buffer));
        if let Some(index_buffer) = self.model_index_buffer.gpu_buffer().cloned() {
            pass.set_index_buffer(index_buffer, super::pipeline_params::IndexType::Short);
        }

        frustum.prepare(
            frustum_pos.x - generator.origin_x(),
            frustum_pos.y,
            frustum_pos.z - generator.origin_z(),
        );

        if !config.use_frustum_culling
            || sp.world_curvature_size != 0
            || !super::pipeline_params::non_zero_first_instance()
        {
            pass.draw_indexed(CUBE_INDICES.len() as i32, generator.points().len() as i32, 0, 0, 0);
        } else {
            self.draw_with_frustum_culling(pass, frustum, &generator, &config);
        }
    }

    /// Upstream `private Config getGeneratorConfig()`.
    fn get_generator_config(&self) -> Config {
        if let Some(generator) = &self.state.generator {
            if let Some(config) = generator.config() {
                return config;
            }
        }
        config_seams_state::instance()
    }

    /// Upstream `public void buildRenderPipeline()`.
    pub fn build_render_pipeline(&mut self) {
        use super::pipeline_params::*;
        let params = super::pipeline_params::get();
        let mut pipe = RenderPipeline::builder()
            .with_location("betterclouds:blaze_3d_renderer")
            .with_vertex_shader("betterclouds:blaze3d/clouds")
            .with_fragment_shader("betterclouds:blaze3d/clouds")
            .with_vertex_binding(0, model_format())
            .with_vertex_binding(1, position_format())
            .with_primitive_topology(PrimitiveTopology::Triangles)
            .with_shader_define("CELESTIAL_BODY_HALO", if params.celestial_body_halo { 1 } else { 0 })
            .with_shader_define("NEAR_CLOUD_FADE", if params.near_cloud_fade { 1 } else { 0 })
            .with_shader_define("NEAR_FADE_DIST", 40)
            .with_shader_define(
                "LOD_ENABLED",
                if params.distant_horizons || params.voxy { 1 } else { 0 },
            )
            .with_shader_define("REVERSE_Z", if params.reverse_z { 1 } else { 0 })
            .with_shader_define("Z_NEG1_TO_1", if params.z_neg_1_to_1 { 1 } else { 0 })
            .with_shader_define("WORLD_CURVATURE", if params.world_curvature { 1 } else { 0 })
            .with_bind_group_layout(shader_bind_group())
            .with_bind_group_layout(super::pipeline_params::BindGroupLayouts::dynamic_transforms())
            .with_bind_group_layout(super::pipeline_params::BindGroupLayouts::projection())
            .with_cull(false)
            .with_depth_stencil_state(Some(DepthStencilState {
                compare_op: CompareOp::GreaterThanOrEqual,
                depth_write_enabled: params.clouds_opaque,
            }))
            .with_color_target_state(ColorTargetState {
                blend: Some(BlendFunction::TRANSLUCENT),
                write_all: true,
            });

        if params.distant_horizons || params.voxy {
            pipe = pipe.with_bind_group_layout(lod_bind_group());
        }
        self.cloud_renderer_pipeline = Some(pipe.build());
    }

    /// Upstream `private void drawWithFrustumCulling(RenderPass pass, Frustum frustumAtOrigin)`.
    /// This algorithm loops over chunks, which are in a line-by-line order.
    /// When a visible chunk is found it's marked as a run start. The run continues until
    /// the next non-visible chunk is found. At the end of a run the entire run is rendered as once.
    /// This is possible due to the memory layout of the instance buffers.
    fn draw_with_frustum_culling(
        &self,
        pass: &mut super::renderpearl::RenderPass,
        frustum_at_origin: &Frustum,
        generator: &ChunkedGenerator,
        config: &Config,
    ) {
        let cloud_height = cloud_renderer::get_cloud_height(&self.state);

        let mut run_start: i32 = -1;
        let mut run_count: i32 = 0;
        for chunk in generator.chunks() {
            let mut chunk = chunk;
            let bounds = chunk.bounds(cloud_height, config.size_xz, config.size_y);
            if !frustum_at_origin.is_visible(&bounds) {
                if run_count != 0 {
                    pass.draw_indexed(CUBE_INDICES.len() as i32, run_count, 0, 0, run_start);
                }
                run_start = -1;
                run_count = 0;
            } else {
                if run_start == -1 {
                    run_start = chunk.start();
                }
                run_count += chunk.count();
            }
        }
        if run_count != 0 {
            pass.draw_indexed(CUBE_INDICES.len() as i32, run_count, 0, 0, run_start);
        }
    }

    /// Upstream `public void uploadPointsToBuffer()`.
    pub fn upload_points(&mut self) {
        let Some(generator) = self.state.generator.clone() else {
            return;
        };
        if generator.points().is_empty() {
            return;
        }

        let points: Vec<Point> = generator.points();
        self.world_cloud_pos_buffer.recreate(
            points.len() * 3 * 4,
            super::renderpearl::USAGE_VERTEX,
            &mut |b: &mut super::renderpearl::ByteBuffer| {
                for p in &points {
                    b.put_float(p.x as f32);
                    b.put_float(p.y as f32);
                    b.put_float(p.z as f32);
                }
            },
        );
    }

    /// Upstream `private Matrix4f createCloudModelViewMatrix(Vector3d cam)`.
    /// Aligns the model view matrix with the generator origin
    fn create_cloud_model_view_matrix(&self, cam: Vec3) -> Mat4f {
        let mut model_view = crate::rendering::cloud_render_coordinator::instance()
            .with(|coordinator| coordinator.captured_view_mat.clone().unwrap_or(IDENTITY_MAT4F));
        model_view.set_m33(0.0);
        model_view.set_m23(0.0);
        model_view.set_m13(0.0);
        model_view.set_m03(0.0);
        let Some(generator) = self.state.generator.clone() else {
            return IDENTITY_MAT4F;
        };
        let cloud_height = cloud_renderer::get_cloud_height(&self.state);
        model_view.translate(
            generator.render_origin_x(cam.x) as f32,
            cloud_height - cam.y as f32,
            generator.render_origin_z(cam.z) as f32,
        );
        model_view.set_m33(1.0);
        model_view
    }

    /// Upstream `public void onClose()`.
    pub fn on_close(&mut self) {
        if let Some(generator) = self.state.generator.take() {
            generator.close();
        }
        self.model_vertex_buffer.close();
        self.model_index_buffer.close();
        self.world_cloud_pos_buffer.close();
        self.u_cloud_vertex_data.close();
        self.u_cloud_frag_data.close();
        self.u_lod_proj_mat.close();
    }

    /// Upstream `public void createModelBuffers()`.
    pub fn create_model_buffers(&mut self) {
        self.model_vertex_buffer.recreate(
            CUBE_VERTICES.len() * 4,
            super::renderpearl::USAGE_VERTEX,
            &mut |b: &mut super::renderpearl::ByteBuffer| {
                for f in CUBE_VERTICES {
                    b.put_float(f);
                }
            },
        );

        self.model_index_buffer.recreate(
            CUBE_INDICES.len() * 2,
            super::renderpearl::USAGE_INDEX,
            &mut |b: &mut super::renderpearl::ByteBuffer| {
                for s in CUBE_INDICES {
                    b.put_short(s);
                }
            },
        );
    }
}

/// Upstream `GpuBuffer.slice()` on the held buffer (port's Option-aware accessor).
fn model_vertex_buffer_slice(buffer: &super::read_only_buffer::ReadOnlyBuffer) -> super::renderpearl::GpuBufferSlice {
    match buffer.gpu_buffer() {
        Some(buffer) => buffer.slice(),
        None => super::renderpearl::GpuBufferSlice { buffer: super::renderpearl::GpuBuffer { handle: 0, size: 0 } },
    }
}

impl CloudRendererHooks for Blaze3DRenderer {
    fn state(&mut self) -> &mut CloudRendererState {
        &mut self.state
    }

    fn prepare(
        &mut self,
        view_mat: &Mat4f,
        proj_mat: &Mat4f,
        cloud_ticks: i64,
        client_ticks: i64,
        tick_delta: f32,
        cam: Vec3,
        fog_data: &FogData,
    ) -> PrepareResult {
        Blaze3DRenderer::prepare(self, view_mat, proj_mat, cloud_ticks, client_ticks, tick_delta, cam, fog_data)
    }

    fn render(
        &mut self,
        pass: Option<&mut super::renderpearl::RenderPass>,
        cloud_ticks: i64,
        tick_delta: f32,
        cam: Vec3,
        frustum_pos: Vec3,
        frustum: &Frustum,
    ) {
        Blaze3DRenderer::render(self, pass, cloud_ticks, tick_delta, cam, frustum_pos, frustum)
    }

    fn on_close(&mut self) {
        self.on_close();
    }

    fn upload_points_to_buffer(&mut self) {
        self.upload_points();
    }
}
