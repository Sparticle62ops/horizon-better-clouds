//! Upstream `config/gui/ConfigGUI.java`: the config screen's option
//! inventory and the package-private static helpers the config package's
//! screens call. The `ConfigGUI` struct itself (constructor + `assemble`)
//! and the four sub-screens of the same package (`ShaderPresetGUI`,
//! `NoisePresetGUI`, `SereneSeasonsGUI`, `DimensionsGUI`) land in the
//! following batches; this file currently carries the shared statics.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::better_clouds_static::MODID;
use crate::gui::yacl_option_builder::create as yacl_option_builder_create;
use crate::gui::yacl_option_builder::YACLOptionBuilder;
use crate::gui::yacl36_option_builder_impl::YACL36OptionBuilderImpl;
use crate::gui::yacl_seam::{label_option_create_with_state, 
    float_field_controller, float_slider_controller, label_option_create,
    string_controller_builder_create, state_manager_create_instant, Binding,
    Component, ControllerBuilderHandle, ControllerFormatFn, ListOptionBuilderHandle,
    OptionDescriptionHandle, OptionHandleT, PlainOptionBuilderDelegate,
};
use crate::minecraft_seam::{Identifier, OVERWORLD_IDENTIFIER, ResourceKeyHandle};
use crate::config::Config;
use crate::config::TimeSource;
use crate::gui::option_group_builder_wrapper::OptionGroupBuilderWrapper;
use std::collections::HashMap;
use crate::config_compat::SereneSeasonsConfig;
use std::sync::Mutex;
use std::sync::Arc;

use crate::config_compat::ShaderPresetConfig;
use crate::preset::NoisePresetConfig;
use crate::gui::custom_button_option::{CustomButtonOption, CustomButtonOptionBuilder};
use crate::gui::custom_integer_field_controller::CustomIntegerFieldController;
use crate::gui::select_dropdown_controller::SelectDropdownController;
use crate::gui::yacl_seam::{
    color_controller, integer_slider_controller, string_controller, tick_box_controller, Color,
    ControllerHandle,
    ChatFormatting, IntFormatFn, OptionGroupBuilder, OptionIntegerDyn, OptionIntegerHandle,
    YaclScreen,
};
use crate::mixin::duck::{OptionDuck, StringControllerDuck, StringControllerDuckOf};
use crate::config_seams_state as config_seams_state;
use crate::gui::yacl_seam::{
    boolean_controller, config_category_builder_build, config_category_builder_group,
    config_category_builder_group_list_option, config_manager_handler,
    config_manager_handler_save, enum_controller, option_group_builder_build,
    option_group_builder_options, yet_another_config_lib_create,
    BoolTextFn, ConfigCategoryBuilder, ConfigCategoryHandle, ScreenRef, YetAnotherConfigLibBuilder,
};
use crate::util::{clamp, Tuple};

/// Upstream `ConfigGUI.lang_key_prefix() = BetterCloudsStatic.MODID + ".config"`
/// (a class-initializer constant; the port derives it at each call).
pub fn lang_key_prefix() -> String {
    format!("{}.config", MODID)
}

/// Upstream `ConfigGUI.createOption(Class<T> typeClass, String key)`.
pub fn create_option<T: Clone + Send + 'static>(key: &str) -> YACL36OptionBuilderImpl<T> {
    create_option_desc(key, true)
}

/// Upstream `ConfigGUI.createOption(Class<T> ignoredTypeClass, String key,
/// boolean hasDescription)`.
pub fn create_option_desc<T: Clone + Send + 'static>(
    key: &str,
    has_description: bool,
) -> YACL36OptionBuilderImpl<T> {
    let mut builder =
        yacl_option_builder_create::<T>(Box::new(PlainOptionBuilderDelegate::default()));
    // Upstream `.name(optionLabel(key))`.
    YACLOptionBuilder::name(&mut builder, option_label(key));
    // Upstream `.instant(false)`.
    YACLOptionBuilder::instant(&mut builder, false);
    // Upstream `.listener((opt, _) -> opt.applyValue())`.
    YACLOptionBuilder::listener(
        &mut builder,
        Box::new(|opt: &OptionHandleT<T>, _: &T| {
            // Upstream `opt.applyValue()`.
            opt.apply_value();
        }),
    );
    if has_description {
        YACLOptionBuilder::description(
            &mut builder,
            OptionDescriptionHandle::of_single(option_description(key)),
        );
    }
    builder
}

/// Upstream `ConfigGUI.formatAsBlocksPerSecond(Float value)`.
pub fn format_as_blocks_per_second(value: f32) -> Component {
    Component::translatable_args(
        format!("{}.unit.blocks_per_second", lang_key_prefix()),
        &[format!("{:.1}", value * 20.0)],
    )
}

/// Upstream `ConfigGUI.formatAsPercent(float value)`.
pub fn format_as_percent(value: f32) -> Component {
    Component::translatable_args(
        format!("{}.unit.percent", lang_key_prefix()),
        &[format!("{}", (value * 100.0) as i32)],
    )
}

/// Upstream `ConfigGUI.formatAsTimes(float value)`.
pub fn format_as_times(value: f32) -> Component {
    Component::translatable_args(
        format!("{}.unit.times", lang_key_prefix()),
        &[format!("{:.2}", value)],
    )
}

/// Upstream `ConfigGUI.formatAsDays(float value)`.
pub fn format_as_days(value: f32) -> Component {
    Component::translatable_args("gui.days", &[format!("{:.2}", value)])
}

/// Upstream `ConfigGUI.formatAsDegrees(Float value)`.
pub fn format_as_degrees(value: f32) -> Component {
    Component::translatable_args(
        format!("{}.unit.degrees", lang_key_prefix()),
        &[format!("{:.0}", value)],
    )
}

/// Upstream `String.format("%,.2f", value)`'s locale grouping separator.
fn format_with_thousands(value: f32) -> String {
    let raw = format!("{:.2}", value);
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => (i.to_string(), f.to_string()),
        None => (raw, String::new()),
    };
    let negative = int_part.starts_with('-');
    let digits = if negative {
        int_part[1..].to_string()
    } else {
        int_part
    };
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if negative {
        grouped.insert(0, '-');
    }
    if frac_part.is_empty() {
        grouped
    } else {
        format!("{}.{}", grouped, frac_part)
    }
}

/// Upstream `ConfigGUI.formatAsTwoDecimals(Float value)`.
pub fn format_as_two_decimals(value: f32) -> Component {
    // Upstream `Component.literal(String.format("%,.2f", value)
    //     .replaceAll("[\u00a0\u202F]", " "))`.
    let text = format_with_thousands(value)
        .replace('\u{a0}', " ")
        .replace('\u{202f}', " ");
    Component::literal(text)
}

/// Upstream `ConfigGUI.categoryLabel(String key)`.
pub fn category_label(key: &str) -> Component {
    Component::translatable(format!("{}.category.{}", lang_key_prefix(), key))
}

/// Upstream `ConfigGUI.groupLabel(String key)`.
pub fn group_label(key: &str) -> Component {
    Component::translatable(format!("{}.group.{}", lang_key_prefix(), key))
}

/// Upstream `ConfigGUI.optionLabel(String key)`.
pub fn option_label(key: &str) -> Component {
    Component::translatable(format!("{}.entry.{}", lang_key_prefix(), key))
}

/// Upstream `ConfigGUI.optionDescription(String key)`.
pub fn option_description(key: &str) -> Component {
    Component::translatable(format!("{}.entry.{}.description", lang_key_prefix(), key))
}

/// Upstream `ConfigGUI.groupDescription(String key)`.
pub fn group_description(key: &str) -> Component {
    Component::translatable(format!("{}.group.{}.description", lang_key_prefix(), key))
}


// --- Upstream `config/gui/DimensionsGUI.java` ---

/// Upstream `config/gui/DimensionsGUI.java`: the compatibility "enabled
/// dimensions" list option. The port keeps `DimensionKey` (the string form)
/// as the stored value and carries the aliased `Config` through a shared
/// cell the closures capture.
pub struct DimensionsGUI {
    /// Upstream `public final ListOption.Builder<String> compatDimensionsListGroup`.
    pub compat_dimensions_list_group: ListOptionBuilderHandle,
    /// Upstream `private List<String> values` (the state closures keep it
    /// current; nothing else reads it on the current surface).
    #[allow(dead_code)]
    values: Arc<Mutex<Vec<String>>>,
}

impl DimensionsGUI {
    /// Upstream `public DimensionsGUI(Config defaults, Config config)`.
    pub fn new(defaults: &Config, config: Arc<Mutex<Config>>) -> Self {
        // Upstream `values = config.enabledDimensions.stream()
        //     .map(key -> key.identifier().toString()).toList()`; `DimensionKey`
        // is already the string form, so the port clones the keys.
        let values = Arc::new(Mutex::new(config.lock().unwrap().enabled_dimensions.clone()));
        let getter_values = values.clone();
        let setter_values = values.clone();
        let setter_config = config.clone();
        // Upstream `.state(StateManager.createInstant(
        //     defaults.enabledDimensions.stream().map(key -> key.identifier().toString()).toList(),
        //     () -> values, this::setValues))`.
        let binding = Binding::generic(
            defaults.enabled_dimensions.clone(),
            Arc::new(move || getter_values.lock().unwrap().clone()),
            Arc::new(move |new_values: &Vec<String>| {
                *setter_values.lock().unwrap() = new_values.clone();
                Self::set_values(&setter_config, new_values.clone());
            }),
        );
        let mut builder = ListOptionBuilderHandle(0);
        builder
            // Upstream `.name(groupLabel("compat.dimensions"))`.
            .name(group_label("compat.dimensions"))
            // Upstream `.description(OptionDescription.of(groupDescription("compat.dimensions")))`.
            .description(OptionDescriptionHandle::of_single(group_description(
                "compat.dimensions",
            )))
            .state(state_manager_create_instant(&binding))
            // Upstream `.listener((option, _) -> option.applyValue())`.
            .listener(Box::new(|| {}))
            // Upstream `.controller(StringControllerBuilder::create)`.
            .controller(Box::new(string_controller_builder_create))
            // Upstream `.initial(BuiltinDimensionTypes.OVERWORLD.identifier().toString())`.
            .initial(OVERWORLD_IDENTIFIER.to_string());
        DimensionsGUI {
            compat_dimensions_list_group: builder,
            values,
        }
    }

    /// Upstream `private void setValues(List<String> values)` (instance
    /// method upstream; the port runs it over the shared cells).
    fn set_values(config: &Arc<Mutex<Config>>, values: Vec<String>) {
        // Upstream `values.stream()
        //     .map(value -> { if (!value.contains(":")) return null;
        //                     return Identifier.tryParse(value); })
        //     .filter(Objects::nonNull).distinct()
        //     .map(value -> ResourceKey.create(Registries.DIMENSION_TYPE, value))
        //     .toList()`.
        let mut out: Vec<String> = Vec::new();
        for value in values.iter().filter_map(|v| Identifier::try_parse(v)) {
            let key = ResourceKeyHandle::create_dimension_type(value).0;
            if !out.contains(&key) {
                out.push(key);
            }
        }
        config.lock().unwrap().enabled_dimensions = out;
    }
}

// --- Upstream `config/gui/SereneSeasonsGUI.java` ---

/// Upstream `List<Option<?>>`: the children of the Serene Seasons group
/// (a `LabelOption` is an `Option<String>`, the rest are `Option<Float>`).
#[derive(Clone)]
pub enum SereneSeasonsOptionRef {
    /// Upstream `info` (`LabelOption.create(optionLabel("sereneSeasons.info"))`).
    Info(OptionHandleT<String>),
    /// Upstream an `Option<Float>`.
    Float(OptionHandleT<f32>),
}

/// Upstream `config/gui/SereneSeasonsGUI.java`: the Serene Seasons
/// compatibility group. The port carries the aliased `Config` through a
/// shared cell the binding closures capture (upstream holds the reference).
pub struct SereneSeasonsGUI {
    /// Upstream `public final List<Option<?>> compatSereneSeasonsGroup`.
    pub compat_serene_seasons_group: Vec<SereneSeasonsOptionRef>,
    /// Upstream `public final LabelOption info`.
    pub info: OptionHandleT<String>,
    /// Upstream `public final Option<Float> ransitionDays`.
    pub transition_days: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> arlySpringCloudiness`.
    pub early_spring_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> idSpringCloudiness`.
    pub mid_spring_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> ateSpringCloudiness`.
    pub late_spring_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> arlySummerCloudiness`.
    pub early_summer_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> idSummerCloudiness`.
    pub mid_summer_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> ateSummerCloudiness`.
    pub late_summer_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> arlyAutumnCloudiness`.
    pub early_autumn_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> idAutumnCloudiness`.
    pub mid_autumn_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> ateAutumnCloudiness`.
    pub late_autumn_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> arlyWinterCloudiness`.
    pub early_winter_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> idWinterCloudiness`.
    pub mid_winter_cloudiness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> ateWinterCloudiness`.
    pub late_winter_cloudiness: OptionHandleT<f32>,
}

impl SereneSeasonsGUI {
    /// Upstream `public SereneSeasonsGUI(SereneSeasonsConfig defaults,
    /// SereneSeasonsConfig config)`; the port aliases the live `Config` so
    /// the bindings read and write `config.sereneSeasonsConfig` through it.
    pub fn new(defaults: &SereneSeasonsConfig, config: Arc<Mutex<Config>>) -> Self {
        // Upstream `info = LabelOption.create(optionLabel("sereneSeasons.info"))`.
        let info = label_option_create(option_label("sereneSeasons.info"));

        // Upstream `transition_days = createOption(float.class, "sereneSeasons.transitionDays", true)...`.
        let transition_days = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.transitionDays", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.transition_days,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.transition_days),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.transition_days = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatFieldController(opt, 0, Float.MAX_VALUE, ConfigGUI::formatAsDays)`.
                float_field_controller(opt, 0.0, f32::MAX, Some(format_as_days as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `early_spring_cloudiness = createOption(float.class, "sereneSeasons.earlySpringCloudiness", false)...`.
        let early_spring_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.earlySpringCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.early_spring_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.early_spring_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.early_spring_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `mid_spring_cloudiness = createOption(float.class, "sereneSeasons.midSpringCloudiness", false)...`.
        let mid_spring_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.midSpringCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.mid_spring_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.mid_spring_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.mid_spring_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `late_spring_cloudiness = createOption(float.class, "sereneSeasons.lateSpringCloudiness", false)...`.
        let late_spring_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.lateSpringCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.late_spring_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.late_spring_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.late_spring_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `early_summer_cloudiness = createOption(float.class, "sereneSeasons.earlySummerCloudiness", false)...`.
        let early_summer_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.earlySummerCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.early_summer_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.early_summer_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.early_summer_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `mid_summer_cloudiness = createOption(float.class, "sereneSeasons.midSummerCloudiness", false)...`.
        let mid_summer_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.midSummerCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.mid_summer_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.mid_summer_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.mid_summer_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `late_summer_cloudiness = createOption(float.class, "sereneSeasons.lateSummerCloudiness", false)...`.
        let late_summer_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.lateSummerCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.late_summer_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.late_summer_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.late_summer_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `early_autumn_cloudiness = createOption(float.class, "sereneSeasons.earlyAutumnCloudiness", false)...`.
        let early_autumn_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.earlyAutumnCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.early_autumn_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.early_autumn_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.early_autumn_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `mid_autumn_cloudiness = createOption(float.class, "sereneSeasons.midAutumnCloudiness", false)...`.
        let mid_autumn_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.midAutumnCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.mid_autumn_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.mid_autumn_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.mid_autumn_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `late_autumn_cloudiness = createOption(float.class, "sereneSeasons.lateAutumnCloudiness", false)...`.
        let late_autumn_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.lateAutumnCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.late_autumn_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.late_autumn_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.late_autumn_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `early_winter_cloudiness = createOption(float.class, "sereneSeasons.earlyWinterCloudiness", false)...`.
        let early_winter_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.earlyWinterCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.early_winter_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.early_winter_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.early_winter_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `mid_winter_cloudiness = createOption(float.class, "sereneSeasons.midWinterCloudiness", false)...`.
        let mid_winter_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.midWinterCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.mid_winter_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.mid_winter_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.mid_winter_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `late_winter_cloudiness = createOption(float.class, "sereneSeasons.lateWinterCloudiness", false)...`.
        let late_winter_cloudiness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sereneSeasons.lateWinterCloudiness", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.late_winter_cloudiness,
                Arc::new(move || cfg_get.lock().unwrap().serene_seasons_config.late_winter_cloudiness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().serene_seasons_config.late_winter_cloudiness = *val),
            );
YACLOptionBuilder::custom_controller(
            &mut builder,
            Box::new(|opt: &OptionHandleT<f32>| {
                // Upstream `new FloatSliderController(opt, 0, 2, 0.1f, ConfigGUI::formatAsTimes)`.
                float_slider_controller(opt, 0.0, 2.0, 0.1, Some(format_as_times as ControllerFormatFn))
            }),
        );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `compatSereneSeasonsGroup.add(info)`.
        let mut compat_serene_seasons_group = vec![SereneSeasonsOptionRef::Info(info.clone())];

        // Upstream `var options = List.of(transitionDays, ...);` and
        // `compatSereneSeasonsGroup.addAll(options);`.
        let options = vec![
            transition_days.clone(),
            early_spring_cloudiness.clone(),
            mid_spring_cloudiness.clone(),
            late_spring_cloudiness.clone(),
            early_summer_cloudiness.clone(),
            mid_summer_cloudiness.clone(),
            late_summer_cloudiness.clone(),
            early_autumn_cloudiness.clone(),
            mid_autumn_cloudiness.clone(),
            late_autumn_cloudiness.clone(),
            early_winter_cloudiness.clone(),
            mid_winter_cloudiness.clone(),
            late_winter_cloudiness.clone()
        ];
        compat_serene_seasons_group.extend(options.iter().map(|opt| SereneSeasonsOptionRef::Float(opt.clone())));

        // Upstream `for (var opt : options) { opt.setAvailable(SereneSeasonsCompat.isActive()); }`.
        for opt in &options {
            opt.set_available(crate::compat::serene_seasons_compat::is_active());
        }

        Self {
            compat_serene_seasons_group,
            info,
            transition_days,
            early_spring_cloudiness,
            mid_spring_cloudiness,
            late_spring_cloudiness,
            early_summer_cloudiness,
            mid_summer_cloudiness,
            late_summer_cloudiness,
            early_autumn_cloudiness,
            mid_autumn_cloudiness,
            late_autumn_cloudiness,
            early_winter_cloudiness,
            mid_winter_cloudiness,
            late_winter_cloudiness,
        }
    }
}
/// Upstream `Option<?>` children of the Shader Preset groups (a `LabelOption`
/// is an `Option<String>`, the two buttons are `CustomButtonOption`s).
#[derive(Clone)]
pub enum ShaderPresetOptionRef {
    /// Upstream an `Option<String>` (presetTitle, description, the label).
    Str(OptionHandleT<String>),
    /// Upstream an `Option<Integer>`.
    Int(OptionHandleT<i32>),
    /// Upstream an `Option<Float>`.
    Float(OptionHandleT<f32>),
    /// Upstream an `Option<Boolean>`.
    Bool(OptionHandleT<bool>),
    /// Upstream an `Option<Color>`.
    Color(OptionHandleT<Color>),
    /// Upstream a `CustomButtonOption`.
    Button(Arc<CustomButtonOption>),
}

/// Upstream `ShaderPresetGUI.setPresetDescription()`.
fn set_preset_description(description: &OptionHandleT<String>) {
    // Upstream `setPresetDescription(description, description.pendingValue().isBlank()
    //     ? "Description is empty" : description.pendingValue())`.
    let pending = description.pending_value();
    let new_value = if pending.trim().is_empty() {
        "Description is empty".to_string()
    } else {
        pending
    };
    set_preset_description_opt(description, &new_value);
}

/// Upstream `ShaderPresetGUI.setPresetDescription(Option<String>, String)`.
fn set_preset_description_opt(description: &OptionHandleT<String>, new_value: &str) {
    // Upstream `((StringControllerDuck) descriptionOption.controller())
    //     .betterclouds$setDescription(OptionDescription.of(Component.literal(newValue)))`;
    // the ported `StringController` carries no state of its own, so the duck
    // is keyed by the owning option's id.
    StringControllerDuck::betterclouds_set_description(
        &StringControllerDuckOf(description.id),
        OptionDescriptionHandle::of_single(Component::literal(new_value.to_string())),
    );
}

/// Upstream `ShaderPresetGUI.setOptionEditable(Option<?>)` (the free form the
/// constructor's closures share with the method).
fn set_option_editable_impl(config: &Arc<Mutex<Config>>, option: &ShaderPresetOptionRef) {
    match option {
        ShaderPresetOptionRef::Str(o) => set_option_editable_typed(config, o),
        ShaderPresetOptionRef::Int(o) => set_option_editable_typed(config, o),
        ShaderPresetOptionRef::Float(o) => set_option_editable_typed(config, o),
        ShaderPresetOptionRef::Bool(o) => set_option_editable_typed(config, o),
        ShaderPresetOptionRef::Color(o) => set_option_editable_typed(config, o),
        // Upstream `setOptionEditable` only ever receives the 19 bound preset
        // options; the buttons never enter this list.
        ShaderPresetOptionRef::Button(_) => {}
    }
}

fn set_option_editable_typed<T: Clone + 'static>(
    config: &Arc<Mutex<Config>>,
    option: &OptionHandleT<T>,
) {
    // Upstream `boolean editable = config.shaderPreset().editable;`
    let editable = config.lock().unwrap().shader_preset().base.editable;
    // Upstream `option.forgetPendingValue();`
    option.forget_pending_value();
    // Upstream `option.setAvailable(editable);`
    option.set_available(editable);
    // Upstream `((OptionDuck) option).betterclouds$appendToDescription(OptionDescription.of(!editable
    //     ? Component.translatable("betterclouds.config.message.fieldControlledByShaderPreset")
    //     : Component.literal("")))`.
    let appended = if !editable {
        Component::translatable("betterclouds.config.message.fieldControlledByShaderPreset")
    } else {
        Component::literal("")
    };
    OptionDuck::betterclouds_append_to_description(
        option,
        OptionDescriptionHandle::of_single(appended),
    );
}

/// Upstream `ShaderPresetGUI.updateNonResponsiveOptions()`.
fn update_non_responsive_options_impl(
    config: &Arc<Mutex<Config>>,
    description: &OptionHandleT<String>,
    preset_options_slot: &Mutex<Vec<ShaderPresetOptionRef>>,
    remove_slot: &Mutex<Option<Arc<CustomButtonOption>>>,
) {
    // Upstream `setPresetDescription();`
    set_preset_description(description);
    // Upstream `shaderConfigPresetOptions.forEach(this::setOptionEditable);`
    let options = preset_options_slot.lock().unwrap().clone();
    for option in &options {
        set_option_editable_impl(config, option);
    }
    // Upstream `if (removePresetButton != null) removePresetButton.setAvailable(
    //     config.shaderPreset().editable && config.presets.size() > 1);`
    let remove = remove_slot.lock().unwrap().clone();
    if let Some(remove) = remove {
        let cfg = config.lock().unwrap();
        remove.set_available(cfg.shader_preset().base.editable && cfg.presets.len() > 1);
    }
}

/// Upstream `config/gui/ShaderPresetGUI.java`: the shader preset screen's
/// option inventory. The port carries the aliased `Config` through shared
/// cells the binding and action closures capture (upstream holds the
/// reference); `presetsToBeDeleted` and the dropdown handle ride the same
/// cells because closures outliving the constructor read them.
pub struct ShaderPresetGUI {
    /// Upstream `public final Option<Float> opacity`.
    pub opacity: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> opacityFactor`.
    pub opacity_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> opacityExponent`.
    pub opacity_exponent: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> sunPathAngle`.
    pub sun_path_angle: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> upscaleResolutionFactor`.
    pub upscale_resolution_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Integer> selectedPreset`.
    pub selected_preset: OptionHandleT<i32>,
    /// Upstream `public final Option<String> presetTitle`.
    pub preset_title: OptionHandleT<String>,
    /// Upstream `public final Option<String> description`.
    pub description: OptionHandleT<String>,
    /// Upstream `public final List<Integer> worldCurvatureValues`.
    pub world_curvature_values: Vec<i32>,
    /// Upstream `public final Option<Integer> worldCurvatureSize` (the option
    /// value is the index into `worldCurvatureValues`).
    pub world_curvature_size: OptionHandleT<i32>,
    /// Upstream `public final Option<Float> saturation`.
    pub saturation: OptionHandleT<f32>,
    /// Upstream `public final Option<Color> topColor`.
    pub top_color: OptionHandleT<Color>,
    /// Upstream `public final Option<Color> bottomColor`.
    pub bottom_color: OptionHandleT<Color>,
    /// Upstream `public final Option<Float> colorTransitionEnd`.
    pub color_transition_end: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> gamma`.
    pub gamma: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> dayBrightness`.
    pub day_brightness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> nightBrightness`.
    pub night_brightness: OptionHandleT<f32>,
    /// Upstream `public final Option<Integer> sunriseStartTime`.
    pub sunrise_start_time: OptionHandleT<i32>,
    /// Upstream `public final Option<Integer> sunriseEndTime`.
    pub sunrise_end_time: OptionHandleT<i32>,
    /// Upstream `public final Option<Integer> sunsetStartTime`.
    pub sunset_start_time: OptionHandleT<i32>,
    /// Upstream `public final Option<Integer> sunsetEndTime`.
    pub sunset_end_time: OptionHandleT<i32>,
    /// Upstream `public final LabelOption irisDisclaimer` (an `Option<String>`).
    pub iris_disclaimer: OptionHandleT<String>,
    /// Upstream `public final Option<Boolean> irisSupport`.
    pub iris_support: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> cloudOverride`.
    pub cloud_override: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> useIrisFBO`.
    pub use_iris_fbo: OptionHandleT<bool>,
    /// Upstream `public final CustomButtonOption copyPresetButton`.
    pub copy_preset_button: Arc<CustomButtonOption>,
    /// Upstream `public final CustomButtonOption removePresetButton`.
    pub remove_preset_button: Arc<CustomButtonOption>,
    /// Upstream `public final List<Tuple<OptionGroup.Builder, List<Option<?>>>> shadersCategory`
    /// (upstream the tuples alias the live group lists; the port snapshots
    /// them, the groups are final and never mutated after construction).
    pub shaders_category: Vec<Tuple<OptionGroupBuilder, Vec<ShaderPresetOptionRef>>>,
    /// Upstream `public final List<Option<?>> commonShadersGroup`.
    pub common_shaders_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `public final List<Option<?>> shadersGeneralGroup`.
    pub shaders_general_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `public final List<Option<?>> shadersPresetGroup`.
    pub shaders_preset_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `public final List<Option<?>> shadersColorGroup`.
    pub shaders_color_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `public final List<Option<?>> shadersMiscGroup`.
    pub shaders_misc_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `public final List<Option<?>> shadersTechnicalGroup`.
    pub shaders_technical_group: Vec<ShaderPresetOptionRef>,
    /// Upstream `private final Config config` (the port aliases the live
    /// `Config` through this cell).
    config: Arc<Mutex<Config>>,
    /// Upstream `private final List<Option<?>> shaderConfigPresetOptions`.
    shader_config_preset_options: Vec<ShaderPresetOptionRef>,
    /// Upstream `private final List<ShaderPresetConfig> presetsToBeDeleted`
    /// (upstream a single-threaded `ArrayList`; the port aliases it in a
    /// shared cell because the dropdown's formatter closure also reads it).
    presets_to_be_deleted: Arc<Mutex<Vec<ShaderPresetConfig>>>,
    /// The `SelectDropdownController` the selectedPreset option's
    /// customController builds (upstream the listener downcasts
    /// `opt.controller()` to it). The `Mutex` wrapper is the port's aliasing
    /// for the single-threaded Java reference.
    select_slot: Arc<Mutex<Option<Arc<Mutex<SelectDropdownController<ShaderPresetConfig>>>>>>,
    /// The slot the constructor fills with `shaderConfigPresetOptions` before
    /// the selectedPreset listener can fire (upstream the field itself).
    preset_options_slot: Arc<Mutex<Vec<ShaderPresetOptionRef>>>,
    /// The slot `removePresetButton` lands in (upstream the nullable field
    /// the listener and copy action read).
    remove_slot: Arc<Mutex<Option<Arc<CustomButtonOption>>>>,
}

impl ShaderPresetGUI {
    /// Upstream `public ShaderPresetGUI(Config defaults, Config config)`; the
    /// port aliases the live `Config` so the bindings read and write
    /// `config.presets` through it.
    pub fn new(defaults: &Config, config: Arc<Mutex<Config>>) -> Self {
        // Upstream `this.config = config; config.sortShaderPresets();`
        config.lock().unwrap().sort_shader_presets(true);

        let presets_to_be_deleted: Arc<Mutex<Vec<ShaderPresetConfig>>> =
            Arc::new(Mutex::new(Vec::new()));
        let select_slot: Arc<Mutex<Option<Arc<Mutex<SelectDropdownController<ShaderPresetConfig>>>>>> =
            Arc::new(Mutex::new(None));
        let preset_options_slot: Arc<Mutex<Vec<ShaderPresetOptionRef>>> =
            Arc::new(Mutex::new(Vec::new()));

        // Upstream `presetTitle = createOption(String.class, "presetTitle", false)
        //     .binding(config.shaderPreset().title, () -> config.shaderPreset().title,
        //              val -> config.shaderPreset().title = val)
        //     .customController(StringController::new).build();`
        let preset_title = {
            let title_default = config.lock().unwrap().shader_preset().base.title.clone();
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<String>("presetTitle", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                title_default,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().base.title.clone()),
                Arc::new(move |val: &String| {
                    cfg_set.lock().unwrap().shader_preset_mut().base.title = val.clone()
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<String>| {
                    // Upstream `.customController(StringController::new)`.
                    string_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `description = createOption(String.class, "presetDescription", false)
        //     .binding("", () -> config.shaderPreset().description,
        //              val -> config.shaderPreset().description = val)
        //     .customController(StringController::new).build();`
        let description = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<String>("presetDescription", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                String::new(),
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().base.description.clone()),
                Arc::new(move |val: &String| {
                    cfg_set.lock().unwrap().shader_preset_mut().base.description = val.clone()
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<String>| {
                    // Upstream `.customController(StringController::new)`.
                    string_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        let remove_slot: Arc<Mutex<Option<Arc<CustomButtonOption>>>> = Arc::new(Mutex::new(None));

        // Upstream `selectedPreset = createOption(int.class, "shaderPreset")
        //     .binding(defaults.selectedPreset, () -> config.selectedPreset,
        //              val -> config.selectedPreset = Mth.clamp(val, 0, config.presets.size() - 1))
        //     .customController(opt -> new SelectDropdownController<>(opt, config.presets, (_, preset) -> {...}))
        //     .listener((opt, _) -> {...}).build();`
        let selected_preset = {
            let select_slot_c = select_slot.clone();
            let cfg_ctrl = config.clone();
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let ptd_fmt = presets_to_be_deleted.clone();
            let mut builder = create_option_desc::<i32>("shaderPreset", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.selected_preset as i32,
                Arc::new(move || cfg_get.lock().unwrap().selected_preset as i32),
                Arc::new(move |val: &i32| {
                    let mut cfg = cfg_set.lock().unwrap();
                    cfg.selected_preset =
                        clamp(*val as i64, 0, cfg.presets.len() as i64 - 1) as usize;
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(move |opt: &OptionHandleT<i32>| {
                    // Upstream `new SelectDropdownController<>(opt, config.presets,
                    //     (_, preset) -> ...)`. The dropdown reads the option through
                    // the `Option<Integer>` surface; the port carries the aliased
                    // config in the closures.
                    let _ = opt;
                    let dyn_option = OptionIntegerDyn::new(
                        Arc::new({
                            let cfg = cfg_ctrl.clone();
                            move || cfg.lock().unwrap().selected_preset as i32
                        }),
                        Arc::new({
                            let cfg = cfg_ctrl.clone();
                            move |value: i32| {
                                // Upstream `Option.requestSet` records the pending
                                // value; the listener applies it to the config.
                                let mut cfg = cfg.lock().unwrap();
                                cfg.selected_preset =
                                    clamp(value as i64, 0, cfg.presets.len() as i64 - 1) as usize;
                            }
                        }),
                        Arc::new(|| false),
                        Arc::new(|| Component::literal(String::new())),
                    );
                    let select = Arc::new(Mutex::new(SelectDropdownController::new(
                        dyn_option,
                        cfg_ctrl.lock().unwrap().presets.clone(),
                        Arc::new({
                            let ptd = ptd_fmt.clone();
                            move |_index: i32, preset: &ShaderPresetConfig| -> Component {
                            // Upstream the dropdown's value formatter.
                            let deleted = ptd.lock().unwrap().contains(preset);
                            if preset.base.title.trim().is_empty() {
                                // Upstream `Component.translatable(LANG_KEY_PREFIX +
                                //     ".entry.shaderPreset.untitled").withStyle(style ->
                                //     style.withColor(GRAY).withItalic(true).withStrikethrough(deleted))`.
                                Component::translatable(format!(
                                    "{}.entry.shaderPreset.untitled",
                                    lang_key_prefix()
                                ))
                                .with_style(|style| {
                                    style
                                        .with_color(ChatFormatting::Gray)
                                        .with_italic(true)
                                        .with_strikethrough(deleted)
                                })
                            } else if !preset.base.editable {
                                // Upstream `Component.literal(preset.title + " \\u00A77(\\u00A7obuilt-in\\u00A7r\\u00A77)\\u00A7r")`.
                                Component::literal(format!(
                                    "{} \u{a7}7(\u{a7}obuilt-in\u{a7}r\u{a7}7)\u{a7}r",
                                    preset.base.title
                                ))
                            } else {
                                // Upstream `Component.literal(preset.title).withStyle(style ->
                                //     style.withStrikethrough(deleted))`.
                                Component::literal(preset.base.title.clone()).with_style(
                                    |style| style.with_strikethrough(deleted),
                                )
                            }
                            }
                        }),
                    )));
                    *select_slot_c.lock().unwrap() = Some(select);
                    ControllerHandle(0)
                }),
            );
            let cfg_l = config.clone();
            let slot_l = select_slot.clone();
            let options_l = preset_options_slot.clone();
            let remove_l = remove_slot.clone();
            let desc_l = description.clone();
            YACLOptionBuilder::listener(
                &mut builder,
                Box::new(move |opt: &OptionHandleT<i32>, _: &i32| {
                    // Upstream `opt.applyValue();`
                    opt.apply_value();
                    // Upstream `if (opt.controller() instanceof SelectDropdownController<?> select)
                    //     select.updateValues();`
                    let select = slot_l.lock().unwrap().clone();
                    if let Some(select) = select {
                        select.lock().unwrap().update_values();
                    }
                    // Upstream `shaderConfigPresetOptions.forEach(this::setOptionEditable);`
                    let options = options_l.lock().unwrap().clone();
                    for option in &options {
                        set_option_editable_impl(&cfg_l, option);
                    }
                    // Upstream `updateNonResponsiveOptions();`
                    update_non_responsive_options_impl(&cfg_l, &desc_l, &options_l, &remove_l);
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `saturation = createOption(float.class, "saturation", true)
        //     .binding(defaults.shaderPreset().saturation, ...).customController(opt ->
        //     new FloatSliderController(opt, 0, 2, 0.05f, ConfigGUI::formatAsPercent)).build();`
        let saturation = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("saturation", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().saturation,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().saturation),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().shader_preset_mut().saturation = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 2.0, 0.05, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `topColor = createOption(Color.class, "topColor", true)
        //     .binding(new Color(defaults...Red, ...Green, ...Blue),
        //              () -> new Color(config...Red, ...Green, ...Blue),
        //              val -> { config...Red = val.getRed() / 255f; ... })
        //     .customController(ColorController::new).build();`
        let top_color = {
            let top_default = Color::new_float(
                defaults.shader_preset().top_color_red,
                defaults.shader_preset().top_color_green,
                defaults.shader_preset().top_color_blue,
            );
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<Color>("topColor", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                top_default,
                Arc::new(move || {
                    let cfg = cfg_get.lock().unwrap();
                    let preset = cfg.shader_preset();
                    Color::new_float(preset.top_color_red, preset.top_color_green, preset.top_color_blue)
                }),
                Arc::new(move |val: &Color| {
                    let mut cfg = cfg_set.lock().unwrap();
                    let preset = cfg.shader_preset_mut();
                    preset.top_color_red = val.get_red() as f32 / 255.0;
                    preset.top_color_green = val.get_green() as f32 / 255.0;
                    preset.top_color_blue = val.get_blue() as f32 / 255.0;
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<Color>| color_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `bottomColor = ...` (the bottom-color bindings).
        let bottom_color = {
            let bottom_default = Color::new_float(
                defaults.shader_preset().bottom_color_red,
                defaults.shader_preset().bottom_color_green,
                defaults.shader_preset().bottom_color_blue,
            );
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<Color>("bottomColor", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                bottom_default,
                Arc::new(move || {
                    let cfg = cfg_get.lock().unwrap();
                    let preset = cfg.shader_preset();
                    Color::new_float(
                        preset.bottom_color_red,
                        preset.bottom_color_green,
                        preset.bottom_color_blue,
                    )
                }),
                Arc::new(move |val: &Color| {
                    let mut cfg = cfg_set.lock().unwrap();
                    let preset = cfg.shader_preset_mut();
                    preset.bottom_color_red = val.get_red() as f32 / 255.0;
                    preset.bottom_color_green = val.get_green() as f32 / 255.0;
                    preset.bottom_color_blue = val.get_blue() as f32 / 255.0;
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<Color>| color_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `colorTransitionEnd = createOption(float.class, "colorTransitionEnd", true)
        //     .customController(opt -> new FloatSliderController(opt, 0, 1, 0.01f, ConfigGUI::formatAsPercent)).build();`
        let color_transition_end = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("colorTransitionEnd", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().color_transition_end,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().color_transition_end),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().color_transition_end = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `gamma = createOption(float.class, "gamma", true)
        //     .customController(opt -> new FloatSliderController(opt, -5, 5, 0.01f, ConfigGUI::formatAsTwoDecimals)).build();`
        let gamma = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("gamma", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().gamma,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().gamma),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().shader_preset_mut().gamma = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, -5.0, 5.0, 0.01, Some(format_as_two_decimals as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `dayBrightness = createOption(float.class, "dayBrightness", true)
        //     .customController(opt -> new FloatSliderController(opt, 0.1f, 4, 0.01f, ConfigGUI::formatAsPercent)).build();`
        let day_brightness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("dayBrightness", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().day_brightness,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().day_brightness),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().day_brightness = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.1, 4.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `nightBrightness = ...` (the same controller shape).
        let night_brightness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("nightBrightness", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().night_brightness,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().night_brightness),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().night_brightness = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.1, 4.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `sunriseStartTime = createOption(int.class, "sunriseStartTime", true)
        //     .customController(opt -> new CustomIntegerFieldController(opt, -6000, 6000)).build();`
        let sunrise_start_time = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<i32>("sunriseStartTime", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().sunrise_start_time,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().sunrise_start_time),
                Arc::new(move |val: &i32| {
                    cfg_set.lock().unwrap().shader_preset_mut().sunrise_start_time = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<i32>| {
                    let _ = CustomIntegerFieldController::new_min_max(OptionIntegerHandle(opt.id), -6000, 6000);
                    ControllerHandle(0)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `sunriseEndTime = createOption(int.class, "sunriseEndTime", true)...`.
        let sunrise_end_time = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<i32>("sunriseEndTime", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().sunrise_end_time,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().sunrise_end_time),
                Arc::new(move |val: &i32| {
                    cfg_set.lock().unwrap().shader_preset_mut().sunrise_end_time = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<i32>| {
                    let _ = CustomIntegerFieldController::new_min_max(OptionIntegerHandle(opt.id), -6000, 6000);
                    ControllerHandle(0)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `sunsetStartTime = createOption(int.class, "sunsetStartTime", true)
        //     .customController(opt -> new CustomIntegerFieldController(opt, 6000, 18000)).build();`
        let sunset_start_time = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<i32>("sunsetStartTime", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().sunset_start_time,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().sunset_start_time),
                Arc::new(move |val: &i32| {
                    cfg_set.lock().unwrap().shader_preset_mut().sunset_start_time = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<i32>| {
                    let _ = CustomIntegerFieldController::new_min_max(OptionIntegerHandle(opt.id), 6000, 18000);
                    ControllerHandle(0)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `sunsetEndTime = createOption(int.class, "sunsetEndTime", true)...`.
        let sunset_end_time = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<i32>("sunsetEndTime", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().sunset_end_time,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().sunset_end_time),
                Arc::new(move |val: &i32| {
                    cfg_set.lock().unwrap().shader_preset_mut().sunset_end_time = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<i32>| {
                    let _ = CustomIntegerFieldController::new_min_max(OptionIntegerHandle(opt.id), 6000, 18000);
                    ControllerHandle(0)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `upscaleResolutionFactor = createOption(float.class, "upscaleResolutionFactor", true)
        //     .customController(opt -> new FloatSliderController(opt, 0.25f, 1, 0.01f, ConfigGUI::formatAsPercent)).build();`
        let upscale_resolution_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("upscaleResolutionFactor", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().upscale_resolution_factor,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().upscale_resolution_factor),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().upscale_resolution_factor = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.25, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `sunPathAngle = createOption(float.class, "sunPathAngle", true)
        //     .customController(opt -> new FloatSliderController(opt, -60, 60, 1, ConfigGUI::formatAsDegrees)).build();`
        let sun_path_angle = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("sunPathAngle", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().sun_path_angle,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().sun_path_angle),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().sun_path_angle = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, -60.0, 60.0, 1.0, Some(format_as_degrees as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `opacityFactor = createOption(float.class, "opacityFactor", true)
        //     .customController(opt -> new FloatSliderController(opt, 0, 1, 0.01f, ConfigGUI::formatAsPercent)).build();`
        let opacity_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("opacityFactor", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().opacity_factor,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().opacity_factor),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().opacity_factor = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `opacityExponent = createOption(float.class, "opacityExponent", true)
        //     .customController(opt -> new FloatSliderController(opt, 0.25f, 4, 0.01f, ConfigGUI::formatAsTwoDecimals)).build();`
        let opacity_exponent = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("opacityExponent", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().opacity_exponent,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().opacity_exponent),
                Arc::new(move |val: &f32| {
                    cfg_set.lock().unwrap().shader_preset_mut().opacity_exponent = *val
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.25, 4.0, 0.01, Some(format_as_two_decimals as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `opacity = createOption(float.class, "opacity", true)
        //     .customController(opt -> new FloatSliderController(opt, 0, 1, 0.01f, ConfigGUI::formatAsPercent)).build();`
        let opacity = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<f32>("opacity", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.shader_preset().opacity,
                Arc::new(move || cfg_get.lock().unwrap().shader_preset().opacity),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().shader_preset_mut().opacity = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `public final List<Integer> worldCurvatureValues = List.of(...)`.
        let world_curvature_values: Vec<i32> =
            vec![-11, -13, -14, -15, -16, -18, -23, 0, 23, 18, 16, 15, 14, 13, 11];

        // Upstream `worldCurvatureSize = createOption(int.class, "worldCurvatureSize", true)
        //     .binding(Math.max(worldCurvatureValues.indexOf(defaults.shaderPreset().worldCurvatureSize), 0),
        //              () -> Math.max(worldCurvatureValues.indexOf(config.shaderPreset().worldCurvatureSize), 0),
        //              val -> config.shaderPreset().worldCurvatureSize = worldCurvatureValues.get(val))
        //     .customController(opt -> new IntegerSliderController(opt, 0, worldCurvatureValues.size() - 1, 1,
        //         i -> worldCurvatureValues.get(i) == 0 ? Component.translatable("options.off")
        //             : Component.literal(worldCurvatureValues.get(i).toString()))).build();`
        let world_curvature_size = {
            let values_def = world_curvature_values.clone();
            let def = values_def
                .iter()
                .position(|&v| v == defaults.shader_preset().world_curvature_size)
                .map(|i| i as i32)
                .unwrap_or(-1)
                .max(0);
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<i32>("worldCurvatureSize", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                def,
                Arc::new(move || {
                    let cfg = cfg_get.lock().unwrap();
                    let value = cfg.shader_preset().world_curvature_size;
                    values_def
                        .iter()
                        .position(|&v| v == value)
                        .map(|i| i as i32)
                        .unwrap_or(-1)
                        .max(0)
                }),
                Arc::new({
                    let values = world_curvature_values.clone();
                    move |val: &i32| {
                        // Upstream `worldCurvatureValues.get(val)` (out of range
                        // throws upstream; the port's index does the same).
                        cfg_set.lock().unwrap().shader_preset_mut().world_curvature_size =
                            values[*val as usize];
                    }
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new({
                    let values = world_curvature_values.clone();
                    move |opt: &OptionHandleT<i32>| {
                        let values = values.clone();
                        integer_slider_controller(
                            opt,
                            0,
                            values.len() as i32 - 1,
                            1,
                            Some(Box::new(move |i: i32| {
                                let value = values[i as usize];
                                if value == 0 {
                                    Component::translatable("options.off")
                                } else {
                                    Component::literal(format!("{}", value))
                                }
                            })),
                        )
                    }
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `shaderConfigPresetOptions.addAll(List.of(presetTitle, description, saturation,
        //     topColor, bottomColor, colorTransitionEnd, gamma, dayBrightness, nightBrightness,
        //     sunriseStartTime, sunriseEndTime, sunsetStartTime, sunsetEndTime,
        //     upscaleResolutionFactor, sunPathAngle, opacityFactor, opacityExponent, opacity,
        //     worldCurvatureSize));`
        let shader_config_preset_options: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Str(preset_title.clone()),
            ShaderPresetOptionRef::Str(description.clone()),
            ShaderPresetOptionRef::Float(saturation.clone()),
            ShaderPresetOptionRef::Color(top_color.clone()),
            ShaderPresetOptionRef::Color(bottom_color.clone()),
            ShaderPresetOptionRef::Float(color_transition_end.clone()),
            ShaderPresetOptionRef::Float(gamma.clone()),
            ShaderPresetOptionRef::Float(day_brightness.clone()),
            ShaderPresetOptionRef::Float(night_brightness.clone()),
            ShaderPresetOptionRef::Int(sunrise_start_time.clone()),
            ShaderPresetOptionRef::Int(sunrise_end_time.clone()),
            ShaderPresetOptionRef::Int(sunset_start_time.clone()),
            ShaderPresetOptionRef::Int(sunset_end_time.clone()),
            ShaderPresetOptionRef::Float(upscale_resolution_factor.clone()),
            ShaderPresetOptionRef::Float(sun_path_angle.clone()),
            ShaderPresetOptionRef::Float(opacity_factor.clone()),
            ShaderPresetOptionRef::Float(opacity_exponent.clone()),
            ShaderPresetOptionRef::Float(opacity.clone()),
            ShaderPresetOptionRef::Int(world_curvature_size.clone()),
        ];
        // Upstream `shaderConfigPresetOptions.forEach(this::setOptionEditable);`
        *preset_options_slot.lock().unwrap() = shader_config_preset_options.clone();
        for option in &shader_config_preset_options {
            set_option_editable_impl(&config, option);
        }

        // Upstream `final Component removeButtonRemoveText = Component.translatable(
        //     LANG_KEY_PREFIX + ".entry.shaderPreset.remove");
        // final Component removeButtonRestoreText = Component.translatable(
        //     LANG_KEY_PREFIX + ".entry.shaderPreset.restore");`
        let remove_button_remove_text =
            Component::translatable(format!("{}.entry.shaderPreset.remove", lang_key_prefix()));
        let remove_button_restore_text =
            Component::translatable(format!("{}.entry.shaderPreset.restore", lang_key_prefix()));

        // Upstream `removePresetButton = CustomButtonOptionBuilder.createBuilder()
        //     .name(() -> presetsToBeDeleted.contains(config.shaderPreset())
        //         ? removeButtonRestoreText : removeButtonRemoveText)
        //     .available(config.presets.size() > 1)
        //     .action((_, option) -> {...}).build();`
        let remove_preset_button = {
            let cfg_name = config.clone();
            let ptd_name = presets_to_be_deleted.clone();
            let cfg_act = config.clone();
            let ptd_act = presets_to_be_deleted.clone();
            let available = config.lock().unwrap().presets.len() > 1;
            let builder = CustomButtonOption::create_builder()
                .name(Some(Arc::new(move || {
                    let current = cfg_name.lock().unwrap().shader_preset().clone();
                    if ptd_name.lock().unwrap().contains(&current) {
                        remove_button_restore_text.clone()
                    } else {
                        remove_button_remove_text.clone()
                    }
                })))
                .available(available)
                .action(Some(Arc::new(
                    move |_: &YaclScreen, option: &Arc<CustomButtonOption>| {
                        // Upstream `if (config.presets.size() <= 1 || !config.shaderPreset().editable) {
                        //     option.setAvailable(false); return; }`
                        let disabled = {
                            let cfg = cfg_act.lock().unwrap();
                            cfg.presets.len() <= 1 || !cfg.shader_preset().base.editable
                        };
                        if disabled {
                            option.set_available(false);
                            return;
                        }
                        // Upstream `if (presetsToBeDeleted.contains(config.shaderPreset())) {
                        //     presetsToBeDeleted.remove(config.shaderPreset());
                        // } else { presetsToBeDeleted.add(config.shaderPreset()); }`
                        let current = cfg_act.lock().unwrap().shader_preset().clone();
                        let mut ptd = ptd_act.lock().unwrap();
                        if let Some(position) = ptd.iter().position(|preset| *preset == current) {
                            ptd.remove(position);
                        } else {
                            ptd.push(current);
                        }
                    },
                )))
                .build();
            builder
        };
        *remove_slot.lock().unwrap() = Some(remove_preset_button.clone());

        // Upstream `updateNonResponsiveOptions();`
        update_non_responsive_options_impl(&config, &description, &preset_options_slot, &remove_slot);

        // Upstream `copyPresetButton = CustomButtonOptionBuilder.createBuilder()
        //     .name(() -> Component.translatable(LANG_KEY_PREFIX + ".entry.shaderPreset.copy"))
        //     .action((_, _) -> {...}).build();`
        let copy_preset_button = {
            let cfg_act = config.clone();
            let slot_act = select_slot.clone();
            let selected_c = selected_preset.clone();
            let desc_c = description.clone();
            let options_c = preset_options_slot.clone();
            let remove_c = remove_slot.clone();
            CustomButtonOption::create_builder()
                .name(Some(Arc::new(|| {
                    Component::translatable(format!("{}.entry.shaderPreset.copy", lang_key_prefix()))
                })))
                .action(Some(Arc::new(
                    move |_: &YaclScreen, _: &Arc<CustomButtonOption>| {
                        // Upstream `ShaderPresetConfig preset = new ShaderPresetConfig(config.shaderPreset());`
                        // (the copy constructor).
                        let mut preset = cfg_act.lock().unwrap().shader_preset().clone();
                        // Upstream `preset.title = Component.translatable(
                        //     LANG_KEY_PREFIX + ".entry.shaderPreset.copyOf", config.shaderPreset().title).getString();`
                        let title_source = cfg_act.lock().unwrap().shader_preset().base.title.clone();
                        preset.base.title =
                            Component::translatable_args(
                                format!("{}.entry.shaderPreset.copyOf", lang_key_prefix()),
                                &[title_source],
                            )
                            .0
                            .clone();
                        // Upstream `preset.markAsCopy();`
                        preset.base.mark_as_copy();
                        // Upstream `config.presets.addFirst(preset);`
                        cfg_act.lock().unwrap().presets.insert(0, preset);
                        // Upstream `selectedPreset.requestSet(0);`
                        selected_c.request_set(0);
                        // Upstream `if (selectedPreset.controller() instanceof SelectDropdownController select)
                        //     select.updateValues();`
                        let select = slot_act.lock().unwrap().clone();
                        if let Some(select) = select {
                            select.lock().unwrap().update_values();
                        }
                        // Upstream `updateNonResponsiveOptions();`
                        update_non_responsive_options_impl(&cfg_act, &desc_c, &options_c, &remove_c);
                    },
                )))
                .build()
        };

        // Upstream `irisDisclaimer = LabelOption.create(Component.translatable(
        //     LANG_KEY_PREFIX + ".text.shaders"));`
        let iris_disclaimer =
            label_option_create(Component::translatable(format!("{}.text.shaders", lang_key_prefix())));

        // Upstream `irisSupport = createOption(boolean.class, "irisSupport")
        //     .binding(defaults.irisSupport, ...).customController(TickBoxController::new).build();`
        let iris_support = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<bool>("irisSupport", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.iris_support,
                Arc::new(move || cfg_get.lock().unwrap().iris_support),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().iris_support = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| tick_box_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `cloudOverride = createOption(boolean.class, "cloudOverride")...`.
        let cloud_override = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<bool>("cloudOverride", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.cloud_override,
                Arc::new(move || cfg_get.lock().unwrap().cloud_override),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().cloud_override = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| tick_box_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `useIrisFBO = createOption(boolean.class, "useIrisFBO")...`.
        let use_iris_fbo = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<bool>("useIrisFBO", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.use_iris_fbo,
                Arc::new(move || cfg_get.lock().unwrap().use_iris_fbo),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().use_iris_fbo = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| tick_box_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `commonShadersGroup.addAll(List.of(irisDisclaimer, irisSupport, gamma,
        //     dayBrightness, nightBrightness, sunPathAngle));`
        let common_shaders_group: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Str(iris_disclaimer.clone()),
            ShaderPresetOptionRef::Bool(iris_support.clone()),
            ShaderPresetOptionRef::Float(gamma.clone()),
            ShaderPresetOptionRef::Float(day_brightness.clone()),
            ShaderPresetOptionRef::Float(night_brightness.clone()),
            ShaderPresetOptionRef::Float(sun_path_angle.clone()),
        ];

        // Upstream the five `shadersCategory.add(new Tuple<>(OptionGroup.createBuilder()
        //     .name(groupLabel(...)), <group>));` entries.
        let shaders_general_group: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Str(iris_disclaimer.clone()),
            ShaderPresetOptionRef::Bool(iris_support.clone()),
            ShaderPresetOptionRef::Bool(cloud_override.clone()),
        ];
        let shaders_preset_group: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Int(selected_preset.clone()),
            ShaderPresetOptionRef::Str(preset_title.clone()),
            ShaderPresetOptionRef::Str(description.clone()),
            ShaderPresetOptionRef::Button(copy_preset_button.clone()),
            ShaderPresetOptionRef::Button(remove_preset_button.clone()),
        ];
        let shaders_color_group: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Float(gamma.clone()),
            ShaderPresetOptionRef::Float(day_brightness.clone()),
            ShaderPresetOptionRef::Float(night_brightness.clone()),
            ShaderPresetOptionRef::Float(saturation.clone()),
            ShaderPresetOptionRef::Color(top_color.clone()),
            ShaderPresetOptionRef::Color(bottom_color.clone()),
            ShaderPresetOptionRef::Float(color_transition_end.clone()),
        ];
        let shaders_misc_group: Vec<ShaderPresetOptionRef> =
            vec![ShaderPresetOptionRef::Int(world_curvature_size.clone())];
        let shaders_technical_group: Vec<ShaderPresetOptionRef> = vec![
            ShaderPresetOptionRef::Float(sun_path_angle.clone()),
            ShaderPresetOptionRef::Int(sunrise_start_time.clone()),
            ShaderPresetOptionRef::Int(sunrise_end_time.clone()),
            ShaderPresetOptionRef::Int(sunset_start_time.clone()),
            ShaderPresetOptionRef::Int(sunset_end_time.clone()),
            ShaderPresetOptionRef::Float(upscale_resolution_factor.clone()),
            ShaderPresetOptionRef::Bool(use_iris_fbo.clone()),
        ];

        let shaders_category: Vec<Tuple<OptionGroupBuilder, Vec<ShaderPresetOptionRef>>> = vec![
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("shaders.general")),
                shaders_general_group.clone(),
            ),
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("shaders.presets")),
                shaders_preset_group.clone(),
            ),
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("shaders.color")),
                shaders_color_group.clone(),
            ),
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("shaders.misc")),
                shaders_misc_group.clone(),
            ),
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("shaders.technical")),
                shaders_technical_group.clone(),
            ),
        ];

        Self {
            opacity,
            opacity_factor,
            opacity_exponent,
            sun_path_angle,
            upscale_resolution_factor,
            selected_preset,
            preset_title,
            description,
            world_curvature_values,
            world_curvature_size,
            saturation,
            top_color,
            bottom_color,
            color_transition_end,
            gamma,
            day_brightness,
            night_brightness,
            sunrise_start_time,
            sunrise_end_time,
            sunset_start_time,
            sunset_end_time,
            iris_disclaimer,
            iris_support,
            cloud_override,
            use_iris_fbo,
            copy_preset_button,
            remove_preset_button,
            shaders_category,
            common_shaders_group,
            shaders_general_group,
            shaders_preset_group,
            shaders_color_group,
            shaders_misc_group,
            shaders_technical_group,
            config,
            shader_config_preset_options,
            presets_to_be_deleted,
            select_slot,
            preset_options_slot,
            remove_slot,
        }
    }

    /// Upstream `private void setPresetDescription()`.
    fn set_preset_description(&self) {
        set_preset_description(&self.description);
    }

    /// Upstream `private void updateNonResponsiveOptions()`.
    fn update_non_responsive_options(&self) {
        update_non_responsive_options_impl(
            &self.config,
            &self.description,
            &self.preset_options_slot,
            &self.remove_slot,
        );
    }

    /// Upstream `public void setOptionEditable(Option<?> option)`.
    pub fn set_option_editable(&self, option: &ShaderPresetOptionRef) {
        set_option_editable_impl(&self.config, option);
    }

    /// Upstream `public void onSave()`.
    pub fn on_save(&self) {
        // Upstream `if (presetsToBeDeleted.isEmpty()) return;`
        let deleted = self.presets_to_be_deleted.lock().unwrap().clone();
        if deleted.is_empty() {
            return;
        }
        let mut cfg = self.config.lock().unwrap();
        // Upstream `ShaderPresetConfig currentPreset = config.shaderPreset();`
        let current_preset = cfg.shader_preset().clone();
        // Upstream `for (ShaderPresetConfig preset : presetsToBeDeleted) config.presets.remove(preset);`
        for preset in deleted {
            if let Some(position) = cfg.presets.iter().position(|p| *p == preset) {
                cfg.presets.remove(position);
            }
        }
        // Upstream `config.selectedPreset = Mth.clamp(config.presets.indexOf(currentPreset),
        //     0, config.presets.size() - 1);` (the port clamps the index non-negative
        // before the `usize` cast; an empty list leaves the selection at 0).
        let index = cfg
            .presets
            .iter()
            .position(|p| *p == current_preset)
            .map(|i| i as i64)
            .unwrap_or(-1);
        let clamped = clamp(index, 0, cfg.presets.len() as i64 - 1);
        cfg.selected_preset = if clamped < 0 { 0 } else { clamped as usize };
    }
}

// --- Upstream `config/gui/NoisePresetGUI.java` ---

/// Upstream `Option<?>` children of the noise preset groups (the label's
/// state is a `Component`, the two buttons are `CustomButtonOption`s).
#[derive(Clone)]
pub enum NoisePresetOptionRef {
    /// Upstream an `Option<String>` (presetTitle, description).
    Str(OptionHandleT<String>),
    /// Upstream an `Option<Integer>` (selectedNoisePreset).
    Int(OptionHandleT<i32>),
    /// Upstream the `LabelOption configInvalidLabel`.
    Label(OptionHandleT<Component>),
    /// Upstream a `CustomButtonOption`.
    Button(Arc<CustomButtonOption>),
}

/// Upstream `NoisePresetGUI.formatLastException()`.
fn format_last_exception() -> String {
    // Upstream `NoisePresetConfig.lastException != null
    //     ? NoisePresetConfig.lastException.getMessage() : ""`.
    crate::preset::LAST_EXCEPTION.with(|last| {
        last.borrow()
            .clone()
            .unwrap_or_else(String::new)
    })
}

/// Upstream `NoisePresetGUI.setPresetDescription()`.
fn noise_set_preset_description(description: &OptionHandleT<String>) {
    // Upstream `setPresetDescription(description, description.pendingValue().isBlank()
    //     ? "Description is empty" : description.pendingValue())`.
    let pending = description.pending_value();
    let new_value = if pending.trim().is_empty() {
        "Description is empty".to_string()
    } else {
        pending
    };
    noise_set_preset_description_opt(description, &new_value);
}

/// Upstream `NoisePresetGUI.setPresetDescription(Option<String>, String)`.
fn noise_set_preset_description_opt(description: &OptionHandleT<String>, new_value: &str) {
    // Upstream `((StringControllerDuck) descriptionOption.controller())
    //     .betterclouds$setDescription(OptionDescription.of(Component.literal(newValue)))`;
    // the ported `StringController` carries no state of its own, so the duck
    // is keyed by the owning option's id.
    StringControllerDuck::betterclouds_set_description(
        &StringControllerDuckOf(description.id),
        OptionDescriptionHandle::of_single(Component::literal(new_value.to_string())),
    );
}

/// Upstream `NoisePresetGUI.setOptionEditable(Option<?>)` (the free form the
/// constructor's closures share with the method).
fn noise_set_option_editable_typed<T: Clone + 'static>(
    config: &Arc<Mutex<Config>>,
    option: &OptionHandleT<T>,
) {
    // Upstream `boolean editable = config.noisePreset().editable;`
    let editable = config.lock().unwrap().noise_preset().base.editable;
    // Upstream `option.forgetPendingValue();`
    option.forget_pending_value();
    // Upstream `option.setAvailable(editable);`
    option.set_available(editable);
    // Upstream `((OptionDuck) option).betterclouds$appendToDescription(
    //     OptionDescription.of(!editable
    //         ? Component.translatable("betterclouds.config.message.fieldControlledByNoisePreset")
    //         : Component.literal("")));`.
    let appended = if !editable {
        Component::translatable("betterclouds.config.message.fieldControlledByNoisePreset")
    } else {
        Component::literal("")
    };
    OptionDuck::betterclouds_append_to_description(
        option,
        OptionDescriptionHandle::of_single(appended),
    );
}

/// Upstream `NoisePresetGUI.updateNonResponsiveOptions()`.
fn noise_update_non_responsive_options_impl(
    config: &Arc<Mutex<Config>>,
    noise_builder: &ListOptionBuilderHandle,
    description: &OptionHandleT<String>,
    preset_options_slot: &Mutex<Vec<NoisePresetOptionRef>>,
    remove_slot: &Mutex<Option<Arc<CustomButtonOption>>>,
) {
    // Upstream `((ListOptionDuck) noiseBuilder).betterclouds$setCollapsed(false);`
    noise_builder.betterclouds_set_collapsed(false);
    // Upstream `noisePresetOptions.forEach(this::setOptionEditable);`
    let options = preset_options_slot.lock().unwrap().clone();
    for option in &options {
        match option {
            NoisePresetOptionRef::Str(o) => noise_set_option_editable_typed(config, o),
            NoisePresetOptionRef::Int(o) => noise_set_option_editable_typed(config, o),
            // Upstream `setOptionEditable` only ever receives the bound preset
            // options; the label and the buttons never enter this list.
            NoisePresetOptionRef::Label(_) => {}
            NoisePresetOptionRef::Button(_) => {}
        }
    }
    // Upstream `noiseBuilder.setAvailable(config.noisePreset().editable);`
    noise_builder.set_available(config.lock().unwrap().noise_preset().base.editable);
    // Upstream `setPresetDescription();`
    noise_set_preset_description(description);
    // Upstream `if (removePresetButton != null) removePresetButton.setAvailable(
    //     config.noisePreset().editable && config.noisePresets.size() > 1);`
    let remove = remove_slot.lock().unwrap().clone();
    if let Some(remove) = remove {
        let cfg = config.lock().unwrap();
        remove.set_available(cfg.noise_preset().base.editable && cfg.noise_presets.len() > 1);
    }
}

/// Upstream `config/gui/NoisePresetGUI.java`: the noise preset screen's
/// option inventory. The port carries the aliased `Config` through shared
/// cells the binding and action closures capture (upstream holds the
/// reference); `presetsToBeDeleted` and the dropdown handle ride the same
/// cells because closures outliving the constructor read them.
pub struct NoisePresetGUI {
    /// Upstream `public final Option<Integer> selectedNoisePreset`.
    pub selected_noise_preset: OptionHandleT<i32>,
    /// Upstream `public final ListOption<String> noiseBuilder`.
    pub noise_builder: ListOptionBuilderHandle,
    /// Upstream `public final Option<String> presetTitle`.
    pub preset_title: OptionHandleT<String>,
    /// Upstream `public final Option<String> description`.
    pub description: OptionHandleT<String>,
    /// Upstream `public final LabelOption configInvalidLabel` (its state is
    /// the `configLabelString` component).
    pub config_invalid_label: OptionHandleT<Component>,
    /// Upstream `public final ButtonOption copyPresetButton`.
    pub copy_preset_button: Arc<CustomButtonOption>,
    /// Upstream `public final ButtonOption removePresetButton`.
    pub remove_preset_button: Arc<CustomButtonOption>,
    /// Upstream `public final List<Tuple<OptionGroup.Builder, List<Option<?>>>> noiseCategory`
    /// (upstream the tuples alias the live group lists; the port snapshots
    /// them, the groups are final and never mutated after construction).
    pub noise_category: Vec<Tuple<OptionGroupBuilder, Vec<NoisePresetOptionRef>>>,
    /// Upstream `public final List<Option<?>> noisePresetGroup`.
    pub noise_preset_group: Vec<NoisePresetOptionRef>,
    /// Upstream `private final List<Option<?>> noisePresetOptions`.
    noise_preset_options: Arc<Mutex<Vec<NoisePresetOptionRef>>>,
    /// Upstream `private final List<Option<?>> noiseErrorMessages`.
    pub noise_error_messages: Vec<NoisePresetOptionRef>,
    /// Upstream `private final Config config` (the port aliases the live
    /// `Config` through this cell).
    config: Arc<Mutex<Config>>,
    /// Upstream `public Component configLabelString` (a mutable field).
    config_label_string: Arc<Mutex<Component>>,
    /// Upstream `private final List<NoisePresetConfig> presetsToBeDeleted`
    /// (upstream a single-threaded `ArrayList`; the port aliases it in a
    /// shared cell because the dropdown's formatter closure also reads it).
    presets_to_be_deleted: Arc<Mutex<Vec<NoisePresetConfig>>>,
    /// The `SelectDropdownController` the selectedNoisePreset option's
    /// customController builds (upstream the listener downcasts
    /// `opt.controller()` to it). The `Mutex` wrapper is the port's aliasing
    /// adaptation for the controller's `RefCell` interior.
    select_slot: Arc<Mutex<Option<Arc<Mutex<SelectDropdownController<NoisePresetConfig>>>>>>,
    /// The `description` handle the description binding's setter reaches
    /// before the option is built (upstream the field reference exists by
    /// construction).
    description_slot: Arc<Mutex<Option<OptionHandleT<String>>>>,
}

impl NoisePresetGUI {
    /// Upstream `public NoisePresetGUI(Config defaults, Config config)`.
    pub fn new(defaults: &Config, config: Arc<Mutex<Config>>) -> Self {
        // Upstream `config.sortNoisePresets();`
        config.lock().unwrap().sort_noise_presets(true);

        let presets_to_be_deleted: Arc<Mutex<Vec<NoisePresetConfig>>> =
            Arc::new(Mutex::new(Vec::new()));
        let config_label_string: Arc<Mutex<Component>> = Arc::new(Mutex::new(
            // Upstream `Component.translatable("betterclouds.config.noisePreset.presetValid", "")`.
            Component::translatable_args(
                "betterclouds.config.noisePreset.presetValid",
                &["".to_string()],
            ),
        ));
        let description_slot: Arc<Mutex<Option<OptionHandleT<String>>>> =
            Arc::new(Mutex::new(None));

        // Upstream `presetTitle = createOption(String.class, "presetTitle", false)
        //     .binding(config.noisePreset().title, () -> config.noisePreset().title,
        //              val -> config.noisePreset().title = val)
        //     .customController(StringController::new).build();`
        let preset_title = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option_desc::<String>("presetTitle", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.noise_preset().base.title.clone(),
                Arc::new(move || cfg_get.lock().unwrap().noise_preset().base.title.clone()),
                Arc::new(move |val: &String| {
                    cfg_set.lock().unwrap().noise_preset_mut().base.title = val.clone()
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<String>| string_controller(opt)),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `description = createOption(String.class, "presetDescription", false)
        //     .binding("", () -> config.noisePreset().description,
        //              val -> { config.noisePreset().description = val; setPresetDescription(); })
        //     .customController(StringController::new).build();`
        let description = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let slot_set = description_slot.clone();
            let mut builder = create_option_desc::<String>("presetDescription", false);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                String::new(),
                Arc::new(move || cfg_get.lock().unwrap().noise_preset().base.description.clone()),
                Arc::new(move |val: &String| {
                    // Upstream `config.noisePreset().description = val; setPresetDescription();`
                    // (the option handle lands in the slot right after `build()`).
                    cfg_set.lock().unwrap().noise_preset_mut().base.description = val.clone();
                    if let Some(description) = slot_set.lock().unwrap().clone() {
                        noise_set_preset_description(&description);
                    }
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<String>| string_controller(opt)),
            );
            let description = YACLOptionBuilder::build(&mut builder);
            *description_slot.lock().unwrap() = Some(description.clone());
            description
        };

        // Upstream `configInvalidLabel = LabelOption.createBuilder().state(
        //     StateManager.createInstant(configLabelString, () -> configLabelString,
        //                               s -> configLabelString = s)).build();`
        let config_invalid_label = {
            let label_get = config_label_string.clone();
            let label_set = config_label_string.clone();
            let binding = Binding::generic(
                config_label_string.lock().unwrap().clone(),
                Arc::new(move || label_get.lock().unwrap().clone()),
                Arc::new(move |state: &Component| *label_set.lock().unwrap() = state.clone()),
            );
            label_option_create_with_state(
                config_label_string.lock().unwrap().clone(),
                &binding,
            )
        };

        // Upstream `noiseBuilder = ListOption.<String>createBuilder().name(...)
        //     .description(...).state(StateManager.createInstant(
        //         defaults.noisePreset().octavesToStringList(),
        //         () -> config.noisePreset().octavesToStringList(),
        //         l -> configInvalidLabel.requestSet(Component.translatable(
        //             config.noisePreset().octavesFromStringList(l)
        //                 ? "...presetValid" : "...presetInvalid", formatLastException()))))
        //     .listener((option, _) -> option.applyValue())
        //     .controller(StringControllerBuilder::create).collapsed(false)
        //     .minimumNumberOfEntries(1).maximumNumberOfEntries(10).initial("").build();`
        let noise_builder = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let label_set = config_invalid_label.clone();
            let binding = Binding::generic(
                // Upstream `defaults.noisePreset().octavesToStringList()`.
                defaults.noise_preset().octaves_to_string_list(),
                Arc::new(move || cfg_get.lock().unwrap().noise_preset().octaves_to_string_list()),
                Arc::new(move |l: &Vec<String>| {
                    let valid =
                        cfg_set.lock().unwrap().noise_preset_mut().octaves_from_string_list(l);
                    let key = if valid {
                        "betterclouds.config.noisePreset.presetValid"
                    } else {
                        "betterclouds.config.noisePreset.presetInvalid"
                    };
                    label_set.request_set(Component::translatable_args(
                        key,
                        &[format_last_exception()],
                    ));
                }),
            );
            let mut builder = ListOptionBuilderHandle(0);
            builder
                .name(group_label("noise.builder"))
                .description(OptionDescriptionHandle::of_single(group_description(
                    "noise.builder",
                )))
                .state(state_manager_create_instant(&binding))
                // Upstream `.listener((option, _) -> option.applyValue())` (the
                // stub-stage `ListOption` surface records nothing).
                .listener(Box::new(|| {}))
                // Upstream `.controller(StringControllerBuilder::create)` (the
                // `StringController` per entry rides the same stub stage).
                .controller(Box::new(string_controller_builder_create))
                // Upstream `.collapsed(false)`.
                .collapsed(false)
                // Upstream `.minimumNumberOfEntries(1)`.
                .minimum_number_of_entries(1)
                // Upstream `.maximumNumberOfEntries(10)`.
                .maximum_number_of_entries(10)
                // Upstream `.initial("")`.
                .initial(String::new());
            // Upstream `((ListOptionDuck) noiseBuilder).betterclouds$setForceExpanded(true);`
            builder.betterclouds_set_force_expanded(true);
            builder
        };

        // Upstream `noisePresetOptions.addAll(Arrays.asList(presetTitle, description));`
        let noise_preset_options_slot: Arc<Mutex<Vec<NoisePresetOptionRef>>> =
            Arc::new(Mutex::new(vec![
                NoisePresetOptionRef::Str(preset_title.clone()),
                NoisePresetOptionRef::Str(description.clone()),
            ]));

        // Upstream `removePresetButton = ...` — the action closures reach the
        // button through this cell.
        let remove_slot: Arc<Mutex<Option<Arc<CustomButtonOption>>>> =
            Arc::new(Mutex::new(None));

        // Upstream `selectedNoisePreset = createOption(int.class, "noisePreset")
        //     .binding(defaults.selectedNoisePreset, () -> config.selectedNoisePreset,
        //              val -> config.selectedNoisePreset = val)
        //     .customController(opt -> new SelectDropdownController<>(opt, config.noisePresets,
        //         (_, preset) -> {...}))
        //     .listener((opt, _) -> {...}).build();`
        let select_slot: Arc<
            Mutex<Option<Arc<Mutex<SelectDropdownController<NoisePresetConfig>>>>>,
        > = Arc::new(Mutex::new(None));
        let selected_noise_preset = {
            let select_slot_c = select_slot.clone();
            let cfg_ctrl = config.clone();
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let ptd_fmt = presets_to_be_deleted.clone();
            let mut builder = create_option_desc::<i32>("noisePreset", true);
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.selected_noise_preset as i32,
                Arc::new(move || cfg_get.lock().unwrap().selected_noise_preset as i32),
                Arc::new(move |val: &i32| {
                    cfg_set.lock().unwrap().selected_noise_preset = *val as usize
                }),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(move |opt: &OptionHandleT<i32>| {
                    // Upstream `new SelectDropdownController<>(opt, config.noisePresets,
                    //     (_, preset) -> ...)`. The dropdown reads the option through
                    // the `Option<Integer>` surface; the port carries the aliased
                    // config in the closures.
                    let _ = opt;
                    let dyn_option = OptionIntegerDyn::new(
                        Arc::new({
                            let cfg = cfg_ctrl.clone();
                            move || cfg.lock().unwrap().selected_noise_preset as i32
                        }),
                        Arc::new({
                            let cfg = cfg_ctrl.clone();
                            move |value: i32| {
                                // Upstream `Option.requestSet` records the pending
                                // value; the listener applies it to the config.
                                cfg.lock().unwrap().selected_noise_preset = value as usize;
                            }
                        }),
                        Arc::new(|| false),
                        Arc::new(|| Component::literal(String::new())),
                    );
                    let select = Arc::new(Mutex::new(SelectDropdownController::new(
                        dyn_option,
                        cfg_ctrl.lock().unwrap().noise_presets.clone(),
                        Arc::new({
                            let ptd = ptd_fmt.clone();
                            move |_index: i32, preset: &NoisePresetConfig| -> Component {
                            // Upstream the dropdown's value formatter.
                            let deleted = ptd.lock().unwrap().contains(preset);
                            if preset.base.title.trim().is_empty() {
                                // Upstream `Component.translatable(LANG_KEY_PREFIX +
                                //     ".entry.noisePreset.untitled").withStyle(style ->
                                //     style.withColor(GRAY).withItalic(true).withStrikethrough(deleted))`.
                                Component::translatable(format!(
                                    "{}.entry.noisePreset.untitled",
                                    lang_key_prefix()
                                ))
                                .with_style(|style| {
                                    style
                                        .with_color(ChatFormatting::Gray)
                                        .with_italic(true)
                                        .with_strikethrough(deleted)
                                })
                            } else if !preset.base.editable {
                                // Upstream `Component.literal(preset.title + " \u00A77(\u00A7obuilt-in\u00A7r\u00A77)\u00A7r")`.
                                Component::literal(format!(
                                    "{} \u{a7}7(\u{a7}obuilt-in\u{a7}r\u{a7}7)\u{a7}r",
                                    preset.base.title
                                ))
                            } else {
                                // Upstream `Component.literal(preset.title).withStyle(style ->
                                //     style.withStrikethrough(deleted))`.
                                Component::literal(preset.base.title.clone()).with_style(
                                    |style| style.with_strikethrough(deleted),
                                )
                            }
                            }
                        }),
                    )));
                    *select_slot_c.lock().unwrap() = Some(select);
                    ControllerHandle(0)
                }),
            );
            let cfg_l = config.clone();
            let slot_l = select_slot.clone();
            let nb_l = noise_builder.clone();
            let options_l = noise_preset_options_slot.clone();
            let remove_l = remove_slot.clone();
            let desc_l = description.clone();
            YACLOptionBuilder::listener(
                &mut builder,
                Box::new(move |opt: &OptionHandleT<i32>, _: &i32| {
                    // Upstream `opt.applyValue();`
                    opt.apply_value();
                    // Upstream `if (opt.controller() instanceof SelectDropdownController select)
                    //     select.updateValues();`
                    let select = slot_l.lock().unwrap().clone();
                    if let Some(select) = select {
                        select.lock().unwrap().update_values();
                    }
                    // Upstream `syncPresetOptions();` — its `noiseBuilder.requestSet(
                    //     config.noisePreset().octavesToStringList())` rides the
                    // stub-stage `ListOption` surface (the ported builder records
                    // nothing until the YACL engine port lands); the
                    // `updateNonResponsiveOptions()` half runs now.
                    noise_update_non_responsive_options_impl(
                        &cfg_l, &nb_l, &desc_l, &options_l, &remove_l,
                    );
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `final Component removeButtonRemoveText = Component.translatable(
        //     LANG_KEY_PREFIX + ".entry.noisePreset.remove");`
        let remove_button_remove_text = Component::translatable(format!(
            "{}.entry.noisePreset.remove",
            lang_key_prefix()
        ));
        // Upstream `final Component removeButtonRestoreText = Component.translatable(
        //     LANG_KEY_PREFIX + ".entry.noisePreset.restore");`
        let remove_button_restore_text = Component::translatable(format!(
            "{}.entry.noisePreset.restore",
            lang_key_prefix()
        ));

        // Upstream `removePresetButton = CustomButtonOption.createBuilder()
        //     .name(() -> presetsToBeDeleted.contains(config.noisePreset())
        //         ? removeButtonRestoreText : removeButtonRemoveText)
        //     .available(config.noisePresets.size() > 1)
        //     .action((_, option) -> {...}).build();`
        let remove_slot: Arc<Mutex<Option<Arc<CustomButtonOption>>>> = Arc::new(Mutex::new(None));
        let remove_preset_button = {
            let cfg_name = config.clone();
            let ptd_name = presets_to_be_deleted.clone();
            let cfg_act = config.clone();
            let ptd_act = presets_to_be_deleted.clone();
            let available = config.lock().unwrap().noise_presets.len() > 1;
            let builder = CustomButtonOption::create_builder()
                .name(Some(Arc::new(move || {
                    // Upstream the remove/restore name supplier.
                    let current = cfg_name.lock().unwrap().noise_preset().clone();
                    if ptd_name.lock().unwrap().contains(&current) {
                        remove_button_restore_text.clone()
                    } else {
                        remove_button_remove_text.clone()
                    }
                })))
                .available(available)
                .action(Some(Arc::new(
                    move |_: &YaclScreen, option: &Arc<CustomButtonOption>| {
                        // Upstream `if (config.noisePresets.size() <= 1
                        //     || !config.noisePreset().editable) {
                        //     option.setAvailable(false); return; }`
                        let disabled = {
                            let cfg = cfg_act.lock().unwrap();
                            cfg.noise_presets.len() <= 1 || !cfg.noise_preset().base.editable
                        };
                        if disabled {
                            option.set_available(false);
                            return;
                        }
                        // Upstream `if (presetsToBeDeleted.contains(config.noisePreset())) {
                        //     presetsToBeDeleted.remove(config.noisePreset());
                        // } else { presetsToBeDeleted.add(config.noisePreset()); }`
                        let current = cfg_act.lock().unwrap().noise_preset().clone();
                        let mut ptd = ptd_act.lock().unwrap();
                        if let Some(position) = ptd.iter().position(|preset| *preset == current) {
                            ptd.remove(position);
                        } else {
                            ptd.push(current);
                        }
                    },
                )))
                .build();
            builder
        };
        *remove_slot.lock().unwrap() = Some(remove_preset_button.clone());

        // Upstream `copyPresetButton = CustomButtonOption.createBuilder()
        //     .name(() -> Component.translatable(LANG_KEY_PREFIX + ".entry.noisePreset.copy"))
        //     .action((_, _) -> {...}).build();`
        let copy_preset_button = {
            let cfg_act = config.clone();
            let slot_act = select_slot.clone();
            let selected_c = selected_noise_preset.clone();
            let desc_c = description.clone();
            let options_c = noise_preset_options_slot.clone();
            let remove_c = remove_slot.clone();
            let nb_c = noise_builder.clone();
            CustomButtonOption::create_builder()
                .name(Some(Arc::new(|| {
                    Component::translatable(format!("{}.entry.noisePreset.copy", lang_key_prefix()))
                })))
                .action(Some(Arc::new(
                    move |_: &YaclScreen, _: &Arc<CustomButtonOption>| {
                        // Upstream `NoisePresetConfig preset = new NoisePresetConfig(config.noisePreset());`
                        // (the copy constructor).
                        let mut preset = cfg_act.lock().unwrap().noise_preset().clone();
                        // Upstream `preset.title = Component.translatable(
                        //     LANG_KEY_PREFIX + ".entry.noisePreset.copyOf",
                        //     config.noisePreset().title).getString();`
                        let title_source =
                            cfg_act.lock().unwrap().noise_preset().base.title.clone();
                        preset.base.title =
                            Component::translatable_args(
                                format!("{}.entry.noisePreset.copyOf", lang_key_prefix()),
                                &[title_source],
                            )
                            .0
                            .clone();
                        // Upstream `preset.markAsCopy();`
                        preset.base.mark_as_copy();
                        // Upstream `config.noisePresets.addFirst(preset);`
                        cfg_act.lock().unwrap().noise_presets.insert(0, preset);
                        // Upstream `selectedNoisePreset.requestSet(0);`
                        selected_c.request_set(0);
                        // Upstream `if (selectedNoisePreset.controller() instanceof
                        //     SelectDropdownController select) select.updateValues();`
                        let select = slot_act.lock().unwrap().clone();
                        if let Some(select) = select {
                            select.lock().unwrap().update_values();
                        }
                        // Upstream `updateNonResponsiveOptions();`
                        noise_update_non_responsive_options_impl(
                            &cfg_act, &nb_c, &desc_c, &options_c, &remove_c,
                        );
                    },
                )))
                .build()
        };

        // Upstream `noisePresetGroup.addAll(Arrays.asList(selectedNoisePreset, presetTitle,
        //     description, copyPresetButton, removePresetButton));`
        let noise_preset_group: Vec<NoisePresetOptionRef> = vec![
            NoisePresetOptionRef::Int(selected_noise_preset.clone()),
            NoisePresetOptionRef::Str(preset_title.clone()),
            NoisePresetOptionRef::Str(description.clone()),
            NoisePresetOptionRef::Button(copy_preset_button.clone()),
            NoisePresetOptionRef::Button(remove_preset_button.clone()),
        ];

        // Upstream `noiseErrorMessages.add(configInvalidLabel);`
        let noise_error_messages: Vec<NoisePresetOptionRef> = vec![
            NoisePresetOptionRef::Label(config_invalid_label.clone()),
        ];

        // Upstream `noiseCategory.add(new Tuple<>(OptionGroup.createBuilder()
        //     .name(groupLabel("noise.preset")), noisePresetGroup));`
        // and the same for `noise.issues` over `noiseErrorMessages`.
        let noise_category: Vec<Tuple<OptionGroupBuilder, Vec<NoisePresetOptionRef>>> = vec![
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("noise.preset")),
                noise_preset_group.clone(),
            ),
            Tuple(
                OptionGroupBuilder::create_builder().name(group_label("noise.issues")),
                noise_error_messages.clone(),
            ),
        ];

        // Upstream `updateNonResponsiveOptions();`
        noise_update_non_responsive_options_impl(
            &config,
            &noise_builder,
            &description,
            &noise_preset_options_slot,
            &remove_slot,
        );

        Self {
            selected_noise_preset,
            noise_builder,
            preset_title,
            description,
            config_invalid_label,
            copy_preset_button,
            remove_preset_button,
            noise_category,
            noise_preset_group,
            noise_preset_options: noise_preset_options_slot,
            noise_error_messages,
            config,
            config_label_string,
            presets_to_be_deleted,
            select_slot,
            description_slot,
        }
    }

    /// Upstream `NoisePresetGUI.onSave()`.
    pub fn on_save(&self) {
        // Upstream `if (presetsToBeDeleted.isEmpty()) return;`
        let to_be_deleted = self.presets_to_be_deleted.lock().unwrap().clone();
        if to_be_deleted.is_empty() {
            return;
        }
        let mut cfg = self.config.lock().unwrap();
        // Upstream `NoisePresetConfig currentPreset = config.noisePreset();`
        let current_preset = cfg.noise_preset().clone();
        // Upstream `for (NoisePresetConfig preset : presetsToBeDeleted)
        //     config.noisePresets.remove(preset);`
        cfg.noise_presets.retain(|preset| !to_be_deleted.contains(preset));
        // Upstream `config.selectedNoisePreset = Mth.clamp(
        //     config.noisePresets.indexOf(currentPreset), 0, config.noisePresets.size() - 1);`
        let index = cfg
            .noise_presets
            .iter()
            .position(|preset| *preset == current_preset)
            .map(|i| i as i64)
            .unwrap_or(-1);
        cfg.selected_noise_preset =
            clamp(index, 0, cfg.noise_presets.len() as i64 - 1) as usize;
    }
}

/// Upstream `ConfigGUI`'s shared `Option<?>` lists: the typed handle for each
/// option that sits in a category or group built here.
#[derive(Clone)]
pub enum ConfigOptionRef {
    /// Upstream an `Option<Integer>` (chunkSize, distance).
    Int(OptionHandleT<i32>),
    /// Upstream an `Option<Float>`.
    Float(OptionHandleT<f32>),
    /// Upstream an `Option<Boolean>`.
    Bool(OptionHandleT<bool>),
    /// Upstream an `Option<Config.TimeSource>`.
    TimeSource(OptionHandleT<TimeSource>),
    /// Upstream an `Option<Color>` (the shaderPresetGUI color options).
    Color(OptionHandleT<Color>),
    /// Upstream the shaderPresetGUI sub-GUI's options.
    Shader(ShaderPresetOptionRef),
    /// Upstream the noisePresetGUI sub-GUI's options.
    Noise(NoisePresetOptionRef),
    /// Upstream the sereneSeasonsCompatGUI sub-GUI's options.
    Serene(SereneSeasonsOptionRef),
}

impl From<OptionHandleT<i32>> for ConfigOptionRef {
    fn from(v: OptionHandleT<i32>) -> Self {
        Self::Int(v)
    }
}

impl From<OptionHandleT<f32>> for ConfigOptionRef {
    fn from(v: OptionHandleT<f32>) -> Self {
        Self::Float(v)
    }
}

impl From<OptionHandleT<bool>> for ConfigOptionRef {
    fn from(v: OptionHandleT<bool>) -> Self {
        Self::Bool(v)
    }
}

impl From<OptionHandleT<TimeSource>> for ConfigOptionRef {
    fn from(v: OptionHandleT<TimeSource>) -> Self {
        Self::TimeSource(v)
    }
}

impl From<OptionHandleT<Color>> for ConfigOptionRef {
    fn from(v: OptionHandleT<Color>) -> Self {
        Self::Color(v)
    }
}

impl From<ShaderPresetOptionRef> for ConfigOptionRef {
    fn from(v: ShaderPresetOptionRef) -> Self {
        Self::Shader(v)
    }
}

impl From<NoisePresetOptionRef> for ConfigOptionRef {
    fn from(v: NoisePresetOptionRef) -> Self {
        Self::Noise(v)
    }
}

impl From<SereneSeasonsOptionRef> for ConfigOptionRef {
    fn from(v: SereneSeasonsOptionRef) -> Self {
        Self::Serene(v)
    }
}

/// Upstream the `OptionGroup.Builder` element of a category's group list:
/// either a real group builder or the wrapper standing in for a list option.
#[derive(Clone)]
pub enum ConfigGroupBuilder {
    /// Upstream `OptionGroup.createBuilder()`.
    Group(OptionGroupBuilder),
    /// Upstream `new OptionGroupBuilderWrapper(ListOption.Builder)`.
    Wrapper(OptionGroupBuilderWrapper),
}

/// Upstream `config/gui/ConfigGUI.java` (the main config screen's option
/// inventory): builds every top-level option, assembles the categories and
/// their groups from the sub-GUIs' shared groups, and keys the noise list
/// option on the noise category's builder for `assemble`.
pub struct ConfigGUI {
    /// Upstream `public final ShaderPresetGUI shaderPresetGUI;`
    pub shader_preset_gui: ShaderPresetGUI,
    /// Upstream `public final NoisePresetGUI noisePresetGUI;`
    pub noise_preset_gui: NoisePresetGUI,
    /// Upstream `public final SereneSeasonsGUI sereneSeasonsCompatGUI;`
    pub serene_seasons_compat_gui: SereneSeasonsGUI,
    /// Upstream `public final DimensionsGUI dimensionsGUI;`
    pub dimensions_gui: DimensionsGUI,

    /// Upstream `public final Option<Integer> chunkSize;`
    pub chunk_size: OptionHandleT<i32>,
    /// Upstream `public final Option<Integer> distance;` (the vanilla cloud
    /// render distance option, bound through `options.cloudRange()`).
    pub distance: OptionHandleT<i32>,
    /// Upstream `public final Option<Float> fuzziness;`
    pub fuzziness: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> spacing;`
    pub spacing: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> sparsity;`
    pub sparsity: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> randomPlacement;`
    pub random_placement: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> yRange;`
    pub y_range: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> yOffset;`
    pub y_offset: OptionHandleT<f32>,
    /// Upstream `public final Option<Config.TimeSource> timeSource;`
    pub time_source: OptionHandleT<TimeSource>,
    /// Upstream `public final Option<Float> bottomSparsity;`
    pub bottom_sparsity: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> samplingScale;`
    pub sampling_scale: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> sizeXZ;`
    pub size_xz: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> sizeY;`
    pub size_y: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> scaleFalloffMin;`
    pub scale_falloff_min: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> travelSpeed;`
    pub travel_speed: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> windEffectFactor;`
    pub wind_effect_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> windSpeedFactor;`
    pub wind_speed_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> colorVariationFactor;`
    pub color_variation_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Boolean> celestialBodyHalo;`
    pub celestial_body_halo: OptionHandleT<bool>,
    /// Upstream `public final Option<Float> sunHaloSizeMultiplier;`
    pub sun_halo_size_multiplier: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> moonHaloSizeMultiplier;`
    pub moon_halo_size_multiplier: OptionHandleT<f32>,
    /// Upstream `public final Option<Boolean> nearCloudFade;`
    pub near_cloud_fade: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> enabled;`
    pub enabled: OptionHandleT<bool>,
    /// Upstream `public final Option<Float> fogRangeFactor;`
    pub fog_range_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> fogDensityFactor;`
    pub fog_density_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Float> fogEndFactor;`
    pub fog_end_factor: OptionHandleT<f32>,
    /// Upstream `public final Option<Boolean> usePersistentBuffers;`
    pub use_persistent_buffers: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> useFrustumCulling;`
    pub use_frustum_culling: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> useSamplerCaching;`
    pub use_sampler_caching: OptionHandleT<bool>,
    /// Upstream `public final Option<Boolean> useFallbacks;`
    pub use_fallbacks: OptionHandleT<bool>,

    /// Upstream `List<Tuple<ConfigCategory.Builder, List<Tuple<OptionGroup.Builder,
    /// List<Option<?>>>>>> categories`.
    pub categories: Vec<Tuple<ConfigCategoryBuilder, Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>>>,
    /// Upstream `Map<ConfigCategory.Builder, Tuple<Integer, ListOption<?>>> listOptions`,
    /// keyed on the builder's id (the ported stand-in for object identity).
    pub list_options: HashMap<u64, (usize, ListOptionBuilderHandle)>,

    /// Upstream the per-category group lists, shared with the categories
    /// assembled here.
    pub common_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>,
    pub generation_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>,
    pub appearance_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>,
    pub performance_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>,
    pub compat_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>,

    /// Upstream the shared group lists.
    pub common_generation_group: Vec<ConfigOptionRef>,
    pub common_appearance_group: Vec<ConfigOptionRef>,
    pub generation_visual_group: Vec<ConfigOptionRef>,
    pub generation_performance_group: Vec<ConfigOptionRef>,
    pub appearance_geometry_group: Vec<ConfigOptionRef>,
    pub appearance_visibility_group: Vec<ConfigOptionRef>,
    pub appearance_color_group: Vec<ConfigOptionRef>,
    pub appearance_sky_group: Vec<ConfigOptionRef>,
    pub performance_generation_group: Vec<ConfigOptionRef>,
    pub performance_technical_group: Vec<ConfigOptionRef>,

    /// Upstream `private final Config config;`
    pub config: Arc<Mutex<Config>>,
}

impl ConfigGUI {
    /// Upstream `public ConfigGUI(Config defaults, Config config)`.
    pub fn new(defaults: &Config, config: Arc<Mutex<Config>>) -> Self {
        // Upstream `shaderPresetGUI = new ShaderPresetGUI(defaults, config);` etc.
        let shader_preset_gui = ShaderPresetGUI::new(defaults, config.clone());
        let noise_preset_gui = NoisePresetGUI::new(defaults, config.clone());
        let serene_seasons_compat_gui =
            SereneSeasonsGUI::new(&defaults.serene_seasons_config, config.clone());
        let dimensions_gui = DimensionsGUI::new(defaults, config.clone());

        // Upstream `chunkSize = createOption(int.class, "chunkSize").binding(defaults.chunkSize,
        //     () -> config.chunkSize, val -> config.chunkSize = val)
        //     .customController(opt -> new IntegerSliderController(opt, 16, 128, 8)).build();`.
        let chunk_size = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<i32>("chunkSize");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.chunk_size,
                Arc::new(move || cfg_get.lock().unwrap().chunk_size),
                Arc::new(move |val: &i32| cfg_set.lock().unwrap().chunk_size = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<i32>| {
                    integer_slider_controller(opt, 16, 128, 8, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `final Supplier<Options> options = () -> Minecraft.getInstance().options;`.
        // Upstream `int defaultDistance = ((SimpleOptionAccessor) (Object) options.get().cloudRange()).getInitialValue();`.
        let default_distance = config_seams_state::cloud_range_initial();

        // Upstream `distance = YACLOptionBuilder.create(Option.<Integer>createBuilder())
        //     .name(Component.translatable("options.renderCloudsDistance")).instant(true)
        //     .binding(defaultDistance, () -> options.get().cloudRange().get(), val -> options.get().cloudRange().set(val))
        //     .customController(opt -> new IntegerSliderController(opt, 1, Math.max(defaultDistance, 128), 1)).build();`
        // (the cloudRange read/write rides the ported seam state).
        let distance = {
            let mut builder =
                yacl_option_builder_create::<i32>(Box::new(PlainOptionBuilderDelegate::default()));
            // Upstream `.name(Component.translatable("options.renderCloudsDistance"))`.
            YACLOptionBuilder::name(
                &mut builder,
                Component::translatable("options.renderCloudsDistance"),
            );
            // Upstream `.instant(true)`.
            YACLOptionBuilder::instant(&mut builder, true);
            let opt_get = Arc::new(move || config_seams_state::cloud_range());
            let opt_set = Arc::new(move |val: &i32| config_seams_state::set_cloud_range(*val));
            YACLOptionBuilder::binding_generic(&mut builder, default_distance, opt_get, opt_set);
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(move |opt: &OptionHandleT<i32>| {
                    integer_slider_controller(opt, 1, default_distance.max(128), 1, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.fuzziness = createOption(float.class, "fuzziness")
        //         .binding(defaults.fuzziness, () -> config.fuzziness, val -> config.fuzziness = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let fuzziness = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("fuzziness");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.fuzziness,
                Arc::new(move || cfg_get.lock().unwrap().fuzziness),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().fuzziness = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.spacing = createOption(float.class, "spacing")
        //         .binding(defaults.spacing, () -> config.spacing, val -> config.spacing = val)
        //         .customController(opt -> new FloatSliderController(opt, 2.0f, 64.0f, 0.25f))
        //         .build();`.
        let spacing = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("spacing");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.spacing,
                Arc::new(move || cfg_get.lock().unwrap().spacing),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().spacing = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 2.0, 64.0, 0.25, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.sparsity = createOption(float.class, "sparsity")
        //         .binding(defaults.sparsity, () -> config.sparsity, val -> config.sparsity = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let sparsity = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("sparsity");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.sparsity,
                Arc::new(move || cfg_get.lock().unwrap().sparsity),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().sparsity = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.randomPlacement = createOption(float.class, "randomPlacement")
        //         .binding(defaults.randomPlacement, () -> config.randomPlacement, val -> config.randomPlacement = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let random_placement = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("randomPlacement");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.random_placement,
                Arc::new(move || cfg_get.lock().unwrap().random_placement),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().random_placement = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.yRange = createOption(float.class, "yRange")
        //         .binding(defaults.yRange, () -> config.yRange, val -> config.yRange = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 265.0f, 1.0f))
        //         .build();`.
        let y_range = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("yRange");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.y_range,
                Arc::new(move || cfg_get.lock().unwrap().y_range),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().y_range = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 265.0, 1.0, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.yOffset = createOption(float.class, "yOffset")
        //         .binding(defaults.yOffset, () -> config.yOffset, val -> config.yOffset = val)
        //         .customController(opt -> new FloatSliderController(opt, -384.0f, 256.0f, 8.0f))
        //         .build();`.
        let y_offset = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("yOffset");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.y_offset,
                Arc::new(move || cfg_get.lock().unwrap().y_offset),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().y_offset = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, -384.0, 256.0, 8.0, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.bottomSparsity = createOption(float.class, "bottomSparsity")
        //         .binding(defaults.bottomSparsity, () -> config.bottomSparsity, val -> config.bottomSparsity = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let bottom_sparsity = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("bottomSparsity");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.bottom_sparsity,
                Arc::new(move || cfg_get.lock().unwrap().bottom_sparsity),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().bottom_sparsity = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.samplingScale = createOption(float.class, "samplingScale")
        //         .binding(defaults.samplingScale, () -> config.samplingScale, val -> config.samplingScale = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.25f, 4.0f, 0.01f, ConfigGUI::formatAstimes))
        //         .build();`.
        let sampling_scale = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("samplingScale");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.sampling_scale,
                Arc::new(move || cfg_get.lock().unwrap().sampling_scale),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().sampling_scale = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.25, 4.0, 0.01, Some(format_as_times as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.sizeXZ = createOption(float.class, "sizeXZ")
        //         .binding(defaults.sizeXZ, () -> config.sizeXZ, val -> config.sizeXZ = val)
        //         .customController(opt -> new FloatSliderController(opt, 2.0f, 64.0f, 1.0f))
        //         .build();`.
        let size_xz = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("sizeXZ");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.size_xz,
                Arc::new(move || cfg_get.lock().unwrap().size_xz),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().size_xz = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 2.0, 64.0, 1.0, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.sizeY = createOption(float.class, "sizeY")
        //         .binding(defaults.sizeY, () -> config.sizeY, val -> config.sizeY = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 32.0f, 1.0f))
        //         .build();`.
        let size_y = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("sizeY");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.size_y,
                Arc::new(move || cfg_get.lock().unwrap().size_y),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().size_y = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 32.0, 1.0, None)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.scaleFalloffMin = createOption(float.class, "scaleFalloffMin")
        //         .binding(defaults.scaleFalloffMin, () -> config.scaleFalloffMin, val -> config.scaleFalloffMin = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.05f, ConfigGUI::formatAspercent))
        //         .build();`.
        let scale_falloff_min = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("scaleFalloffMin");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.scale_falloff_min,
                Arc::new(move || cfg_get.lock().unwrap().scale_falloff_min),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().scale_falloff_min = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.05, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.travelSpeed = createOption(float.class, "travelSpeed")
        //         .binding(defaults.travelSpeed, () -> config.travelSpeed, val -> config.travelSpeed = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 0.4f, 0.005f, ConfigGUI::formatAsblocks_per_second))
        //         .build();`.
        let travel_speed = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("travelSpeed");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.travel_speed,
                Arc::new(move || cfg_get.lock().unwrap().travel_speed),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().travel_speed = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 0.4, 0.005, Some(format_as_blocks_per_second as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.windEffectFactor = createOption(float.class, "windEffectFactor")
        //         .binding(defaults.windEffectFactor, () -> config.windEffectFactor, val -> config.windEffectFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.05f, ConfigGUI::formatAspercent))
        //         .build();`.
        let wind_effect_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("windEffectFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.wind_effect_factor,
                Arc::new(move || cfg_get.lock().unwrap().wind_effect_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().wind_effect_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.05, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.windSpeedFactor = createOption(float.class, "windSpeedFactor")
        //         .binding(defaults.windSpeedFactor, () -> config.windSpeedFactor, val -> config.windSpeedFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.05f, ConfigGUI::formatAspercent))
        //         .build();`.
        let wind_speed_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("windSpeedFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.wind_speed_factor,
                Arc::new(move || cfg_get.lock().unwrap().wind_speed_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().wind_speed_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.05, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.colorVariationFactor = createOption(float.class, "colorVariationFactor")
        //         .binding(defaults.colorVariationFactor, () -> config.colorVariationFactor, val -> config.colorVariationFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.0f, 1.0f, 0.05f, ConfigGUI::formatAspercent))
        //         .build();`.
        let color_variation_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("colorVariationFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.color_variation_factor,
                Arc::new(move || cfg_get.lock().unwrap().color_variation_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().color_variation_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.0, 1.0, 0.05, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.sunHaloSizeMultiplier = createOption(float.class, "sunHaloSizeMultiplier")
        //         .binding(defaults.sunHaloSizeMultiplier, () -> config.sunHaloSizeMultiplier, val -> config.sunHaloSizeMultiplier = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.05f, 2.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let sun_halo_size_multiplier = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("sunHaloSizeMultiplier");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.sun_halo_size_multiplier,
                Arc::new(move || cfg_get.lock().unwrap().sun_halo_size_multiplier),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().sun_halo_size_multiplier = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.05, 2.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.moonHaloSizeMultiplier = createOption(float.class, "moonHaloSizeMultiplier")
        //         .binding(defaults.moonHaloSizeMultiplier, () -> config.moonHaloSizeMultiplier, val -> config.moonHaloSizeMultiplier = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.05f, 2.0f, 0.01f, ConfigGUI::formatAspercent))
        //         .build();`.
        let moon_halo_size_multiplier = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("moonHaloSizeMultiplier");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.moon_halo_size_multiplier,
                Arc::new(move || cfg_get.lock().unwrap().moon_halo_size_multiplier),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().moon_halo_size_multiplier = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.05, 2.0, 0.01, Some(format_as_percent as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.fogRangeFactor = createOption(float.class, "fogRangeFactor")
        //         .binding(defaults.fogRangeFactor, () -> config.fogRangeFactor, val -> config.fogRangeFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.1f, 8.0f, 0.1f, ConfigGUI::formatAstimes))
        //         .build();`.
        let fog_range_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("fogRangeFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.fog_range_factor,
                Arc::new(move || cfg_get.lock().unwrap().fog_range_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().fog_range_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.1, 8.0, 0.1, Some(format_as_times as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.fogDensityFactor = createOption(float.class, "fogDensityFactor")
        //         .binding(defaults.fogDensityFactor, () -> config.fogDensityFactor, val -> config.fogDensityFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.1f, 8.0f, 0.1f, ConfigGUI::formatAstimes))
        //         .build();`.
        let fog_density_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("fogDensityFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.fog_density_factor,
                Arc::new(move || cfg_get.lock().unwrap().fog_density_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().fog_density_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.1, 8.0, 0.1, Some(format_as_times as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.fogEndFactor = createOption(float.class, "fogEndFactor")
        //         .binding(defaults.fogEndFactor, () -> config.fogEndFactor, val -> config.fogEndFactor = val)
        //         .customController(opt -> new FloatSliderController(opt, 0.1f, 8.0f, 0.1f, ConfigGUI::formatAstimes))
        //         .build();`.
        let fog_end_factor = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<f32>("fogEndFactor");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.fog_end_factor,
                Arc::new(move || cfg_get.lock().unwrap().fog_end_factor),
                Arc::new(move |val: &f32| cfg_set.lock().unwrap().fog_end_factor = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<f32>| {
                    float_slider_controller(opt, 0.1, 8.0, 0.1, Some(format_as_times as ControllerFormatFn))
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.celestialBodyHalo = createOption(boolean.class, "celestialBodyHalo")
        //         .binding(defaults.celestialBodyHalo, () -> config.celestial_body_halo, val -> config.celestial_body_halo = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let celestial_body_halo = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("celestialBodyHalo");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.celestial_body_halo,
                Arc::new(move || cfg_get.lock().unwrap().celestial_body_halo),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().celestial_body_halo = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.nearCloudFade = createOption(boolean.class, "nearCloudFade")
        //         .binding(defaults.nearCloudFade, () -> config.near_cloud_fade, val -> config.near_cloud_fade = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let near_cloud_fade = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("nearCloudFade");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.near_cloud_fade,
                Arc::new(move || cfg_get.lock().unwrap().near_cloud_fade),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().near_cloud_fade = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.enabled = createOption(boolean.class, "enabled")
        //         .binding(defaults.enabled, () -> config.enabled, val -> config.enabled = val)
        //         .customController(BOOLCTRL)
        //         .build();`.
        let enabled = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("enabled");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.enabled,
                Arc::new(move || cfg_get.lock().unwrap().enabled),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().enabled = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    boolean_controller(
                        opt,
                        Some(Box::new(|val: bool| {
                            Component::translatable(format!("{}.entry.enabled.{}", lang_key_prefix(), val))
                        })),
                        false,
                    )
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.usePersistentBuffers = createOption(boolean.class, "usePersistentBuffers")
        //         .binding(defaults.usePersistentBuffers, () -> config.use_persistent_buffers, val -> config.use_persistent_buffers = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let use_persistent_buffers = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("usePersistentBuffers");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.use_persistent_buffers,
                Arc::new(move || cfg_get.lock().unwrap().use_persistent_buffers),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().use_persistent_buffers = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.useFrustumCulling = createOption(boolean.class, "useFrustumCulling")
        //         .binding(defaults.useFrustumCulling, () -> config.use_frustum_culling, val -> config.use_frustum_culling = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let use_frustum_culling = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("useFrustumCulling");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.use_frustum_culling,
                Arc::new(move || cfg_get.lock().unwrap().use_frustum_culling),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().use_frustum_culling = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.useSamplerCaching = createOption(boolean.class, "useSamplerCaching")
        //         .binding(defaults.useSamplerCaching, () -> config.use_sampler_caching, val -> config.use_sampler_caching = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let use_sampler_caching = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("useSamplerCaching");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.use_sampler_caching,
                Arc::new(move || cfg_get.lock().unwrap().use_sampler_caching),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().use_sampler_caching = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };
        // Upstream `this.useFallbacks = createOption(boolean.class, "useFallbacks")
        //         .binding(defaults.useFallbacks, () -> config.use_fallbacks, val -> config.use_fallbacks = val)
        //         .customController(TickBoxController::new)
        //         .build();`.
        let use_fallbacks = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<bool>("useFallbacks");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.use_fallbacks,
                Arc::new(move || cfg_get.lock().unwrap().use_fallbacks),
                Arc::new(move |val: &bool| cfg_set.lock().unwrap().use_fallbacks = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<bool>| {
                    tick_box_controller(opt)
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream `timeSource = createOption(Config.TimeSource.class, "timeSource")
        //     .binding(defaults.timeSource, () -> config.timeSource, val -> config.timeSource = val)
        //     .customController(opt -> new EnumController<>(opt, Config.TimeSource.class)).build();`.
        let time_source = {
            let cfg_get = config.clone();
            let cfg_set = config.clone();
            let mut builder = create_option::<TimeSource>("timeSource");
            YACLOptionBuilder::binding_generic(
                &mut builder,
                defaults.time_source,
                Arc::new(move || cfg_get.lock().unwrap().time_source),
                Arc::new(move |val: &TimeSource| cfg_set.lock().unwrap().time_source = *val),
            );
            YACLOptionBuilder::custom_controller(
                &mut builder,
                Box::new(|opt: &OptionHandleT<TimeSource>| {
                    enum_controller(opt, &["WORLD", "PLAYTIME", "RENDERER"])
                }),
            );
            YACLOptionBuilder::build(&mut builder)
        };

        // Upstream the shared group Vecs, filled in the categories assembly.
        // Upstream `commonAppearanceGroup.addAll(List.of(enabled, shaderPresetGUI.opacity, shaderPresetGUI.opacityFactor));`.
        let common_appearance_group: Vec<ConfigOptionRef> = vec![
            enabled.clone().into(),
            shader_preset_gui.opacity.clone().into(),
            shader_preset_gui.opacity_factor.clone().into(),
        ];

        // Upstream `commonGenerationGroup.addAll(List.of(sizeXZ, sizeY, spacing, samplingScale, distance));`.
        let common_generation_group: Vec<ConfigOptionRef> = vec![
            size_xz.clone().into(),
            size_y.clone().into(),
            spacing.clone().into(),
            sampling_scale.clone().into(),
            distance.clone().into(),
        ];

        // Upstream `generationVisualGroup.addAll(List.of(randomPlacement, fuzziness, sparsity, yRange, yOffset, timeSource, bottomSparsity, spacing, samplingScale));`.
        let generation_visual_group: Vec<ConfigOptionRef> = vec![
            random_placement.clone().into(),
            fuzziness.clone().into(),
            sparsity.clone().into(),
            y_range.clone().into(),
            y_offset.clone().into(),
            time_source.clone().into(),
            bottom_sparsity.clone().into(),
            spacing.clone().into(),
            sampling_scale.clone().into(),
        ];

        // Upstream `generationPerformanceGroup.addAll(List.of(distance, chunkSize));`.
        let generation_performance_group: Vec<ConfigOptionRef> = vec![
            distance.clone().into(),
            chunk_size.clone().into(),
        ];

        // Upstream `appearanceGeometryGroup.addAll(List.of(sizeXZ, sizeY, scaleFalloffMin, travelSpeed, windEffectFactor, windSpeedFactor));`.
        let appearance_geometry_group: Vec<ConfigOptionRef> = vec![
            size_xz.clone().into(),
            size_y.clone().into(),
            scale_falloff_min.clone().into(),
            travel_speed.clone().into(),
            wind_effect_factor.clone().into(),
            wind_speed_factor.clone().into(),
        ];

        // Upstream `appearanceVisibilityGroup.addAll(List.of(enabled, shaderPresetGUI.opacity, shaderPresetGUI.opacityFactor, shaderPresetGUI.opacityExponent, fogRangeFactor, fogDensityFactor, fogEndFactor));`.
        let appearance_visibility_group: Vec<ConfigOptionRef> = vec![
            enabled.clone().into(),
            shader_preset_gui.opacity.clone().into(),
            shader_preset_gui.opacity_factor.clone().into(),
            shader_preset_gui.opacity_exponent.clone().into(),
            fog_range_factor.clone().into(),
            fog_density_factor.clone().into(),
            fog_end_factor.clone().into(),
        ];

        // Upstream `appearanceColorGroup.addAll(List.of(colorVariationFactor, shaderPresetGUI.gamma, shaderPresetGUI.dayBrightness, shaderPresetGUI.nightBrightness, shaderPresetGUI.saturation, shaderPresetGUI.topColor, shaderPresetGUI.bottomColor, shaderPresetGUI.colorTransitionEnd));`.
        let appearance_color_group: Vec<ConfigOptionRef> = vec![
            color_variation_factor.clone().into(),
            shader_preset_gui.gamma.clone().into(),
            shader_preset_gui.day_brightness.clone().into(),
            shader_preset_gui.night_brightness.clone().into(),
            shader_preset_gui.saturation.clone().into(),
            shader_preset_gui.top_color.clone().into(),
            shader_preset_gui.bottom_color.clone().into(),
            shader_preset_gui.color_transition_end.clone().into(),
        ];

        // Upstream `appearanceSkyGroup.addAll(List.of(nearCloudFade, celestialBodyHalo, sunHaloSizeMultiplier, moonHaloSizeMultiplier));`.
        let appearance_sky_group: Vec<ConfigOptionRef> = vec![
            near_cloud_fade.clone().into(),
            celestial_body_halo.clone().into(),
            sun_halo_size_multiplier.clone().into(),
            moon_halo_size_multiplier.clone().into(),
        ];

        // Upstream `performanceGenerationGroup.addAll(List.of(spacing, chunkSize, distance, sparsity, fuzziness));`.
        let performance_generation_group: Vec<ConfigOptionRef> = vec![
            spacing.clone().into(),
            chunk_size.clone().into(),
            distance.clone().into(),
            sparsity.clone().into(),
            fuzziness.clone().into(),
        ];

        // Upstream `performanceTechnicalGroup.addAll(List.of(usePersistentBuffers, useFrustumCulling, useSamplerCaching, useFallbacks));`.
        let performance_technical_group: Vec<ConfigOptionRef> = vec![
            use_persistent_buffers.clone().into(),
            use_frustum_culling.clone().into(),
            use_sampler_caching.clone().into(),
            use_fallbacks.clone().into(),
        ];

        // Upstream the per-category group lists.
        // Upstream `commonCategory.add(new Tuple<>(OptionGroup.createBuilder().name(groupLabel("common.appearance")), commonAppearanceGroup));` etc.
        let common_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>> = vec![
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("common.appearance"))),
                common_appearance_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("common.generation"))),
                common_generation_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("common.shaders"))),
                shader_preset_gui
                    .common_shaders_group
                    .clone()
                    .into_iter()
                    .map(ConfigOptionRef::Shader)
                    .collect(),
            ),
        ];

        let generation_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>> = vec![
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("generation.visual"))),
                generation_visual_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("generation.performance"))),
                generation_performance_group.clone(),
            ),
        ];

        let appearance_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>> = vec![
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("appearance.geometry"))),
                appearance_geometry_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("appearance.visibility"))),
                appearance_visibility_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("appearance.color"))),
                appearance_color_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("appearance.sky"))),
                appearance_sky_group.clone(),
            ),
        ];

        let performance_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>> = vec![
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("performance.generation"))),
                performance_generation_group.clone(),
            ),
            Tuple(
                ConfigGroupBuilder::Group(OptionGroupBuilder::create_builder().name(group_label("performance.technical"))),
                performance_technical_group.clone(),
            ),
        ];

        let compat_category: Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>> = vec![
            // Upstream `compatCategory.add(new Tuple<>(new OptionGroupBuilderWrapper(dimensionsGUI.compatDimensionsListGroup), List.of()));`.
            Tuple(
                ConfigGroupBuilder::Wrapper(OptionGroupBuilderWrapper {
                    delegate: dimensions_gui.compat_dimensions_list_group.clone(),
                }),
                Vec::new(),
            ),
            // Upstream `compatCategory.add(new Tuple<>(OptionGroup.createBuilder().name(groupLabel("compat.sereneSeasons")).description(OptionDescription.of(groupDescription("compat.sereneSeasons"))).collapsed(true), sereneSeasonsCompatGUI.compatSereneSeasonsGroup));`.
            Tuple(
                ConfigGroupBuilder::Group(
                    OptionGroupBuilder::create_builder()
                        .name(group_label("compat.sereneSeasons"))
                        .description(OptionDescriptionHandle::of_single(group_description(
                            "compat.sereneSeasons",
                        )))
                        .collapsed(true),
                ),
                serene_seasons_compat_gui
                    .compat_serene_seasons_group
                    .clone()
                    .into_iter()
                    .map(ConfigOptionRef::Serene)
                    .collect(),
            ),
        ];

        let mut categories: Vec<
            Tuple<ConfigCategoryBuilder, Vec<Tuple<ConfigGroupBuilder, Vec<ConfigOptionRef>>>>,
        > = Vec::new();

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("common")), commonCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("common")),
            common_category.clone(),
        ));

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("generation")), generationCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("generation")),
            generation_category.clone(),
        ));

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("appearance")), appearanceCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("appearance")),
            appearance_category.clone(),
        ));

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("performance")), performanceCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("performance")),
            performance_category.clone(),
        ));

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("shaders")), shaderPresetGUI.shadersCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("shaders")),
            shader_preset_gui
                .shaders_category
                .clone()
                .into_iter()
                .map(|Tuple(group, options)| {
                    Tuple(
                        ConfigGroupBuilder::Group(group),
                        options.into_iter().map(ConfigOptionRef::Shader).collect(),
                    )
                })
                .collect(),
        ));

        // Upstream `ConfigCategory.Builder builder = ConfigCategory.createBuilder().name(categoryLabel("noise"));`
        // `categories.add(new Tuple<>(builder, noisePresetGUI.noiseCategory));`
        // `listOptions.put(builder, new Tuple<>(1, noisePresetGUI.noiseBuilder));`.
        let noise_category_builder =
            ConfigCategoryBuilder::create_builder().name(category_label("noise"));
        categories.push(Tuple(
            noise_category_builder.clone(),
            noise_preset_gui
                .noise_category
                .clone()
                .into_iter()
                .map(|Tuple(group, options)| {
                    Tuple(
                        ConfigGroupBuilder::Group(group),
                        options.into_iter().map(ConfigOptionRef::Noise).collect(),
                    )
                })
                .collect(),
        ));
        let mut list_options: HashMap<u64, (usize, ListOptionBuilderHandle)> = HashMap::new();
        list_options.insert(
            noise_category_builder.id,
            (1, noise_preset_gui.noise_builder.clone()),
        );

        // Upstream `categories.add(new Tuple<>(ConfigCategory.createBuilder().name(categoryLabel("compat")), compatCategory));`.
        categories.push(Tuple(
            ConfigCategoryBuilder::create_builder().name(category_label("compat")),
            compat_category.clone(),
        ));

        Self {
            shader_preset_gui,
            noise_preset_gui,
            serene_seasons_compat_gui,
            dimensions_gui,
            chunk_size,
            distance,
            fuzziness,
            spacing,
            sparsity,
            random_placement,
            y_range,
            y_offset,
            time_source,
            bottom_sparsity,
            sampling_scale,
            size_xz,
            size_y,
            scale_falloff_min,
            travel_speed,
            wind_effect_factor,
            wind_speed_factor,
            color_variation_factor,
            celestial_body_halo,
            sun_halo_size_multiplier,
            moon_halo_size_multiplier,
            near_cloud_fade,
            enabled,
            fog_range_factor,
            fog_density_factor,
            fog_end_factor,
            use_persistent_buffers,
            use_frustum_culling,
            use_sampler_caching,
            use_fallbacks,
            categories,
            list_options,
            common_category,
            generation_category,
            appearance_category,
            performance_category,
            compat_category,
            common_generation_group,
            common_appearance_group,
            generation_visual_group,
            generation_performance_group,
            appearance_geometry_group,
            appearance_visibility_group,
            appearance_color_group,
            appearance_sky_group,
            performance_generation_group,
            performance_technical_group,
            config,
        }
    }

    /// Upstream `ConfigGUI.assemble(YetAnotherConfigLib.Builder)`.
    pub fn assemble(self, builder: &mut YetAnotherConfigLibBuilder) {
        // Upstream `builder.save(() -> { shaderPresetGUI.onSave(); noisePresetGUI.onSave();
        //     config.selectedPreset = Mth.clamp(config.selectedPreset, 0, config.presets.size());
        //     config.sortShaderPresets();
        //     config.selectedNoisePreset = Mth.clamp(config.selectedNoisePreset, 0, config.noisePresets.size());
        //     config.sortNoisePresets(); ConfigManager.handler().save(); })`.
        let config = self.config;
        let shader_preset_gui = self.shader_preset_gui;
        let noise_preset_gui = self.noise_preset_gui;
        let categories = self.categories;
        let list_options = self.list_options;
        builder.save(Box::new(move || {
            shader_preset_gui.on_save();
            noise_preset_gui.on_save();
            let mut cfg = config.lock().unwrap();
            cfg.selected_preset = clamp(cfg.selected_preset as i64, 0, cfg.presets.len() as i64) as usize;
            // Upstream `config.sortShaderPresets()` (the no-arg overload passes
            // updateSelectedIndex=true).
            cfg.sort_shader_presets(true);
            cfg.selected_noise_preset =
                clamp(cfg.selected_noise_preset as i64, 0, cfg.noise_presets.len() as i64) as usize;
            cfg.sort_noise_presets(true);
            drop(cfg);
            // Upstream `ConfigManager.handler().save()`.
            config_manager_handler_save();
        }));

        // Upstream `.title(Component.translatable(LANG_KEY_PREFIX + ".title"))`.
        builder.title(Component::translatable(format!("{}.title", lang_key_prefix())));

        for Tuple(mut category_builder, groups) in categories {
            // Upstream `int listInsertInd = listOptions.containsKey(categoryBuilder)
            //     ? listOptions.get(categoryBuilder).getA() : -1;`.
            let list_insert_ind = list_options
                .get(&category_builder.id)
                .map(|(ind, _)| *ind)
                .unwrap_or(usize::MAX);
            let mut i: usize = 0;
            for Tuple(group_builder, options) in groups {
                let insert_list = i == list_insert_ind;
                i += 1;
                if insert_list {
                    // Upstream `if (i++ == listInsertInd) { categoryBuilder.group(listOptions.get(categoryBuilder).getB()); i++; }`.
                    if let Some((_, list_builder)) = list_options.get(&category_builder.id) {
                        config_category_builder_group_list_option(
                            &mut category_builder,
                            list_builder.clone(),
                        );
                    }
                    i += 1;
                }
                match group_builder {
                    // Upstream `OptionGroup.Builder groupBuilder = groupPair.getA();
                    //     if (!groupPair.getB().isEmpty()) groupBuilder.options(groupPair.getB());
                    //     categoryBuilder.group(groupBuilder.build());`.
                    ConfigGroupBuilder::Group(mut group_builder) => {
                        if !options.is_empty() {
                            option_group_builder_options(&mut group_builder, options);
                        }
                        let handle = option_group_builder_build(&group_builder);
                        config_category_builder_group(&mut category_builder, handle);
                    }
                    // Upstream the wrapper group builds through its delegate.
                    ConfigGroupBuilder::Wrapper(wrapper) => {
                        let handle = wrapper.build();
                        config_category_builder_group(&mut category_builder, handle);
                    }
                }
            }
            // Upstream `builder.category(categoryBuilder.build());`.
            let handle = config_category_builder_build(&category_builder);
            builder.category(handle);
        }
    }

    /// Upstream `ConfigGUI.create(Screen parent)`.
    pub fn create(parent: Option<ScreenRef>) -> ScreenRef {
        // Upstream `YetAnotherConfigLib yacl = YetAnotherConfigLib.create(ConfigManager.handler(),
        //     (defaults, config, builder) -> new ConfigGUI(defaults, config).assemble(builder));`.
        let defaults = config_seams_state::instance();
        let config = Arc::new(Mutex::new(config_seams_state::instance()));
        let yacl = yet_another_config_lib_create(config_manager_handler(), |builder| {
            ConfigGUI::new(&defaults, config).assemble(builder);
        });
        // Upstream `return new ConfigScreen(yacl, parent);` — the engine-integration
        // stage owns the built screen; the ported ref stays the variant.
        let screen = crate::gui::config_screen::ConfigScreen::new(yacl, parent);
        std::mem::forget(screen);
        ScreenRef::ConfigScreen
    }
}
