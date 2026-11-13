//! Upstream `platform/ModLoader.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::path::PathBuf;
use std::sync::OnceLock;

use super::mod_version::ModVersion;

/// Upstream `ModLoader.Backend`.
pub trait ModLoaderBackend: Send + Sync {
    fn get_config_dir(&self) -> PathBuf;
    fn get_game_dir(&self) -> PathBuf;
    fn is_mod_loaded(&self, mod_id: &str) -> bool;
    fn is_development_environment(&self) -> bool;
    fn is_client_environment(&self) -> bool;
    fn get_mod_version(&self, mod_id: &str) -> ModVersion;
}

/// Upstream `instantiate(className)`'s reflective lookups. The platform side
/// answers here for `com.qendolin.betterclouds.platform.fabric.ModLoaderImpl`
/// and `com.qendolin.betterclouds.platform.neoforge.ModLoaderImpl` at engine
/// stage.
pub fn instantiate(_class_name: &str) -> Option<Box<dyn ModLoaderBackend>> {
    None
}

/// Upstream `ModLoader.loadBackend()`: fabric first, then neoforge, else the
/// upstream `IllegalStateException`.
pub fn load_backend() -> Box<dyn ModLoaderBackend> {
    instantiate("com.qendolin.betterclouds.platform.fabric.ModLoaderImpl")
        .or_else(|| instantiate("com.qendolin.betterclouds.platform.neoforge.ModLoaderImpl"))
        .expect("No platform ModLoader implementation found")
}

/// Upstream `ModLoader.BACKEND` (`private static final`, class-load eager
/// there; the port resolves it on first access).
static BACKEND: OnceLock<Box<dyn ModLoaderBackend>> = OnceLock::new();

fn backend() -> &'static dyn ModLoaderBackend {
    BACKEND.get_or_init(load_backend).as_ref()
}

/// Upstream `ModLoader.getConfigDir()`.
pub fn get_config_dir() -> PathBuf {
    backend().get_config_dir()
}

/// Upstream `ModLoader.getGameDir()`.
pub fn get_game_dir() -> PathBuf {
    backend().get_game_dir()
}

/// Upstream `ModLoader.isModLoaded(modId)`.
pub fn is_mod_loaded(mod_id: &str) -> bool {
    backend().is_mod_loaded(mod_id)
}

/// Upstream `ModLoader.isDevelopmentEnvironment()`.
pub fn is_development_environment() -> bool {
    backend().is_development_environment()
}

/// Upstream `ModLoader.isClientEnvironment()`.
pub fn is_client_environment() -> bool {
    backend().is_client_environment()
}

/// Upstream `ModLoader.getModVersion(modId)`.
pub fn get_mod_version(mod_id: &str) -> ModVersion {
    backend().get_mod_version(mod_id)
}
