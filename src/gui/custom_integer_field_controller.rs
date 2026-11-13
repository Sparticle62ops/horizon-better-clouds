//! Upstream `gui/CustomIntegerFieldController.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::yacl_seam::{Component, OptionIntegerHandle};

/// Upstream `Function<Integer, Component>`.
pub type IntFormatter = Box<dyn Fn(i32) -> Component + Send>;

pub struct CustomIntegerFieldController {
    pub option: OptionIntegerHandle,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub formatter: Option<IntFormatter>,
}

impl CustomIntegerFieldController {
    /// Upstream `(Option<Integer> option, int min, int max, Function<Integer,
    /// Component> formatter)`.
    pub fn new(option: OptionIntegerHandle, min: i32, max: i32, formatter: IntFormatter) -> Self {
        Self {
            option,
            min: Some(min),
            max: Some(max),
            formatter: Some(formatter),
        }
    }

    /// Upstream `(Option<Integer> option, int min, int max)`.
    pub fn new_min_max(option: OptionIntegerHandle, min: i32, max: i32) -> Self {
        Self {
            option,
            min: Some(min),
            max: Some(max),
            formatter: None,
        }
    }

    /// Upstream `(Option<Integer> option, Function<Integer, Component> formatter)`.
    pub fn new_formatter(option: OptionIntegerHandle, formatter: IntFormatter) -> Self {
        Self {
            option,
            min: None,
            max: None,
            formatter: Some(formatter),
        }
    }

    /// Upstream `(Option<Integer> option)`.
    pub fn new_simple(option: OptionIntegerHandle) -> Self {
        Self {
            option,
            min: None,
            max: None,
            formatter: None,
        }
    }

    /// Upstream override `isInputValid(String input)`:
    /// `input.matches("-?\\d+|-|")` (full-string match; the trailing `|`
    /// adds the empty alternative).
    pub fn is_input_valid(&self, input: &str) -> bool {
        if input.is_empty() || input == "-" {
            return true;
        }
        let digits = input.strip_prefix('-').unwrap_or(input);
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
    }
}
