//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream mixin classes under mixin/optional/ (Iris-gated encoder mixins
//! and the Iris shader accessors). Applied only when Iris is installed
//! (plugin.rs OptionalMixinPlugin).
//!

/// Upstream `GlCommandEncoderMixin.injectFramebuffer` (MixinSquared handler
/// wrapping Iris's `iris$bypassSetup` on
/// com.mojang.renderpearl.backend.opengl.GlCommandEncoder, priority 1500):
/// this is where Iris sets up the framebuffer, so Better Clouds must set up
/// its own afterward.
pub fn gl_command_encoder_inject_framebuffer() {
    if !crate::rendering::blaze3d::iris_framebuffer::is_active()
        || !crate::compat::iris_compat::is_shaders_enabled()
    {
        return;
    }

    crate::rendering::blaze3d::iris_framebuffer::bind();
}

/// Upstream `VulkanCommandEncoderMixin.injectFramebuffer` (MixinSquared
/// handler wrapping Iris's `iris$beginRenderPass` on
/// com.mojang.renderpearl.backend.vulkan.VulkanCommandEncoder, priority 1500).
pub fn vulkan_command_encoder_inject_framebuffer() {
    if !crate::rendering::blaze3d::iris_framebuffer::is_active()
        || !crate::compat::iris_compat::is_shaders_enabled()
    {
        return;
    }

    crate::rendering::blaze3d::iris_framebuffer::bind();
}

/// Upstream `net.irisshaders.iris.gl.framebuffer.GlFramebuffer` surface.
#[derive(Clone, Copy, Debug)]
pub struct GlFramebuffer(pub u64);

/// Upstream `optional/FallbackShaderAccessor.java`:
/// `writingToBeforeTranslucent` / `writingToAfterTranslucent` accessors on
/// `net.irisshaders.iris.pipeline.programs.FallbackShader` (remap = false).
pub struct FallbackShaderAccessorSurface {
    pub writing_to_before_translucent: Option<GlFramebuffer>,
    pub writing_to_after_translucent: Option<GlFramebuffer>,
}

/// Upstream `optional/ExtendedShaderAccessor.java`: the same accessors on
/// `net.irisshaders.iris.pipeline.programs.ExtendedShader`.
pub struct ExtendedShaderAccessorSurface {
    pub writing_to_before_translucent: Option<GlFramebuffer>,
    pub writing_to_after_translucent: Option<GlFramebuffer>,
}
