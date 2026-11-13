//! Upstream `compat/VoxyCompat.java` and `compat/VoxyCompatImpl.java`: the
//! abstract base with its default behavior plus the Voxy-bound
//! implementation. The Voxy client APIs resolve through the `voxy_runtime`
//! seam module (engine-integration stage); the exact control flow carries
//! over 1:1.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::{Arc, Mutex};

use crate::compat::iris_compat;
use crate::compat::mod_loaded::ModLoaded;
use crate::rendering::blaze3d::renderpearl;
use crate::rendering::texture_wrapper::TextureWrapper;

/// Engine-integration seams for the Voxy client API (upstream:
/// `me.cortex.voxy.*` direct calls). Defaults mirror "Voxy API not wired";
/// the engine stage installs the real calls.
pub mod voxy_runtime {
    use crate::compat::iris_compat::PipelineHandle;

    /// Upstream `IVoxyRenderSystemHolder.getNullable()` +
    /// `rsHolder.getViewport().projection.get(values)`; returns false when
    /// the holder or viewport is null (upstream's early return).
    pub fn put_viewport_projection(_values: &mut [f32; 16]) -> bool {
        false
    }

    /// Upstream `pipeline instanceof IGetIrisVoxyPipelineData` +
    /// `voxyPipeline.voxy$getPipelineData()`; `None` when the pipeline is not
    /// a Voxy pipeline or the data is absent.
    pub fn iris_voxy_pipeline_data(_pipeline: &PipelineHandle) -> Option<VoxyPipelineData> {
        None
    }

    /// Upstream `IGetIrisVoxyPipelineData.voxy$getPipelineData()`.
    pub struct VoxyPipelineData {
        /// Upstream `voxyPipeline.voxy$getPipelineData().thePipeline`.
        pub the_pipeline: Option<VoxyFb>,
    }

    /// Upstream `thePipeline.fb`.
    pub struct VoxyFb;

    impl VoxyFb {
        /// Upstream `thePipeline.fb.getDepthTex()`.
        pub fn get_depth_tex(&self) -> Option<DepthTex> {
            None
        }
    }

    /// Upstream the depth texture surface (`depthTex.id/getWidth/getHeight`).
    pub struct DepthTex {
        pub id: i32,
        pub width: i32,
        pub height: i32,
    }

    /// Upstream `VoxyConfig.CONFIG.isRenderingEnabled()`.
    pub fn rendering_enabled() -> bool {
        false
    }

    /// Upstream `RenderProperties.getRenderProperties().isZero2One()`.
    pub fn zero2one() -> bool {
        false
    }
}

enum VoxyInstance {
    Base,
    Impl,
}

static INSTANCE: Mutex<Option<VoxyInstance>> = Mutex::new(None);

/// Upstream `public static void initialize()`.
pub fn initialize() {
    if INSTANCE.lock().unwrap().is_some() {
        return;
    }
    // Upstream: instance = ModLoaded.VOXY ? new VoxyCompatImpl() : new VoxyCompat() {}
    if ModLoaded::VOXY {
        *INSTANCE.lock().unwrap() = Some(VoxyInstance::Impl);
    } else {
        *INSTANCE.lock().unwrap() = Some(VoxyInstance::Base);
    }
}

fn is_impl() -> bool {
    matches!(*INSTANCE.lock().unwrap(), Some(VoxyInstance::Impl))
}

/// Upstream `VoxyCompat.instance.putProjMat(float[])`.
pub fn put_proj_mat(values: &mut [f32; 16]) {
    if !is_impl() {
        return; // base: empty body
    }
    voxy_runtime::put_viewport_projection(values);
}

/// Upstream `VoxyCompat.instance.getOpaqueDepthTexture()`.
pub fn get_opaque_depth_texture() -> Option<Arc<TextureWrapper>> {
    if !is_impl() {
        return None; // base: null
    }

    // Upstream: WorldRenderingPipeline pipeline = IrisCompat.instance.getPipeline();
    let pipeline = iris_compat::get_pipeline()?;

    // Upstream: if (!(pipeline instanceof IGetIrisVoxyPipelineData voxyPipeline)) return null;
    //           if (voxyPipeline.voxy$getPipelineData() == null || ...thePipeline == null) return null;
    let data = voxy_runtime::iris_voxy_pipeline_data(&pipeline)?;
    let the_pipeline = data.the_pipeline?;

    // Upstream: var depthTex = voxyPipeline.voxy$getPipelineData().thePipeline.fb.getDepthTex();
    //           if (depthTex == null) return null;
    let depth_tex = the_pipeline.get_depth_tex()?;

    // Upstream: return TextureWrapper.from("LodDepthTexture", depthTex.id,
    //     () -> RenderSystem.getDevice().createTextureView(new
    //     BorrowedGlTexture(depthTex.id, depthTex.getWidth(),
    //     depthTex.getHeight())), TextureWrapper::defaultSampler);
    let id = depth_tex.id;
    let (w, h) = (depth_tex.width, depth_tex.height);
    let view = move || renderpearl::create_texture_view_borrowed(id, w, h);
    Some(TextureWrapper::from(
        "LodDepthTexture",
        id,
        Box::new(view),
        Box::new(TextureWrapper::default_sampler),
    ))
}

/// Upstream `VoxyCompat.instance.isEnabled()`.
pub fn is_enabled() -> bool {
    if !is_impl() {
        return false;
    }
    voxy_runtime::rendering_enabled()
}

/// Upstream `VoxyCompat.instance.isZNeg1To1()`.
pub fn is_z_neg_1_to1() -> bool {
    if !is_impl() {
        return false;
    }
    // Upstream: !RenderProperties.getRenderProperties().isZero2One()
    !voxy_runtime::zero2one()
}
