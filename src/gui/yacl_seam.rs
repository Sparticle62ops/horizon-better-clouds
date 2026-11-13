//! YACL (`dev.isxander.yacl3`) and Minecraft screen seam surfaces for the
//! gui package. The real widget API lands with the engine-integration stage;
//! these carry the exact signatures and semantics the ported classes use.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `net.minecraft.network.chat.Component`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component(pub String);

impl Component {
    pub fn literal(s: impl Into<String>) -> Self {
        Component(s.into())
    }

    /// Upstream `Component.translatable(String key)` (the no-argument
    /// overload).
    pub fn translatable(key: impl Into<String>) -> Self {
        Component(key.into())
    }

    /// Upstream `Component.translatable(String key, Object... args)` (the
    /// formatted overload). The YACL engine port carries the key/argument
    /// split; until it lands the port bakes the arguments into the
    /// component's visible string so the formatted value stays readable.
    pub fn translatable_args(key: impl Into<String>, args: &[String]) -> Self {
        Component(format!("{} {}", key.into(), args.join(" ")))
    }

    /// Upstream `net.minecraft.network.chat.CommonComponents.EMPTY`.
    pub fn empty() -> Self {
        Component(String::new())
    }

    /// Upstream `Component.getStyle()` (style surface is opaque for now).
    pub fn get_style(&self) {}

    /// Upstream `Component.setStyle(Style)`.
    pub fn set_style(self, _style: ()) -> Self {
        self
    }
}

/// Upstream `dev.isxander.yacl3.api.Option<Integer>` handle.
pub struct OptionIntegerHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.Option<?>` handle.
pub struct OptionHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.OptionDescription` handle.
#[derive(Clone, Copy, Debug)]
pub struct OptionDescriptionHandle(pub u64);

impl OptionDescriptionHandle {
    /// Upstream `OptionDescription.EMPTY`.
    pub const EMPTY: OptionDescriptionHandle = OptionDescriptionHandle(0);

    /// Upstream `OptionDescription.text()`.
    pub fn text(&self) -> Component {
        Component::empty()
    }
}

impl OptionDescriptionHandle {
    /// Upstream `OptionDescription.of(Component name, Component text)` (the
    /// two-`Component` overload the OptionMixin uses; the description surface
    /// is opaque until the YACL engine port).
    pub fn of(_name: Component, _text: Component) -> Self {
        OptionDescriptionHandle(0)
    }

    /// Upstream `OptionDescription.of(Component text)` (the single-`Component`
    /// overload).
    pub fn of_single(_text: Component) -> Self {
        OptionDescriptionHandle(0)
    }
}


/// Upstream `dev.isxander.yacl3.api.OptionGroup` handle.
pub struct OptionGroupHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.ListOption.Builder<?>` handle.
#[derive(Clone)]
pub struct ListOptionBuilderHandle(pub u64);

/// Upstream `ListOption.Builder.build()` (YACL surface).
pub fn list_option_builder_build(_delegate: &ListOptionBuilderHandle) -> OptionGroupHandle {
    OptionGroupHandle(0)
}

/// Upstream `net.minecraft.client.gui.components.tabs.Tab` / `TabManager`
/// handles.
#[derive(Clone, Copy, Debug)]
pub struct TabHandle(pub u64);
#[derive(Clone, Copy, Debug)]
pub struct TabManagerHandle(pub u64);

/// Upstream the screens the translucent-theme check tests. `ConfigScreen` is
/// the betterclouds screen (full port is the next gui batch);
/// `PopupControllerScreen` is YACL's.
#[derive(Clone, PartialEq)]
pub enum ScreenRef {
    ConfigScreen,
    PopupControllerScreen {
        /// Upstream `PopupControllerScreenAccessor.getBackgroundYaclScreen()`.
        background_yacl_screen: Option<Box<ScreenRef>>,
    },
    Other,
}

/// Upstream `net.minecraft.client.Minecraft` surface the gui reads.
pub struct MinecraftClient {
    /// Upstream `client.level`.
    pub level: Option<u64>,
    /// Upstream `client.gui.screen()`.
    pub screen: Option<ScreenRef>,
}

/// Upstream `dev.isxander.yacl3.api.utils.Dimension<Integer>`.
#[derive(Clone, Copy, Debug)]
pub struct DimensionI32 {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl DimensionI32 {
    /// Upstream `Dimension.x()`.
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Upstream `Dimension.y()`.
    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn x_limit(&self) -> i32 {
        self.x + self.width
    }

    pub fn y_limit(&self) -> i32 {
        self.y + self.height
    }

    /// Upstream `Dimension.isPointInside(int x, int y)`.
    pub fn is_point_inside(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x_limit() && y >= self.y && y < self.y_limit()
    }

    /// Upstream `Dimension.ofInt(x, y, width, height)`.
    pub fn of_int(x: i32, y: i32, width: i32, height: i32) -> Self {
        DimensionI32 { x, y, width, height }
    }
}

/// Upstream `dev.isxander.yacl3.api.ButtonOption` surface. `name()` is the
/// upstream dynamic accessor (callers may supply computed names).
#[derive(Clone)]
pub struct ButtonOptionHandle {
    pub id: u64,
    name: std::sync::Arc<dyn Fn() -> Component + Send + Sync>,
    /// Upstream `Option.changed()`.
    changed: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
}

impl ButtonOptionHandle {
    pub fn new(
        id: u64,
        name: std::sync::Arc<dyn Fn() -> Component + Send + Sync>,
        changed: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
    ) -> Self {
        Self { id, name, changed }
    }

    pub fn changed(&self) -> bool {
        (self.changed)()
    }

    pub fn name(&self) -> Component {
        (self.name)()
    }
}

/// Upstream `net.minecraft.client.gui.GuiGraphicsExtractor` surface.
pub struct GuiGraphics(pub u64);

impl GuiGraphics {
    /// Upstream `context.text(textRenderer, name, x, y, color)`.
    pub fn text(&mut self, _text: &Component, _x: i32, _y: i32, _color: i32) {}

    /// Upstream `context.fill(x1, y1, x2, y2, color)` (YACL engine surface).
    pub fn fill(&mut self, _x1: i32, _y1: i32, _x2: i32, _y2: i32, _color: i32) {}

    /// Upstream `context.outline(x, y, width, height, color)` (YACL engine
    /// surface).
    pub fn outline(&mut self, _x: i32, _y: i32, _width: i32, _height: i32, _color: i32) {}
}

/// Upstream `dev.isxander.yacl3.gui.YACLScreen` handle. The popup-controller
/// state is shared across clones (upstream: one screen object).
#[derive(Clone)]
pub struct YaclScreen {
    pub id: u64,
    /// Upstream `YACLScreen.popupControllerVisible`.
    pub popup_controller_visible: std::sync::Arc<std::cell::Cell<bool>>,
    /// Upstream `YACLScreen.currentPopupController` (widget identity proxy).
    pub current_popup_controller: std::sync::Arc<std::cell::Cell<Option<u64>>>,
}

impl YaclScreen {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            popup_controller_visible: std::sync::Arc::new(std::cell::Cell::new(false)),
            current_popup_controller: std::sync::Arc::new(std::cell::Cell::new(None)),
        }
    }

    /// Upstream `YACLScreen.addPopupControllerWidget(widget)` (engine
    /// surface): shows the popup-controller layer and tracks the active one.
    pub fn add_popup_controller_widget(&self, popup_id: u64) {
        self.popup_controller_visible.set(true);
        self.current_popup_controller.set(Some(popup_id));
    }
}

/// Identity proxy for `ControllerPopupWidget` instances.
pub fn next_popup_controller_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Upstream `Minecraft.font.width(Component)` (the gui's `textRenderer.width`).
pub fn text_renderer_width(_text: &Component) -> i32 {
    0
}

/// Upstream `dev.isxander.yacl3.api.Option<T>` surface.
#[derive(Clone)]
pub struct OptionHandleT<T> {
    pub id: u64,
    _t: std::marker::PhantomData<T>,
}

impl<T: Clone + 'static> OptionHandleT<T> {
    /// Upstream `Option.pendingValue()`. The registry carries the binding
    /// getter plus any `requestSet` value the engine stashed.
    pub fn pending_value(&self) -> T {
        let map = OPTION_STATES.lock().unwrap();
        if let Some(states) = map.as_ref() {
            if let Some(state) = states.get(&self.id) {
                let requested = state.requested.lock().unwrap();
                if let Some(value) = requested.as_ref() {
                    return value.downcast_ref::<T>().expect("option state type mismatch").clone();
                }
                drop(requested);
                let value = (state.get)();
                return *value.downcast::<T>().expect("option state type mismatch");
            }
        }
        panic!("Option.pendingValue() is a YACL engine surface");
    }

    /// Upstream `Option.applyValue()` (applies the pending value, else the
    /// binding's current value, through the binding setter).
    pub fn apply_value(&self) {
        let map = OPTION_STATES.lock().unwrap();
        if let Some(states) = map.as_ref() {
            if let Some(state) = states.get(&self.id) {
                let Some(set) = &state.set else {
                    return;
                };
                let requested = state.requested.lock().unwrap().take();
                let value = match requested {
                    Some(value) => value,
                    None => (state.get)(),
                };
                set(&*value);
                return;
            }
        }
        panic!("Option.applyValue() is a YACL engine surface");
    }

    /// Upstream `Option.setAvailable(boolean)`.
    pub fn set_available(&self, available: bool) {
        let map = OPTION_STATES.lock().unwrap();
        if let Some(states) = map.as_ref() {
            if let Some(state) = states.get(&self.id) {
                state.available.store(available, std::sync::atomic::Ordering::Relaxed);
                return;
            }
        }
        panic!("Option.setAvailable(boolean) is a YACL engine surface");
    }

    /// Upstream `Option.forgetPendingValue()`.
    pub fn forget_pending_value(&self) {
        let map = OPTION_STATES.lock().unwrap();
        if let Some(states) = map.as_ref() {
            if let Some(state) = states.get(&self.id) {
                state.requested.lock().unwrap().take();
                return;
            }
        }
        panic!("Option.forgetPendingValue() is a YACL engine surface");
    }
}

impl<T: Clone + Send + 'static> OptionHandleT<T> {
    /// Upstream `Option.requestSet(T)` (the ported registry stashes the
    /// pending value; `applyValue` applies it).
    pub fn request_set(&self, value: T) {
        let map = OPTION_STATES.lock().unwrap();
        if let Some(states) = map.as_ref() {
            if let Some(state) = states.get(&self.id) {
                *state.requested.lock().unwrap() = Some(Box::new(value));
                return;
            }
        }
        panic!("Option.requestSet(T) is a YACL engine surface");
    }
}

/// Upstream the listener event parameter (`OptionEventListener`'s second
/// argument; the ported builders never read it).
pub struct OptionEvent;

/// Upstream `dev.isxander.yacl3.api.OptionEventListener<T>`:
/// `(Option<T>, event) -> ()`.
pub type EventListener<T> = Box<dyn Fn(&OptionHandleT<T>, OptionEvent) + Send + Sync>;

/// Upstream `BiConsumer<Option<T>, T>`.
pub type Listener<T> = Box<dyn Fn(&OptionHandleT<T>, &T) + Send + Sync>;

/// Upstream `Function<Option<T>, Controller<T>>`.
pub type ControllerFn<T> = Box<dyn Fn(&OptionHandleT<T>) -> ControllerHandle + Send + Sync>;

/// Upstream `Function<T, OptionDescription>`.
pub type DescriptionFn<T> = Box<dyn Fn(&T) -> OptionDescriptionHandle + Send + Sync>;

/// Upstream `Function<Option<T>, ControllerBuilder<T>>`.
pub type ControllerBuilderFn<T> =
    Box<dyn Fn(&OptionHandleT<T>) -> ControllerBuilderHandle + Send + Sync>;

/// Upstream `dev.isxander.yacl3.gui.controllers.Controller<T>` handle.
pub struct ControllerHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.controller.ControllerBuilder<T>` handle.
pub struct ControllerBuilderHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.OptionFlag` (pass-through; the variants
/// resolve with the YACL engine port).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionFlag(pub u32);

/// Upstream `dev.isxander.yacl3.api.StateManager` handle.
#[derive(Clone, Copy, Debug)]
pub struct StateManagerHandle(pub u64);

/// Upstream `StateManager.createInstant(binding)`.
pub fn state_manager_create_instant<T>(_binding: &Binding<T>) -> StateManagerHandle {
    StateManagerHandle(0)
}

/// Upstream `StateManager.createSimple(binding)` (binding may be null
/// upstream; `None` carries that).
pub fn state_manager_create_simple<T>(_binding: Option<&Binding<T>>) -> StateManagerHandle {
    StateManagerHandle(0)
}

/// Upstream `dev.isxander.yacl3.api.Binding<T>`. The ported builders only
/// construct it through `Binding.generic`.
#[derive(Clone)]
pub enum Binding<T> {
    /// Upstream `Binding.generic(def, getter, setter)`.
    Generic {
        def: T,
        getter: std::sync::Arc<dyn Fn() -> T + Send + Sync>,
        setter: std::sync::Arc<dyn Fn(&T) + Send + Sync>,
    },
}

impl<T: 'static> Binding<T> {
    /// Upstream `Binding.generic(T def, Supplier<T> getter, Consumer<T> setter)`.
    pub fn generic(
        def: T,
        getter: std::sync::Arc<dyn Fn() -> T + Send + Sync>,
        setter: std::sync::Arc<dyn Fn(&T) + Send + Sync>,
    ) -> Self {
        Binding::Generic { def, getter, setter }
    }
}

/// Upstream `dev.isxander.yacl3.api.Option.Builder<T>`: the delegate the
/// option builders drive. Implementations land with the YACL engine port.
pub trait OptionBuilderDelegate<T>: 'static {
    fn yacl_name(&mut self, name: &Component);
    fn custom_controller(&mut self, control: &ControllerFn<T>);
    fn set_available(&mut self, available: bool);
    fn set_description(&mut self, description: &OptionDescriptionHandle);
    fn add_listeners(&mut self, listeners: Vec<EventListener<T>>);
    fn set_description_fn(&mut self, f: &DescriptionFn<T>);
    fn add_listener(&mut self, listener: EventListener<T>);
    fn set_controller(&mut self, controller_builder: &ControllerBuilderFn<T>);
    fn add_flag(&mut self, flag: &[OptionFlag]);
    fn set_state_manager(&mut self, state_manager: &StateManagerHandle);
    fn build(&mut self) -> OptionHandleT<T>;
}

/// Upstream `Minecraft.font.lineHeight` (the gui's `textRenderer.lineHeight`).
pub fn text_renderer_line_height() -> i32 {
    0
}

/// Upstream `Minecraft.getWindow().getGuiScaledHeight()`.
pub fn window_gui_scaled_height() -> i32 {
    0
}

/// Upstream `Minecraft.getInstance().gui.screen()` (engine surface).
pub fn minecraft_gui_screen() -> Option<ScreenRef> {
    None
}

/// Upstream `Minecraft.getInstance().gui.setScreen(screen)` (engine surface).
pub fn minecraft_gui_set_screen(_screen: ScreenRef) {}

/// Upstream `net.minecraft.client.input.KeyEvent` (the ported code reads
/// `key()` only).
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub key: i32,
}

/// Upstream `net.minecraft.client.input.MouseButtonEvent` (the ported code
/// reads `x()`, `y()` and `button()`).
#[derive(Clone, Copy, Debug)]
pub struct MouseButtonEvent {
    pub x: f64,
    pub y: f64,
    pub button: i32,
}

/// Upstream `com.mojang.blaze3d.platform.InputConstants` key constants
/// (GLFW key/button codes, as upstream reads them).
pub mod input_constants {
    pub const MOUSE_BUTTON_LEFT: i32 = 0;
    pub const KEY_RETURN: i32 = 257;
    pub const KEY_SPACE: i32 = 32;
    pub const KEY_NUMPADENTER: i32 = 336;
    pub const KEY_LEFT: i32 = 263;
    pub const KEY_RIGHT: i32 = 262;
}

/// Upstream `dev.isxander.yacl3.gui.utils.GuiUtils.shortenString` (engine
/// surface; trims through the port's text-width seam).
pub fn shorten_string(text: &str, max_width: i32, ellipsis: &str) -> String {
    if text_renderer_width(&Component(text.to_string())) <= max_width {
        return text.to_string();
    }
    let mut shortened: String = text.chars().collect();
    while !shortened.is_empty()
        && text_renderer_width(&Component(format!("{}{}", shortened, ellipsis))) > max_width
    {
        shortened.pop();
    }
    format!("{}{}", shortened, ellipsis)
}

/// Upstream `dev.isxander.yacl3.api.Option<Integer>` as the dropdown drives
/// it (dynamic surface; the YACL engine wires the closures).
#[derive(Clone)]
pub struct OptionIntegerDyn {
    pending: std::sync::Arc<dyn Fn() -> i32 + Send + Sync>,
    request_set: std::sync::Arc<dyn Fn(i32) + Send + Sync>,
    changed: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
    name: std::sync::Arc<dyn Fn() -> Component + Send + Sync>,
}

impl OptionIntegerDyn {
    pub fn new(
        pending: std::sync::Arc<dyn Fn() -> i32 + Send + Sync>,
        request_set: std::sync::Arc<dyn Fn(i32) + Send + Sync>,
        changed: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
        name: std::sync::Arc<dyn Fn() -> Component + Send + Sync>,
    ) -> Self {
        Self {
            pending,
            request_set,
            changed,
            name,
        }
    }

    /// Upstream `Option.pendingValue()`.
    pub fn pending_value(&self) -> i32 {
        (self.pending)()
    }

    /// Upstream `Option.requestSet(value)`.
    pub fn request_set(&self, value: i32) {
        (self.request_set)(value)
    }

    /// Upstream `Option.changed()`.
    pub fn changed(&self) -> bool {
        (self.changed)()
    }

    /// Upstream `Option.name()`.
    pub fn name(&self) -> Component {
        (self.name)()
    }
}

/// Upstream `dev.isxander.yacl3.gui.OptionListWidget` handle.
#[derive(Clone, Copy, Debug)]
pub struct OptionListWidgetHandle(pub u64);

/// Upstream `dev.isxander.yacl3.gui.controllers.LabelController` marker.
#[derive(Clone, Copy, Debug)]
pub struct LabelControllerHandle(pub u64);

/// Upstream `dev.isxander.yacl3.api.controller.Controller` surface the
/// OptionListWidgetMixin matches on (`instanceof LabelController`).
pub enum ControllerRef {
    LabelController(LabelControllerHandle),
    Other,
}

/// Upstream `dev.isxander.yacl3.gui.AbstractWidget` surface the mixin reads.
#[derive(Clone, Copy, Debug)]
pub struct AbstractWidgetSurface {
    /// Upstream `AbstractWidget.getDimension()` result.
    pub dimension: DimensionI32,
}

impl AbstractWidgetSurface {
    /// Upstream `getDimension()`.
    pub fn get_dimension(&self) -> DimensionI32 {
        self.dimension
    }
}

/// Upstream `net.minecraft.client.gui.components.ContainerObjectSelectionList.Entry<?>`
/// self view the render callbacks receive; the mixin re-checks the concrete
/// entry kind's `isViewable()` on it.
#[derive(Clone, Copy, Debug)]
pub struct ContainerEntrySelf {
    /// Upstream `((OptionListWidget.OptionEntry) self).isViewable()` (or the
    /// `GroupSeparatorEntry` equivalent).
    pub is_viewable: bool,
}

/// Upstream `net.minecraft.client.gui.narration.NarratableEntry` surface.
pub struct NarratableEntryRef;

/// Upstream `OptionListEntryExtensionDuck.BeforeRenderCallback`
/// (`ContainerObjectSelectionList.Entry<?> self, GuiGraphicsExtractor context,
/// int x, int y, int width, int height, int mouseX, int mouseY, boolean
/// hovered, float tickDelta`).
pub type BeforeRenderCallback = std::rc::Rc<
    dyn Fn(ContainerEntrySelf, &mut GuiGraphics, i32, i32, i32, i32, i32, i32, bool, f32),
>;

/// Upstream `OptionListEntryExtensionDuck.AfterRenderCallback` (same shape).
pub type AfterRenderCallback = std::rc::Rc<
    dyn Fn(ContainerEntrySelf, &mut GuiGraphics, i32, i32, i32, i32, i32, i32, bool, f32),
>;

/// Upstream `OptionListWidget.Entry` children view the mixin walks.
pub enum OptionListChild {
    /// Upstream `child instanceof OptionListWidget.OptionEntry`.
    OptionEntry {
        /// Upstream `entry.option.controller()`.
        controller: ControllerRef,
        /// Upstream `entry.widget`.
        widget: AbstractWidgetSurface,
        /// The entry as its duck, when it extends
        /// `OptionListEntryExtensionDuck`.
        duck: Option<std::rc::Rc<dyn crate::mixin::duck::OptionListEntryExtensionDuck>>,
    },
    /// Upstream `child instanceof OptionListWidget.GroupSeparatorEntry`.
    GroupSeparatorEntry {
        /// The entry as its duck, when it extends
        /// `OptionListEntryExtensionDuck`.
        duck: Option<std::rc::Rc<dyn crate::mixin::duck::OptionListEntryExtensionDuck>>,
    },
    /// Any other entry kind.
    Other,
}

/// Upstream `Option.<T>createBuilder()`'s starting builder state: the YACL
/// engine surface `createOption` and friends drive, carried here until the
/// YACL engine port lands. It stores nothing and builds a fresh
/// `OptionHandleT`.
pub struct PlainOptionBuilderDelegate<T> {
    _t: std::marker::PhantomData<T>,
}

impl<T> Default for PlainOptionBuilderDelegate<T> {
    fn default() -> Self {
        PlainOptionBuilderDelegate {
            _t: std::marker::PhantomData,
        }
    }
}

impl<T> OptionBuilderDelegate<T> for PlainOptionBuilderDelegate<T>
where
    T: Clone + 'static,
{
    fn yacl_name(&mut self, _name: &Component) {}
    fn custom_controller(&mut self, _control: &ControllerFn<T>) {}
    fn set_available(&mut self, _available: bool) {}
    fn set_description(&mut self, _description: &OptionDescriptionHandle) {}
    fn add_listeners(&mut self, _listeners: Vec<EventListener<T>>) {}
    fn set_description_fn(&mut self, _f: &DescriptionFn<T>) {}
    fn add_listener(&mut self, _listener: EventListener<T>) {}
    fn set_controller(&mut self, _controller_builder: &ControllerBuilderFn<T>) {}
    fn add_flag(&mut self, _flag: &[OptionFlag]) {}
    fn set_state_manager(&mut self, _state_manager: &StateManagerHandle) {}
    fn build(&mut self) -> OptionHandleT<T> {
        OptionHandleT {
            id: next_option_id(),
            _t: std::marker::PhantomData,
        }
    }
}

/// Upstream `dev.isxander.yacl3.api.ListOption.Builder<String>` chain
/// surface (stub stage: setters record nothing until the YACL engine port
/// lands).
impl ListOptionBuilderHandle {
    /// Upstream `name(Component)`.
    pub fn name(&mut self, _name: Component) -> &mut Self {
        self
    }

    /// Upstream `description(OptionDescription)`.
    pub fn description(&mut self, _description: OptionDescriptionHandle) -> &mut Self {
        self
    }

    /// Upstream `state(StateManager<T>)`.
    pub fn state(&mut self, _state: StateManagerHandle) -> &mut Self {
        self
    }

    /// Upstream `listener(BiConsumer<ListOption<T>, T>)` (the ported call
    /// sites pass the `option.applyValue()` listener; the stub drops it).
    pub fn listener(&mut self, _listener: Box<dyn Fn() + Send + Sync>) -> &mut Self {
        self
    }

    /// Upstream `controller(Function<Option<T>, ControllerBuilder<T>>)`.
    pub fn controller(
        &mut self,
        _controller_builder: Box<dyn Fn() -> ControllerBuilderHandle + Send + Sync>,
    ) -> &mut Self {
        self
    }

    /// Upstream `initial(T)`.
    pub fn initial(&mut self, _initial: String) -> &mut Self {
        self
    }

    /// Upstream `collapsed(boolean)` (the stub stage records nothing until the
    /// YACL engine port lands).
    pub fn collapsed(&mut self, _collapsed: bool) -> &mut Self {
        self
    }

    /// Upstream `minimumNumberOfEntries(int)`.
    pub fn minimum_number_of_entries(&mut self, _minimum: usize) -> &mut Self {
        self
    }

    /// Upstream `maximumNumberOfEntries(int)`.
    pub fn maximum_number_of_entries(&mut self, _maximum: usize) -> &mut Self {
        self
    }

    /// Upstream `Option.setAvailable(boolean)` (stub stage).
    pub fn set_available(&self, _available: bool) -> &Self {
        self
    }

    /// Upstream `ListOptionDuck.betterclouds$setForceExpanded(boolean)`
    /// (stub stage).
    pub fn betterclouds_set_force_expanded(&self, _force_expanded: bool) -> &Self {
        self
    }

    /// Upstream `ListOptionDuck.betterclouds$setCollapsed(boolean)`
    /// (stub stage).
    pub fn betterclouds_set_collapsed(&self, _collapsed: bool) -> &Self {
        self
    }
}

// ===== ShaderPresetGUI seam additions (upstream `config/gui/ShaderPresetGUI.java`) =====

/// The ported engine's per-option runtime state. Upstream the YACL engine
/// holds it on each `Option` instance; the ported handles are opaque ids, so
/// the state lives here, keyed by the handle id.
pub struct OptionState {
    /// Upstream the binding getter (`Supplier<T>`).
    pub get: Box<dyn Fn() -> Box<dyn std::any::Any + Send> + Send + Sync>,
    /// Upstream the binding setter (`Consumer<T>`), `None` when the option
    /// was built without a binding.
    pub set: Option<Box<dyn Fn(&(dyn std::any::Any + Send)) + Send + Sync>>,
    /// Upstream the option's `available` flag.
    pub available: std::sync::atomic::AtomicBool,
    /// Upstream the pending value `requestSet` stashed before `applyValue`.
    pub requested: std::sync::Mutex<Option<Box<dyn std::any::Any + Send>>>,
}

static OPTION_STATES: std::sync::Mutex<Option<std::collections::HashMap<u64, std::sync::Arc<OptionState>>>> =
    std::sync::Mutex::new(None);

static NEXT_OPTION_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// The next fresh option handle id (upstream the engine allocates one per
/// option).
pub fn next_option_id() -> u64 {
    NEXT_OPTION_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Registers an option's binding state under its handle id (upstream the
/// engine does this as part of building the option). The ported engine's
/// option values are the `Send` primitives, `String` and `Color`.
pub fn register_option_state<T: Clone + Send + 'static>(id: u64, binding: Option<&Binding<T>>) {
    let Some(binding) = binding else {
        return;
    };
    let Binding::Generic { getter, setter, def: _ } = binding;
    let getter = getter.clone();
    let setter = setter.clone();
    let get: Box<dyn Fn() -> Box<dyn std::any::Any + Send> + Send + Sync> =
        Box::new(move || Box::new(getter()));
    let set: Box<dyn Fn(&(dyn std::any::Any + Send)) + Send + Sync> = {
        let s = setter.clone();
        Box::new(move |v: &(dyn std::any::Any + Send)| {
            if let Some(v) = v.downcast_ref::<T>() {
                s(v);
            }
        })
    };
    let mut guard = OPTION_STATES.lock().unwrap();
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    map.insert(
        id,
        std::sync::Arc::new(OptionState {
            get,
            set: Some(set),
            available: std::sync::atomic::AtomicBool::new(true),
            requested: std::sync::Mutex::new(None),
        }),
    );
}

/// The mixin-duck description state the engine reads through the owning
/// option (upstream the mixins inject the description onto the option /
/// controller instances; the ported handles are ids, so it lives here).
#[derive(Default)]
pub struct DuckDescriptionState {
    /// `betterclouds$setDescription` (a replace).
    pub set: Option<OptionDescriptionHandle>,
    /// `betterclouds$appendToDescription` (appends).
    pub appended: Vec<OptionDescriptionHandle>,
}

static DUCK_DESCRIPTIONS: std::sync::Mutex<Option<std::collections::HashMap<u64, DuckDescriptionState>>> =
    std::sync::Mutex::new(None);

/// Upstream `StringControllerDuck.betterclouds$setDescription` /
/// `OptionDuck.betterclouds$setDescription`.
pub fn duck_description_set(id: u64, description: OptionDescriptionHandle) {
    let mut guard = DUCK_DESCRIPTIONS.lock().unwrap();
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    map.entry(id).or_default().set = Some(description);
}

/// Upstream `OptionDuck.betterclouds$appendToDescription`.
pub fn duck_description_append(id: u64, description: OptionDescriptionHandle) {
    let mut guard = DUCK_DESCRIPTIONS.lock().unwrap();
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    map.entry(id).or_default().appended.push(description);
}

/// Upstream `dev.isxander.yacl3.api.OptionGroup.Builder` (stub stage).
#[derive(Clone, Debug)]
pub struct OptionGroupBuilder {
    /// Upstream the builder's name.
    pub name: Option<Component>,
    /// Upstream the builder's description.
    pub description: Option<OptionDescriptionHandle>,
    /// Upstream the builder's collapsed flag.
    pub collapsed: Option<bool>,
}

impl OptionGroupBuilder {
    /// Upstream `OptionGroup.createBuilder()`.
    pub fn create_builder() -> Self {
        Self { name: None, description: None, collapsed: None }
    }

    /// Upstream `name(Component)`.
    pub fn name(mut self, name: Component) -> Self {
        self.name = Some(name);
        self
    }

    /// Upstream `description(OptionDescription)`.
    pub fn description(mut self, description: OptionDescriptionHandle) -> Self {
        self.description = Some(description);
        self
    }

    /// Upstream `collapsed(boolean)`.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }
}

/// Upstream `java.awt.Color` restricted to the surface the config GUI uses:
/// the (float, float, float) constructor and the int getters.
#[derive(Clone, Copy, Debug)]
pub struct Color {
    /// Upstream the 0..255 component (`getRed()` returns int).
    pub red: i32,
    pub green: i32,
    pub blue: i32,
}

impl Color {
    /// Upstream `new Color(float r, float g, float b)`: each component maps
    /// through `(int) (v * 255.0f + 0.5f)`.
    pub fn new_float(r: f32, g: f32, b: f32) -> Self {
        let conv = |v: f32| (v * 255.0 + 0.5) as i32;
        Color {
            red: conv(r),
            green: conv(g),
            blue: conv(b),
        }
    }

    /// Upstream `getRed()`.
    pub fn get_red(&self) -> i32 {
        self.red
    }

    /// Upstream `getGreen()`.
    pub fn get_green(&self) -> i32 {
        self.green
    }

    /// Upstream `getBlue()`.
    pub fn get_blue(&self) -> i32 {
        self.blue
    }
}

/// Upstream `net.minecraft.ChatFormatting` (the color codes the config GUI
/// styles with; only GRAY is referenced).
pub enum ChatFormatting {
    /// Upstream `ChatFormatting.GRAY`.
    Gray,
}

impl ChatFormatting {
    /// Upstream the formatting code character sequence.
    pub fn code(&self) -> &'static str {
        match self {
            ChatFormatting::Gray => "\u{a7}7",
        }
    }
}

/// Upstream `net.minecraft.network.chat.ClickEvent` (the two variants the
/// commands use).
#[derive(Clone, Debug, PartialEq)]
pub enum ClickEvent {
    /// Upstream `ClickEvent.RunCommand`.
    RunCommand(String),
    /// Upstream `ClickEvent.OpenFile`.
    OpenFile(String),
}

/// Upstream `net.minecraft.network.chat.Style` (the fields the config GUI's
/// `withStyle` lambdas and the command components touch).
#[derive(Default)]
pub struct Style {
    /// Upstream `Style.color`.
    pub color: Option<ChatFormatting>,
    /// Upstream `Style.italic`.
    pub italic: bool,
    /// Upstream `Style.strikethrough`.
    pub strikethrough: bool,
    /// Upstream `Style.underlined`.
    pub underline: bool,
    /// Upstream `Style.clickEvent` (the engine resolves the action; the flat
    /// string does not carry it).
    pub click_event: Option<ClickEvent>,
}

impl Style {
    /// Upstream `Style.withColor(ChatFormatting)`.
    pub fn with_color(&mut self, color: ChatFormatting) -> &mut Self {
        self.color = Some(color);
        self
    }

    /// Upstream `Style.withItalic(Boolean)`.
    pub fn with_italic(&mut self, italic: bool) -> &mut Self {
        self.italic = italic;
        self
    }

    /// Upstream `Style.withStrikethrough(Boolean)`.
    pub fn with_strikethrough(&mut self, strikethrough: bool) -> &mut Self {
        self.strikethrough = strikethrough;
        self
    }

    /// Upstream `Style.withUnderlined(Boolean)`.
    pub fn with_underlined(&mut self, underlined: bool) -> &mut Self {
        self.underline = underlined;
        self
    }

    /// Upstream `Style.withClickEvent(ClickEvent)`.
    pub fn with_click_event(&mut self, click_event: ClickEvent) -> &mut Self {
        self.click_event = Some(click_event);
        self
    }
}

impl Component {
    /// Upstream `Component.append(Component)`.
    pub fn append(&self, other: &Component) -> Self {
        Component(format!("{}{}", self.0, other.0))
    }

    /// Upstream `Component.withStyle(UnaryOperator<Style>)`. The ported
    /// `Component` is a flat string, so the style rides along as the leading
    /// `\u{a7}` formatting codes (what the vanilla renderer reads).
    pub fn with_style(&self, f: impl FnOnce(&mut Style) -> &mut Style) -> Self {
        let mut style = Style::default();
        f(&mut style);
        let mut codes = String::new();
        if let Some(color) = &style.color {
            codes.push_str(color.code());
        }
        if style.italic {
            codes.push_str("\u{a7}o");
        }
        if style.strikethrough {
            codes.push_str("\u{a7}m");
        }
        if style.underline {
            codes.push_str("\u{a7}n");
        }
        Component(format!("{}{}", codes, self.0))
    }
}

/// Upstream `dev.isxander.yacl3.gui.controllers.slider.IntegerSliderController`'s
/// `Function<Integer, Component>` formatter.
pub type IntFormatFn = Box<dyn Fn(i32) -> Component + Send>;

/// Upstream `new IntegerSliderController(opt, min, max, step[, format])`.
pub fn integer_slider_controller(
    _opt: &OptionHandleT<i32>,
    _min: i32,
    _max: i32,
    _step: i32,
    _format: Option<IntFormatFn>,
) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `new TickBoxController(opt)`.
pub fn tick_box_controller(_opt: &OptionHandleT<bool>) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `new ColorController(opt)`.
pub fn color_controller(_opt: &OptionHandleT<Color>) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `new StringController(opt)`.
pub fn string_controller(_opt: &OptionHandleT<String>) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `dev.isxander.yacl3.api.controller.StringControllerBuilder.create()`.
pub fn string_controller_builder_create() -> ControllerBuilderHandle {
    ControllerBuilderHandle(0)
}

/// Upstream a controller `FormatFunction<Float, Component>`.
pub type ControllerFormatFn = fn(f32) -> Component;

/// Upstream `dev.isxander.yacl3.gui.controllers.string.number.FloatFieldController`
/// constructor (`new FloatFieldController(opt, min, max, format)`).
pub fn float_field_controller(
    _opt: &OptionHandleT<f32>,
    _min: f32,
    _max: f32,
    _format: Option<ControllerFormatFn>,
) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `dev.isxander.yacl3.gui.controllers.slider.FloatSliderController`
/// constructor (`new FloatSliderController(opt, min, max, step[, format])`).
pub fn float_slider_controller(
    _opt: &OptionHandleT<f32>,
    _min: f32,
    _max: f32,
    _step: f32,
    _format: Option<ControllerFormatFn>,
) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `dev.isxander.yacl3.api.LabelOption.create(Component text)` (a
/// `LabelOption` is an `Option<String>`).
pub fn label_option_create(_text: Component) -> OptionHandleT<String> {
    OptionHandleT {
        id: next_option_id(),
        _t: std::marker::PhantomData,
    }
}

/// Upstream `LabelOption.createBuilder().state(StateManager<T>).build()` over a
/// non-`String` state (the noise preset label's state is the
/// `configLabelString` component).
pub fn label_option_create_with_state<T: Clone + Send + 'static>(
    _text: Component,
    binding: &Binding<T>,
) -> OptionHandleT<T> {
    let handle = OptionHandleT {
        id: next_option_id(),
        _t: std::marker::PhantomData,
    };
    register_option_state(handle.id, Some(binding));
    handle
}

/// Upstream `dev.isxander.yacl3.gui.controllers.BooleanController`'s
/// `Function<Boolean, Component>` text supplier.
pub type BoolTextFn = Box<dyn Fn(bool) -> Component + Send>;

/// Upstream `new BooleanController(opt, textSupplier, colored)`.
pub fn boolean_controller(
    _opt: &OptionHandleT<bool>,
    _text: Option<BoolTextFn>,
    _colored: bool,
) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `new EnumController<>(opt, Config.TimeSource.class)` (the YACL
/// enum controller renders each constant's translatable name; the ported
/// handle carries the variant labels for the engine-integration stage).
pub fn enum_controller<T>(
    _opt: &OptionHandleT<T>,
    _variants: &'static [&'static str],
) -> ControllerHandle {
    ControllerHandle(0)
}

/// Upstream `dev.isxander.yacl3.api.ConfigCategory.Builder`. `id` stands in
/// for the builder's object identity: `ConfigGUI.listOptions` keys the noise
/// list option on the noise category's builder and `assemble` re-reads it.
#[derive(Clone, Debug)]
pub struct ConfigCategoryBuilder {
    pub id: u64,
    /// Upstream the builder's name.
    pub name: Option<Component>,
}

impl ConfigCategoryBuilder {
    /// Upstream `ConfigCategory.createBuilder()`.
    pub fn create_builder() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::SeqCst),
            name: None,
        }
    }

    /// Upstream `name(Component)`.
    pub fn name(mut self, name: Component) -> Self {
        self.name = Some(name);
        self
    }
}

/// Upstream `dev.isxander.yacl3.api.ConfigCategory` handle (engine surface).
pub struct ConfigCategoryHandle(pub u64);

/// Upstream `ConfigCategory.Builder.group(OptionGroup)` (the built group
/// rides into the engine-integration stage).
pub fn config_category_builder_group(
    _builder: &mut ConfigCategoryBuilder,
    _group: OptionGroupHandle,
) {
}

/// Upstream `ConfigCategory.Builder.group(ListOption.Builder)` (the noise
/// list option's group; engine-integration stage).
pub fn config_category_builder_group_list_option(
    _builder: &mut ConfigCategoryBuilder,
    _group: ListOptionBuilderHandle,
) {
}

/// Upstream `ConfigCategory.Builder.build()`.
pub fn config_category_builder_build(_builder: &ConfigCategoryBuilder) -> ConfigCategoryHandle {
    ConfigCategoryHandle(0)
}

/// Upstream `OptionGroup.Builder.options(Collection<? extends Option<?>>)`
/// (the options ride into the engine-integration stage with the group).
pub fn option_group_builder_options<T>(_builder: &mut OptionGroupBuilder, _options: Vec<T>) {}

/// Upstream `OptionGroup.Builder.build()` (YACL surface).
pub fn option_group_builder_build(_builder: &OptionGroupBuilder) -> OptionGroupHandle {
    OptionGroupHandle(0)
}

/// Upstream `dev.isxander.yacl3.api.YetAnotherConfigLib.Builder` surface
/// `ConfigGUI.assemble` drives.
#[derive(Default)]
pub struct YetAnotherConfigLibBuilder {
    /// Upstream the save action.
    pub save: Option<Box<dyn FnOnce() + Send>>,
    /// Upstream `initConsumer` (better-clouds never sets it).
    pub init_consumer: Option<Box<dyn Fn() + Send>>,
    /// Upstream the title.
    pub title: Option<Component>,
    /// Upstream the registered categories.
    pub categories: Vec<ConfigCategoryHandle>,
}

impl YetAnotherConfigLibBuilder {
    /// Upstream `save(Runnable)`.
    pub fn save(&mut self, action: Box<dyn FnOnce() + Send>) -> &mut Self {
        self.save = Some(action);
        self
    }

    /// Upstream `title(Component)`.
    pub fn title(&mut self, title: Component) -> &mut Self {
        self.title = Some(title);
        self
    }

    /// Upstream `category(ConfigCategory)`.
    pub fn category(&mut self, category: ConfigCategoryHandle) -> &mut Self {
        self.categories.push(category);
        self
    }
}

/// Upstream YACL's `ConfigHandler` handle (`ConfigManager.handler()`).
pub struct ConfigHandlerHandle(pub u64);

/// Upstream `ConfigManager.handler()` (YACL's handler holding the defaults
/// and live config pair; engine-integration stage).
pub fn config_manager_handler() -> ConfigHandlerHandle {
    ConfigHandlerHandle(0)
}

/// Upstream `ConfigManager.handler().save()` (the handler persists the live
/// config; engine-integration stage).
pub fn config_manager_handler_save() {}

/// Upstream `ConfigManager.handler().load()` (the handler reloads the live
/// config; engine-integration stage).
pub fn config_manager_handler_load() {}

/// Upstream `dev.isxander.yacl3.api.YetAnotherConfigLib` (the built config).
#[derive(Default)]
pub struct YetAnotherConfigLib {
    /// Upstream the `save()` action registered on the builder
    /// (`saveFunction()`).
    pub save_function: Option<Box<dyn Fn() + Send>>,
    /// Upstream `initConsumer` (better-clouds never sets it;
    /// engine-integration stage).
    pub init_consumer: Option<Box<dyn Fn() + Send>>,
    /// Upstream the registered categories (`categories()`).
    pub categories: Vec<ConfigCategoryHandle>,
}

impl YetAnotherConfigLib {
    /// Upstream `saveFunction().run()`.
    pub fn run_save_function(&self) {
        if let Some(save) = &self.save_function {
            save();
        }
    }

    /// Upstream `categories()`.
    pub fn categories(&self) -> &[ConfigCategoryHandle] {
        &self.categories
    }
}

/// Upstream `YetAnotherConfigLib.create(ConfigHandler, BiConsumer)` (the YACL
/// build entry: runs the assemble lambda over a fresh builder, with the
/// handler's save as the default `saveFunction`).
pub fn yet_another_config_lib_create(
    _handler: ConfigHandlerHandle,
    assemble: impl FnOnce(&mut YetAnotherConfigLibBuilder),
) -> YetAnotherConfigLib {
    let mut builder = YetAnotherConfigLibBuilder::default();
    assemble(&mut builder);
    YetAnotherConfigLib {
        // Upstream the save `Runnable` is the builder's `save()` action when one
        // was registered, else the handler's save; the ported action is
        // `FnOnce` (it consumes the sub-GUIs), so the `Fn` wrapper runs it once.
        save_function: Some(match builder.save {
            Some(action) => {
                let action = std::sync::Mutex::new(Some(action));
                let wrapped: Box<dyn Fn() + Send> = Box::new(move || {
                    if let Some(f) = action.lock().unwrap().take() {
                        f();
                    }
                });
                wrapped
            }
            None => Box::new(config_manager_handler_save),
        }),
        init_consumer: builder.init_consumer,
        categories: builder.categories,
    }
}

/// Upstream `net.minecraft.client.gui.navigation.ScreenRectangle` (the
/// position + size surface ConfigScreen touches).
#[derive(Clone, Copy, Debug)]
pub struct ScreenRectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRectangle {
    /// Upstream `new ScreenRectangle(x, y, width, height)`.
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self { x, y, width, height }
    }

    /// Upstream `top()`.
    pub fn top(&self) -> i32 {
        self.y
    }

    /// Upstream `bottom()`.
    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }
}

/// Upstream `Minecraft.getInstance().level == null` (engine surface; the
/// engine injects the real level state).
pub fn minecraft_level_is_null() -> bool {
    true
}

/// Upstream `dev.isxander.yacl3.api.utils.OptionUtils.consumeOptions(config,
/// consumer)` (walks every option in the built config, short-circuiting on
/// `true`). The built config's category handles do not carry the option
/// surface yet (engine-integration stage), so the walk visits nothing.
pub fn option_utils_consume_options(_config: &YetAnotherConfigLib, _consumer: &mut dyn FnMut(u64) -> bool) {}

/// Identity proxy for `Tab` widget instances (CategoryTab / PlaceholderTab).
pub fn next_tab_handle() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Identity proxy for `TabManager` instances.
pub fn next_tab_manager_handle() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Upstream `net.minecraft.client.gui.components.Button` handle.
#[derive(Clone, Copy, Debug)]
pub struct ButtonHandle(pub u64);

/// Identity proxy for `Button` widget instances.
pub fn next_button_handle() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
