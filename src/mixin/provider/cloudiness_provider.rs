//! Upstream `mixin/provider/CloudinessProvider.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::compat::mod_loaded::ModLoaded;
use crate::minecraft_seam::ClientLevel;
use crate::util;

/// Upstream `CloudinessProvider.getCloudiness(ClientLevel world, float tickDelta)`.
pub fn get_cloudiness(world: Option<&ClientLevel>, tick_delta: f32) -> f32 {
    let Some(world) = world else {
        return 1.0;
    };
    let weather = 0.6f32
        .mul_add(get_true_rain_gradient(world, tick_delta), 0.0)
        .max(get_true_thunder_gradient(world, tick_delta));
    let mut cloudiness = weather * 0.3 + 0.5;
    // Upstream: cloudiness *= SereneSeasonsCompat.instance().getCloudinessFactor(world);
    cloudiness *= crate::compat::serene_seasons_compat::get_cloudiness_factor(
        crate::compat::serene_seasons_compat::LevelHandle(world.0),
    );
    util::clamp_f32(cloudiness, 0.0, 1.0)
}

/// Upstream `getTrueRainGradient(ClientLevel world, float tickDelta)`.
fn get_true_rain_gradient(world: &ClientLevel, tick_delta: f32) -> f32 {
    if ModLoaded::HEAD_IN_THE_CLOUDS {
        // Upstream: ((WorldDuck) world).betterclouds$getOriginalRainGradient(tickDelta)
        return world.get_original_rain_gradient(tick_delta);
    }
    world.get_rain_level(tick_delta)
}

/// Upstream `getTrueThunderGradient(ClientLevel world, float tickDelta)`.
fn get_true_thunder_gradient(world: &ClientLevel, tick_delta: f32) -> f32 {
    if ModLoaded::HEAD_IN_THE_CLOUDS {
        // Upstream: ((WorldDuck) world).betterclouds$getOriginalThunderGradient(tickDelta)
        return world.get_original_thunder_gradient(tick_delta);
    }
    world.get_thunder_level(tick_delta)
}
