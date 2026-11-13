//! Upstream `rendering/CloudRenderer.java`: the abstract renderer base.
//! The abstract hooks (`prepare`, `render`, `onClose`,
//! `uploadPointsToBuffer`) are the trait methods `Blaze3DRenderer`
//! implements.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::Arc;

use crate::better_clouds_static;
use crate::compat::profiler_wrapper;
use crate::config_seams_state;
use crate::generator::chunked_generator::ChunkedGenerator;
use crate::minecraft_seam::{ClientLevel, FogData, FogType, Frustum, Minecraft, Vec3};
use crate::rendering::blaze3d::renderpearl::{self, RenderPass};
use crate::rendering::prepare_result::PrepareResult;
use crate::rendering::texture_wrapper::TextureWrapper;
use crate::seams_matrix::Mat4f;
use crate::util::log_seam;

/// Upstream: this is where the noise texture wraps around i think.
/// todo: document how i got to this value
pub const CLOUD_TIME_PERIOD_TICKS: i64 = 320_000;

/// The concrete renderer state (upstream protected fields).
pub struct CloudRendererState {
    pub client: Minecraft,
    pub generator: Option<Arc<ChunkedGenerator>>,
    pub level: Option<ClientLevel>,
    pub cloud_height: f32,
    pub closed: bool,
}

/// Upstream abstract hooks Blaze3DRenderer supplies.
pub trait CloudRendererHooks {
    fn state(&mut self) -> &mut CloudRendererState;

    fn prepare(
        &mut self,
        view_mat: &Mat4f,
        proj_mat: &Mat4f,
        cloud_ticks: i64,
        client_ticks: i64,
        tick_delta: f32,
        cam: Vec3,
        fog_data: &FogData,
    ) -> PrepareResult;

    fn render(
        &mut self,
        pass: Option<&mut RenderPass>,
        cloud_ticks: i64,
        tick_delta: f32,
        cam: Vec3,
        frustum_pos: Vec3,
        frustum: &Frustum,
    );

    fn on_close(&mut self);

    fn upload_points_to_buffer(&mut self);

    /// Upstream `CloudRenderer.getCloudHeight()`.
    fn get_cloud_height(&mut self) -> f32 {
        self.state().cloud_height
    }
}

/// Upstream `public CloudRenderer()`.
pub fn new_state() -> CloudRendererState {
    let mut state = CloudRendererState {
        client: Minecraft::get_instance(),
        generator: None,
        level: None,
        cloud_height: 0.0,
        closed: false,
    };
    reload_generator(&mut state);
    state
}

/// Upstream `public long calculateDayTime()`.
pub fn calculate_day_time(state: &CloudRendererState, level: Option<ClientLevel>) -> i64 {
    // try { Timeline timeline = ... Timelines.OVERWORLD_DAY ...;
    // return timeline.getCurrentTicks / periodTicks.orElse(24000) * 24000; }
    // catch (Exception e) { return level.getDefaultClockTime() % 24000; }
    if let Some(level) = level {
        if let Some(current_ticks) = level.overworld_day_ticks() {
            return (current_ticks as f64 / 24000.0 * 24000.0) as i64;
        }
        return level.default_clock_time() % 24000;
    }
    let _ = state;
    0
}

/// Upstream `public void reload(ResourceManager resourceManager)`.
pub fn reload(_resource_manager: &str) {}

/// Upstream `public void reloadGenerator()`.
pub fn reload_generator(state: &mut CloudRendererState) {
    let seed = get_world_seed(state, state.level);
    state.generator = Some(Arc::new(ChunkedGenerator::new(
        seed,
        &config_seams_state::instance(),
    )));
}

/// Upstream `public PrepareResult checkAndPrepare(...)`.
pub fn check_and_prepare(
    hooks: &mut dyn CloudRendererHooks,
    view_mat: &Mat4f,
    proj_mat: &Mat4f,
    cloud_ticks: i64,
    client_ticks: i64,
    tick_delta: f32,
    cam: Vec3,
    fog_data: &FogData,
) -> PrepareResult {
    let state = hooks.state();
    let client_level = state.client.level();
    if state.level != client_level {
        set_level(state, client_level);
    }
    if state.closed || state.level.is_none() {
        return PrepareResult::Fallback;
    }

    // Rendering clouds when underwater was making them very visible in unloaded chunks
    if state.client.fluid_in_camera() != FogType::None {
        return PrepareResult::NoRender;
    }

    let level = state.level.unwrap();
    state.cloud_height =
        level.cloud_height_at(cam) + config_seams_state::instance().y_offset;
    let cloud_height = state.cloud_height;
    let _ = cloud_height;
    hooks.prepare(view_mat, proj_mat, cloud_ticks, client_ticks, tick_delta, cam, fog_data)
}

/// Upstream `public void checkAndRender(RenderPass pass, ...)`.
pub fn check_and_render(
    hooks: &mut dyn CloudRendererHooks,
    pass: Option<&mut RenderPass>,
    ticks: i64,
    tick_delta: f32,
    cam: Vec3,
    frustum_pos: Vec3,
    frustum: &Frustum,
) {
    if hooks.state().level.is_none() {
        return;
    }
    hooks.render(pass, ticks, tick_delta, cam, frustum_pos, frustum);
}

/// Upstream `public RenderPass newRenderPass()`.
pub fn new_render_pass(state: &CloudRendererState) -> Option<RenderPass> {
    let clouds_target = state.client.main_render_target();
    let cv = clouds_target.color_texture_view;
    let dv = clouds_target.depth_texture_view;
    if cv.is_none() || dv.is_none() {
        return None;
    }
    // Upstream label: () -> BetterCloudsStatic.MODID + ":" + "renderClouds"
    Some(renderpearl::create_render_pass(
        format!("{}:{}", better_clouds_static::MODID, "renderClouds"),
        cv,
        dv,
    ))
}

/// Upstream `close()` (AutoCloseable).
pub fn close<T: CloudRendererHooks + ?Sized>(hooks: &mut T, type_name: &str) {
    if hooks.state().closed {
        log_seam::named("betterclouds")
            .warn(&format!("{} is already closed, skipping close", type_name));
        return;
    }
    // Upstream try/catch: onClose(); generator.close();
    // TextureWrapper.closeAllWrappers(); closed = true;
    hooks.on_close();
    if let Some(gen) = &hooks.state().generator {
        gen.close();
    }
    TextureWrapper::close_all_wrappers();
    hooks.state().closed = true;
}

/// Upstream `public long getWorldSeed()`.
pub fn get_world_seed(state: &CloudRendererState, level: Option<ClientLevel>) -> i64 {
    if level.is_none() {
        log_seam::named("betterclouds").warn("No level when getWorldSeed was called?");
        return 0;
    }
    let seed = level.unwrap().biome_seed();
    log_seam::named("betterclouds").debug(&format!("Biome seed: {}", seed));
    seed
}

/// Upstream `public float getCloudHeight()`.
pub fn get_cloud_height(state: &CloudRendererState) -> f32 {
    state.cloud_height
}

/// Upstream `public void setLevel(ClientLevel level)`.
pub fn set_level(state: &mut CloudRendererState, level: Option<ClientLevel>) {
    state.level = level;
}

/// Upstream `public void updateGenerator(Vector3d cam, ...)`.
pub fn update_generator(
    hooks: &mut dyn CloudRendererHooks,
    cam: Vec3,
    cloud_ticks: i64,
    client_ticks: i64,
    tick_delta: f32,
) {
    // Upstream passes `this::uploadPointsToBuffer` as the upload callback, so the
    // port routes the swap-time upload through the hooks object itself.
    let state = hooks.state();
    let cloudiness =
        crate::mixin::provider::cloudiness_provider::get_cloudiness(state.level.as_ref(), tick_delta);

    let gen = match state.generator.clone() {
        Some(gen) => gen,
        None => return,
    };
    {
        gen.update(
            cam.x,
            cam.z,
            cloud_ticks,
            client_ticks,
            tick_delta,
            &config_seams_state::instance(),
            cloudiness,
        );
        if gen.can_swap() {
            profiler_wrapper::get_profiler().pop_push("swap");
            gen.swap();
            hooks.upload_points_to_buffer();
            profiler_wrapper::get_profiler().pop_push("render_setup");
        }
        if gen.can_generate() && !gen.generating() {
            profiler_wrapper::get_profiler().pop_push("generate_clouds");
            gen.generate();
            profiler_wrapper::get_profiler().pop_push("render_setup");
        }
    }
}
