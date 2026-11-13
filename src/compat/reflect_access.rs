//! Upstream `compat/ReflectAccess.java`: the shared reflection wrapper and
//! its `IncompatibleModDependencyException`. Horizon has no Java reflection,
//! so the wrapper carries the dependency name and the call surface; a failed
//! engine-seam call raises the same exception with the same message.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.


/// Upstream `ReflectAccess.IncompatibleModDependencyException`.
#[derive(Clone, Debug)]
pub struct IncompatibleModDependencyException {
    pub message: String,
    pub cause: Option<String>,
}

impl IncompatibleModDependencyException {
    /// Upstream `new IncompatibleModDependencyException(message, cause)`.
    pub fn with_cause(message: &str, cause: &str) -> Self {
        Self { message: message.to_string(), cause: Some(cause.to_string()) }
    }

    /// Upstream `new IncompatibleModDependencyException(message)`.
    pub fn new(message: &str) -> Self {
        Self { message: message.to_string(), cause: None }
    }

    /// Upstream `of(String dependencyName, Throwable cause)`.
    pub fn of(dependency_name: &str, cause: &str) -> Self {
        Self::with_cause(
            &format!(
                "Your versions of Better Clouds and {} are not compatible!",
                dependency_name
            ),
            cause,
        )
    }

    /// Upstream `of(String dependencyName, String message)`.
    pub fn of_message(dependency_name: &str, message: &str) -> Self {
        Self::new(&format!(
            "Your versions of Better Clouds and {} are not compatible! {}",
            dependency_name, message
        ))
    }
}

/// Upstream `ReflectAccess`: carries the dependency name the exception cites.
pub struct ReflectAccess {
    pub name: String,
}

impl ReflectAccess {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }

    /// Upstream `protected <T> T invoke(Object instance, Method m, Object...
    /// args)`: the engine seam performs the reflected call; an
    /// IllegalAccessException / InvocationTargetException / ClassCastException
    /// maps to `IncompatibleModDependencyException.of(name, e)`, which
    /// upstream throws.
    pub fn invoke<T, F>(&self, call: F) -> T
    where
        F: FnOnce() -> Result<T, String>,
    {
        match call() {
            Ok(value) => value,
            Err(cause) => {
                let e = IncompatibleModDependencyException::of(&self.name, &cause);
                panic!("{}", e.message)
            }
        }
    }
}
