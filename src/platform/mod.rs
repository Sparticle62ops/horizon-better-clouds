//! Upstream `platform/`: the loader abstraction the mod entry points read
//! through (`ModLoader`, `ModVersion`) and the engine event hooks the
//! initializer registers on (`EventHooks`). The fabric/neoforge
//! `ModLoaderImpl` classes resolve at engine stage through `instantiate`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod event_hooks;
pub mod mod_loader;
pub mod mod_version;
