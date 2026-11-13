//! Upstream package com.qendolin.betterclouds.gui: the config-screen widget
//! layer. Files port 1:1; the YACL/Minecraft widget APIs resolve through
//! `yacl_seam` (engine-integration stage). Still to port: ConfigScreen,
//! CustomButtonOption, YACLOptionBuilder, YACL36OptionBuilderImpl,
//! SelectDropdownController.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

pub mod custom_action_controller;
pub mod custom_button_option;
pub mod select_dropdown_controller;
pub mod yacl36_option_builder_impl;
pub mod config_gui;
pub mod yacl_option_builder;
pub mod custom_integer_field_controller;
pub mod custom_scrollable_navigation_bar;
pub mod config_screen;
pub mod option_group_builder_wrapper;
pub mod yacl_seam;
