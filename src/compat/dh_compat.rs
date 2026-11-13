//! Upstream `compat/DhCompat.java` and `compat/DhCompatImpl.java`: the
//! abstract base with its default behavior plus the DistantHorizons-bound
//! implementation. The DH API resolves through the `dh_api` seam module
//! (engine-integration stage); the exact control flow, event-handler bodies
//! and branching carry over 1:1.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::compat::mod_loaded::ModLoaded;
use crate::rendering::blaze3d::renderpearl::{GpuSampler, GpuTextureView};
use crate::rendering::texture_wrapper::TextureWrapper;
use crate::seams_matrix::Mat4;
use crate::util::log_seam;

/// Upstream `com.seibel.distanthorizons.api.enums.rendering.EDhApiRenderPass`
/// values the before-render handler tests; other variants land in `Other`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EDhApiRenderPass {
    Opaque,
    OpaqueAndTransparent,
    Transparent,
    Shadow,
    Other,
}

/// Upstream `com.seibel.distanthorizons.api.enums.config.EDhApiDepthRange`
/// values the depth-range test reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EDhApiDepthRange {
    ZeroToOne,
    NegOneToPosOne,
    Other,
}

/// Upstream `DhApiRenderParam`: the fields the port reads.
#[derive(Clone, Debug)]
pub struct DhApiRenderParam {
    pub render_pass: EDhApiRenderPass,
    /// Upstream `dhProjectionMatrix`, carried as JOML's column-major
    /// `getValuesAsArray()` ordering.
    pub dh_projection_matrix: Option<[f32; 16]>,
}

/// Upstream `BlazeDhMetaRenderer.INSTANCE.dhDepthTextureWrapper` surface.
pub struct BlazeDhDepthTexture {
    /// Upstream `wrap.getName().hashCode()`.
    pub name_hash: i32,
    /// Upstream `wrap::getTextureView` producer.
    pub view: Box<dyn Fn() -> Option<GpuTextureView> + Send>,
    /// Upstream `wrap::getTextureSampler` producer.
    pub sampler: Box<dyn Fn() -> Option<GpuSampler> + Send>,
}

/// Engine-integration seams for the DistantHorizons API (upstream: direct
/// `DhApi.*` calls). Defaults mirror "DH API not wired"; the engine stage
/// installs the real calls and fires the event handlers below.
pub mod dh_api {
    use super::{BlazeDhDepthTexture, EDhApiDepthRange};

    /// Upstream `DhApi.getApiMajorVersion()/getApiMinorVersion()/getApiPatchVersion()`.
    pub fn api_version() -> (i32, i32, i32) {
        (0, 0, 0)
    }

    /// Upstream `DhApiEventRegister.on(DhApiAfterDhInitEvent.class, handler)`.
    pub fn register_after_dh_init() {}

    /// Upstream `DhApiEventRegister.on(DhApiBeforeRenderEvent.class, handler)`.
    pub fn register_before_render() {}

    /// Upstream `DhApiEventRegister.on(DhApiAfterColorDepthTextureCreatedEvent.class, handler)`.
    pub fn register_after_color_depth_texture_created() {}

    /// Upstream `DhApi.Delayed.configs.graphics().renderingEnabled().getValue()`.
    pub fn graphics_rendering_enabled() -> bool {
        false
    }

    /// Upstream `DhApi.Delayed.configs.graphics().genericRendering()
    /// .cloudRenderingEnabled().setValue(false, "Better Clouds")`.
    pub fn set_cloud_rendering_enabled(_enabled: bool, _reason: &str) {}

    /// Upstream `DhApi.Delayed.renderProxy.getDhDepthTextureGlId()`
    /// (`DhApiResult<Integer>`); a result carries the payload only on success.
    pub fn get_dh_depth_texture_gl_id() -> Option<i32> {
        None
    }

    /// Upstream `DhApi.Delayed.renderProxy.isNativeRenderer()` (whether DH is
    /// using its OpenGL renderer).
    pub fn is_native_renderer() -> bool {
        false
    }

    /// Upstream `DhApi.Delayed.renderProxy.getDepthRange()`.
    pub fn get_depth_range() -> EDhApiDepthRange {
        EDhApiDepthRange::Other
    }

    /// Upstream `BlazeDhMetaRenderer.INSTANCE.dhDepthTextureWrapper`.
    pub fn blaze_dh_depth_texture() -> Option<BlazeDhDepthTexture> {
        None
    }
}

/// Upstream `DhCompatImpl`'s private fields.
struct DhImplState {
    texture_create_flag: bool,
    is_dh_initialized: bool,
    last_render_param: Option<DhApiRenderParam>,
    depth_texture_width: i32,
    depth_texture_height: i32,
}

static IMPL_STATE: Mutex<DhImplState> = Mutex::new(DhImplState {
    texture_create_flag: false,
    is_dh_initialized: false,
    last_render_param: None,
    depth_texture_width: 0,
    depth_texture_height: 0,
});

enum DhInstance {
    Base,
    Impl,
}

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static INSTANCE: Mutex<Option<DhInstance>> = Mutex::new(None);

fn is_impl() -> bool {
    matches!(*INSTANCE.lock().unwrap(), Some(DhInstance::Impl))
}

/// Upstream `public static void initialize()`.
pub fn initialize() {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }

    if !ModLoaded::DISTANT_HORIZONS {
        log_seam::named("betterclouds").info("DistantHorizons: not loaded");
        *INSTANCE.lock().unwrap() = Some(DhInstance::Base);
        return;
    }

    log_seam::named("betterclouds").info("DistantHorizons: initializing compat");
    let (maj, min, patch) = dh_api::api_version();
    log_seam::named("betterclouds").info(&format!(
        "DistantHorizons API version is {}.{}.{}",
        maj, min, patch
    ));

    // Upstream: instance = new DhCompatImpl(); the constructor logs and
    // registers the three API event handlers.
    log_seam::named("betterclouds").info("Registering DH Api events");
    dh_api::register_after_dh_init();
    dh_api::register_before_render();
    dh_api::register_after_color_depth_texture_created();
    *INSTANCE.lock().unwrap() = Some(DhInstance::Impl);
}

// --- Upstream event-handler bodies (registered by the Impl constructor; the
// engine seam fires them when DH emits the events). ---

/// Upstream `DhApiAfterDhInitEvent.afterDistantHorizonsInit(...)`.
pub fn after_distant_horizons_init() {
    if crate::better_clouds_static::is_enabled() {
        disable_lod_clouds();
    }
}

/// Upstream `DhApiBeforeRenderEvent.beforeRender(...)`. Upstream comment kept:
/// With shaders the transparent rendering pass might be deferred and doesn't
/// have a 'valid' dhProjectionMatrix. Don't know if that's how it's supposed
/// to be, but I can't use it.
pub fn before_render(param: &DhApiRenderParam) {
    {
        let mut st = IMPL_STATE.lock().unwrap();
        st.is_dh_initialized = true;
        if param.render_pass == EDhApiRenderPass::Opaque
            || param.render_pass == EDhApiRenderPass::OpaqueAndTransparent
        {
            st.last_render_param = Some(param.clone());
        }
    }
    if crate::better_clouds_static::is_enabled() {
        disable_lod_clouds();
    }
}

/// Upstream `DhApiAfterColorDepthTextureCreatedEvent.onResize(...)`.
pub fn on_color_depth_texture_created(new_width: i32, new_height: i32) {
    let mut st = IMPL_STATE.lock().unwrap();
    st.depth_texture_width = new_width;
    st.depth_texture_height = new_height;
}

/// Upstream `DhCompat.instance.isReady()`.
pub fn is_ready() -> bool {
    if !is_impl() {
        return false;
    }
    let st = IMPL_STATE.lock().unwrap();
    st.is_dh_initialized && st.last_render_param.is_some()
}

/// Upstream `DhCompat.instance.isEnabled()`.
pub fn is_enabled() -> bool {
    if !is_impl() {
        return false;
    }
    let st = IMPL_STATE.lock().unwrap();
    st.is_dh_initialized && dh_api::graphics_rendering_enabled()
}

/// Upstream `new Matrix4f(dhProjectionMatrix.getValuesAsArray()).transpose()`:
/// JOML fills column-major from the array, so the transposed matrix's rows
/// are the array's consecutive chunks.
fn mat4_transposed_from_joml_array(a: &[f32; 16]) -> Mat4 {
    Mat4([
        [a[0], a[1], a[2], a[3]],
        [a[4], a[5], a[6], a[7]],
        [a[8], a[9], a[10], a[11]],
        [a[12], a[13], a[14], a[15]],
    ])
}

/// Upstream `projMat.copy(); projMat.transpose(); projMat.putValuesInArray(values)`
/// (JOML writes column-major).
fn transposed_joml_array(a: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for i in 0..16 {
        out[i] = a[(i % 4) * 4 + i / 4];
    }
    out
}

/// Upstream `DhCompat.instance.getProjectionMatrix()`.
pub fn get_projection_matrix() -> Option<Mat4> {
    if !is_impl() {
        return None;
    }
    let st = IMPL_STATE.lock().unwrap();
    let param = st.last_render_param.as_ref()?;
    let arr = param.dh_projection_matrix.as_ref()?;
    Some(mat4_transposed_from_joml_array(arr))
}

/// Upstream `DhCompat.instance.putProjMat(float[])`.
pub fn put_proj_mat(values: &mut [f32; 16]) {
    if !is_impl() {
        return;
    }
    let st = IMPL_STATE.lock().unwrap();
    let Some(param) = st.last_render_param.as_ref() else {
        return;
    };
    let Some(arr) = param.dh_projection_matrix.as_ref() else {
        return;
    };
    *values = transposed_joml_array(arr);
}

/// Upstream `DhCompat.instance.getDepthTextureId()`.
pub fn get_depth_texture_id() -> Option<i32> {
    if !is_impl() {
        return None;
    }
    dh_api::get_dh_depth_texture_gl_id()
}

/// Upstream `DhCompat.instance.getDepthTexture()`, 1:1 over the two
/// renderer branches.
pub fn get_depth_texture() -> Option<Arc<TextureWrapper>> {
    if !is_impl() {
        return None;
    }
    let (initialized, width, height) = {
        let st = IMPL_STATE.lock().unwrap();
        (st.is_dh_initialized, st.depth_texture_width, st.depth_texture_height)
    };
    if !initialized {
        return None;
    }

    // native renderer = whether dh is using opengl renderer
    if dh_api::is_native_renderer() {
        if width + height <= 0 {
            return None;
        }
        let id = get_depth_texture_id()?;
        return Some(TextureWrapper::from_borrowed_texture(
            "LodDepthTexture", id, width, height,
        ));
    }

    // Upstream: var wrap = BlazeDhMetaRenderer.INSTANCE.dhDepthTextureWrapper;
    //           if (wrap == null) return null;
    let wrap = dh_api::blaze_dh_depth_texture()?;
    let view = wrap.view;
    let sampler = wrap.sampler;
    Some(TextureWrapper::from(
        "LodDepthTexture",
        wrap.name_hash,
        Box::new(move || view()),
        Box::new(move || sampler()),
    )
    .as_borrowed())
}

/// Upstream `DhCompat.instance.disableLodClouds()`.
pub fn disable_lod_clouds() {
    if !is_impl() {
        return; // base: empty body
    }
    dh_api::set_cloud_rendering_enabled(false, "Better Clouds");
}

/// Upstream `DhCompat.instance.isZNeg1To1()`.
pub fn is_z_neg_1_to1() -> bool {
    if !is_impl() {
        return false;
    }
    if !IMPL_STATE.lock().unwrap().is_dh_initialized {
        return false;
    }
    dh_api::get_depth_range() == EDhApiDepthRange::NegOneToPosOne
}

/// Upstream `DhCompat.instance.isTextureCreateFlagSet()`.
pub fn is_texture_create_flag_set() -> bool {
    if !is_impl() {
        return false;
    }
    IMPL_STATE.lock().unwrap().texture_create_flag
}

/// Upstream `DhCompat.instance.resetTextureCreateFlag()`.
pub fn reset_texture_create_flag() {
    if !is_impl() {
        return;
    }
    IMPL_STATE.lock().unwrap().texture_create_flag = false;
}
