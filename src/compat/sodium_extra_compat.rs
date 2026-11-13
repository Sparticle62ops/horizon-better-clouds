//! Upstream `compat/SodiumExtraCompat.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cell::Cell;

thread_local! {
    /// Upstream `ThreadLocal<Boolean> PREVENT_FOG_MODIFICATION =
    /// ThreadLocal.withInitial(() -> false)`.
    pub static PREVENT_FOG_MODIFICATION: Cell<bool> = const { Cell::new(false) };
}
