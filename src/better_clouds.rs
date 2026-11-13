//! Upstream `BetterClouds.java`, the client initializer extending
//! `BetterCloudsStatic`. The engine stage's entry points call these at the
//! spots upstream's fabric client initializer does.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::better_clouds_static::{
    is_initialized, is_initialized_early, logger, set_initialized,
    set_initialized_early, set_logger_name, set_version, Commands, IS_CLIENT, IS_DEV, MODID,
};
use crate::compat::{dh_compat, iris_compat, serene_seasons_compat, voxy_compat};
use crate::config_seams_state;
use crate::generator::random_path;
use crate::gui::yacl_seam::{config_manager_handler, Component, ConfigHandlerHandle};
use crate::platform::event_hooks;
use crate::platform::mod_loader;
use crate::renderdoc::renderdoc;
use crate::util::data_directory_migration;
use crate::util::ChatUtil;

/// Upstream `BetterClouds`' static block runs `PreLaunchGuard.check()`; the
/// pre-launch guard is an engine-stage surface, so the port's entry type
/// carries the marker only.
pub struct BetterClouds;

/// Upstream `BetterClouds.initializeClientEarly()`.
pub fn initialize_client_early() {
    if !IS_CLIENT {
        panic!("Minecraft environment is not 'client' but the early client initializer was called");
    }
    if is_initialized_early() {
        return;
    }
    set_initialized_early();
    set_logger_name("BetterClouds");
    config_seams_state::initialize();
    config_seams_state::load_with_failure_backup();
    set_version(mod_loader::get_mod_version(MODID));
}

/// Upstream `BetterClouds.initializeClient()`.
#[allow(unreachable_code)]
pub fn initialize_client() {
    if !IS_CLIENT {
        panic!("Minecraft environment is not 'client' but the client initializer was called");
    }
    if is_initialized() {
        return;
    }
    set_initialized();
    dh_compat::initialize();
    voxy_compat::initialize();
    iris_compat::initialize();
    serene_seasons_compat::initialize();
    random_path::initialize();
    data_directory_migration::run_migration();
    if !IS_DEV {
        return;
    }
    logger().info("Initialized in dev mode, performance might vary");
}

/// Upstream `BetterClouds.initializeClientEvents()`.
pub fn initialize_client_events() {
    let mut hooks = event_hooks::instance();
    let hooks = hooks.as_mut().expect("EventHooks.instance is not set");
    hooks.on_world_join(Box::new(|_minecraft| {
        if renderdoc::is_available() {
            ChatUtil::debug_chat_message(Component::translatable_args(
                ChatUtil::debug_chat_message_key("renderdoc.load.ready"),
                &[renderdoc::get_api_version().to_string()],
            ));
        }
    }));
    for preset_loader in crate::preset::all_presets() {
        hooks.on_client_resources_reload(Box::new(move || preset_loader.clone()));
    }
    hooks
        .on_client_command_registration(Box::new(|dispatcher| Commands::register(dispatcher)));
}

/// Upstream `BetterClouds.isEnabled()` (ported in `better_clouds_static`
/// beside the statics it reads).
pub use crate::better_clouds_static::is_enabled;

/// Upstream `BetterClouds.getConfig()` (`@Deprecated`).
pub fn get_config() -> crate::config::Config {
    config_seams_state::instance()
}

/// Upstream `BetterClouds.getConfigHandler()` (`@Deprecated`).
pub fn get_config_handler() -> ConfigHandlerHandle {
    config_manager_handler()
}
