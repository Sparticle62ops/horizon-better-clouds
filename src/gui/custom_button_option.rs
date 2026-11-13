//! Upstream `gui/CustomButtonOption.java`: the fire-and-forget button option.
//! The YACL `ButtonOption` interface surface ports method-for-method; the
//! controller/binding/state-manager wiring keeps the upstream construction.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cell::Cell;
use std::sync::{Arc, Weak};

use crate::gui::custom_action_controller::CustomActionController;
use crate::gui::yacl_seam::{
    ButtonOptionHandle, Component, OptionDescriptionHandle, StateManagerHandle, YaclScreen,
};

/// Upstream `BiConsumer<YACLScreen, ButtonOption>`; the ported type is the
/// concrete `CustomButtonOption`.
pub type ButtonAction =
    Arc<dyn Fn(&YaclScreen, &Arc<CustomButtonOption>) + Send + Sync>;

/// Upstream `CustomButtonOption.EmptyBinderImpl`.
pub struct EmptyBinderImpl;

impl EmptyBinderImpl {
    /// Upstream `getValue()`: `throw new UnsupportedOperationException()`.
    pub fn get_value(&self) -> ! {
        panic!("UnsupportedOperationException")
    }

    /// Upstream `setValue(...)`: empty body.
    pub fn set_value(&self, _value: ()) {}

    /// Upstream `defaultValue()`: `throw new UnsupportedOperationException()`.
    pub fn default_value(&self) -> ! {
        panic!("UnsupportedOperationException")
    }
}

pub struct CustomButtonOption {
    /// Upstream `Supplier<Component> name`.
    name: Arc<dyn Fn() -> Component + Send + Sync>,
    /// Upstream `OptionDescription description`.
    description: OptionDescriptionHandle,
    /// Upstream `BiConsumer<YACLScreen, ButtonOption> action`.
    action: ButtonAction,
    /// Upstream `Controller<...> controller = new CustomActionController(this)`.
    controller: CustomActionController,
    /// Upstream `Binding<...> binding = new EmptyBinderImpl()`.
    binding: EmptyBinderImpl,
    /// Upstream `StateManager<...> stateManager = StateManager.createImmutable(action)`.
    state_manager: StateManagerHandle,
    /// Upstream `private boolean available`.
    available: std::sync::atomic::AtomicBool,
}

impl CustomButtonOption {
    /// Upstream `public static CustomButtonOption.Builder createBuilder()`.
    pub fn create_builder() -> CustomButtonOptionBuilder {
        CustomButtonOptionBuilder {
            name: None,
            description: OptionDescriptionHandle::EMPTY,
            available: true,
            action: None,
        }
    }

    /// Upstream the constructor; the controller's option handle proxies `this`
    /// (changed() is always false, name() goes through the supplier).
    fn build(
        name: Arc<dyn Fn() -> Component + Send + Sync>,
        description: OptionDescriptionHandle,
        action: ButtonAction,
        available: bool,
    ) -> Arc<Self> {
        Arc::new_cyclic(|weak: &Weak<CustomButtonOption>| {
            let this = weak.clone();
            let name_for_handle = name.clone();
            let handle = ButtonOptionHandle::new(
                0,
                Arc::new(move || name_for_handle()),
                Arc::new(|| false),
            );
            let _ = this;
            Self {
                name,
                description,
                action,
                controller: CustomActionController::new(handle),
                binding: EmptyBinderImpl,
                state_manager: StateManagerHandle(0),
                available: std::sync::atomic::AtomicBool::new(available),
            }
        })
    }

    /// Upstream `stateManager()`.
    pub fn state_manager(&self) -> StateManagerHandle {
        self.state_manager
    }

    /// Upstream `addEventListener(...)`: intentionally empty.
    pub fn add_event_listener(&self, _listener: ()) {}

    /// Upstream `name()`: `return name.get()`.
    pub fn name(&self) -> Component {
        (self.name)()
    }

    /// Upstream `tooltip()`: `return description().text()`.
    pub fn tooltip(&self) -> Component {
        self.description().text()
    }

    /// Upstream `description()`.
    pub fn description(&self) -> &OptionDescriptionHandle {
        &self.description
    }

    /// Upstream `action()`.
    pub fn action(&self) -> &ButtonAction {
        &self.action
    }

    /// Upstream `available()`.
    pub fn available(&self) -> bool {
        self.available.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Upstream `setAvailable(boolean)`.
    pub fn set_available(&self, available: bool) {
        self.available.store(available, std::sync::atomic::Ordering::Relaxed);
    }

    /// Upstream `controller()`.
    pub fn controller(&self) -> &CustomActionController {
        &self.controller
    }

    /// Upstream `binding()`.
    pub fn binding(&self) -> &EmptyBinderImpl {
        &self.binding
    }

    /// Upstream `flags()`: `return ImmutableSet.of()`.
    pub fn flags(&self) -> () {
        ()
    }

    /// Upstream `changed()`: always false.
    pub fn changed(&self) -> bool {
        false
    }

    /// Upstream `pendingValue()`: `throw new UnsupportedOperationException()`.
    pub fn pending_value(&self) -> ! {
        panic!("UnsupportedOperationException")
    }

    /// Upstream `requestSet(...)`: `throw new UnsupportedOperationException()`.
    pub fn request_set(&self, _value: ()) -> ! {
        panic!("UnsupportedOperationException")
    }

    /// Upstream `applyValue()`: returns false.
    pub fn apply_value(&self) -> bool {
        false
    }

    /// Upstream `forgetPendingValue()`: empty body.
    pub fn forget_pending_value(&self) {}

    /// Upstream `requestSetDefault()`: empty body.
    pub fn request_set_default(&self) {}

    /// Upstream `isPendingValueDefault()`:
    /// `throw new UnsupportedOperationException()`.
    pub fn is_pending_value_default(&self) -> ! {
        panic!("UnsupportedOperationException")
    }

    /// Upstream `addListener(...)`: intentionally empty.
    pub fn add_listener(&self, _listener: ()) {}
}

/// Upstream `CustomButtonOption.Builder`.
pub struct CustomButtonOptionBuilder {
    name: Option<Arc<dyn Fn() -> Component + Send + Sync>>,
    description: OptionDescriptionHandle,
    available: bool,
    action: Option<ButtonAction>,
}

impl CustomButtonOptionBuilder {
    /// Upstream `name(Supplier<Component>)` with the
    /// `Validate.notNull(name, "`name` cannot be null")` check.
    pub fn name(mut self, name: Option<Arc<dyn Fn() -> Component + Send + Sync>>) -> Self {
        let Some(_) = &name else {
            panic!("`name` cannot be null");
        };
        self.name = name;
        self
    }

    /// Upstream `description(OptionDescription)`.
    pub fn description(mut self, description: Option<OptionDescriptionHandle>) -> Self {
        let Some(_) = &description else {
            panic!("`description` cannot be null");
        };
        self.description = description.unwrap();
        self
    }

    /// Upstream `action(BiConsumer<YACLScreen, ButtonOption>)`.
    pub fn action(mut self, action: Option<ButtonAction>) -> Self {
        let Some(_) = &action else {
            panic!("`action` cannot be null");
        };
        self.action = action;
        self
    }

    /// Upstream `available(boolean)`.
    pub fn available(mut self, available: bool) -> Self {
        self.available = available;
        self
    }

    /// Upstream `build()` with the two build-time null checks.
    pub fn build(self) -> Arc<CustomButtonOption> {
        let Some(name) = self.name else {
            panic!("`name` must not be null when building `Option`");
        };
        let Some(action) = self.action else {
            panic!("`action` must not be null when building `Option`");
        };
        CustomButtonOption::build(name, self.description, action, self.available)
    }
}
