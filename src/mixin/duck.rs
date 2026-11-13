//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream mixin duck interfaces (WorldDuck, BiomeManagerDuck,
//! TabNavigationWidgetExtensionDuck). The implementations live with the mixin
//! classes that add them (required::world_mixin via the ClientLevel seam).
//!

/// Upstream `mixin/duck/WorldDuck.java`.
pub trait WorldDuck {
    fn betterclouds_get_original_rain_gradient(&self, delta: f32) -> f32;
    fn betterclouds_get_original_thunder_gradient(&self, delta: f32) -> f32;
}

/// Upstream `mixin/duck/BiomeManagerDuck.java`.
pub trait BiomeManagerDuck {
    fn betterclouds_biome_seed(&self) -> i64;
}

/// Upstream `mixin/duck/TabNavigationWidgetExtensionDuck.java`.
pub trait TabNavigationWidgetExtensionDuck {
    fn betterclouds_set_render_background(&mut self, render_background: bool);
}

use crate::gui::yacl_seam::OptionDescriptionHandle;

/// Upstream `mixin/duck/OptionDuck.java`.
pub trait OptionDuck {
    fn betterclouds_set_description(&self, description: OptionDescriptionHandle);

    fn betterclouds_append_to_description(&self, description: OptionDescriptionHandle);
}

/// Upstream `mixin/duck/StringControllerDuck.java`.
pub trait StringControllerDuck {
    fn betterclouds_set_description(&self, description: OptionDescriptionHandle);
}

/// Upstream `mixin/duck/ListOptionDuck.java`.
pub trait ListOptionDuck {
    fn betterclouds_set_collapsed(&self, collapsed: bool);

    fn betterclouds_set_force_expanded(&self, force_expanded: bool);

    fn betterclouds_force_expanded(&self) -> bool;
}

/// Upstream `mixin/duck/CustomOptionListWidgetDuck.java`.
pub trait CustomOptionListWidgetDuck {
    fn betterclouds_apply_override(&mut self);
}

/// Upstream `mixin/duck/CustomCategoryTabDuck.java`.
pub trait CustomCategoryTabDuck {
    fn betterclouds_apply_override(&mut self);
}

use crate::gui::yacl_seam::{AfterRenderCallback, BeforeRenderCallback};

/// Upstream `mixin/duck/OptionListEntryExtensionDuck.java` and its nested
/// `BeforeRenderCallback` / `AfterRenderCallback` functional interfaces (the
/// callback types live on the seam). The default `betterclouds$setYPadding`
/// throws like the upstream default.
pub trait OptionListEntryExtensionDuck {
    fn betterclouds_on_before_render(&self, callback: BeforeRenderCallback);

    fn betterclouds_on_after_render(&self, callback: AfterRenderCallback);

    fn betterclouds_set_y_padding(&self, _padding: i32) {
        panic!("Not implemented");
    }

    fn betterclouds_get_y_padding(&self) -> i32 {
        0
    }

    fn betterclouds_set_expanded(&self, _expanded: bool) {}
}

/// The ported `Option` mixin duck: the state rides the option's handle id.
impl<T: Clone + 'static> OptionDuck for crate::gui::yacl_seam::OptionHandleT<T> {
    fn betterclouds_set_description(&self, description: crate::gui::yacl_seam::OptionDescriptionHandle) {
        crate::gui::yacl_seam::duck_description_set(self.id, description);
    }

    fn betterclouds_append_to_description(&self, description: crate::gui::yacl_seam::OptionDescriptionHandle) {
        crate::gui::yacl_seam::duck_description_append(self.id, description);
    }
}

/// The ported `StringController` carries no state of its own; the duck is
/// keyed by the owning option's id (the engine reads it through the option).
pub struct StringControllerDuckOf(pub u64);

impl StringControllerDuck for StringControllerDuckOf {
    fn betterclouds_set_description(&self, description: crate::gui::yacl_seam::OptionDescriptionHandle) {
        crate::gui::yacl_seam::duck_description_set(self.0, description);
    }
}
