//! Upstream `gui/CustomScrollableNavigationBar.java`. The base-class widget
//! state (the `ScrollableNavigationBar` super) lands with the YACL engine
//! port; the duck call and the theme check are the ported behavior.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::yacl_seam::{MinecraftClient, ScreenRef, TabHandle, TabManagerHandle};
use crate::mixin::duck::TabNavigationWidgetExtensionDuck;

pub struct CustomScrollableNavigationBar {
    /// Upstream `public final int width`.
    pub width: i32,
    /// Upstream the super's `renderBackground` flag (set through the duck).
    render_background: bool,
}

impl TabNavigationWidgetExtensionDuck for CustomScrollableNavigationBar {
    fn betterclouds_set_render_background(&mut self, render_background: bool) {
        self.render_background = render_background;
    }
}

impl CustomScrollableNavigationBar {
    /// Upstream constructor: `super(width, tabManager, tabs)` (base state,
    /// engine port), then
    /// `((TabNavigationWidgetExtensionDuck) this).betterclouds$setRenderBackground(false)`.
    pub fn new(width: i32, _tab_manager: TabManagerHandle, _tabs: Vec<TabHandle>) -> Self {
        let mut nav = Self {
            width,
            render_background: true,
        };
        nav.betterclouds_set_render_background(false);
        nav
    }

    /// Upstream static `betterclouds$useTranslucentTheme(Minecraft client)`.
    pub fn use_translucent_theme(client: &MinecraftClient) -> bool {
        if client.level.is_none() {
            return false;
        }
        match &client.screen {
            Some(ScreenRef::ConfigScreen) => true,
            Some(ScreenRef::PopupControllerScreen {
                background_yacl_screen: Some(bg),
            }) => matches!(**bg, ScreenRef::ConfigScreen),
            _ => false,
        }
    }
}
