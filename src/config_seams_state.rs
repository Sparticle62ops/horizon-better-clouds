//! Injectable seam state for the config module (upstream reads the live
//! client; tests and the Horizon host inject these values).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cell::Cell;

thread_local! {
    static CLOUD_RANGE: Cell<i32> = const { Cell::new(12) };
}

pub fn cloud_range() -> i32 {
    CLOUD_RANGE.with(|c| c.get())
}

pub fn set_cloud_range(v: i32) {
    CLOUD_RANGE.with(|c| c.set(v));
}

// --- Upstream `ConfigManager.instance()`: the live config snapshot. The
// --- engine-integration stage wires the real instance; until then the
// --- default config is served and tests can inject one.
thread_local! {
    static LIVE_CONFIG: std::cell::RefCell<Option<crate::config::Config>> =
        const { std::cell::RefCell::new(None) };
}

pub fn set_live_config(config: crate::config::Config) {
    LIVE_CONFIG.with(|c| *c.borrow_mut() = Some(config));
}

pub fn instance() -> crate::config::Config {
    LIVE_CONFIG.with(|c| c.borrow().clone()).unwrap_or_default()
}

/// Upstream mutating through `ConfigManager.instance()` (the live singleton;
/// the engine-integration stage wires the real instance, so mutations outside
/// a loaded snapshot are dropped like the commands running pre-init).
pub fn instance_mut(f: impl FnOnce(&mut crate::config::Config)) {
    LIVE_CONFIG.with(|c| {
        if let Some(config) = c.borrow_mut().as_mut() {
            f(config);
        }
    });
}

/// Upstream `ConfigManager.isInitialized()`: whether the live config
/// snapshot has been loaded.
pub fn is_initialized() -> bool {
    LIVE_CONFIG.with(|c| c.borrow().is_some())
}

/// Upstream `((SimpleOptionAccessor) (Object) options.get().cloudRange())
/// .getInitialValue()`: the cloud render distance option's initial value
/// (vanilla default 12 chunks; the engine injects the real value).
pub fn cloud_range_initial() -> i32 {
    12
}

/// Upstream `ConfigManager.initialize()`: the engine stage resolves the
/// config-directory load path; the live config starts from the default
/// constructor and the initialized flag comes up with it.
pub fn initialize() {
    if !is_initialized() {
        set_live_config(crate::config::Config::default());
    }
}

/// Upstream `ConfigManager.loadWithFailureBackup()`: the engine stage wires
/// the serialized load and its failure-backup rewrite; the port keeps the
/// live default until then.
pub fn load_with_failure_backup() {}
