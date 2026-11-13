//! Exact 1:1 translation of config/compat/* (upstream com.qendolin.betterclouds.config.compat).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use serde::{Deserialize, Serialize};

use crate::preset::AbstractPresetConfig;

/// Upstream `ShaderPresetConfig extends AbstractPresetConfig`. The base
/// fields ride along as `base` (upstream: inherited fields, same JSON keys).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaderPresetConfig {
    #[serde(flatten)]
    pub base: AbstractPresetConfig,
    /// Upstream @SerialEntry fields, same initializers.
    pub upscale_resolution_factor: f32, // = 1
    pub gamma: f32,                     // = 1
    pub sun_path_angle: f32,            // = 0
    pub sunrise_start_time: i32,        // = -785
    pub sunrise_end_time: i32,          // = 1163
    pub sunset_start_time: i32,         // = 10837
    pub sunset_end_time: i32,           // = 12785
    pub day_brightness: f32,            // = 1
    pub night_brightness: f32,          // = 1
    pub saturation: f32,                // = 1
    pub opacity: f32,                   // = 0.2
    pub opacity_factor: f32,            // = 1
    pub opacity_exponent: f32,          // = 1.5
    pub top_color_red: f32,             // = 1
    pub top_color_green: f32,           // = 1
    pub top_color_blue: f32,            // = 1
    pub bottom_color_red: f32,          // = 0.75
    pub bottom_color_green: f32,        // = 0.75
    pub bottom_color_blue: f32,         // = 0.75
    pub color_transition_end: f32,      // = 0.5
    pub world_curvature_size: i32,      // = 0
}

impl ShaderPresetConfig {
    /// Upstream `EMPTY_PRESET`.
    pub const EMPTY_PRESET: ShaderPresetConfig = ShaderPresetConfig {
        base: AbstractPresetConfig::EMPTY,
        upscale_resolution_factor: 1.0,
        gamma: 1.0,
        sun_path_angle: 0.0,
        sunrise_start_time: -785,
        sunrise_end_time: 1163,
        sunset_start_time: 10837,
        sunset_end_time: 12785,
        day_brightness: 1.0,
        night_brightness: 1.0,
        saturation: 1.0,
        opacity: 0.2,
        opacity_factor: 1.0,
        opacity_exponent: 1.5,
        top_color_red: 1.0,
        top_color_green: 1.0,
        top_color_blue: 1.0,
        bottom_color_red: 0.75,
        bottom_color_green: 0.75,
        bottom_color_blue: 0.75,
        color_transition_end: 0.5,
        world_curvature_size: 0,
    };

    /// Upstream `ShaderPresetConfig(String title)`.
    pub fn with_title(title: &str) -> Self {
        let mut c = Self::EMPTY_PRESET;
        c.base.title = title.to_string();
        c
    }

    /// Upstream copy constructor (`Configs.copy(this, other)`): full deep copy.
    pub fn copied_from(&mut self, other: &Self) {
        *self = other.clone();
    }

    /// Upstream `float gamma()`: positive values pass through, negative map
    /// to `-1/gamma` (a safe division since gamma != 0 is implied by the sign).
    pub fn gamma_value(&self) -> f32 {
        if self.gamma > 0.0 {
            self.gamma
        } else {
            -1.0 / self.gamma
        }
    }
}

impl Default for ShaderPresetConfig {
    /// Upstream no-arg constructor (this("") then all field initializers).
    fn default() -> Self {
        let mut c = ShaderPresetConfig::EMPTY_PRESET;
        c.base.title = String::new();
        c
    }
}

/// Upstream `EMPTY_PRESET` as a stable static (Java's static constant).
pub static EMPTY_SHADER_PRESET: ShaderPresetConfig = ShaderPresetConfig::EMPTY_PRESET;

/// Upstream `SereneSeasonsConfig`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SereneSeasonsConfig {
    pub transition_days: f32,             // = 2
    pub early_spring_cloudiness: f32,     // = 1.2
    pub mid_spring_cloudiness: f32,       // = 1.0
    pub late_spring_cloudiness: f32,      // = 0.9
    pub early_summer_cloudiness: f32,     // = 0.8
    pub mid_summer_cloudiness: f32,       // = 0.7
    pub late_summer_cloudiness: f32,      // = 0.8
    pub early_autumn_cloudiness: f32,     // = 0.9
    pub mid_autumn_cloudiness: f32,       // = 1.0
    pub late_autumn_cloudiness: f32,      // = 1.2
    pub early_winter_cloudiness: f32,     // = 1.3
    pub mid_winter_cloudiness: f32,       // = 1.4
    pub late_winter_cloudiness: f32,      // = 1.3
}

impl SereneSeasonsConfig {
    /// Upstream copy constructor: field-for-field copy.
    pub fn copied_from(&mut self, other: &Self) {
        *self = other.clone();
    }
}
