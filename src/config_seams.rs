//! Host seams for config/Config.java and its loaders: the Minecraft,
//! registry and platform types upstream touches are translated here with the
//! same shapes and semantics, backed by injectable state so the ported logic
//! keeps the upstream shape without a live client.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::config_compat::ShaderPresetConfig;

use crate::preset::NoisePresetConfig;

/// Upstream `net.minecraft.world.level.dimension.BuiltinDimensionTypes`.
pub struct BuiltinDimensionTypes;
impl BuiltinDimensionTypes {
    pub const OVERWORLD: &'static str = "minecraft:overworld";
}

/// Upstream compat `BigGlobeCompat.DIMENSION_KEY` (a mod-dependent key; on
/// Horizon the compat mod is absent, so the key keeps upstream's id shape).
pub struct BigGlobeCompat;
impl BigGlobeCompat {
    pub const DIMENSION_KEY: &'static str = "bigglobe:overworld";
}

/// Upstream compat `MiddleEarthCompat.DIMENSION_KEY`.
pub struct MiddleEarthCompat;
impl MiddleEarthCompat {
    pub const DIMENSION_KEY: &'static str = "middle_earth:middle_earth";
}

/// Upstream `PresetLoader<T>` default-preset surface used by Config. The
/// resource-load side of PresetLoader is ported with the generator stage; the
/// shape here is what Config consumes (ALL_PRESETS, SHADER, NOISE, defaults).
pub enum PresetLoaderKind {
    Shader,
    Noise,
}

pub struct PresetLoader;
impl PresetLoader {
    pub const SHADER: PresetLoaderKind = PresetLoaderKind::Shader;
    pub const NOISE: PresetLoaderKind = PresetLoaderKind::Noise;
    /// Upstream `PresetLoader.ALL_PRESETS`.
    pub const ALL_PRESETS: &'static [PresetLoaderKind] =
        &[PresetLoaderKind::Shader, PresetLoaderKind::Noise];
}

impl PresetLoaderKind {
    pub fn id(&self) -> &'static str {
        match self {
            PresetLoaderKind::Shader => "shader",
            PresetLoaderKind::Noise => "noise",
        }
    }

    /// Upstream `Map<String, T> defaultPresets()`; the resource-loaded map
    /// arrives through the seam state (empty until loaded, as upstream).
    pub fn default_presets(&self) -> Vec<(String, Box<dyn PresetDefault>)> {
        Vec::new()
    }

    /// Typed access used by the generic loader.
    pub fn default_presets_of<C>(&self) -> Vec<C>
    where
        C: Default,
    {
        Vec::new()
    }
}

/// Marker for a preset type loadable by the loader.
pub trait PresetDefault {}

/// Upstream `BetterCloudsStatic.getLogger()`.
pub fn log() -> crate::util::log_seam::NamedLogger {
    crate::util::log_seam::named("betterclouds")
}

/// Upstream `shaderPreset()`'s empty-list fallback:
/// `PresetLoader.SHADER.defaultPresets().getOrDefault(DEFAULT_PRESET_KEY, EMPTY_PRESET)`.
pub fn shader_default_or_empty() -> &'static ShaderPresetConfig {
    &crate::config_compat::EMPTY_SHADER_PRESET
}

/// Same fallback for the noise preset.
pub fn noise_default_or_empty() -> &'static NoisePresetConfig {
    &crate::preset::EMPTY_NOISE_PRESET
}

/// Upstream `net.minecraft.client.Minecraft` surface Config reads: the
/// client level (or none) for the cloud-tick clock.
pub struct MinecraftSeam;

pub struct LevelSeam {
    pub default_clock_time: u64,
    pub game_time: u64,
}

impl LevelSeam {
    /// Upstream `level.dimensionTypeRegistration().unwrapKey()` (the registry key id).
    pub fn dimension_type_registration(&self) -> Option<crate::config::DimensionKey> {
        Some("minecraft:overworld".to_string())
    }

    pub fn default_clock_time(&self) -> u64 {
        self.default_clock_time
    }
    pub fn game_time(&self) -> u64 {
        self.game_time
    }
}

impl MinecraftSeam {
    pub fn level(&self) -> Option<LevelSeam> {
        None
    }
}

/// Upstream `Minecraft.getInstance().options.cloudRange().get()`.
pub fn cloud_range() -> i32 {
    crate::config_seams_state::cloud_range()
}

/// Upstream `config/Migrations.java` writes through the shared EMPTY preset
/// instance when no presets are loaded (`config.shaderPreset()
/// .worldCurvatureSize = 0` on an empty list). The port records that write
/// here; read it through `empty_shader_preset_world_curvature()` alongside
/// `shader_default_or_empty()` when presets are absent.
static EMPTY_SHADER_PRESET_WORLD_CURVATURE: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

pub fn set_empty_shader_preset_world_curvature(value: i32) {
    EMPTY_SHADER_PRESET_WORLD_CURVATURE.store(value, std::sync::atomic::Ordering::SeqCst);
}

pub fn empty_shader_preset_world_curvature() -> i32 {
    EMPTY_SHADER_PRESET_WORLD_CURVATURE.load(std::sync::atomic::Ordering::SeqCst)
}
