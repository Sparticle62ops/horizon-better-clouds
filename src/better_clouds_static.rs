//! Upstream `BetterCloudsStatic` constants the ported classes read.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `BetterCloudsStatic.MODID`.
pub const MODID: &str = "betterclouds";

/// Upstream `BetterCloudsStatic.IS_DEV` (a build-mode constant there).
pub const IS_DEV: bool = false;

/// Upstream `BetterClouds.initialized` static flag.
static INITIALIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Upstream `BetterClouds.isInitialized()`.
pub fn is_initialized() -> bool {
    INITIALIZED.load(std::sync::atomic::Ordering::Acquire)
}

/// Upstream `BetterClouds.initializeClient()` sets the flag (the full
/// initializer lands with the engine stage).
pub fn set_initialized() {
    INITIALIZED.store(true, std::sync::atomic::Ordering::Release);
}

/// Upstream `BetterClouds.getDataDirectory()` (seam; the full initializer
/// lands with the engine stage).
pub fn data_directory() -> std::path::PathBuf {
    std::path::PathBuf::from("betterclouds")
}

/// Upstream `BetterClouds.isEnabled()`:
/// `if (!ConfigManager.isInitialized()) return false; Config config =
/// ConfigManager.instance(); if (!config.enabled) return false; return
/// config.irisSupport || !IrisCompat.instance.isShadersEnabled();`
pub fn is_enabled() -> bool {
    if !crate::config_seams_state::is_initialized() {
        return false;
    }
    let config = crate::config_seams_state::instance();
    if !config.enabled {
        return false;
    }
    config.iris_support || !crate::compat::iris_compat::is_shaders_enabled()
}

/// Upstream `BetterCloudsStatic.IS_CLIENT` (a build-mode constant there).
pub const IS_CLIENT: bool = true;

/// Upstream `BetterCloudsStatic.logger`'s name (the pre-launch logger until
/// `initializeClientEarly()` replaces it).
static LOGGER_NAME: std::sync::Mutex<Option<&'static str>> = std::sync::Mutex::new(None);

/// Upstream `BetterCloudsStatic.getLogger()`.
pub fn logger() -> crate::util::log_seam::NamedLogger {
    let name = LOGGER_NAME
        .lock()
        .unwrap()
        .unwrap_or("BetterClouds/PreLaunch");
    crate::util::log_seam::named(name)
}

/// Upstream `initializeClientEarly()`'s `logger = ...` assignment.
pub fn set_logger_name(name: &'static str) {
    *LOGGER_NAME.lock().unwrap() = Some(name);
}

/// Upstream `BetterCloudsStatic.version`.
static VERSION: std::sync::Mutex<Option<crate::platform::mod_version::ModVersion>> =
    std::sync::Mutex::new(None);

/// Upstream `BetterCloudsStatic.getVersion()`.
pub fn get_version() -> crate::platform::mod_version::ModVersion {
    VERSION
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_else(crate::platform::mod_version::none)
}

pub fn set_version(version: crate::platform::mod_version::ModVersion) {
    *VERSION.lock().unwrap() = Some(version);
}

/// Upstream `BetterCloudsStatic.initializedEarly`.
static INITIALIZED_EARLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn is_initialized_early() -> bool {
    INITIALIZED_EARLY.load(std::sync::atomic::Ordering::Acquire)
}

pub fn set_initialized_early() {
    INITIALIZED_EARLY.store(true, std::sync::atomic::Ordering::Release);
}

use crate::commands_seams::{
    bool_arg, dispatcher_register, float_arg, level_dimension_type_registration_key,
    minecraft_gui_set_screen, minecraft_schedule, ArgumentType, CommandDispatcherHandle,
    LiteralArgumentBuilder, RequiredArgumentBuilder,
};
use crate::gui::yacl_seam::{
    config_manager_handler_load, config_manager_handler_save, ChatFormatting, ClickEvent,
    Component,
};

/// Upstream mixin glue class `Commands` (BetterClouds#Commands).
pub struct Commands;

impl Commands {
    /// Upstream `Commands.register(CommandDispatcher<?> dispatcher)` (the
    /// unchecked-cast wrapper; the ported dispatcher surface is untyped).
    pub fn register(dispatcher: &CommandDispatcherHandle) {
        Self::register_impl(dispatcher);
    }

    /// Upstream `Commands.registerImpl(CommandDispatcher<Object> dispatcher)`;
    /// `final Minecraft client = Minecraft.getInstance();` rides the seam.
    fn register_impl(dispatcher: &CommandDispatcherHandle) {
        dispatcher_register(
            dispatcher,
            literal(format!("{}:config", MODID))
                .then(literal("open").executes(Box::new(|_| {
                    // Upstream `client.schedule(() -> client.gui.setScreen(ConfigGUI.create(null)));`
                    // (the chat screen would call setScreen(null) after the
                    // command handler and override the call).
                    minecraft_schedule(Box::new(|| {
                        minecraft_gui_set_screen(crate::gui::config_gui::ConfigGUI::create(None))
                    }));
                    1
                })))
                .then(literal("reload").executes(Box::new(|_| {
                    crate::util::ChatUtil::debug_chat_message(Component::translatable(
                        crate::util::ChatUtil::debug_chat_message_key("reloadingConfig"),
                    ));
                    config_manager_handler_load();
                    crate::util::ChatUtil::debug_chat_message(Component::translatable(
                        crate::util::ChatUtil::debug_chat_message_key("configReloaded"),
                    ));
                    1
                })))
                .then(
                    literal("set")
                        .then(literal("cloudSpeed").then(
                            argument("speed", float_arg(0.0, 1024.0)).executes(Box::new(|context| {
                                // Upstream `ConfigManager.instance().travelSpeed = FloatArgumentType.getFloat(context, "speed") / 20;`.
                                config_seams_state_instance_mut(|config| {
                                    config.travel_speed = context.get_float("speed") / 20.0;
                                });
                                1
                            })),
                        ))
                        .then(literal("cloudsDisabledMessage").then(
                            argument("enable", bool_arg()).executes(Box::new(|context| {
                                let enable = context.get_bool("enable");
                                // Upstream `if (ConfigManager.instance().cloudsDisabledMessageEnabled == enable) return 1;`.
                                if config_seams_state_instance().clouds_disabled_message_enabled == enable {
                                    return 1;
                                }
                                config_seams_state_instance_mut(|config| {
                                    config.clouds_disabled_message_enabled = enable;
                                });
                                config_manager_handler_save();
                                crate::util::ChatUtil::debug_chat_message(Component::translatable(
                                    crate::util::ChatUtil::debug_chat_message_key("updatedPreferences"),
                                ));
                                1
                            })),
                        )),
                ),
        );
        dispatcher_register(
            dispatcher,
            literal(format!("{}:dimension", MODID))
                .then(literal("enable").executes(Box::new(|_| {
                    // Upstream `if (client.level == null) return 0;
                    //     var entry = client.level.dimensionTypeRegistration();
                    //     var key = entry.unwrapKey().orElse(null); if (key == null) return 0;`
                    let Some(key) = level_dimension_type_registration_key() else {
                        return 0;
                    };
                    // Upstream `if (!ConfigManager.instance().enabledDimensions.contains(key)) {
                    //     ConfigManager.instance().enabledDimensions.add(key); }`.
                    config_seams_state_instance_mut(|config| {
                        if !config.enabled_dimensions.contains(&key) {
                            config.enabled_dimensions.push(key.clone());
                        }
                    });
                    config_manager_handler_save();
                    crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                        crate::util::ChatUtil::debug_chat_message_key("dimensionAdded"),
                        &[key],
                    ));
                    1
                })))
                .then(literal("disable").executes(Box::new(|_| {
                    let Some(key) = level_dimension_type_registration_key() else {
                        return 0;
                    };
                    // Upstream `ConfigManager.instance().enabledDimensions.remove(key);`.
                    config_seams_state_instance_mut(|config| {
                        config.enabled_dimensions.retain(|entry| entry != &key);
                    });
                    config_manager_handler_save();
                    crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                        crate::util::ChatUtil::debug_chat_message_key("dimensionRemoved"),
                        &[key],
                    ));
                    1
                }))),
        );
        dispatcher_register(
            dispatcher,
            literal(format!("{}:debug", MODID)).then(Self::renderdoc_commands()),
        );
    }

    /// Upstream `Commands.renderdocCommands()`.
    fn renderdoc_commands() -> LiteralArgumentBuilder {
        literal("renderdoc")
            .then(literal("capture").executes(Box::new(|_| {
                if crate::renderdoc::renderdoc::is_available() {
                    crate::util::ChatUtil::debug_chat_message(Component::translatable(
                        crate::util::ChatUtil::debug_chat_message_key("renderdoc.capture.trigger"),
                    ));
                    crate::renderdoc::capture_manager::capture(Box::new(|result| {
                        // Upstream `if (result == null) ... else { Path path = Path.of(result.path()); ... }`.
                        match result {
                            None => crate::util::ChatUtil::debug_chat_message(Component::translatable(
                                crate::util::ChatUtil::debug_chat_message_key("renderdoc.capture.failure"),
                            )),
                            Some(result) => {
                                let path = std::path::PathBuf::from(&result.path);
                                let component = Component::literal(
                                    path.to_string_lossy().to_string(),
                                )
                                .with_style(|style| {
                                    style
                                        .with_underlined(true)
                                        .with_click_event(Self::create_open_file_click_event(
                                            path.parent()
                                                .unwrap_or(&path)
                                                .to_string_lossy()
                                                .to_string(),
                                        ))
                                });
                                crate::util::ChatUtil::debug_chat_message(component);
                            }
                        }
                    }));
                    1
                } else if crate::renderdoc::renderdoc_loader::is_available() {
                    crate::util::ChatUtil::debug_chat_message(
                        Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.prompt.load"),
                        )
                        .append(
                            &Component::translatable(crate::util::ChatUtil::debug_chat_message_key(
                                "renderdoc.prompt.load.action",
                            ))
                            .with_style(|style| {
                                style.with_underlined(true).with_click_event(
                                    Self::create_command_click_event(
                                        "/betterclouds:debug renderdoc load",
                                    ),
                                )
                            }),
                        ),
                    );
                    0
                } else {
                    crate::util::ChatUtil::debug_chat_message(
                        Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.prompt.install"),
                        )
                        .append(
                            &Component::translatable(crate::util::ChatUtil::debug_chat_message_key(
                                "renderdoc.prompt.install.action",
                            ))
                            .with_style(|style| {
                                style.with_underlined(true).with_click_event(
                                    Self::create_command_click_event(
                                        "/betterclouds:debug renderdoc install",
                                    ),
                                )
                            }),
                        ),
                    );
                    0
                }
            })))
            .then(literal("install").executes(Box::new(|_| {
                // Upstream `CompletableFuture.runAsync(() -> { ... });`.
                std::thread::spawn(|| {
                    if !crate::renderdoc::renderdoc::is_available()
                        && !crate::renderdoc::renderdoc_loader::is_available()
                    {
                        crate::util::ChatUtil::debug_chat_message(Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.downloading"),
                        ));
                        // Upstream `try { RenderDocLoader.install(); } catch (Exception e) { ... }`.
                        if let Err(e) = crate::renderdoc::renderdoc_loader::install() {
                            crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                                crate::util::ChatUtil::debug_chat_message_key("generic.error"),
                                &[e.to_string()],
                            ));
                        }
                    }
                    let path = crate::renderdoc::renderdoc_loader::lib_path();
                    crate::util::ChatUtil::debug_chat_message(
                        Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.installed"),
                        )
                        .append(
                            &Component::literal(path.to_string_lossy().to_string()).with_style(
                                |style| {
                                    style.with_underlined(true).with_click_event(
                                        Self::create_open_file_click_event(
                                            path.parent()
                                                .unwrap_or(&path)
                                                .to_string_lossy()
                                                .to_string(),
                                        ),
                                    )
                                },
                            ),
                        ),
                    );
                });
                1
            })))
            .then(literal("uninstall").executes(Box::new(|_| {
                // Upstream `try { RenderDocLoader.uninstall(); } catch (Exception e) { ... return 0; } return 1;`.
                match crate::renderdoc::renderdoc_loader::uninstall() {
                    Err(e) => {
                        crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                            crate::util::ChatUtil::debug_chat_message_key("generic.error"),
                            &[e.to_string()],
                        ));
                        0
                    }
                    Ok(()) => 1,
                }
            })))
            .then(literal("load").executes(Box::new(|_| {
                if !crate::renderdoc::renderdoc_loader::is_available() {
                    crate::util::ChatUtil::debug_chat_message(
                        Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.prompt.install"),
                        )
                        .append(
                            &Component::translatable(crate::util::ChatUtil::debug_chat_message_key(
                                "renderdoc.prompt.install.action",
                            ))
                            .with_style(|style| {
                                style.with_underlined(true).with_click_event(
                                    Self::create_command_click_event(
                                        "/betterclouds:debug renderdoc install",
                                    ),
                                )
                            }),
                        ),
                    );
                    return 0;
                }
                if crate::renderdoc::renderdoc::is_available() {
                    crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                        crate::util::ChatUtil::debug_chat_message_key("renderdoc.load.ready"),
                        &[crate::renderdoc::renderdoc::get_api_version().to_string()],
                    ));
                    return 1;
                }
                // Upstream `// in 12 hours
                //     long expires = System.currentTimeMillis() + 1000 * 60 * 60 * 12;`.
                let expires = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as i64
                    + 1000 * 60 * 60 * 12;
                // Upstream `try { CaptureManager.writeLaunchConfig(new CaptureManager.LaunchConfig(true, true, expires)); } catch (IOException e) { ... return 0; }`.
                match crate::renderdoc::capture_manager::write_launch_config(
                    &crate::renderdoc::capture_manager::LaunchConfig::new(true, true, expires),
                ) {
                    Err(e) => {
                        crate::util::ChatUtil::debug_chat_message(Component::translatable_args(
                            crate::util::ChatUtil::debug_chat_message_key("generic.error"),
                            &[e.to_string()],
                        ));
                        0
                    }
                    Ok(()) => {
                        crate::util::ChatUtil::debug_chat_message(Component::translatable(
                            crate::util::ChatUtil::debug_chat_message_key("renderdoc.load.queued"),
                        ));
                        1
                    }
                }
            })))
    }

    /// Upstream `Commands.sendCloudsDisabledMessage()`.
    pub fn send_clouds_disabled_message() {
        let mut component = Component::translatable(crate::util::ChatUtil::debug_chat_message_key(
            "cloudsDisabledMessage",
        ));
        // Upstream `if (DhCompat.instance.isEnabled()) ...`.
        if crate::compat::dh_compat::is_enabled() {
            component = component.append(&Component::translatable(
                crate::util::ChatUtil::debug_chat_message_key("distantHorizonsDisablingMessage"),
            ));
        }
        component = component
            .append(&Component::literal("\n - "))
            .append(
                &Component::translatable(crate::util::ChatUtil::debug_chat_message_key(
                    "generic.disable",
                ))
                .with_style(|style| {
                    style
                        .with_italic(true)
                        .with_underlined(true)
                        .with_color(ChatFormatting::Gray)
                        .with_click_event(Self::create_command_click_event(
                            "/betterclouds:config set cloudsDisabledMessage false",
                        ))
                }),
            );
        crate::util::ChatUtil::debug_chat_message(component);
    }

    /// Upstream `Commands.sendCrashChatMessage()`.
    pub fn send_crash_chat_message() {
        crate::util::ChatUtil::debug_chat_message(Component::translatable(
            crate::util::ChatUtil::debug_chat_message_key("crashMessage"),
        ));
    }

    /// Upstream `Commands.createCommandClickEvent(String command)`.
    fn create_command_click_event(command: impl Into<String>) -> ClickEvent {
        ClickEvent::RunCommand(command.into())
    }

    /// Upstream `Commands.createOpenFileClickEvent(String path)`.
    fn create_open_file_click_event(path: impl Into<String>) -> ClickEvent {
        ClickEvent::OpenFile(path.into())
    }
}

/// Upstream `Commands.literal(String name)` (the private helper).
fn literal(name: impl Into<String>) -> LiteralArgumentBuilder {
    LiteralArgumentBuilder::literal(name)
}

/// Upstream `Commands.argument(String name, ArgumentType<T> type)` (the
/// private helper).
fn argument(name: impl Into<String>, argument_type: ArgumentType) -> RequiredArgumentBuilder {
    RequiredArgumentBuilder::argument(name, argument_type)
}

/// Upstream `ConfigManager.instance()` read through the seam state.
fn config_seams_state_instance() -> crate::config::Config {
    crate::config_seams_state::instance()
}

/// Upstream mutating through `ConfigManager.instance()`.
fn config_seams_state_instance_mut(f: impl FnOnce(&mut crate::config::Config)) {
    crate::config_seams_state::instance_mut(f)
}
