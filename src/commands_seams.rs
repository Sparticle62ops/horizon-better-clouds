//! Host seams for the command tree (upstream Brigadier and the
//! `Minecraft`/`Gui` surfaces Commands.java touches; the engine-integration
//! stage consumes the tree and drives the client).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::gui::yacl_seam::ScreenRef;

/// Upstream Brigadier `CommandDispatcher<Object>` handle.
pub struct CommandDispatcherHandle;

/// Upstream `CommandContext<Object>` (the engine fills the parsed arguments).
pub struct CommandContext {
    /// Upstream the parsed arguments, keyed by name.
    pub values: std::collections::HashMap<String, f64>,
}

impl CommandContext {
    /// Upstream `FloatArgumentType.getFloat(context, name)`.
    pub fn get_float(&self, name: &str) -> f32 {
        self.values.get(name).copied().unwrap_or(0.0) as f32
    }

    /// Upstream `BoolArgumentType.getBool(context, name)`.
    pub fn get_bool(&self, name: &str) -> bool {
        self.values.get(name).copied().unwrap_or(0.0) != 0.0
    }
}

/// Upstream `com.mojang.brigadier.Command<Object>` action.
pub type CommandFn = Box<dyn Fn(&CommandContext) -> i32 + Send>;

/// Upstream `com.mojang.brigadier.arguments.ArgumentType<T>` surface (the
/// declared bounds; the engine parses and stores the value).
#[derive(Clone)]
pub struct ArgumentType {
    /// Upstream `FloatArgumentType.floatArg(min, max)` bounds.
    pub min: Option<f32>,
    pub max: Option<f32>,
}

/// Upstream `FloatArgumentType.floatArg(min, max)`.
pub fn float_arg(min: f32, max: f32) -> ArgumentType {
    ArgumentType {
        min: Some(min),
        max: Some(max),
    }
}

/// Upstream `BoolArgumentType.bool()`.
pub fn bool_arg() -> ArgumentType {
    ArgumentType { min: None, max: None }
}

/// Upstream a Brigadier command tree node (literal or argument).
pub struct CommandNode {
    /// Upstream the literal or argument name.
    pub name: String,
    /// Upstream `.then(...)` children.
    pub children: Vec<CommandNode>,
    /// Upstream `.executes(...)` action.
    pub executes: Option<CommandFn>,
    /// Set when the node is an argument node.
    pub argument: bool,
}

impl CommandNode {
    /// Upstream `.then(node)`.
    pub fn then(mut self, node: CommandNode) -> Self {
        self.children.push(node);
        self
    }

    /// Upstream `.executes(action)`.
    pub fn executes(mut self, action: CommandFn) -> Self {
        self.executes = Some(action);
        self
    }
}

/// Upstream `LiteralArgumentBuilder<Object>`.
pub struct LiteralArgumentBuilder(CommandNode);

impl LiteralArgumentBuilder {
    /// Upstream `LiteralArgumentBuilder.literal(name)`.
    pub fn literal(name: impl Into<String>) -> Self {
        Self(CommandNode {
            name: name.into(),
            children: Vec::new(),
            executes: None,
            argument: false,
        })
    }

    /// Upstream `.then(node)`.
    pub fn then(self, node: impl Into<CommandNode>) -> Self {
        Self(self.0.then(node.into()))
    }

    /// Upstream `.executes(action)`.
    pub fn executes(self, action: CommandFn) -> Self {
        Self(self.0.executes(action))
    }
}

impl From<LiteralArgumentBuilder> for CommandNode {
    fn from(builder: LiteralArgumentBuilder) -> Self {
        builder.0
    }
}

/// Upstream `RequiredArgumentBuilder<Object, T>`.
pub struct RequiredArgumentBuilder(CommandNode);

impl RequiredArgumentBuilder {
    /// Upstream `RequiredArgumentBuilder.argument(name, type)`.
    pub fn argument(name: impl Into<String>, _argument_type: ArgumentType) -> Self {
        Self(CommandNode {
            name: name.into(),
            children: Vec::new(),
            executes: None,
            argument: true,
        })
    }

    /// Upstream `.then(node)`.
    pub fn then(self, node: impl Into<CommandNode>) -> Self {
        Self(self.0.then(node.into()))
    }

    /// Upstream `.executes(action)`.
    pub fn executes(self, action: CommandFn) -> Self {
        Self(self.0.executes(action))
    }
}

impl From<RequiredArgumentBuilder> for CommandNode {
    fn from(builder: RequiredArgumentBuilder) -> Self {
        builder.0
    }
}

/// Upstream `dispatcher.register(node)` (the engine consumes the tree).
pub fn dispatcher_register(_dispatcher: &CommandDispatcherHandle, _node: impl Into<CommandNode>) {}

/// Upstream `Minecraft.getInstance().schedule(Runnable)` (engine surface).
pub fn minecraft_schedule(_runnable: Box<dyn FnOnce() + Send>) {}

/// Upstream `client.gui.setScreen(Screen)` (engine surface).
pub fn minecraft_gui_set_screen(_screen: ScreenRef) {}

/// Upstream `client.level == null` plus
/// `client.level.dimensionTypeRegistration().unwrapKey()` (engine surface;
/// the current level's dimension key, None while no level is loaded).
pub fn level_dimension_type_registration_key() -> Option<String> {
    None
}
