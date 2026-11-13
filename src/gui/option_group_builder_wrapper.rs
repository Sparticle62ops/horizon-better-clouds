//! Upstream `gui/OptionGroupBuilderWrapper.java`: the record wrapping a
//! `ListOption.Builder<?>` as an `OptionGroup.Builder`. Every real builder
//! method throws `AssertionError`; only `build()` delegates.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::yacl_seam::{
    list_option_builder_build, Component, ListOptionBuilderHandle, OptionDescriptionHandle,
    OptionGroupHandle, OptionHandle,
};

#[derive(Clone)]
pub struct OptionGroupBuilderWrapper {
    /// Upstream record component `delegate`.
    pub delegate: ListOptionBuilderHandle,
}

impl OptionGroupBuilderWrapper {
    /// Upstream `name(Component)`: `throw new AssertionError()`.
    pub fn name(&mut self, _name: Component) -> &mut Self {
        panic!("AssertionError");
    }

    /// Upstream `description(OptionDescription)`.
    pub fn description(&mut self, _description: OptionDescriptionHandle) -> &mut Self {
        panic!("AssertionError");
    }

    /// Upstream `option(Option<?>)`.
    pub fn option(&mut self, _option: OptionHandle) -> &mut Self {
        panic!("AssertionError");
    }

    /// Upstream `options(Collection<? extends Option<?>>)`.
    pub fn options(&mut self, _options: Vec<OptionHandle>) -> &mut Self {
        panic!("AssertionError");
    }

    /// Upstream `collapsed(boolean)`.
    pub fn collapsed(&mut self, _collapsible: bool) -> &mut Self {
        panic!("AssertionError");
    }

    /// Upstream `build()`: `return delegate.build()`.
    pub fn build(&self) -> OptionGroupHandle {
        list_option_builder_build(&self.delegate)
    }
}
