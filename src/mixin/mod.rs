//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream package com.qendolin.betterclouds.mixin: the mixin plugins, the
//! required/optional/runtime mixin classes, the ducks and the provider impls.
//! Each upstream mixin class ports 1:1 as a module of callback functions the
//! Horizon carrier wires into the injection points (the carrier splice +
//! horizon-mixin.toml carry the @Mixin/@Inject/@WrapMethod wiring itself).
//!

pub mod duck;
pub mod optional;
pub mod plugin;
pub mod provider;
pub mod required;
pub mod runtime;
