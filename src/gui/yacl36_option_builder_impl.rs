//! Upstream `gui/YACL36OptionBuilderImpl.java`: the YACL 3.6 implementation
//! of `YACLOptionBuilder`. Control flow, listener mapping and the
//! instant/binding state-manager choice are 1:1.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::Arc;

use crate::gui::yacl_option_builder::YACLOptionBuilder;
use crate::gui::yacl_seam::{
    state_manager_create_instant, state_manager_create_simple, Binding, Component,
    ControllerBuilderFn, ControllerFn, DescriptionFn, EventListener, Listener, OptionEvent,
    OptionFlag, OptionHandleT, OptionBuilderDelegate, OptionDescriptionHandle, StateManagerHandle,
    register_option_state,
};

pub struct YACL36OptionBuilderImpl<T> {
    /// Upstream `Option.Builder<T> delegate`.
    delegate: Box<dyn OptionBuilderDelegate<T>>,
    /// Upstream `private boolean instant`.
    instant: bool,
    /// Upstream `private Binding<T> binding` (nullable upstream).
    binding: Option<Binding<T>>,
}

impl<T: Clone + 'static> YACL36OptionBuilderImpl<T> {
    /// Upstream constructor.
    pub fn new(delegate: Box<dyn OptionBuilderDelegate<T>>) -> Self {
        Self {
            delegate,
            instant: false,
            binding: None,
        }
    }
}

impl<T: Clone + Send + 'static> YACLOptionBuilder<T> for YACL36OptionBuilderImpl<T> {
    fn name(&mut self, name: Component) -> &mut Self {
        self.delegate.yacl_name(&name);
        self
    }

    fn custom_controller(&mut self, control: ControllerFn<T>) -> &mut Self {
        self.delegate.custom_controller(&control);
        self
    }

    fn available(&mut self, available: bool) -> &mut Self {
        self.delegate.set_available(available);
        self
    }

    fn build(&mut self) -> OptionHandleT<T> {
        if self.instant {
            let Some(binding) = &self.binding else {
                panic!("Cannot build option with instant when binding is not set");
            };
            let state_manager: StateManagerHandle = state_manager_create_instant(binding);
            self.delegate.set_state_manager(&state_manager);
        } else {
            self.delegate
                .set_state_manager(&state_manager_create_simple(self.binding.as_ref()));
        }
        let handle = self.delegate.build();
        // The port registers the option's binding state under the fresh handle
        // id (upstream the engine does this as part of building the option).
        register_option_state(handle.id, self.binding.as_ref());
        handle
    }

    fn description(&mut self, description: OptionDescriptionHandle) -> &mut Self {
        self.delegate.set_description(&description);
        self
    }

    fn listeners(&mut self, listeners: Vec<Listener<T>>) -> &mut Self {
        // upstream: delegate.addListeners(listeners.stream()
        //     .map(listener -> (OptionEventListener<T>) (opt, event) ->
        //             listener.accept(opt, opt.pendingValue())).toList());
        let mapped: Vec<EventListener<T>> = listeners
            .into_iter()
            .map(|listener| {
                let listener: Listener<T> = Box::new(listener);
                let listener: Listener<T> = Box::new(move |opt, value| listener(opt, value));
                Box::new(move |opt: &OptionHandleT<T>, _event: OptionEvent| {
                    listener(opt, &opt.pending_value())
                }) as EventListener<T>
            })
            .collect();
        self.delegate.add_listeners(mapped);
        self
    }

    fn description_fn(&mut self, t_option_description_function: DescriptionFn<T>) -> &mut Self {
        self.delegate.set_description_fn(&t_option_description_function);
        self
    }

    fn binding(&mut self, binding: Binding<T>) -> &mut Self {
        self.binding = Some(binding);
        self
    }

    fn listener(&mut self, listener: Listener<T>) -> &mut Self {
        // upstream: delegate.addListener((opt, event) -> listener.accept(opt, opt.pendingValue()));
        self.delegate.add_listener(Box::new(
            move |opt: &OptionHandleT<T>, _event: OptionEvent| listener(opt, &opt.pending_value()),
        ));
        self
    }

    fn controller(&mut self, controller_builder: ControllerBuilderFn<T>) -> &mut Self {
        self.delegate.set_controller(&controller_builder);
        self
    }

    fn binding_generic(
        &mut self,
        def: T,
        getter: Arc<dyn Fn() -> T + Send + Sync>,
        setter: Arc<dyn Fn(&T) + Send + Sync>,
    ) -> &mut Self {
        self.binding(Binding::generic(def, getter, setter));
        self
    }

    fn flag(&mut self, flag: &[OptionFlag]) -> &mut Self {
        self.delegate.add_flag(flag);
        self
    }

    fn instant(&mut self, instant: bool) -> &mut Self {
        self.instant = instant;
        self
    }
}
