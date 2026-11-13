//! Upstream `compat/SereneSeasonsCompat.java` and
//! `compat/SereneSeasonsCompatImpl.java`: the abstract base with its default
//! behavior plus the Serene Seasons-bound implementation. The reflection API
//! record (`Api.load()`) resolves through the `season_api` seam module
//! (engine-integration stage); when no resolver is installed the API is
//! `None`, exactly upstream's `ClassNotFoundException` path, and every
//! cloudiness query falls back to 1.0.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::compat::mod_loaded::ModLoaded;
use crate::config_compat::SereneSeasonsConfig;
use crate::util::log_seam;

/// Upstream `net.minecraft.world.level.Level` handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelHandle(pub u64);

/// Upstream `sereneseasons.api.season.ISeasonState` handle.
#[derive(Clone, Copy, Debug)]
pub struct SeasonStateHandle(pub u64);

/// Upstream a `sereneseasons.api.season.Season$SubSeason` enum constant,
/// carried by name plus enum ordinal (what the reflection logic reads).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubSeasonHandle {
    pub name: String,
    pub ordinal: usize,
}

/// Upstream `Api(Method getSeasonState, Method getSubSeason, Method
/// getSeasonCycleTicks, Method getSubSeasonDuration, Method getDayDuration,
/// Object[] subSeasons)`: the reflected SeasonHelper surface.
pub struct SeasonHelperApi {
    /// Upstream `SeasonHelper.getSeasonState(Level)` (one parameter).
    pub get_season_state: fn(world: LevelHandle) -> Option<SeasonStateHandle>,
    /// Upstream `ISeasonState.getSubSeason()`.
    pub get_sub_season: fn(state: SeasonStateHandle) -> Option<SubSeasonHandle>,
    /// Upstream `ISeasonState.getSeasonCycleTicks()`.
    pub get_season_cycle_ticks: fn(state: SeasonStateHandle) -> i32,
    /// Upstream `ISeasonState.getSubSeasonDuration()`.
    pub get_sub_season_duration: fn(state: SeasonStateHandle) -> i32,
    /// Upstream `ISeasonState.getDayDuration()`; `None` mirrors upstream's
    /// `orElse(null)` lookup.
    pub get_day_duration: Option<fn(state: SeasonStateHandle) -> i32>,
    /// Upstream `Season$SubSeason.values()`.
    pub sub_seasons: Vec<SubSeasonHandle>,
}

/// Upstream `Map<String, Function<SereneSeasonsConfig, Float>>
/// SUB_SEASON_CLOUDINESS_LOOKUP`: the twelve sub-season entries plus the
/// `getOrDefault(key, config -> 1.0f)` default.
pub fn sub_season_cloudiness(key: &str, cfg: &SereneSeasonsConfig) -> f32 {
    match key {
        "early_spring" => cfg.early_spring_cloudiness,
        "mid_spring" => cfg.mid_spring_cloudiness,
        "late_spring" => cfg.late_spring_cloudiness,
        "early_summer" => cfg.early_summer_cloudiness,
        "mid_summer" => cfg.mid_summer_cloudiness,
        "late_summer" => cfg.late_summer_cloudiness,
        "early_autumn" => cfg.early_autumn_cloudiness,
        "mid_autumn" => cfg.mid_autumn_cloudiness,
        "late_autumn" => cfg.late_autumn_cloudiness,
        "early_winter" => cfg.early_winter_cloudiness,
        "mid_winter" => cfg.mid_winter_cloudiness,
        "late_winter" => cfg.late_winter_cloudiness,
        _ => 1.0,
    }
}

/// Upstream `net.minecraft.util.Mth.clampedLerp(float delta, float start,
/// float end)`.
fn clamped_lerp(delta: f32, start: f32, end: f32) -> f32 {
    if delta < 0.0 {
        return start;
    }
    if delta > 1.0 {
        return end;
    }
    start + delta * (end - start)
}

mod season_api {
    use std::sync::OnceLock;

    use super::SeasonHelperApi;

    /// Upstream `Api.load()`: the engine installs the resolver that performs
    /// the reflection; with none installed the load fails like upstream's
    /// `ClassNotFoundException` catch and returns `None`.
    static RESOLVER: OnceLock<fn() -> Option<SeasonHelperApi>> = OnceLock::new();
    static API: OnceLock<Option<SeasonHelperApi>> = OnceLock::new();

    /// Engine seam: register the SeasonHelper reflection resolver.
    pub fn register_resolver(f: fn() -> Option<SeasonHelperApi>) {
        let _ = RESOLVER.set(f);
    }

    pub fn api() -> &'static Option<SeasonHelperApi> {
        API.get_or_init(|| match RESOLVER.get() {
            Some(load) => load(),
            None => None,
        })
    }
}

enum SereneInstance {
    Base,
    Impl,
}

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static INSTANCE: Mutex<Option<SereneInstance>> = Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Upstream `public static void initialize()`.
pub fn initialize() {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }

    if !ModLoaded::SERENE_SEASONS {
        log_seam::named("betterclouds").info("SereneSeasons: not loaded");
        *INSTANCE.lock().unwrap() = Some(SereneInstance::Base);
        return;
    }

    log_seam::named("betterclouds").info("SereneSeasons: initializing compat");

    // Upstream: try { instance = new SereneSeasonsCompatImpl(); } catch
    // (Throwable e) { log "SereneSeasons version not compatible" }. The
    // constructor only loads the reflection API (a seam here) and cannot
    // throw, so the success path always installs.
    *INSTANCE.lock().unwrap() = Some(SereneInstance::Impl);
    ACTIVE.store(true, Ordering::SeqCst);
}

/// Upstream `public static boolean isActive()`.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

/// Upstream `public static SereneSeasonsCompat instance()` presence.
pub fn instance_installed() -> bool {
    INSTANCE.lock().unwrap().is_some()
}

/// Upstream `SereneSeasonsCompat.instance().getCloudinessFactor(Level)`.
pub fn get_cloudiness_factor(world: LevelHandle) -> f32 {
    match INSTANCE.lock().unwrap().as_ref() {
        Some(SereneInstance::Impl) => get_cloudiness_factor_impl(world),
        _ => 1.0, // upstream base getCloudinessFactor
    }
}

/// Upstream `private static String seasonName(Object season)`.
fn season_name(season: &SubSeasonHandle) -> String {
    season.name.clone()
}

/// Upstream `private Object getRelativeSeason(Object season, int d)`. The
/// `!(season instanceof Enum)` guard is structural here: handles are always
/// enum-shaped.
fn get_relative_season(season: &SubSeasonHandle, d: i32, api: &SeasonHelperApi) -> SubSeasonHandle {
    if d == 0 {
        return season.clone();
    }

    if api.sub_seasons.is_empty() {
        return season.clone();
    }

    let length = api.sub_seasons.len() as i32;
    let index = ((season.ordinal as i32 + d) % length + length) % length;
    api.sub_seasons[index as usize].clone()
}

/// Upstream `private float getSeasonCloudiness(Object season)`.
fn get_season_cloudiness(season: &SubSeasonHandle) -> f32 {
    let key = season_name(season).to_lowercase();
    let cfg = crate::config_seams_state::instance();
    sub_season_cloudiness(&key, &cfg.serene_seasons_config)
}

/// Upstream `private int getSubSeasonTicks(Object state)`; reflection
/// failures upstream return through the catch, here the seam fns are
/// infallible.
fn get_sub_season_ticks(state: SeasonStateHandle, api: &SeasonHelperApi) -> i32 {
    let time = (api.get_season_cycle_ticks)(state);
    let duration = (api.get_sub_season_duration)(state);
    if duration <= 0 {
        return 0;
    }
    time % duration
}

/// Upstream `SereneSeasonsCompatImpl.getCloudinessFactor(Level)`; the
/// `try/catch (InvocationTargetException | IllegalAccessException)` fallback
/// maps to the seam fns' infallible results.
fn get_cloudiness_factor_impl(world: LevelHandle) -> f32 {
    let Some(api) = season_api::api() else {
        return 1.0; // upstream: API == null
    };
    let Some(state) = (api.get_season_state)(world) else {
        return 1.0; // upstream: state == null
    };
    let Some(season) = (api.get_sub_season)(state) else {
        return 1.0; // upstream: season == null
    };

    let season_ticks = get_sub_season_ticks(state, api);
    let season_duration = (api.get_sub_season_duration)(state);
    if season_duration <= 0 {
        return get_season_cloudiness(&season);
    }
    let half: i32 = if season_ticks < season_duration / 2 { 0 } else { 1 };

    let mut day_duration: i32 = 24000;
    if api.get_day_duration.is_some() {
        day_duration = ((api.get_day_duration).unwrap())(state);
    }
    let cfg = crate::config_seams_state::instance();
    let mut transition_ticks =
        (cfg.serene_seasons_config.transition_days * day_duration as f32) as i32;
    transition_ticks = transition_ticks.min(season_duration);

    if transition_ticks <= 0 {
        return get_season_cloudiness(&season);
    }

    let start = get_season_cloudiness(&get_relative_season(&season, half - 1, api));
    let end = get_season_cloudiness(&get_relative_season(&season, half, api));

    let blend: f32 = if half == 0 {
        season_ticks as f32 / transition_ticks as f32 + 0.5
    } else {
        let blend = (season_duration - season_ticks) as f32 / transition_ticks as f32 + 0.5;
        1.0 - blend
    };

    clamped_lerp(blend, start, end)
}
