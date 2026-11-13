//! Upstream `gui/YACLOptionBuilder.java`: the option-builder interface and
//! its static `create` factory. The interface ports as a trait; the only
//! implementation is `YACL36OptionBuilderImpl`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::Arc;

use crate::gui::yacl36_option_builder_impl::YACL36OptionBuilderImpl;
use crate::gui::yacl_seam::{
    Binding, Component, ControllerBuilderFn, ControllerFn, DescriptionFn, Listener, OptionFlag,
    OptionHandleT, OptionDescriptionHandle,
};

pub trait YACLOptionBuilder<T>: 'static {
    /// Upstream `name(Component)`.
    fn name(&mut self, name: Component) -> &mut Self;

    /// Upstream `customController(Function<Option<T>, Controller<T>> control)`.
    fn custom_controller(&mut self, control: ControllerFn<T>) -> &mut Self;

    /// Upstream `available(boolean)`.
    fn available(&mut self, available: bool) -> &mut Self;

    /// Upstream `build()`.
    fn build(&mut self) -> OptionHandleT<T>;

    /// Upstream `description(OptionDescription)`.
    fn description(&mut self, description: OptionDescriptionHandle) -> &mut Self;

    /// Upstream `listeners(Collection<BiConsumer<Option<T>, T>>)` (invoked
    /// upon changing the pending value).
    fn listeners(&mut self, listeners: Vec<Listener<T>>) -> &mut Self;

    /// Upstream `description(Function<T, OptionDescription>)` (the second
    /// overload; Rust names it `description_fn`).
    fn description_fn(&mut self, t_option_description_function: DescriptionFn<T>) -> &mut Self;

    /// Upstream `binding(Binding<T>)`.
    fn binding(&mut self, binding: Binding<T>) -> &mut Self;

    /// Upstream `listener(BiConsumer<Option<T>, T>)`.
    fn listener(&mut self, listener: Listener<T>) -> &mut Self;

    /// Upstream `controller(Function<Option<T>, ControllerBuilder<T>>)`.
    fn controller(&mut self, controller_builder: ControllerBuilderFn<T>) -> &mut Self;

    /// Upstream `binding(T def, Supplier<T> getter, Consumer<T> setter)`
    /// (the `Binding.generic` shorthand; Rust names it `binding_generic`).
    fn binding_generic(
        &mut self,
        def: T,
        getter: Arc<dyn Fn() -> T + Send + Sync>,
        setter: Arc<dyn Fn(&T) + Send + Sync>,
    ) -> &mut Self;

    /// Upstream `flag(OptionFlag...)`.
    fn flag(&mut self, flag: &[OptionFlag]) -> &mut Self;

    /// Upstream `instant(boolean)`.
    fn instant(&mut self, instant: bool) -> &mut Self;
}

/// Upstream static `YACLOptionBuilder.create(Option.Builder<T> delegate)`.
pub fn create<T: Clone + 'static>(
    delegate: Box<dyn crate::gui::yacl_seam::OptionBuilderDelegate<T>>,
) -> YACL36OptionBuilderImpl<T> {
    YACL36OptionBuilderImpl::new(delegate)
}
