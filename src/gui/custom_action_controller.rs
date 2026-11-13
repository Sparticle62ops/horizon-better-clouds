//! Upstream `gui/CustomActionController.java` and its element. The
//! ActionController base-class behavior (hover state machine, button rect
//! drawing, value text) lands with the YACL engine port; the overridden
//! render-state body and the empty value-text override are the ported
//! behavior.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::yacl_seam::{
    text_renderer_width, ButtonOptionHandle, Component, DimensionI32, GuiGraphics, YaclScreen,
};

#[derive(Clone)]
pub struct CustomActionController {
    /// Upstream super's `option`.
    pub option: ButtonOptionHandle,
    /// Upstream super's `label = CommonComponents.EMPTY`.
    pub label: Component,
}

impl CustomActionController {
    /// Upstream constructor `super(option, CommonComponents.EMPTY)`.
    pub fn new(option: ButtonOptionHandle) -> Self {
        Self {
            option,
            label: Component::empty(),
        }
    }

    /// Upstream `provideWidget(YACLScreen screen, Dimension<Integer>
    /// widgetDimension)`.
    pub fn provide_widget(
        &self,
        _screen: &YaclScreen,
        widget_dimension: DimensionI32,
    ) -> CustomActionControllerElement {
        CustomActionControllerElement::new(self.clone(), widget_dimension)
    }
}

/// Upstream `CustomActionController.CustomActionControllerElement`.
pub struct CustomActionControllerElement {
    /// Upstream `ActionControllerElement.control`.
    pub control: CustomActionController,
    /// Upstream `ActionControllerElement.hovered`.
    pub hovered: bool,
    /// Upstream `ActionControllerElement.modifiedOptionName` (set by the base
    /// class once the button is clicked; none until then).
    pub modified_option_name: Option<Component>,
    /// Upstream `getDimension()`.
    pub dim: DimensionI32,
    /// Upstream `getTextY()` (base-class layout value).
    pub text_y: i32,
}

impl CustomActionControllerElement {
    /// Upstream super constructor `(control, screen, dim)`.
    pub fn new(control: CustomActionController, dim: DimensionI32) -> Self {
        Self {
            control,
            hovered: false,
            modified_option_name: None,
            dim,
            text_y: 0,
        }
    }

    /// Upstream base `isMouseOver(int, int)` (widget-bounds test).
    pub fn is_mouse_over(&self, mouse_x: i32, mouse_y: i32) -> bool {
        mouse_x >= self.dim.x
            && mouse_x < self.dim.x_limit()
            && mouse_y >= self.dim.y
            && mouse_y < self.dim.y_limit()
    }

    /// Upstream base `isHovered()`.
    pub fn is_hovered(&self) -> bool {
        self.hovered
    }

    /// Upstream base `isAvailable()`.
    pub fn is_available(&self) -> bool {
        true
    }

    /// Upstream base `getValueColor()`.
    pub fn get_value_color(&self) -> i32 {
        -1
    }

    /// Upstream base `drawButtonRect(...)` (YACL render, engine port).
    pub fn draw_button_rect(
        &self,
        _context: &mut GuiGraphics,
        _x: i32,
        _y: i32,
        _x_limit: i32,
        _y_limit: i32,
        _hovered: bool,
        _available: bool,
    ) {
    }

    /// Upstream base `extractHoveredControl(...)`.
    pub fn extract_hovered_control(
        &mut self,
        _context: &mut GuiGraphics,
        _mouse_x: i32,
        _mouse_y: i32,
        _delta: f32,
    ) {
    }

    /// Upstream override `extractRenderState(GuiGraphicsExtractor context,
    /// int mouseX, int mouseY, float delta)`, 1:1.
    pub fn extract_render_state(
        &mut self,
        context: &mut GuiGraphics,
        mouse_x: i32,
        mouse_y: i32,
        delta: f32,
    ) {
        self.hovered = self.is_mouse_over(mouse_x, mouse_y);

        let name = if self.control.option.changed() {
            self.modified_option_name.clone().unwrap_or(Component::empty())
        } else {
            self.control.option.name()
        };

        self.draw_button_rect(
            context,
            self.dim.x,
            self.dim.y,
            self.dim.x_limit(),
            self.dim.y_limit(),
            self.is_hovered(),
            self.is_available(),
        );
        let text_x = self.dim.x as f32 + self.dim.width as f32 / 2.0
            - text_renderer_width(&name) as f32 / 2.0;
        context.text(&name, text_x as i32, self.text_y, self.get_value_color());

        if self.is_hovered() {
            self.extract_hovered_control(context, mouse_x, mouse_y, delta);
        }
    }

    /// Upstream override `extractValueText(...)`: intentionally empty.
    pub fn extract_value_text(
        &mut self,
        _context: &mut GuiGraphics,
        _mouse_x: i32,
        _mouse_y: i32,
        _delta: f32,
    ) {
    }
}
