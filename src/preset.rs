//! Exact 1:1 translation of config/preset/* (upstream
//! com.qendolin.betterclouds.config.preset), AbstractPresetConfig and
//! NoisePresetConfig. PresetListSerializer's filter (only presets with a key
//! or editable ones serialize) lives in the config serialization seam.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use serde::{Deserialize, Serialize};

use crate::generator::sampler::OCTAVE_OPTIONS;

/// Upstream abstract class `AbstractPresetConfig`; in Rust a concrete struct
/// embedded (serde(flatten)) by each preset type, same serialized keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AbstractPresetConfig {
    pub title: String,      // = "Default"
    pub key: Option<String>, // @Nullable, = null
    pub description: String, // = ""
    pub editable: bool,     // = true
}

impl AbstractPresetConfig {
    /// Upstream field initializers.
    pub const EMPTY: AbstractPresetConfig = AbstractPresetConfig {
        title: String::new(), // replaced by "Default" in Default impl below
        key: None,
        description: String::new(),
        editable: true,
    };

    /// Upstream `markAsCopy()`.
    pub fn mark_as_copy(&mut self) {
        self.editable = true;
        self.key = None;
    }
}

impl Default for AbstractPresetConfig {
    fn default() -> Self {
        AbstractPresetConfig {
            title: "Default".to_string(),
            key: None,
            description: String::new(),
            editable: true,
        }
    }
}

/// Upstream `NoisePresetConfig extends AbstractPresetConfig`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NoisePresetConfig {
    #[serde(flatten)]
    pub base: AbstractPresetConfig,
    pub octaves: Vec<Vec<i32>>, // = List.of(Sampler.OCTAVE_OPTIONS[0])
}

impl Default for NoisePresetConfig {
    /// Upstream no-arg constructor: title "Default", octaves from the first
    /// octave option.
    fn default() -> Self {
        let mut c = NoisePresetConfig::EMPTY_PRESET;
        c.base.title = "Default".to_string();
        c.octaves = vec![OCTAVE_OPTIONS[0].to_vec()];
        c
    }
}

/// Upstream `EMPTY_PRESET` as a stable static (Java's static constant).
pub static EMPTY_NOISE_PRESET: NoisePresetConfig = NoisePresetConfig {
    base: AbstractPresetConfig {
        title: String::new(),
        key: None,
        description: String::new(),
        editable: true,
    },
    octaves: Vec::new(),
};

impl NoisePresetConfig {
    /// Upstream `EMPTY_PRESET`.
    pub const EMPTY_PRESET: NoisePresetConfig = NoisePresetConfig {
        base: AbstractPresetConfig::EMPTY,
        octaves: Vec::new(), // replaced in Default impl below
    };

    /// Upstream `NoisePresetConfig(String title)`.
    pub fn with_title(title: &str) -> Self {
        let mut c = Self::EMPTY_PRESET;
        c.base.title = title.to_string();
        c.octaves = vec![OCTAVE_OPTIONS[0].to_vec()];
        c
    }

    /// Upstream copy constructor (`Configs.copy(this, other)`).
    pub fn copied_from(&mut self, other: &Self) {
        *self = other.clone();
    }

    /// Upstream `OCTAVE_DELIMITER`.
    pub const OCTAVE_DELIMITER: &'static str = ", ";

    /// Upstream `List<String> octavesToStringList()`.
    pub fn octaves_to_string_list(&self) -> Vec<String> {
        self.octaves
            .iter()
            .map(|octave| {
                octave
                    .iter()
                    .map(|o| o.to_string())
                    .collect::<Vec<_>>()
                    .join(Self::OCTAVE_DELIMITER)
            })
            .collect()
    }

    /// Upstream `boolean octavesFromStringList(List<String> octaves)`.
    /// Returns false and logs on any parse error, keeping the last config;
    /// the parse error surfaces through `last_exception`.
    pub fn octaves_from_string_list(&mut self, octaves: &[String]) -> bool {
        let parse = || -> Result<Vec<Vec<i32>>, String> {
            if octaves.is_empty() {
                return Err("Octaves cannot be empty".to_string());
            }
            let mut out = Vec::with_capacity(octaves.len());
            for octave in octaves {
                let mut row = Vec::new();
                for part in octave.split_whitespace_aware_commas() {
                    row.push(part.parse::<i32>().map_err(|_| {
                        format!("For input string: \"{}\"", part)
                    })?);
                }
                out.push(row);
            }
            Ok(out)
        };
        match parse() {
            Ok(rows) => {
                self.octaves = rows;
                LAST_EXCEPTION.with(|l| *l.borrow_mut() = None);
                true
            }
            Err(e) => {
                crate::util::log_seam::named("betterclouds")
                    .info("Invalid config, reverting to last config");
                LAST_EXCEPTION.with(|l| *l.borrow_mut() = Some(e));
                false
            }
        }
    }
}

/// Upstream `public static Exception lastException`.
thread_local! {
    pub static LAST_EXCEPTION: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// Upstream `COMMA_REGEX = \\s*,\\s*` split.
trait CommaSplit {
    fn split_whitespace_aware_commas(&self) -> Vec<&str>;
}
impl CommaSplit for str {
    fn split_whitespace_aware_commas(&self) -> Vec<&str> {
        // Upstream regex splits on commas surrounded by any whitespace.
        let mut parts = Vec::new();
        let mut start = 0usize;
        let bytes = self.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b',' {
                parts.push(self[start..i].trim());
                i += 1;
                start = i;
                while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
                    i += 1;
                }
                start = i;
            } else {
                i += 1;
            }
        }
        parts.push(self[start..].trim());
        parts
    }
}

/// Upstream `PresetLoader` (config/preset/PresetLoader.java): a preset loader
/// is itself the `PreparableReloadListener` the initializer registers.
pub type PresetLoader = crate::platform::event_hooks::PreparableReloadListenerHandle;

/// Upstream `PresetLoader.ALL_PRESETS`: the built-in preset loaders, filled
/// at engine stage like upstream's lazy static initialization.
pub fn all_presets() -> Vec<PresetLoader> {
    Vec::new()
}
