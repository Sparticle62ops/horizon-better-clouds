//! Exact 1:1 Rust translation of Better Clouds
//! (Qendolin/better-clouds, MPL-2.0).
//!
//! Upstream package com.qendolin.betterclouds, @d6c33c0 (fix(b3d): make sure
//! render pass is not closed). Translation by sparticle. Carries the upstream
//! MPL-2.0 license and credit.
//!
//! Module map (upstream -> here):
//!   config/Config.java            -> config
//!   config/Configs.java           -> configs
//!   config/ConfigManager.java     -> config_manager
//!   config/Migrations.java        -> migrations
//!   config/compat/*               -> config_compat
//!   config/preset/*               -> preset
//!   generator/*                   -> generator
//!   rendering/*                   -> rendering
//!   platform/*                    -> platform
//!   util/*                        -> util
//!   mixin/*                       -> mixins
//!   compat/* (YACL/Iris/Sodium/DH/…) -> compat
//! Host seams for Minecraft / platform types live in the *_seams modules. Upstream
//! is a multiloader source tree (common / fabric / neoforge); this port
//! carries the common + fabric paths, which is the branch Horizon's 26.3 tree
//! corresponds to.
//!
//! Upstream's reflection-based config machinery (Configs.copy/equal/hashCode
//! over @SerialEntry fields) maps to Rust derives over the same field sets:
//! copy is Clone, equal is PartialEq, hashCode is Hash, with the same
//! recursive/list semantics upstream's SerialField walk implements.

pub mod config;
pub mod configs;
pub mod config_compat;
pub mod config_seams;
pub mod config_seams_state;
pub mod commands_seams;
pub mod generator;
pub mod generator_seams;
pub mod preset;
pub mod seams_matrix;
pub mod util;

/// Upstream mod id.
pub const MOD_ID: &str = "betterclouds";
pub mod better_clouds;
pub mod better_clouds_static;
pub mod compat;
pub mod rendering;
pub mod mixin;
pub mod gui;
pub mod renderdoc;
pub mod minecraft_seam;
pub mod platform;

use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
