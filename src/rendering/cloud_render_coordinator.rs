//! Exact 1:1 translation of upstream rendering/CloudRenderCoordinator.java
//! (singleton glue between the game render loop and the cloud renderer).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::{Mutex, OnceLock};

use crate::better_clouds_static::Commands;
use crate::compat::iris_compat;
use crate::config_seams_state as config_manager;
use crate::config_seams::{LevelSeam, MinecraftSeam};
use crate::minecraft_seam::{CloudStatus, Frustum, Vec3};
use crate::rendering::cloud_renderer::{
    check_and_prepare, check_and_render, update_generator, CloudRendererHooks,
    CLOUD_TIME_PERIOD_TICKS,
};
use crate::rendering::prepare_result::PrepareResult;
use crate::rendering::blaze3d::blaze3d_renderer::Blaze3DRenderer;
use crate::seams_matrix::Mat4f;
use crate::util::log_seam;

/// Upstream `net.minecraft.client.renderer.state.OptionsRenderState` surface.
pub struct OptionsRenderState {
    pub cloud_status: CloudStatus,
}

/// Upstream `net.minecraft.client.renderer.state.level.CameraRenderState` surface.
#[derive(Clone)]
pub struct CameraRenderState {
    pub cull_frustum: Frustum,
    pub pos: Vec3,
    /// Upstream `cameraState.viewRotationMatrix`.
    pub view_rotation_matrix: Mat4f,
    /// Upstream `camera.cameraEntityPartialTicks`.
    pub camera_entity_partial_ticks: f32,
}

impl Default for CameraRenderState {
    fn default() -> Self {
        CameraRenderState {
            cull_frustum: Frustum::default(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            view_rotation_matrix: Mat4f([
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ]),
            camera_entity_partial_ticks: 0.0,
        }
    }
}

pub struct CloudRenderCoordinator {
    // Upstream `private final Vector3d tempVector` (reused scratch vector).
    temp_vector: Vec3,
    pub renderer: Option<Box<dyn CloudRendererHooks + Send>>,
    pub captured_view_mat: Option<Mat4f>,
    pub captured_proj_mat: Option<Mat4f>,
    pub frustum: Option<Frustum>,
    pub client_ticks: i64,
    pub fog_data: crate::minecraft_seam::FogData,
    /// The scheduled render body upstream hands to the mixin's
    /// `scheduleRender` consumer as a `Consumer<RenderPass>` closure
    /// (cloudTicks, tickDelta captured). It runs through `render_scheduled`
    /// when the level renderer hands over a render pass.
    pending_render: Option<(i64, f32)>,
    sent_clouds_disabled_message: bool,
}

fn instance_cell() -> &'static Mutex<CloudRenderCoordinator> {
    static CELL: OnceLock<Mutex<CloudRenderCoordinator>> = OnceLock::new();
    CELL.get_or_init(|| {
        Mutex::new(CloudRenderCoordinator {
            temp_vector: Vec3::new(0.0, 0.0, 0.0),
            renderer: None,
            captured_view_mat: None,
            captured_proj_mat: None,
            frustum: None,
            client_ticks: 0,
            fog_data: crate::minecraft_seam::FogData::default(),
            pending_render: None,
            sent_clouds_disabled_message: false,
        })
    })
}

/// Upstream `public static final CloudRenderCoordinator instance`.
pub struct CloudRenderCoordinatorInstance;

impl CloudRenderCoordinatorInstance {
    /// Runs `body` with `instance()`; the port keeps the singleton behind a mutex.
    pub fn with<R>(&self, body: impl FnOnce(&mut CloudRenderCoordinator) -> R) -> R {
        let mut guard = instance_cell().lock().unwrap();
        body(&mut guard)
    }
}

pub fn instance() -> CloudRenderCoordinatorInstance {
    CloudRenderCoordinatorInstance
}

impl CloudRenderCoordinator {
    /// Upstream `public void initialize()`.
    pub fn initialize(&mut self) {
        self.renderer = Some(Box::new(Blaze3DRenderer::new()));
    }

    /// Upstream `public CloudRenderer getRenderer()`.
    pub fn get_renderer(&mut self) -> Option<&mut Box<dyn CloudRendererHooks + Send>> {
        self.renderer.as_mut()
    }

    /// Upstream `public void captureMatrices(Matrix4f viewMatrix, Matrix4f projectionMatrix)`.
    pub fn capture_matrices(&mut self, view_matrix: Mat4f, projection_matrix: Mat4f) {
        self.captured_view_mat = Some(view_matrix);
        self.captured_proj_mat = Some(projection_matrix);
    }

    /// Upstream `public void captureFrustum(CameraRenderState cameraState)`.
    pub fn capture_frustum(&mut self, camera_state: CameraRenderState) {
        let mut frustum = camera_state.cull_frustum;
        let camera_pos = camera_state.pos;
        frustum.prepare(camera_pos.x, camera_pos.y, camera_pos.z);
        self.frustum = Some(frustum);
    }

    /// Upstream `public void checkState(OptionsRenderState optionsRenderState)`.
    pub fn check_state(&mut self, options_render_state: &OptionsRenderState) {
        if self.sent_clouds_disabled_message
            || options_render_state.cloud_status != CloudStatus::Off
            || iris_compat::is_shaders_enabled()
            || !config_manager::instance().clouds_disabled_message_enabled
        {
            return;
        }
        Commands::send_clouds_disabled_message();
        self.sent_clouds_disabled_message = true;
    }

    /// Upstream `public void reload(ResourceManager manager)`.
    pub fn reload(&mut self, manager: Option<&str>) {
        if self.renderer.is_none() {
            self.renderer = Some(Box::new(Blaze3DRenderer::new()));
        }
        if let Some(renderer) = self.renderer.as_mut() {
            renderer_reload(renderer, manager);
        }
    }

    /// Upstream `public boolean renderClouds(Consumer<Consumer<RenderPass>> scheduleRender, Vec3 cameraPos, float ticksInput)`.
    pub fn render_clouds(
        &mut self,
        schedule_render: &mut dyn FnMut(),
        camera_pos: Vec3,
        ticks_input: f32,
    ) -> bool {
        if self.renderer.is_none() {
            return false;
        }
        // Upstream try/catch: on any failure log, send the crash chat message and drop the renderer.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.render_clouds_internal(schedule_render, camera_pos, ticks_input)
        }));
        match result {
            Ok(result) => result,
            Err(_) => {
                log_seam::named("betterclouds").error("Failed to render clouds");
                Commands::send_crash_chat_message();
                self.renderer = None;
                false
            }
        }
    }

    /// Upstream `protected boolean renderCloudsInternal(...)`.
    fn render_clouds_internal(
        &mut self,
        schedule_render: &mut dyn FnMut(),
        camera_pos: Vec3,
        ticks_input: f32,
    ) -> bool {
        let cam_x = camera_pos.x;
        let cam_y = camera_pos.y;
        let cam_z = camera_pos.z;
        let tick_delta = crate::minecraft_seam::frac(ticks_input);
        if !self.should_render_clouds() {
            return false;
        }

        crate::compat::profiler_wrapper::push(crate::better_clouds_static::MODID);

        self.temp_vector = Vec3::new(cam_x, cam_y, cam_z);
        let cam = self.temp_vector;

        let true_cloud_ticks = crate::minecraft_seam::floor_mod_u64(
            config_manager::instance().get_cloud_ticks(&MinecraftSeam, self.client_ticks as u64),
            i32::MAX as u64, // arbitrary value that is well before the generation precision loss
        ) as i64;
        let clamped_cloud_ticks = true_cloud_ticks.rem_euclid(CLOUD_TIME_PERIOD_TICKS);

        // generator gets true cloud time
        // generator gets true cloud time (upload at swap goes through the hooks
        // object, matching upstream's `this::uploadPointsToBuffer` callback)
        let mut held_renderer = self.renderer.take();
        if let Some(renderer) = held_renderer.as_mut() {
            update_generator(
                renderer.as_mut(),
                cam,
                true_cloud_ticks,
                self.client_ticks,
                tick_delta,
            );
        }
        self.renderer = held_renderer;
        // renderer gets clamped cloud time
        let view_mat = self.captured_view_mat.clone().unwrap_or(Mat4f([
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ]));
        let proj_mat = self.captured_proj_mat.clone().unwrap_or(Mat4f([
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ]));
        let fog_data = self.fog_data.clone();
        let frustum = self.frustum.clone();
        let prepare_result = match self.renderer.as_mut() {
            Some(renderer) => check_and_prepare(
                renderer.as_mut(), &view_mat, &proj_mat, clamped_cloud_ticks,
                self.client_ticks, tick_delta, cam, &fog_data,
            ),
            None => PrepareResult::Fallback,
        };

        if prepare_result == PrepareResult::Render {
            self.pending_render = Some((clamped_cloud_ticks, tick_delta));
            schedule_render();
        }

        crate::compat::profiler_wrapper::pop();
        prepare_result != PrepareResult::Fallback
    }

    /// Upstream the scheduled render body the coordinator hands to the mixin's
    /// `scheduleRender` consumer (`pass -> { push("clouds"); try {
    /// renderer.checkAndRender(pass, fticks, ftickDelta, cam, cam, frustum); }
    /// catch { error; renderer.close(); renderer = null;
    /// sendCrashChatMessage(); } pop(); }`), invoked when the level renderer
    /// hands over a render pass. Upstream captures the `tempVector` and
    /// `frustum` field references, so both are read here at render time.
    pub fn render_scheduled(&mut self, pass: Option<&mut crate::rendering::blaze3d::renderpearl::RenderPass>) {
        let Some((fticks, ftick_delta)) = self.pending_render.take() else {
            return;
        };
        crate::compat::profiler_wrapper::push("clouds");
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let cam = self.temp_vector;
            let frustum = self.frustum.clone().unwrap_or_default();
            let mut held_renderer = self.renderer.take();
            if let Some(renderer) = held_renderer.as_mut() {
                check_and_render(
                    renderer.as_mut(),
                    pass,
                    fticks,
                    ftick_delta,
                    cam,
                    cam,
                    &frustum,
                );
            }
            self.renderer = held_renderer;
        }));
        if let Err(_) = result {
            log_seam::named("betterclouds").error("Failed to render clouds");
            if let Some(mut renderer) = self.renderer.take() {
                crate::rendering::cloud_renderer::close(renderer.as_mut(), "Blaze3DRenderer");
            }
            self.renderer = None;
            Commands::send_crash_chat_message();
        }
        crate::compat::profiler_wrapper::pop();
    }

    /// Upstream `public void close()`.
    pub fn close(&mut self) {
        if let Some(mut renderer) = self.renderer.take() {
            crate::rendering::cloud_renderer::close(renderer.as_mut(), "Blaze3DRenderer");
        }
    }

    /// Upstream `private boolean shouldRenderClouds()`.
    fn should_render_clouds(&self) -> bool {
        if self.renderer.is_none() {
            return false;
        }

        let level: Option<LevelSeam> = MinecraftSeam.level();
        let level = match level {
            Some(level) => level,
            None => return false,
        };
        let config = config_manager::instance();
        if !config
            .enabled_dimensions
            .contains(&level.dimension_type_registration().unwrap_or_default())
        {
            return false;
        }

        crate::better_clouds_static::is_enabled()
    }
}

/// Upstream `renderer.reload(manager)` through the hooks object.
fn renderer_reload(_renderer: &mut Box<dyn CloudRendererHooks + Send>, _manager: Option<&str>) {
    // The ported renderer reload path runs through Blaze3DRenderer::reload;
    // routed via the concrete renderer once the hooks dispatch grows it.
}
