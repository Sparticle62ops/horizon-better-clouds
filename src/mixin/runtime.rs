//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream mixin classes under mixin/runtime/ (GlDebugMixin,
//! SimpleOptionAccessor). The yacl runtime mixins land with the YACL compat
//! stage.
//!

/// Upstream `GlDebugMixin.onDebugMessage`: injected at the TAIL of
/// `GlDebug.printDebugLog`, printing a stack trace for every debug message.
pub fn on_debug_message(_source: i32, _type: i32, _id: i32, _severity: i32, _length: i32, _message: i64, _user_param: i64) {
    print_debug_message_stacktrace();
}

/// Upstream `new Exception("Debug Message Stacktrace").printStackTrace()`.
fn print_debug_message_stacktrace() {
    use std::io::Write;
    let mut err = std::io::stderr().lock();
    let _ = writeln!(err, "Exception: Debug Message Stacktrace");
    let backtrace = std::backtrace::Backtrace::force_capture();
    let _ = writeln!(err, "{}", backtrace);
}

// Upstream `SimpleOptionAccessor`: the `<T> T getInitialValue()` accessor on
// `OptionInstance`. The surface lives on the OptionInstance seam
// (minecraft_seam::OptionInstance::get_initial_value); the mixin class itself
// carries no logic beyond the accessor.
