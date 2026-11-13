//! Exact 1:1 translation of config/Config.java (upstream
//! com.qendolin.betterclouds.config.Config).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use serde::{Deserialize, Serialize};

use crate::config_compat::{SereneSeasonsConfig, ShaderPresetConfig};
use crate::config_seams::{self, MinecraftSeam};
use crate::preset::NoisePresetConfig;
use crate::util::clamp;

/// Upstream `DEFAULT_PRESET_KEY`.
pub const DEFAULT_PRESET_KEY: &str = "default";

/// Upstream `enum TimeSource` (the YACL display-name seam is host-side).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeSource {
    #[serde(rename = "WORLD")]
    World,
    #[serde(rename = "PLAYTIME")]
    Playtime,
    #[serde(rename = "RENDERER")]
    Renderer,
}

/// Upstream `ResourceKey<DimensionType>`: carried as its identifier string,
/// exactly what upstream's RegistryKeySerializer writes out.
pub type DimensionKey = String;

/// Upstream class `Config`; every @SerialEntry field with its initializer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub presets: Vec<ShaderPresetConfig>,
    pub noise_presets: Vec<NoisePresetConfig>,
    pub serene_seasons_config: SereneSeasonsConfig,
    pub migration_version: u32, // = 0
    pub enabled: bool,          // = true
    pub random_placement: f32,  // = 1.0
    pub fuzziness: f32,         // = 1.0
    pub y_range: f32,           // = 64
    pub y_offset: f32,          // = 0
    pub bottom_sparsity: f32,   // = 0
    pub sparsity: f32,          // = 0
    pub spacing: f32,           // = 5.25
    pub size_xz: f32,           // = 16
    pub size_y: f32,            // = 8
    pub travel_speed: f32,      // = 0.03
    pub wind_effect_factor: f32,     // = 1.0
    pub wind_speed_factor: f32,      // = 0.8
    pub color_variation_factor: f32, // = 0.8
    pub celestial_body_halo: bool,   // = true
    pub sun_halo_size_multiplier: f32,  // = 1
    pub moon_halo_size_multiplier: f32, // = 1
    pub near_cloud_fade: bool,       // = false
    pub chunk_size: i32,             // = 64
    pub sampling_scale: f32,         // = 1
    pub scale_falloff_min: f32,      // = 0.25
    pub fog_range_factor: f32,       // = 1
    pub fog_density_factor: f32,     // = 1
    pub fog_end_factor: f32,         // = 1
    pub time_source: TimeSource,     // = WORLD
    pub use_persistent_buffers: bool, // = true
    pub use_frustum_culling: bool,   // = true
    pub use_sampler_caching: bool,   // = true
    pub iris_support: bool,          // = true
    pub cloud_override: bool,        // = true
    pub use_iris_fbo: bool,          // = true
    pub selected_preset: usize,      // = 0
    pub selected_noise_preset: usize, // = 0
    pub use_fallbacks: bool,         // = false
    pub enabled_dimensions: Vec<DimensionKey>, // = getDefaultDimensions()
    pub clouds_disabled_message_enabled: bool, // = true
}

impl Default for Config {
    /// Upstream no-arg constructor: all field initializers.
    fn default() -> Self {
        Config {
            presets: Vec::new(),
            noise_presets: Vec::new(),
            serene_seasons_config: SereneSeasonsConfig::default(),
            migration_version: 0,
            enabled: true,
            random_placement: 1.0,
            fuzziness: 1.0,
            y_range: 64.0,
            y_offset: 0.0,
            bottom_sparsity: 0.0,
            sparsity: 0.0,
            spacing: 5.25,
            size_xz: 16.0,
            size_y: 8.0,
            travel_speed: 0.03,
            wind_effect_factor: 1.0,
            wind_speed_factor: 0.8,
            color_variation_factor: 0.8,
            celestial_body_halo: true,
            sun_halo_size_multiplier: 1.0,
            moon_halo_size_multiplier: 1.0,
            near_cloud_fade: false,
            chunk_size: 64,
            sampling_scale: 1.0,
            scale_falloff_min: 0.25,
            fog_range_factor: 1.0,
            fog_density_factor: 1.0,
            fog_end_factor: 1.0,
            time_source: TimeSource::World,
            use_persistent_buffers: true,
            use_frustum_culling: true,
            use_sampler_caching: true,
            iris_support: true,
            cloud_override: true,
            use_iris_fbo: true,
            selected_preset: 0,
            selected_noise_preset: 0,
            use_fallbacks: false,
            enabled_dimensions: default_dimensions(),
            clouds_disabled_message_enabled: true,
        }
    }
}

/// Upstream copy constructor (`Configs.copy(this, other)`): deep copy.
impl Config {
    pub fn copied_from(&mut self, other: &Self) {
        *self = other.clone();
    }
}

/// Upstream `getDefaultDimensions()`: the built-in overworld key plus the two
/// compat dimension keys (which the compat seams resolve to their ids).
pub fn default_dimensions() -> Vec<DimensionKey> {
    vec![
        config_seams::BuiltinDimensionTypes::OVERWORLD.to_string(),
        config_seams::BigGlobeCompat::DIMENSION_KEY.to_string(),
        config_seams::MiddleEarthCompat::DIMENSION_KEY.to_string(),
    ]
}

impl Config {
    /// Upstream `loadDefaultPresets()`: waits (logs and returns) while any
    /// preset loader has no defaults loaded yet, then seeds both preset
    /// lists with the defaults, keeping editable entries, and sorts.
    pub fn load_default_presets(&mut self) {
        for loader in config_seams::PresetLoader::ALL_PRESETS {
            if loader.default_presets().is_empty() {
                config_seams::log().info(&format!(
                    "{} not loaded yet, waiting for next resource load",
                    loader.id()
                ));
                return;
            }
        }

        config_seams::log()
            .info("All preset resources loaded, initializing preset config");
        Self::load_default_preset(&config_seams::PresetLoader::SHADER, &mut self.presets);
        Self::load_default_noise_preset(&config_seams::PresetLoader::NOISE, &mut self.noise_presets);
        self.sort_shader_presets(false);
        self.sort_noise_presets(false);
    }

    /// Upstream generic `loadDefaultPreset(PresetLoader<T>, List<T>)`.
    fn load_default_preset_generic<C: AbstractPresetAccess + Default>(
        loader: &config_seams::PresetLoaderKind,
        presets: &mut Vec<C>,
    ) {
        let defaults = loader.default_presets_of::<C>();
        presets.retain(|i| i.base_editable());
        presets.extend(defaults);
        let mut seen = std::collections::HashSet::new();
        presets.retain(|i| match i.base_key() {
            Some(k) => seen.insert(k.clone()),
            None => true,
        });
    }

    pub fn load_default_preset(
        loader: &config_seams::PresetLoaderKind,
        presets: &mut Vec<ShaderPresetConfig>,
    ) {
        Self::load_default_preset_generic(loader, presets)
    }

    pub fn load_default_noise_preset(
        loader: &config_seams::PresetLoaderKind,
        presets: &mut Vec<NoisePresetConfig>,
    ) {
        Self::load_default_preset_generic(loader, presets)
    }

    /// Upstream `shaderPreset()`.
    pub fn shader_preset(&self) -> &ShaderPresetConfig {
        if self.presets.is_empty() {
            return config_seams::shader_default_or_empty();
        }
        // Clamp is only observable through the mutable accessor upstream;
        // the index math here mirrors `Mth.clamp(selectedPreset, 0, size-1)`.
        let idx = clamp(self.selected_preset as i64, 0, self.presets.len() as i64 - 1) as usize;
        &self.presets[idx]
    }

    /// Upstream `Config.shaderPreset()`: the Rust `&mut` twin of the same
    /// accessor (the GUI setters mutate through it). The empty-presets
    /// fallback seeds `EMPTY_PRESET` so the returned reference is live, the
    /// same shape as the immutable accessor's `shader_default_or_empty()`.
    pub fn shader_preset_mut(&mut self) -> &mut ShaderPresetConfig {
        if self.presets.is_empty() {
            self.presets.push(ShaderPresetConfig::EMPTY_PRESET.clone());
            self.selected_preset = 0;
        }
        let idx = clamp(self.selected_preset as i64, 0, self.presets.len() as i64 - 1) as usize;
        &mut self.presets[idx]
    }

    /// Upstream `sortShaderPresets()` / `sortShaderPresets(boolean)`.
    pub fn sort_shader_presets(&mut self, update_selected_index: bool) {
        let selected = self.shader_preset().clone();
        // Comparator: editable first, then the default key, then by title.
        self.presets.sort_by(|a, b| {
            a.base.editable
                .cmp(&b.base.editable)
                .then_with(|| {
                    (a.base.key.as_deref() == Some(DEFAULT_PRESET_KEY))
                        .cmp(&(b.base.key.as_deref() == Some(DEFAULT_PRESET_KEY)))
                })
                .then_with(|| a.base.title.cmp(&b.base.title))
        });
        if update_selected_index {
            if let Some(idx) = self.presets.iter().position(|p| *p == selected) {
                self.selected_preset = idx;
            }
        }
    }

    /// Upstream `noisePreset()`.
    pub fn noise_preset(&self) -> &NoisePresetConfig {
        if self.noise_presets.is_empty() {
            return config_seams::noise_default_or_empty();
        }
        let idx =
            clamp(self.selected_noise_preset as i64, 0, self.noise_presets.len() as i64 - 1) as usize;
        &self.noise_presets[idx]
    }

    /// The mutation path through the same upstream `noisePreset()` reference
    /// (the read side carries the empty-list default fallback; the write side
    /// has no static to hand out, so an empty list is the upstream index
    /// error).
    pub fn noise_preset_mut(&mut self) -> &mut NoisePresetConfig {
        assert!(
            !self.noise_presets.is_empty(),
            "noisePresets is empty"
        );
        let idx =
            clamp(self.selected_noise_preset as i64, 0, self.noise_presets.len() as i64 - 1) as usize;
        &mut self.noise_presets[idx]
    }

    /// Upstream `sortNoisePresets()` / `sortNoisePresets(boolean)`. Upstream
    /// inverts the default-key comparison here (thenComparing(preset ->
    /// !DEFAULT_PRESET_KEY.equals(preset.key))), carried as-is.
    pub fn sort_noise_presets(&mut self, update_selected_index: bool) {
        let selected = self.noise_preset().clone();
        self.noise_presets.sort_by(|a, b| {
            a.base.editable
                .cmp(&b.base.editable)
                .then_with(|| {
                    (a.base.key.as_deref() != Some(DEFAULT_PRESET_KEY))
                        .cmp(&(b.base.key.as_deref() != Some(DEFAULT_PRESET_KEY)))
                })
                .then_with(|| a.base.title.cmp(&b.base.title))
        });
        if update_selected_index {
            if let Some(idx) = self.noise_presets.iter().position(|p| *p == selected) {
                self.selected_noise_preset = idx;
            }
        }
    }

    /// Upstream `getCloudTicks(Minecraft, long)`: the world/level reads are
    /// the host seam; level == null falls back to clientTicks.
    pub fn get_cloud_ticks(&self, client: &MinecraftSeam, client_ticks: u64) -> u64 {
        let level = match client.level() {
            Some(l) => l,
            None => return client_ticks,
        };
        match self.time_source {
            TimeSource::World => level.default_clock_time(),
            TimeSource::Playtime => level.game_time(),
            TimeSource::Renderer => client_ticks,
        }
    }

    /// Upstream `blockDistance()`: options.cloudRange() * 16.
    pub fn block_distance(&self) -> i32 {
        config_seams::cloud_range() * 16
    }

}

// Upstream equals/hashCode delegate to Configs; in Rust the derives on the
// same field set are that walk.

/// Upstream `AbstractPresetConfig` access used by the generic preset loader.
pub trait AbstractPresetAccess {
    fn base_key(&self) -> &Option<String>;
    fn base_editable(&self) -> bool;
}

impl AbstractPresetAccess for ShaderPresetConfig {
    fn base_key(&self) -> &Option<String> {
        &self.base.key
    }
    fn base_editable(&self) -> bool {
        self.base.editable
    }
}

impl AbstractPresetAccess for NoisePresetConfig {
    fn base_key(&self) -> &Option<String> {
        &self.base.key
    }
    fn base_editable(&self) -> bool {
        self.base.editable
    }
}

/// Upstream `config/Migrations.java`: the ordered config-migration chain,
/// keyed by `Config.migrationVersion`. The `try/catch -> RuntimeException`
/// wrapper is an engine-integration concern (the fns here are infallible).
pub mod migrations {
    use super::Config;
    use crate::config_seams;

    type Migration = fn(&mut Config);

    /// Upstream `if (!config.enabledDimensions.contains(BigGlobeCompat.DIMENSION_KEY))
    /// config.enabledDimensions.add(BigGlobeCompat.DIMENSION_KEY);`
    fn migration_big_globe(config: &mut Config) {
        let key = config_seams::BigGlobeCompat::DIMENSION_KEY.to_string();
        if !config.enabled_dimensions.contains(&key) {
            config.enabled_dimensions.push(key);
        }
    }

    fn migration_middle_earth(config: &mut Config) {
        let key = config_seams::MiddleEarthCompat::DIMENSION_KEY.to_string();
        if !config.enabled_dimensions.contains(&key) {
            config.enabled_dimensions.push(key);
        }
    }

    /// Upstream no-op: used to migrate old color names to new color names
    /// (commit 839a162a562afd6af503a682a9ff253d1eec4f60 for earlier code).
    fn migration_color_names(_config: &mut Config) {}

    /// Upstream no-op: goodbye opengl renderer.
    fn migration_goodbye_opengl(_config: &mut Config) {}

    /// Upstream: units are different from before
    /// `config.shaderPreset().worldCurvatureSize = 0;`
    fn migration_world_curvature(config: &mut Config) {
        if config.presets.is_empty() {
            // Upstream mutates the shared EMPTY preset instance here; the
            // port records the write in the seam. Presets are normally
            // already loaded by the time migrations run, so the branch is
            // transient.
            config_seams::set_empty_shader_preset_world_curvature(0);
            return;
        }
        let idx = (config.selected_preset as i64).clamp(0, config.presets.len() as i64 - 1) as usize;
        config.presets[idx].world_curvature_size = 0;
    }

    const MIGRATIONS: [Migration; 5] = [
        migration_big_globe,
        migration_middle_earth,
        migration_color_names,
        migration_goodbye_opengl,
        migration_world_curvature,
    ];

    /// Upstream `public static void migrate(Config config)`.
    pub fn migrate(config: &mut Config) {
        while (config.migration_version as usize) < MIGRATIONS.len() {
            let version = config.migration_version;
            config.migration_version += 1; // MIGRATIONS.get(config.migrationVersion++)
            MIGRATIONS[version as usize](config);
        }
    }
}
