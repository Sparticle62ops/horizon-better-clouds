//! Upstream `rendering/blaze3d/IrisFramebuffer.java`: the nested
//! framebuffer-binding stack used while Iris renders.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

use crate::compat::iris_compat;
use crate::util::log_seam;

type BindFn = Box<dyn Fn() + Send>;

fn bindings() -> &'static Mutex<VecDeque<BindFn>> {
    static BINDINGS: OnceLock<Mutex<VecDeque<BindFn>>> = OnceLock::new();
    BINDINGS.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Upstream `begin()` (binds through IrisCompat).
pub fn begin() {
    begin_with(Box::new(|| iris_compat::bind_framebuffer()));
}

/// Upstream `begin(Runnable bindFramebuffer)`.
pub fn begin_with(bind_framebuffer: BindFn) {
    bindings().lock().unwrap().push_back(bind_framebuffer);
}

/// Upstream `bind()`: `bindings.element().run()` (throws on empty upstream).
pub fn bind() {
    let mut b = bindings().lock().unwrap();
    let front = b.front_mut().expect("NoSuchElementException: bindings.element() on empty");
    front();
}

/// Upstream `end()`.
pub fn end() {
    let mut b = bindings().lock().unwrap();
    if b.is_empty() {
        log_seam::named("betterclouds")
            .error("there are more draw ends than begins. UH OH FORCING TO ZERO");
        return;
    }
    b.pop_back();
}

/// Upstream `isActive()`.
pub fn is_active() -> bool {
    !bindings().lock().unwrap().is_empty()
}
