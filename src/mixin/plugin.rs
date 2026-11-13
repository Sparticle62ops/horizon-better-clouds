//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream mixin plugin classes: MixinPlugin (base), RequiredMixinPlugin,
//! OptionalMixinPlugin, RuntimeMixinPlugin.
//!
//! Upstream these drive the Sponge mixin config plugin API
//! (IMixinConfigPlugin) plus MixinSquared bootstrap. The port keeps the exact
//! decision logic; the config plumbing itself lives in the carrier.
//!

use crate::compat::mod_loaded::ModLoaded;

/// Upstream `MixinPlugin.onLoad(mixinPackage)`: `MixinSquaredBootstrap.init()`.
pub fn mixin_plugin_on_load() {
    // MixinSquaredBootstrap.init(); carrier-side bootstrap.
}

/// Upstream `MixinPlugin.getRefMapperConfig()`.
pub fn mixin_plugin_get_ref_mapper_config() -> &'static str {
    ""
}

/// Upstream `MixinPlugin.shouldApplyMixin(targetClassName, mixinClassName)`.
pub fn mixin_plugin_should_apply_mixin(_target_class_name: &str, _mixin_class_name: &str) -> bool {
    true
}

/// Upstream `MixinPlugin.acceptTargets(myTargets, otherTargets)` (no-op).
pub fn mixin_plugin_accept_targets(_my_targets: &[String], _other_targets: &[String]) {}

/// Upstream `MixinPlugin.getMixins()` (base returns null).
pub fn mixin_plugin_get_mixins() -> Option<Vec<String>> {
    None
}

/// Upstream `MixinPlugin.preApply(...)` (no-op).
pub fn mixin_plugin_pre_apply() {}

/// Upstream `MixinPlugin.postApply(...)` (no-op).
pub fn mixin_plugin_post_apply() {}

/// Upstream `RequiredMixinPlugin` (extends MixinPlugin with no overrides).
pub fn required_mixin_plugin_should_apply_mixin(target: &str, mixin: &str) -> bool {
    mixin_plugin_should_apply_mixin(target, mixin)
}

/// Upstream `OptionalMixinPlugin.shouldApplyMixin`:
/// the Iris accessor/encoder mixins apply only with Iris installed; the
/// Vulkan encoder mixin is excluded everywhere else.
pub fn optional_mixin_plugin_should_apply_mixin(_target_class_name: &str, mixin_class_name: &str) -> bool {
    if mixin_class_name.ends_with("ExtendedShaderAccessor")
        || mixin_class_name.ends_with("FallbackShaderAccessor")
        || mixin_class_name.ends_with("GlCommandEncoderMixin")
    {
        return ModLoaded::IRIS;
    }
    !mixin_class_name.ends_with("VulkanCommandEncoderMixin")
}

/// Upstream `RuntimeMixinPlugin.getMixins()`:
/// null outside a client environment, otherwise the runtime mixin list.
pub fn runtime_mixin_plugin_get_mixins() -> Option<Vec<String>> {
    if !crate::compat::mod_loaded::is_client_environment() {
        return None;
    }

    let mut classes: Vec<String> = Vec::new();

    classes.push("SimpleOptionAccessor".to_string());

    classes.push("yacl.OptionListGroupSeparatorEntryMixin".to_string());
    classes.push("yacl.OptionListOptionEntryMixin".to_string());

    if classes.is_empty() {
        return None;
    }

    Some(classes)
}
