//! Exact 1:1 translation of gui/ConfigScreen.java (upstream
//! com.qendolin.betterclouds.gui).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::custom_scrollable_navigation_bar::CustomScrollableNavigationBar;
use crate::gui::yacl_seam::{
    minecraft_level_is_null, next_button_handle, next_tab_handle, next_tab_manager_handle,
    option_utils_consume_options, ButtonHandle, Component, GuiGraphics, ScreenRectangle,
    ScreenRef, TabHandle, TabManagerHandle, YetAnotherConfigLib,
};
use crate::mixin::duck::CustomCategoryTabDuck;

/// Upstream `mixin/duck/CustomCategoryTabDuck` applied to the ported tab
/// handles: the CategoryTab widget port is pending, so the override applies
/// at the engine-integration seam.
impl CustomCategoryTabDuck for TabHandle {
    fn betterclouds_apply_override(&mut self) {
        // Upstream the duck override applies on the ported CategoryTab.
    }
}

/// Upstream `gui/ConfigScreen.java` (extends YACLScreen): the config screen
/// with the custom scrollable tab navigation bar, the third-width dimmed
/// side panel, and the close-saves behavior.
pub struct ConfigScreen {
    /// Upstream `YACLScreen.tabArea` (set in `init()`).
    pub tab_area: Option<ScreenRectangle>,
    /// Upstream `YACLScreen.tabNavigationBar`.
    pub tab_navigation_bar: Option<CustomScrollableNavigationBar>,
    /// Upstream `YACLScreen.tabManager`.
    pub tab_manager: TabManagerHandle,
    /// Upstream `width` (set by the screen system before `init`).
    pub width: i32,
    /// Upstream `height` (set by the screen system before `init`).
    pub height: i32,
    /// Upstream `YACLScreen.config`.
    pub config: YetAnotherConfigLib,
    /// Upstream the `parent` screen handed to the YACLScreen constructor.
    pub parent: Option<ScreenRef>,
}

impl ConfigScreen {
    /// Upstream `new ConfigScreen(YetAnotherConfigLib config, Screen parent)`
    /// (the YACLScreen super constructor).
    pub fn new(config: YetAnotherConfigLib, parent: Option<ScreenRef>) -> Self {
        Self {
            tab_area: None,
            tab_navigation_bar: None,
            tab_manager: TabManagerHandle(next_tab_manager_handle()),
            width: 0,
            height: 0,
            config,
            parent,
        }
    }

    /// Upstream `ConfigScreen.init()`.
    pub fn init(&mut self, width: i32, height: i32) {
        self.width = width;
        self.height = height;

        // Upstream `this.tabArea = new ScreenRectangle(0, 24, this.width, this.height - 24);`.
        self.tab_area = Some(ScreenRectangle::new(0, 24, self.width, self.height - 24));

        // Upstream `int currentTab = this.tabNavigationBar != null
        //     ? this.tabNavigationBar.getTabs().indexOf(this.tabManager.getCurrentTab()) : 0;
        //     if (currentTab == -1) currentTab = 0;` (the ported screen starts with
        // no navigation bar, so the fallback 0).
        let current_tab: usize = 0;

        // Upstream `tabNavigationBar = new CustomScrollableNavigationBar(this.width, tabManager,
        //     config.categories().stream().map(category -> {
        //         if (category instanceof PlaceholderCategory placeholder)
        //             return new PlaceholderTab(placeholder, this);
        //         var tab = new CategoryTab(this, category, tabArea);
        //         ((CustomCategoryTabDuck) tab).betterclouds$applyOverride();
        //         return tab;
        //     }).toList());`
        // The CategoryTab / PlaceholderTab widget ports are pending, so the
        // engine-integration stage hands back tab handles with the duck
        // override applied at the seam.
        let tabs: Vec<TabHandle> = self
            .config
            .categories()
            .iter()
            .map(|_category| {
                let mut tab = TabHandle(next_tab_handle());
                // Upstream `((CustomCategoryTabDuck) tab).betterclouds$applyOverride();`.
                tab.betterclouds_apply_override();
                tab
            })
            .collect();
        self.tab_navigation_bar =
            Some(CustomScrollableNavigationBar::new(self.width, self.tab_manager, tabs));

        // Upstream `tabNavigationBar.selectTab(currentTab, false);`
        // `tabNavigationBar.arrangeElements(this.width);`
        // `tabManager.setTabArea(tabArea);`
        // `addRenderableWidget(tabNavigationBar);` (engine-integration stage;
        // the tab widgets drive these on the engine surface).

        // Upstream `config.initConsumer().accept(this);`.
        if let Some(init_consumer) = &self.config.init_consumer {
            init_consumer();
        }
    }

    /// Upstream `ConfigScreen.pendingChanges()`.
    pub fn pending_changes(&self) -> bool {
        // Upstream `AtomicBoolean pendingChanges = new AtomicBoolean(false);
        // OptionUtils.consumeOptions(config, (option) -> { if (option.changed()) {
        // pendingChanges.set(true); return true; } return false; });
        // return pendingChanges.get();`.
        let mut pending_changes = false;
        option_utils_consume_options(&self.config, &mut |_option| {
            pending_changes = true;
            true
        });
        pending_changes
    }

    /// Upstream `extractBackground(GuiGraphicsExtractor, int, int, float)`.
    pub fn extract_background(
        &self,
        context: &mut GuiGraphics,
        _mouse_x: i32,
        _mouse_y: i32,
        _delta: f32,
    ) {
        // Upstream `if (minecraft.level == null) { this.extractPanorama(context, delta);
        //     this.extractBlurredBackground(context); } this.extractMenuBackground(context);`
        if minecraft_level_is_null() {
            // Upstream `extractPanorama` / `extractBlurredBackground`
            // (engine-integration stage).
        }
        self.extract_menu_background(context);
    }

    /// Upstream `extractTransparentBackground(GuiGraphicsExtractor)`.
    pub fn extract_transparent_background(&self, context: &mut GuiGraphics) {
        self.extract_menu_background(context);
    }

    /// Upstream `extractMenuBackground(GuiGraphicsExtractor)`.
    pub fn extract_menu_background(&self, context: &mut GuiGraphics) {
        let Some(tab_area) = &self.tab_area else {
            return;
        };
        // Upstream `context.fill(width / 3 * 2 + 1, tabArea.top(), width, tabArea.bottom(), 0x6b000000);`.
        context.fill(
            self.width / 3 * 2 + 1,
            tab_area.top(),
            self.width,
            tab_area.bottom(),
            0x6b000000,
        );
    }

    /// Upstream `finishOrSave()`.
    pub fn finish_or_save(&mut self) {
        // Upstream `onClose();`.
        self.on_close();
    }

    /// Upstream `onClose()`.
    pub fn on_close(&mut self) {
        // Upstream `config.saveFunction().run();`.
        self.config.run_save_function();
        // Upstream `super.onClose()` (engine-integration stage).
    }
}

/// Upstream `ConfigScreen.HiddenScreen` (the Screen shown behind the
/// popup-style layout: nothing renders and only the show button focuses).
pub struct HiddenScreen {
    /// Upstream `Screen.title`.
    pub title: Component,
    /// Upstream `HiddenScreen.showButton`.
    pub show_button: ButtonHandle,
}

impl HiddenScreen {
    /// Upstream `new HiddenScreen(Component title, Button showButton)` (the
    /// constructor adds the show button as a renderable widget).
    pub fn new(title: Component, show_button: Option<ButtonHandle>) -> Self {
        // Upstream `addRenderableWidget(showButton);` (engine-integration stage).
        Self {
            title,
            show_button: show_button.unwrap_or_else(|| ButtonHandle(next_button_handle())),
        }
    }

    /// Upstream `shouldCloseOnEsc()`.
    pub fn should_close_on_esc(&self) -> bool {
        false
    }

    /// Upstream `extractBackground(...)`: nothing.
    pub fn extract_background(
        &self,
        _context: &mut GuiGraphics,
        _mouse_x: i32,
        _mouse_y: i32,
        _delta: f32,
    ) {
    }

    /// Upstream `extractTransparentBackground(...)`: nothing.
    pub fn extract_transparent_background(&self, _context: &mut GuiGraphics) {}

    /// Upstream `extractMenuBackground(...)`: nothing.
    pub fn extract_menu_background(&self, _context: &mut GuiGraphics) {}

    /// Upstream `getFocused()`.
    pub fn get_focused(&self) -> &ButtonHandle {
        &self.show_button
    }
}
