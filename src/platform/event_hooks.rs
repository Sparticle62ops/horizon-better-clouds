//! Upstream `platform/EventHooks.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::commands_seams::CommandDispatcherHandle;
use crate::minecraft_seam::Minecraft;

/// Upstream `net.minecraft.server.packs.resources.PreparableReloadListener`
/// surface, resolved at engine stage.
#[derive(Clone)]
pub struct PreparableReloadListenerHandle {
    /// The id the engine stage assigns when it installs the listener.
    pub id: u64,
}

/// Upstream `EventHooks`' abstract methods: one per engine event the mod
/// subscribes to. The platform side installs the impl into [`instance`]
/// at engine stage.
pub trait EventHooksImpl: Send {
    fn on_client_started(&mut self, callback: Box<dyn FnMut(&mut Minecraft) + Send>);
    fn on_world_join(&mut self, callback: Box<dyn FnMut(&mut Minecraft) + Send>);
    fn on_client_resources_reload(
        &mut self,
        supplier: Box<dyn FnMut() -> PreparableReloadListenerHandle + Send>,
    );
    fn on_client_tick(&mut self, callback: Box<dyn FnMut(&mut Minecraft) + Send>);
    fn on_client_command_registration(
        &mut self,
        callback: Box<dyn FnMut(&mut CommandDispatcherHandle) + Send>,
    );
}

/// Upstream `EventHooks.instance`.
static INSTANCE: OnceLock<Mutex<Option<Box<dyn EventHooksImpl>>>> = OnceLock::new();

fn instance_cell() -> &'static Mutex<Option<Box<dyn EventHooksImpl>>> {
    INSTANCE.get_or_init(|| Mutex::new(None))
}

/// Reads `EventHooks.instance` (the platform side sets it before the
/// initializer runs; engine stage).
pub fn instance() -> MutexGuard<'static, Option<Box<dyn EventHooksImpl>>> {
    instance_cell().lock().unwrap()
}
