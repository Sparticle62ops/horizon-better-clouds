//! Upstream `gui/SelectDropdownController.java`: the generic dropdown
//! controller over an `Option<Integer>` plus its element and popup. The
//! ControllerWidget / ControllerPopupWidget base-class plumbing lands with
//! the YACL engine port; the overridden behavior is ported 1:1.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cell::RefCell;
use std::sync::Arc;

use crate::gui::yacl_seam::{
    input_constants, minecraft_gui_screen, minecraft_gui_set_screen,
    next_popup_controller_id, shorten_string, text_renderer_line_height,
    text_renderer_width, window_gui_scaled_height, Component, DimensionI32, GuiGraphics,
    KeyEvent, MouseButtonEvent, OptionIntegerDyn, ScreenRef, YaclScreen,
};

/// Upstream `SelectDropdownController<T> implements Controller<Integer>`.
pub struct SelectDropdownController<T> {
    /// Upstream `Option<Integer> option`.
    option: OptionIntegerDyn,
    /// Upstream `BiFunction<Integer, T, Component> valueFormatter`.
    value_formatter: Arc<dyn Fn(i32, &T) -> Component + Send + Sync>,
    /// Upstream `List<Component> formattedValues` (rebuilt by `updateValues`).
    formatted_values: RefCell<Vec<Component>>,
    /// Upstream `List<T> refValues`.
    ref_values: Vec<T>,
    /// Upstream `List<T> values` (rebuilt by `updateValues`).
    values: RefCell<Vec<T>>,
}

impl<T: Clone + 'static> SelectDropdownController<T> {
    /// Upstream constructor.
    pub fn new(
        option: OptionIntegerDyn,
        values: Vec<T>,
        value_formatter: Arc<dyn Fn(i32, &T) -> Component + Send + Sync>,
    ) -> Self {
        Self {
            option,
            ref_values: values,
            value_formatter,
            formatted_values: RefCell::new(Vec::new()),
            values: RefCell::new(Vec::new()),
        }
        .with_values_updated()
    }

    fn with_values_updated(mut self) -> Self {
        self.update_values();
        self
    }

    /// Upstream `option()`.
    pub fn option(&self) -> &OptionIntegerDyn {
        &self.option
    }

    /// Upstream `formatValue()`:
    /// `return formatValueAtIndex(option.pendingValue())`.
    pub fn format_value(&self) -> Component {
        self.format_value_at_index(self.option.pending_value())
    }

    /// Upstream `updateValues()`, 1:1.
    pub fn update_values(&self) {
        // upstream: values = ImmutableList.copyOf(refValues);
        *self.values.borrow_mut() = self.ref_values.clone();

        self.formatted_values.borrow_mut().clear();
        let len = self.values.borrow().len();
        for i in 0..len {
            let value = self.values.borrow()[i].clone();
            self.formatted_values
                .borrow_mut()
                .push((self.value_formatter)(i as i32, &value));
        }

        let current = self.option.pending_value();
        if current < 0 || current as usize >= len {
            if !self.values.borrow().is_empty() {
                self.option.request_set(0);
            }
        }
    }

    /// Upstream `formatValueAtIndex(int index)`.
    pub fn format_value_at_index(&self, index: i32) -> Component {
        if index >= 0 {
            if let Some(value) = self.formatted_values.borrow().get(index as usize) {
                return value.clone();
            }
        }

        Component::literal("Invalid")
    }

    /// Upstream `getValueCount()`.
    pub fn get_value_count(&self) -> i32 {
        self.values.borrow().len() as i32
    }

    /// Upstream `cycle(int direction)`, 1:1.
    pub fn cycle(&self, direction: i32) {
        let count = self.get_value_count();
        if count == 0 {
            return;
        }

        let mut index = self.option.pending_value().clamp(0, count - 1);
        index = (index + direction + count) % count;
        self.option.request_set(index);
    }

    /// Upstream `provideWidget(YACLScreen screen, Dimension<Integer>
    /// widgetDimension)`.
    pub fn provide_widget(
        self: &Arc<Self>,
        screen: &YaclScreen,
        widget_dimension: DimensionI32,
    ) -> SelectDropdownElement<T> {
        SelectDropdownElement::new(self.clone(), screen.clone(), widget_dimension)
    }
}

/// Upstream the `ControllerWidget<SelectDropdownController<T>>` base-class
/// fields the overrides touch. The full base lands with the YACL engine port.
pub struct ControllerWidgetBase<T> {
    /// Upstream `ControllerWidget.control`.
    pub control: Arc<SelectDropdownController<T>>,
    /// Upstream `ControllerWidget.screen`.
    pub screen: YaclScreen,
    /// Upstream `getDimension()`.
    pub dim: DimensionI32,
    /// Upstream `AbstractWidget.hovered`.
    pub hovered: bool,
    /// Upstream `AbstractWidget.focused`.
    pub focused: bool,
    /// Upstream `ControllerWidget.modifiedOptionName` (set by the base class
    /// once the value is edited; none until then).
    pub modified_option_name: Option<Component>,
}

impl<T: Clone + 'static> ControllerWidgetBase<T> {
    /// Upstream super constructor `(control, screen, dim)`.
    pub fn new(control: Arc<SelectDropdownController<T>>, screen: YaclScreen, dim: DimensionI32) -> Self {
        Self {
            control,
            screen,
            dim,
            hovered: false,
            focused: false,
            modified_option_name: None,
        }
    }

    /// Upstream base `isMouseOver(double, double)` (widget-bounds test).
    pub fn is_mouse_over(&self, mouse_x: f64, mouse_y: f64) -> bool {
        (mouse_x as i32) >= self.dim.x
            && (mouse_x as i32) < self.dim.x_limit()
            && (mouse_y as i32) >= self.dim.y
            && (mouse_y as i32) < self.dim.y_limit()
    }

    /// Upstream base `isAvailable()`.
    pub fn is_available(&self) -> bool {
        true
    }

    /// Upstream base `isFocused()`.
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Upstream base `unfocus()`.
    pub fn unfocus(&mut self) {
        self.focused = false;
    }

    /// Upstream base `playDownSound()` (engine surface).
    pub fn play_down_sound(&self) {}

    /// Upstream base `getControlWidth()` (engine layout surface).
    pub fn get_control_width(&self) -> i32 {
        0
    }

    /// Upstream base `getXPadding()` (engine layout surface).
    pub fn get_x_padding(&self) -> i32 {
        0
    }
}

/// Upstream `SelectDropdownController.SelectDropdownElement<T>`.
pub struct SelectDropdownElement<T> {
    /// Upstream the `ControllerWidget` base.
    pub base: ControllerWidgetBase<T>,
    /// Upstream `private SelectDropdownPopup<T> popupWidget`.
    pub popup_widget: Option<SelectDropdownPopup<T>>,
    /// Upstream `private boolean popupVisible`.
    pub popup_visible: bool,
}

impl<T: Clone + 'static> SelectDropdownElement<T> {
    /// Upstream super constructor `(control, screen, dim)`.
    pub fn new(control: Arc<SelectDropdownController<T>>, screen: YaclScreen, dim: DimensionI32) -> Self {
        Self {
            base: ControllerWidgetBase::new(control, screen, dim),
            popup_widget: None,
            popup_visible: false,
        }
    }

    /// Upstream override `getValueText()`, 1:1.
    pub fn get_value_text(&self) -> Component {
        let value_text = self.base.control.format_value();
        let max_width = (self.base.dim.width - self.base.get_control_width() - self.base.get_x_padding()).max(0);
        let shortened = shorten_string(&value_text.0, max_width, "...");
        Component::literal(shortened).set_style(value_text.get_style())
    }

    /// Upstream override `getUnhoveredControlWidth()`.
    pub fn get_unhovered_control_width(&self) -> i32 {
        let name = if self.base.control.option().changed() {
            self.base
                .modified_option_name
                .clone()
                .unwrap_or_else(Component::empty)
        } else {
            self.base.control.option().name()
        };
        text_renderer_width(&name)
    }

    /// Upstream override `getHoveredControlWidth()`:
    /// `return getUnhoveredControlWidth()`.
    pub fn get_hovered_control_width(&self) -> i32 {
        self.get_unhovered_control_width()
    }

    /// Upstream override `mouseClicked(MouseButtonEvent, boolean)`, 1:1.
    pub fn mouse_clicked(&mut self, event: MouseButtonEvent, _double_click: bool) -> bool {
        if !self.base.is_mouse_over(event.x, event.y) || !self.base.is_available() {
            return false;
        }

        if event.button == input_constants::MOUSE_BUTTON_LEFT {
            self.toggle_popup();
            self.base.play_down_sound();
            return true;
        }

        if event.button == 1 {
            // upstream: MOUSE_BUTTON_RIGHT
            self.base.control.cycle(1);
            self.base.play_down_sound();
            return true;
        }

        false
    }

    /// Upstream override `keyPressed(KeyEvent)`, 1:1.
    pub fn key_pressed(&mut self, event: KeyEvent) -> bool {
        if !self.base.is_focused() {
            return false;
        }

        match event.key {
            input_constants::KEY_RETURN | input_constants::KEY_SPACE | input_constants::KEY_NUMPADENTER => {
                self.toggle_popup();
                true
            }
            input_constants::KEY_LEFT => {
                self.base.control.cycle(-1);
                true
            }
            input_constants::KEY_RIGHT => {
                self.base.control.cycle(1);
                true
            }
            _ => false,
        }
    }

    /// Upstream override `unfocus()`: `super.unfocus(); closePopup()`.
    pub fn unfocus(&mut self) {
        self.base.unfocus();
        self.close_popup();
    }

    /// Upstream `private void togglePopup()`, 1:1.
    fn toggle_popup(&mut self) {
        if self.popup_visible {
            self.close_popup();
        } else {
            self.open_popup();
        }
    }

    /// Upstream `public void openPopup()`, 1:1.
    pub fn open_popup(&mut self) {
        if self.popup_visible || self.base.control.get_value_count() == 0 {
            return;
        }

        self.popup_visible = true;
        let popup_id = next_popup_controller_id();
        self.popup_widget = Some(SelectDropdownPopup::new(
            self.base.control.clone(),
            self.base.screen.clone(),
            self.base.dim,
            popup_id,
        ));
        self.base.screen.add_popup_controller_widget(popup_id);
    }

    /// Upstream `public void closePopup()`, 1:1. Upstream
    /// `popupWidget.close()` runs `parentElement.removePopupWidget()` first;
    /// that parent-side clear is folded in here (this element is the only
    /// creator/closer of the popup).
    pub fn close_popup(&mut self) {
        if !self.popup_visible || self.popup_widget.is_none() {
            return;
        }

        self.popup_widget.as_ref().unwrap().close();
        self.remove_popup_widget();
    }

    /// Upstream `public void removePopupWidget()`, 1:1.
    pub fn remove_popup_widget(&mut self) {
        self.popup_visible = false;
        self.popup_widget = None;
    }
}

/// Upstream `SelectDropdownController.SelectDropdownPopup<T>` extends
/// `ControllerPopupWidget<SelectDropdownController<T>>`.
pub struct SelectDropdownPopup<T> {
    /// Upstream the `ControllerPopupWidget` base's `control`.
    pub control: Arc<SelectDropdownController<T>>,
    /// Upstream `private final SelectDropdownController<T> dropdownController`.
    pub dropdown_controller: Arc<SelectDropdownController<T>>,
    /// Upstream `YACLScreen screen` (the base's screen).
    pub screen: YaclScreen,
    /// Identity proxy for `screen.currentPopupController == this`.
    pub id: u64,
    /// Upstream `private final int itemHeight`.
    pub item_height: i32,
    /// Upstream `private final Dimension<Integer> popupDimension`.
    pub popup_dimension: DimensionI32,
    /// Upstream `private int firstVisibleIndex = 0`.
    pub first_visible_index: i32,
    /// Upstream `AbstractWidget.hovered`.
    pub hovered: bool,
}

impl<T: Clone + 'static> SelectDropdownPopup<T> {
    /// Upstream `private static final int MAX_VISIBLE_ITEMS = 7`.
    pub const MAX_VISIBLE_ITEMS: i32 = 7;
    /// Upstream `private static final int ITEM_PADDING = 4`.
    const ITEM_PADDING: i32 = 4;

    /// Upstream constructor `(control, screen, dim, parentElement)`.
    pub fn new(
        control: Arc<SelectDropdownController<T>>,
        screen: YaclScreen,
        dim: DimensionI32,
        id: u64,
    ) -> Self {
        let item_height = text_renderer_line_height() + Self::ITEM_PADDING;
        let popup_dimension = Self::calculate_dimensions(&control, item_height, dim);
        let mut popup = Self {
            control: control.clone(),
            dropdown_controller: control,
            screen,
            id,
            item_height,
            popup_dimension,
            first_visible_index: 0,
            hovered: false,
        };
        popup.center_on_selection();
        popup
    }

    /// Upstream `private Dimension<Integer> calculateDimensions(Dimension<Integer> anchorDim)`, 1:1.
    fn calculate_dimensions(
        dropdown_controller: &SelectDropdownController<T>,
        item_height: i32,
        anchor_dim: DimensionI32,
    ) -> DimensionI32 {
        let visible_count = dropdown_controller.get_value_count().clamp(1, Self::MAX_VISIBLE_ITEMS);
        let popup_height = visible_count * item_height + 2;
        let mut popup_y = anchor_dim.y_limit() + 1;
        let screen_height = window_gui_scaled_height();

        if popup_y + popup_height > screen_height {
            popup_y = anchor_dim.y - popup_height - 1;
        }

        DimensionI32::of_int(
            anchor_dim.x,
            popup_y.max(0),
            anchor_dim.width,
            popup_height,
        )
    }

    /// Upstream `private void centerOnSelection()`, 1:1.
    fn center_on_selection(&mut self) {
        let selected = self.dropdown_controller.option().pending_value();
        let half_view = Self::MAX_VISIBLE_ITEMS / 2;

        if selected > half_view {
            self.first_visible_index = (selected - half_view)
                .min(self.dropdown_controller.get_value_count() - Self::MAX_VISIBLE_ITEMS);
        } else {
            self.first_visible_index = 0;
        }

        if self.first_visible_index < 0 {
            self.first_visible_index = 0;
        }
    }

    /// Upstream override `extractRenderState(GuiGraphicsExtractor, int, int, float)`, 1:1.
    pub fn extract_render_state(&mut self, context: &mut GuiGraphics, mouse_x: i32, mouse_y: i32, _delta: f32) {
        if self.dropdown_controller.get_value_count() == 0 {
            return;
        }

        self.hovered = self.is_mouse_over(mouse_x as f64, mouse_y as f64);

        let x = self.popup_dimension.x;
        let y = self.popup_dimension.y;
        let x_limit = self.popup_dimension.x_limit();
        let y_limit = self.popup_dimension.y_limit();

        context.fill(x, y, x_limit, y_limit, 0xFF202020u32 as i32);
        context.outline(x, y, self.popup_dimension.width, self.popup_dimension.height, 0xFFAAAAAAu32 as i32);

        let count = Self::MAX_VISIBLE_ITEMS.min(self.dropdown_controller.get_value_count());
        let start_y = y + 1;
        let selected_index = self.dropdown_controller.option().pending_value();
        let max_text_width = (self.popup_dimension.width - 8).max(0);

        for i in 0..count {
            let item_index = self.first_visible_index + i;
            if item_index >= self.dropdown_controller.get_value_count() {
                break;
            }

            let item_y = start_y + (i * self.item_height);
            let hovered_item = self.is_mouse_over_item(mouse_x as f64, mouse_y as f64, item_y);
            let selected_item = item_index == selected_index;

            if selected_item {
                context.fill(x + 1, item_y, x_limit - 1, item_y + self.item_height, 0xFF404040u32 as i32);
            } else if hovered_item {
                context.fill(x + 1, item_y, x_limit - 1, item_y + self.item_height, 0xFF303030u32 as i32);
            }

            let text = self.dropdown_controller.format_value_at_index(item_index);
            let shortened = shorten_string(&text.0, max_text_width, "...");
            let rendered_text = Component::literal(shortened).set_style(text.get_style());
            let text_x = x_limit - text_renderer_width(&rendered_text) - 4;
            let text_y = item_y + (self.item_height - text_renderer_line_height()) / 2;

            context.text(&rendered_text, text_x, text_y, 0xFFFFFFFFu32 as i32);
        }
    }

    /// Upstream `private boolean isMouseOverItem(double, double, int)`, 1:1.
    fn is_mouse_over_item(&self, mouse_x: f64, mouse_y: f64, item_y: i32) -> bool {
        (mouse_x as i32) >= self.popup_dimension.x
            && (mouse_x as i32) <= self.popup_dimension.x_limit()
            && (mouse_y as i32) >= item_y
            && (mouse_y as i32) < item_y + self.item_height
    }

    /// Upstream override `mouseClicked(MouseButtonEvent, boolean)`, 1:1.
    pub fn mouse_clicked(&mut self, event: MouseButtonEvent, _double_click: bool) -> bool {
        if event.button != input_constants::MOUSE_BUTTON_LEFT {
            return false;
        }

        let mouse_x = event.x;
        let mouse_y = event.y;

        if self
            .popup_dimension
            .is_point_inside(mouse_x as i32, mouse_y as i32)
        {
            let relative_y = mouse_y as i32 - (self.popup_dimension.y + 1);
            let clicked_index = (relative_y / self.item_height) + self.first_visible_index;

            if clicked_index >= 0 && clicked_index < self.dropdown_controller.get_value_count() {
                self.dropdown_controller.option().request_set(clicked_index);
                self.play_down_sound();
            }

            self.close();
            return true;
        }

        self.close();
        true
    }

    /// Upstream base `playDownSound()` (engine surface).
    fn play_down_sound(&self) {}

    /// Upstream override `mouseScrolled(double, double, double, double)`, 1:1.
    pub fn mouse_scrolled(&mut self, mouse_x: f64, mouse_y: f64, _horizontal_amount: f64, vertical_amount: f64) -> bool {
        if !self
            .popup_dimension
            .is_point_inside(mouse_x as i32, mouse_y as i32)
        {
            return false;
        }

        let max_first_visible = (self.dropdown_controller.get_value_count() - Self::MAX_VISIBLE_ITEMS).max(0);
        if vertical_amount > 0.0 && self.first_visible_index > 0 {
            self.first_visible_index -= 1;
        } else if vertical_amount < 0.0 && self.first_visible_index < max_first_visible {
            self.first_visible_index += 1;
        }

        vertical_amount != 0.0
    }

    /// Upstream override `isMouseOver(double, double)`, 1:1.
    pub fn is_mouse_over(&self, mouse_x: f64, mouse_y: f64) -> bool {
        self.popup_dimension
            .is_point_inside(mouse_x as i32, mouse_y as i32)
    }

    /// Upstream override `close()`, 1:1. Upstream also calls
    /// `parentElement.removePopupWidget()` first; that parent-side clear is
    /// folded into `SelectDropdownElement::close_popup` (this element is the
    /// only creator/closer of the popup).
    pub fn close(&self) {
        self.screen.popup_controller_visible.set(false);
        if self.screen.current_popup_controller.get() == Some(self.id) {
            self.screen.current_popup_controller.set(None);
        }
        // upstream: if (Minecraft.getInstance().gui.screen() != screen)
        //              Minecraft.getInstance().gui.setScreen(screen);
        if minecraft_gui_screen() != Some(ScreenRef::ConfigScreen) {
            minecraft_gui_set_screen(ScreenRef::ConfigScreen);
        }
    }

    /// Upstream override `popupTitle()`: `return Component.empty()`.
    pub fn popup_title(&self) -> Component {
        Component::empty()
    }
}
