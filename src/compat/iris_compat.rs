//! Upstream `compat/IrisCompat.java` and `compat/IrisCompatImpl.java`: the
//! abstract base with its default behavior plus the Iris-bound
//! implementation. The Iris runtime APIs resolve through the `iris_runtime`
//! seam module (engine-integration stage); the exact control flow, branch
//! order and error strings carry over 1:1.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use crate::compat::mod_loaded::ModLoaded;
use crate::mixin::optional::{
    ExtendedShaderAccessorSurface, FallbackShaderAccessorSurface, GlFramebuffer,
};
use crate::util::log_seam;

/// Upstream `net.irisshaders.iris.pipeline.WorldRenderingPipeline` handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PipelineHandle(pub u64);

/// Upstream the shader map's `ShaderKey.CLOUDS` program, split the way
/// `bindFramebuffer` distinguishes it.
pub enum CloudShaderProgram {
    Extended(ExtendedShaderAccessorSurface),
    Fallback(FallbackShaderAccessorSurface),
    /// Upstream: neither `ExtendedShader` nor `FallbackShader`.
    Incompatible(String),
}

/// Upstream `net.irisshaders.iris.pipeline.IrisRenderingPipeline` surface:
/// the fields `bindFramebuffer` reads off the core pipeline.
pub struct IrisCorePipeline {
    pub is_before_translucent: bool,
    /// Upstream `corePipeline.getShaderMap().getShader(ShaderKey.CLOUDS)`;
    /// `None` is upstream's null program.
    pub cloud_shader: Option<CloudShaderProgram>,
    /// Upstream `Iris.getVersion()`.
    pub version: String,
}

/// Engine-integration seams for the Iris runtime (upstream: direct Iris API
/// calls). Defaults mirror "no Iris runtime surface installed"; the engine
/// stage wires the real calls in.
pub mod iris_runtime {
    use super::{CloudShaderProgram, IrisCorePipeline, PipelineHandle};
    use crate::mixin::optional::GlFramebuffer;

    /// Upstream `Class.forName("net.irisshaders.iris.Iris")`.
    pub fn iris_class_present() -> bool {
        false
    }

    /// Upstream `Iris.getIrisConfig() != null &&
    /// Iris.getIrisConfig().areShadersEnabled() &&
    /// Iris.getCurrentPack().isPresent()`.
    pub fn shaders_enabled() -> bool {
        false
    }

    /// Upstream `Iris.getPipelineManager().getPipelineNullable()`.
    pub fn pipeline_nullable() -> Option<PipelineHandle> {
        None
    }

    /// Upstream `pipeline.shouldDisableFrustumCulling()`.
    pub fn should_disable_frustum_culling(_pipeline: &PipelineHandle) -> bool {
        false
    }

    /// Upstream the `IrisRenderingPipeline` cast plus
    /// `getShaderMap().getShader(ShaderKey.CLOUDS)` and `Iris.getVersion()`.
    pub fn core_pipeline(_pipeline: &PipelineHandle) -> Option<IrisCorePipeline> {
        None
    }

    /// Upstream `GlFramebuffer.bind()`.
    pub fn bind_gl_framebuffer(_fbo: &GlFramebuffer) {}
}

enum IrisInstance {
    Base,
    Impl,
}

struct IrisState {
    active: AtomicBool,
    instance: Mutex<Option<IrisInstance>>,
}

static STATE: IrisState = IrisState {
    active: AtomicBool::new(false),
    instance: Mutex::new(None),
};

/// Upstream `private static final String INCOMPATIBLE_ERROR`.
const INCOMPATIBLE_ERROR: &str = "Incompatible Iris version for Better Clouds, please report this issue to Better Clouds. Details: ";

/// Upstream `public static void initialize()`.
pub fn initialize() {
    if STATE.instance.lock().unwrap().is_some() {
        return;
    }

    if !ModLoaded::IRIS {
        log_seam::named("betterclouds").info("Iris: not loaded");
        *STATE.instance.lock().unwrap() = Some(IrisInstance::Base);
        return;
    }

    log_seam::named("betterclouds").info("Iris: initializing compat");

    // Upstream: probe Class.forName("net.irisshaders.iris.Iris"), then
    // `instance = new IrisCompatImpl()` inside try { if (irisshadersPackage)
    // ... else throw new RuntimeException("net.irisshaders.iris package not
    // found"); } catch (Throwable e) { error("Iris version not compatible") }.
    // The Impl constructor cannot throw here, so the probe outcome decides:
    // present installs the Impl and activates, absent lands in the catch and
    // falls back to the base instance.
    if iris_runtime::iris_class_present() {
        *STATE.instance.lock().unwrap() = Some(IrisInstance::Impl);
        STATE.active.store(true, Ordering::SeqCst);
    } else {
        log_seam::named("betterclouds").error("Iris version not compatible");
        *STATE.instance.lock().unwrap() = Some(IrisInstance::Base);
    }
}

/// Upstream `public static boolean isActive()`.
pub fn is_active() -> bool {
    STATE.active.load(Ordering::SeqCst)
}

fn is_impl() -> bool {
    matches!(*STATE.instance.lock().unwrap(), Some(IrisInstance::Impl))
}

/// Upstream `IrisCompat.instance.isShadersEnabled()`.
pub fn is_shaders_enabled() -> bool {
    if !is_impl() {
        return false;
    }
    iris_runtime::shaders_enabled()
}

/// Upstream `IrisCompat.instance.isFrustumCullingDisabled()`.
pub fn is_frustum_culling_disabled() -> bool {
    if !is_impl() {
        return false;
    }
    let Some(pipeline) = iris_runtime::pipeline_nullable() else {
        return false;
    };
    iris_runtime::should_disable_frustum_culling(&pipeline)
}

/// Upstream `IrisCompat.instance.getPipeline()`.
pub fn get_pipeline() -> Option<PipelineHandle> {
    if !is_impl() {
        return None;
    }
    iris_runtime::pipeline_nullable()
}

/// Upstream `IrisCompat.instance.bindFramebuffer()`.
pub fn bind_framebuffer() {
    if !is_impl() {
        return; // base: empty body
    }
    impl_bind_framebuffer();
}

/// Upstream `IrisCompatImpl.bindFramebuffer()`, 1:1.
fn impl_bind_framebuffer() {
    let Some(pipeline) = iris_runtime::pipeline_nullable() else {
        return; // upstream: !(pipeline instanceof IrisRenderingPipeline)
    };
    let Some(core) = iris_runtime::core_pipeline(&pipeline) else {
        return;
    };

    let (before, after) = match core.cloud_shader {
        Some(CloudShaderProgram::Extended(ref access)) => (
            access.writing_to_before_translucent.clone(),
            access.writing_to_after_translucent.clone(),
        ),
        Some(CloudShaderProgram::Fallback(ref access)) => (
            access.writing_to_before_translucent.clone(),
            access.writing_to_after_translucent.clone(),
        ),
        Some(CloudShaderProgram::Incompatible(ref class_name)) => panic!(
            "{}Shader is of type {}, Iris Version: {}",
            INCOMPATIBLE_ERROR, class_name, core.version
        ),
        None => panic!(
            "{}Shader is of type null, Iris Version: {}",
            INCOMPATIBLE_ERROR, core.version
        ),
    };

    // Upstream: GlFramebuffer required = corePipeline.isBeforeTranslucent ?
    // before : after; if (required == null) throw ...
    let Some(required) = (if core.is_before_translucent { before } else { after }) else {
        panic!(
            "{}Required framebuffer is null, Iris Version: {}",
            INCOMPATIBLE_ERROR, core.version
        );
    };

    // Upstream: if (corePipeline.isBeforeTranslucent) { before.bind(); } else
    // { after.bind(); } (the same framebuffer as `required`).
    iris_runtime::bind_gl_framebuffer(&required);
}
