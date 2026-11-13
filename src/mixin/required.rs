//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Upstream mixin classes under mixin/required/ (minus the yacl ones, which
//! land with the YACL compat stage). Each upstream @Mixin class ports 1:1 as
//! its injection-callback functions; the carrier splice + horizon-mixin.toml
//! wire them into the injection points and supply the shadowed fields.
//!

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::better_clouds_static;
use crate::config_seams_state;
use crate::minecraft_seam::{CloudStatus, FogData, Options};
use crate::rendering::blaze3d::renderpearl::RenderPass;
use crate::rendering::cloud_render_coordinator::{
    instance, CameraRenderState, OptionsRenderState,
};
use crate::seams_matrix::Mat4f;

// ---------------------------------------------------------------------------
// required/MinecraftMixin.java
// ---------------------------------------------------------------------------

/// Upstream `MinecraftMixin.afterSwapBuffers`: injected after
/// `GpuSurface.present()` in `Minecraft.renderFrame`.
pub fn after_swap_buffers() {
    crate::renderdoc::capture_manager::on_swap_buffers();
}

/// Upstream `MinecraftMixin.afterTick`: injected at the TAIL of
/// `Minecraft.tick`, assigning the shadowed `clientTickCount` into
/// `CloudRenderCoordinator.instance.clientTicks`.
pub fn after_tick(client_tick_count: i64) {
    instance().with(|c| c.client_ticks = client_tick_count);
}

/// Upstream `MinecraftMixin.reloadBetterCloudsRenderer`: injected at the TAIL
/// of `Minecraft.onResourceLoadFinished(GameLoadCookie)`. The carrier supplies
/// `Minecraft#getResourceManager()`.
pub fn reload_better_clouds_renderer(resource_manager: Option<&str>) {
    if !better_clouds_static::is_initialized() {
        return;
    }
    instance().with(|c| c.reload(resource_manager));
}

// ---------------------------------------------------------------------------
// required/GameRendererMixin.java (priority 1100: runs before Iris so the
// wrap operation sees the variables after Iris postprocessing)
// ---------------------------------------------------------------------------

/// Upstream `GameRendererMixin.iris$renderLevel`: the WrapOperation around
/// `LevelRenderer.render(...)` inside `GameRenderer.renderLevel`, capturing
/// the view rotation and projection matrices before delegating to the
/// original call.
pub fn iris_render_level<R>(
    camera_state: &CameraRenderState,
    projection_matrix: Mat4f,
    original: impl FnOnce() -> R,
) -> R {
    instance().with(|c| {
        c.capture_matrices(
            camera_state.view_rotation_matrix.clone(),
            projection_matrix.clone(),
        )
    });
    original()
}

// ---------------------------------------------------------------------------
// required/WorldRendererMixin.java (priority 900: runs after DH)
// ---------------------------------------------------------------------------

struct WorldRendererMixinState {
    /// Upstream `betterclouds$replaceClouds`.
    replace_clouds: bool,
    /// Upstream `betterclouds$renderClouds` (Consumer<RenderPass>); invoked
    /// once with the pass the level renderer hands over, or None after the
    /// transparent stage.
    render_clouds: Option<Box<dyn for<'a> FnOnce(Option<&'a mut RenderPass>) + Send>>,
    /// Upstream `betterclouds$lastCameraPos`.
    last_camera_pos: Option<crate::minecraft_seam::Vec3>,
}

fn wr_state() -> &'static Mutex<WorldRendererMixinState> {
    static CELL: OnceLock<Mutex<WorldRendererMixinState>> = OnceLock::new();
    CELL.get_or_init(|| {
        Mutex::new(WorldRendererMixinState {
            replace_clouds: false,
            render_clouds: None,
            last_camera_pos: None,
        })
    })
}

/// Upstream `WorldRendererMixin.captureFrustumAndCheckState`: injected at the
/// HEAD of `LevelRenderer.render`. `optionsRenderState` is the shadowed
/// `LevelRenderer#optionsRenderState` field.
pub fn capture_frustum_and_check_state(
    camera_state: &CameraRenderState,
    options_render_state: &OptionsRenderState,
) {
    {
        let mut s = wr_state().lock().unwrap();
        s.replace_clouds = false;
        s.render_clouds = None;
    }
    instance().with(|c| {
        c.capture_frustum(camera_state.clone());
        c.check_state(options_render_state);
    });
}

/// Upstream `WorldRendererMixin.prepareClouds`: injected before
/// `FrameGraphBuilder.execute` inside `LevelRenderer.render`.
pub fn prepare_clouds(camera: &CameraRenderState, options_render_state: &OptionsRenderState) {
    if options_render_state.cloud_status != CloudStatus::Off {
        let mut s = wr_state().lock().unwrap();
        s.last_camera_pos = Some(camera.pos);
        // Upstream passes `render -> betterclouds$renderClouds = render` as the
        // scheduleRender consumer: the assignment callback. The coordinator
        // stores the scheduled render body itself, so the stored consumer
        // forwards the pass handed over by the level renderer.
        let scheduled = std::cell::Cell::new(false);
        instance().with(|c| {
            c.render_clouds(
                &mut || scheduled.set(true),
                camera.pos,
                camera.camera_entity_partial_ticks,
            );
        });
        if scheduled.get() {
            s.render_clouds = Some(Box::new(|pass| {
                instance().with(|c| c.render_scheduled(pass));
            }));
        }
    }
}

/// Upstream `WorldRendererMixin.renderCloudsBeforeTransparent`: injected at
/// the TAIL of `LevelRenderer.executeSolid` (after opaque, before
/// transparency; only runs when the camera is below the cloud level).
/// `frontend_render_pass_open` stands in for upstream's
/// `renderPass instanceof FrontendRenderPass && !((FrontendRenderPassAccessor)
/// renderPass).isClosed()` check; the carrier wiring supplies it.
pub fn render_clouds_before_transparent(
    _chunk_sections_to_render: (),
    _feature_frame: (),
    render_pass: Option<&mut RenderPass>,
    frontend_render_pass_open: bool,
) {
    let consumer = {
        let mut s = wr_state().lock().unwrap();
        let consumer = s.render_clouds.take();
        let last = s.last_camera_pos;
        (consumer, last)
    };
    let (consumer, last_camera_pos) = consumer;
    let Some(consumer) = consumer else { return };
    let Some(last_camera_pos) = last_camera_pos else { return };

    let cloud_height = instance().with(|c| {
        c.renderer
            .as_mut()
            .map(|r| r.get_cloud_height())
    });
    // Upstream: lastCameraPos.y > (r != null ? r.getCloudHeight() : Integer.MAX_VALUE)
    let limit = match cloud_height {
        Some(h) => h as f64,
        None => 2147483647.0f64,
    };
    if last_camera_pos.y > limit {
        return;
    }

    let pass = match render_pass {
        Some(p) if frontend_render_pass_open => Some(p),
        _ => None,
    };
    consumer(pass);
}

/// Upstream `WorldRendererMixin.renderCloudsAfterTransparent`: injected at the
/// HEAD of `LevelRenderer.executeOutline` (after transparency, before debug;
/// only runs when the camera is above the cloud level).
pub fn render_clouds_after_transparent() {
    let consumer = wr_state().lock().unwrap().render_clouds.take();
    if let Some(consumer) = consumer {
        consumer(None);
    }
}

/// Upstream `WorldRendererMixin.renderVanillaClouds`: the WrapWithCondition on
/// `CloudRenderer.render` inside `executeClassicTransparency`.
pub fn render_vanilla_clouds() -> bool {
    !wr_state().lock().unwrap().replace_clouds
}

/// Upstream `WorldRendererMixin.renderVanillaOitClouds`: the
/// WrapWithCondition on `CloudRenderer.renderOit` inside `executeOit`.
pub fn render_vanilla_oit_clouds() -> bool {
    !wr_state().lock().unwrap().replace_clouds
}

/// Upstream `WorldRendererMixin.close`: injected at the HEAD of
/// `LevelRenderer.close`.
pub fn world_renderer_close() {
    instance().with(|c| c.close());
}

// ---------------------------------------------------------------------------
// required/BiomeManagerMixin.java
// ---------------------------------------------------------------------------

/// Upstream `BiomeManagerMixin.betterclouds$biomeSeed()`: the shadowed
/// `BiomeManager#biomeZoomSeed` field. The carrier wiring supplies it.
pub fn biome_manager_biome_seed(biome_zoom_seed: i64) -> i64 {
    biome_zoom_seed
}

// ---------------------------------------------------------------------------
// required/RenderSystemMixin.java
// ---------------------------------------------------------------------------

/// Upstream `RenderSystemMixin.afterInitRenderer`: injected at the TAIL of the
/// static `RenderSystem.initRenderer`.
pub fn after_init_renderer() {
    instance().with(|c| c.initialize());
}

// ---------------------------------------------------------------------------
// required/AtmosphericFogEnvironmentMixin.java (priority 100: runs after
// simple fog control modifies the fog data)
// ---------------------------------------------------------------------------

/// Upstream `AtmosphericFogEnvironmentMixin.captureFogData`: injected at the
/// TAIL of `AtmosphericFogEnvironment.setupFog`, assigning the fog data into
/// `CloudRenderCoordinator.instance.fogData`. Upstream stores the reference;
/// the port snapshots the value at capture (the seam surface is opaque).
pub fn capture_fog_data(fog: &FogData, _camera: (), _level: (), _render_distance: f32, _delta_tracker: ()) {
    instance().with(|c| c.fog_data = fog.clone());
}

// ---------------------------------------------------------------------------
// required/FrontendRenderPassAccessor.java
// ---------------------------------------------------------------------------

/// Upstream `FrontendRenderPassAccessor` (@Accessor("isClosed") boolean
/// isClosed()). The carrier wiring supplies the live value.
pub fn frontend_render_pass_is_closed(is_closed: bool) -> bool {
    is_closed
}

// ---------------------------------------------------------------------------
// required/CloudSettingMixin.java (priority 1010: runs before Iris)
// ---------------------------------------------------------------------------

/// Upstream `CloudSettingMixin.overrideCloudRenderMode`: the WrapMethod on
/// `Options.getCloudStatus` returning the clouds setting when Better Clouds is
/// enabled and the override is configured.
pub fn override_cloud_render_mode(options: &Options, original: impl FnOnce() -> CloudStatus) -> CloudStatus {
    if better_clouds_static::is_enabled() && config_seams_state::instance().cloud_override {
        return options.get_cloud_status();
    }
    original()
}

// ---------------------------------------------------------------------------
// required/TabNavigationWidgetMixin.java
// ---------------------------------------------------------------------------

/// Upstream `TabNavigationWidgetMixin`: adds the
/// `betterclouds$renderBackground` field (default true) to
/// `TabNavigationBar` behind the duck.
static TAB_NAV_RENDER_BACKGROUND: OnceLock<Mutex<HashMap<u64, bool>>> = OnceLock::new();

fn tab_nav_map() -> &'static Mutex<HashMap<u64, bool>> {
    TAB_NAV_RENDER_BACKGROUND.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Upstream `TabNavigationWidgetMixin.betterclouds$setRenderBackground`.
pub fn tab_navigation_set_render_background(handle: u64, render_background: bool) {
    tab_nav_map().lock().unwrap().insert(handle, render_background);
}

/// The stored flag, for the gui-stage mixins that read it back.
pub fn tab_navigation_render_background(handle: u64) -> bool {
    *tab_nav_map().lock().unwrap().get(&handle).unwrap_or(&true)
}

// ---------------------------------------------------------------------------
// required/GameRendererAccessor.java
// ---------------------------------------------------------------------------

/// Upstream `GameRendererAccessor` (@Accessor FogRenderer getFogRenderer()).
pub struct FogRenderer;

/// The accessor as a seam: the carrier wiring supplies the live value.
pub fn game_renderer_get_fog_renderer(handle: Option<FogRenderer>) -> Option<FogRenderer> {
    handle
}

// ===================== required/yacl mixins =====================
// Upstream `mixin/required/yacl/*`: the mixins that adapt better-clouds'
// config screen onto YACL's classes. Each ports 1:1 as a struct/callback the
// Horizon carrier wires into the injection points; the shadowed fields and
// `@Unique` state live on the handle.

use crate::gui::custom_scrollable_navigation_bar::CustomScrollableNavigationBar;
use crate::gui::yacl_seam::{GuiGraphics, MinecraftClient, OptionDescriptionHandle, ScreenRef};
use crate::mixin::duck::{ListOptionDuck, OptionDuck, StringControllerDuck};
use std::cell::Cell;
use std::sync::Arc;

/// Upstream `mixin/required/yacl/ScrollableNavigationBarMixin.java`
/// (`@Mixin(ScrollableNavigationBar.class, remap = false)`): the
/// `@Inject(method = "extractWidgetRenderState", at = @At("HEAD"))` body. The
/// upstream `instanceof CustomScrollableNavigationBar` check is the `custom`
/// parameter (the carrier only calls this on the custom subclass).
pub fn scrollable_navigation_bar_mixin_extract_widget_render_state_head(
    graphics: &mut GuiGraphics,
    _mouse_x: i32,
    _mouse_y: i32,
    _a: f32,
    custom: &CustomScrollableNavigationBar,
    client: &MinecraftClient,
) {
    if !CustomScrollableNavigationBar::use_translucent_theme(client) {
        return;
    }

    graphics.fill(0, 0, custom.width, 23, 0x6b000000u32 as i32);
    graphics.fill(0, 23, custom.width, 24, 0xff000000u32 as i32);
}

/// Upstream `mixin/required/yacl/StringControllerMixin.java`
/// (`@Mixin(StringController.class, remap = false)`, implements
/// `StringControllerDuck`): the shadowed `public abstract Option<String>
/// option()` stays on the handle; the body is the delegation.
pub struct StringControllerHandle {
    /// Upstream `StringController.option()`, aliased like the Java original.
    pub option: Arc<dyn OptionDuck + Send + Sync>,
}

impl StringControllerDuck for StringControllerHandle {
    fn betterclouds_set_description(&self, description: OptionDescriptionHandle) {
        self.option.betterclouds_set_description(description);
    }
}

/// Upstream `mixin/required/yacl/OptionMixin.java` (`@Mixin(OptionImpl.class)`).
/// The shadowed `private OptionDescription description` and the `@Unique
/// betterclouds$originalDescription` live on the handle; `Cell` keeps the
/// Java aliasing semantics (one shared option object, mutated in place).
pub struct OptionImplHandle {
    /// Upstream `OptionImpl.description`.
    pub description: Cell<OptionDescriptionHandle>,
    /// Upstream `@Unique betterclouds$originalDescription`.
    pub original_description: Cell<Option<OptionDescriptionHandle>>,
}

impl OptionDuck for OptionImplHandle {
    fn betterclouds_set_description(&self, description: OptionDescriptionHandle) {
        self.original_description.set(Some(description));
        self.description.set(description);
    }

    fn betterclouds_append_to_description(&self, description: OptionDescriptionHandle) {
        if self.original_description.get().is_none() {
            self.original_description.set(Some(self.description.get()));
        }
        let original = self
            .original_description
            .get()
            .unwrap_or(OptionDescriptionHandle::EMPTY);
        self.description
            .set(OptionDescriptionHandle::of(original.text(), description.text()));
    }
}

/// Upstream `mixin/required/yacl/ListOptionMixin.java`
/// (`@Mixin(ListOptionImpl.class)`). The upstream `@Mutable @Shadow @Final
/// private boolean collapsed` and `@Unique betterclouds$forceExpanded` live
/// on the handle; the "final" collapse flag is mutable exactly as upstream
/// makes it (`@Mutable`).
pub struct ListOptionImplHandle {
    /// Upstream `ListOptionImpl.collapsed` (`@Mutable @Shadow @Final`).
    pub collapsed: Cell<bool>,
    /// Upstream `@Unique betterclouds$forceExpanded`.
    pub force_expanded: Cell<bool>,
}

impl ListOptionDuck for ListOptionImplHandle {
    fn betterclouds_set_collapsed(&self, collapsed: bool) {
        self.collapsed.set(collapsed);
    }

    fn betterclouds_set_force_expanded(&self, force_expanded: bool) {
        self.force_expanded.set(force_expanded);
    }

    fn betterclouds_force_expanded(&self) -> bool {
        self.force_expanded.get()
    }
}

/// Upstream `mixin/required/yacl/PopupControllerScreenAccessor.java`
/// (`@Mixin(value = PopupControllerScreen.class, remap = false)`,
/// `@Accessor getBackgroundYaclScreen()`): the seam's
/// `ScreenRef::PopupControllerScreen` carries the field, so the accessor
/// resolves against it.
pub trait PopupControllerScreenAccessor {
    fn get_background_yacl_screen(&self) -> Option<Box<ScreenRef>>;
}

impl PopupControllerScreenAccessor for ScreenRef {
    fn get_background_yacl_screen(&self) -> Option<Box<ScreenRef>> {
        match self {
            ScreenRef::PopupControllerScreen {
                background_yacl_screen,
            } => background_yacl_screen.clone(),
            _ => None,
        }
    }
}

/// Upstream `mixin/required/yacl/AbstractWidgetMixin.java`
/// (`@Mixin(AbstractWidget.class, remap = false)`).
pub struct AbstractWidgetMixinHandle {
    /// Upstream `@Shadow @Final protected Minecraft client`.
    pub client: MinecraftClient,
}

impl AbstractWidgetMixinHandle {
    /// Upstream `@Unique betterclouds$drawOutline(GuiGraphicsExtractor, x1, y1, x2, y2, width, color)`.
    pub fn betterclouds_draw_outline(
        context: &mut GuiGraphics,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        width: i32,
        color: i32,
    ) {
        context.fill(x1, y1, x2, y1 + width, color);
        context.fill(x2, y1, x2 - width, y2, color);
        context.fill(x1, y2, x2, y2 - width, color);
        context.fill(x1, y1, x1 + width, y2, color);
    }

    /// Upstream `@Unique betterclouds$useTranslucentTheme()`.
    pub fn betterclouds_use_translucent_theme(&self) -> bool {
        // Upstream `if (client == null || client.level == null)`: the handle
        // owns the client, so only the level check stays.
        if self.client.level.is_none() {
            return false;
        }
        match &self.client.screen {
            Some(ScreenRef::ConfigScreen) => true,
            Some(ScreenRef::PopupControllerScreen {
                background_yacl_screen,
            }) => match background_yacl_screen {
                // Upstream `((PopupControllerScreenAccessor) popupScreen)
                // .getBackgroundYaclScreen() instanceof ConfigScreen`.
                Some(bg) => matches!(**bg, ScreenRef::ConfigScreen),
                None => false,
            },
            _ => false,
        }
    }

    /// Upstream `@Inject(method = "drawButtonRect", at = @At("HEAD"),
    /// cancellable = true)`. The `x1..y2` coordinates swap in place like the
    /// upstream locals; returns `true` when the injection cancelled the
    /// original body.
    pub fn on_draw_button_rect(
        &self,
        graphics: &mut GuiGraphics,
        x1: &mut i32,
        y1: &mut i32,
        x2: &mut i32,
        y2: &mut i32,
        hovered: bool,
        _enabled: bool,
    ) -> bool {
        if !self.betterclouds_use_translucent_theme() {
            return false;
        }

        if *x1 > *x2 {
            std::mem::swap(x1, x2);
        }
        if *y1 > *y2 {
            std::mem::swap(y1, y2);
        }

        graphics.fill(
            *x1,
            *y1,
            *x2,
            *y2,
            if hovered { 0xa1000000u32 as i32 } else { 0x60000000u32 as i32 },
        );
        true
    }
}

use crate::gui::yacl_seam::{ControllerRef, OptionListChild};
use crate::mixin::duck::{CustomOptionListWidgetDuck, OptionListEntryExtensionDuck};
use std::cell::RefCell;
use std::rc::Rc;

/// Upstream the anonymous `widget.new Entry()` padding row the mixin appends
/// ("I cannot believe that this works"): empty `children()`/`narratables()`
/// and an empty `extractContent`, with its height set to 4.
pub struct OptionListWidgetPaddingEntry;

impl OptionListWidgetPaddingEntry {
    /// Upstream the overridden `children()` (`List.of()`).
    pub fn children(&self) -> [OptionListChild; 0] {
        []
    }

    /// Upstream the overridden `narratables()` (`List.of()`).
    pub fn narratables(&self) -> [crate::gui::yacl_seam::NarratableEntryRef; 0] {
        []
    }

    /// Upstream the overridden `extractContent(...)`: empty.
    pub fn extract_content(
        &self,
        _context: &mut GuiGraphics,
        _mouse_x: i32,
        _mouse_y: i32,
        _hovered: bool,
        _delta_ticks: f32,
    ) {
    }

    /// Upstream the reflective `setHeight(4)` call. Upstream reaches
    /// `setHeight` through `getMethod` because its presence varies with the
    /// mappings; this surface carries the method, so the
    /// `NoSuchMethodException` branch is structurally impossible.
    pub fn set_height(&mut self, _height: i32) {}
}

/// Upstream `mixin/required/yacl/OptionListWidgetMixin.java`
/// (`@Mixin(value = OptionListWidget.class)`, extends
/// `AbstractSelectionList<OptionListWidget.Entry>`). The super state (the
/// `Minecraft client` field) lands with the YACL engine port; the children
/// view and the `addEntry` hook are supplied by the carrier.
pub struct OptionListWidgetMixinHandle {
    /// Upstream `@Unique betterclouds$override`.
    pub override_flag: Cell<bool>,
    /// Upstream the super's `Minecraft client` (`minecraft.level` is read
    /// live inside the render callbacks, like the Java original).
    pub client: MinecraftClient,
    /// Live `minecraft.level != null` read (upstream reads the field inside
    /// the callbacks).
    pub level_present: Rc<dyn Fn() -> bool>,
    /// Upstream `children()`, refreshed by the carrier before each inject.
    pub children: RefCell<Vec<OptionListChild>>,
    /// Upstream `@Shadow(remap = false) public abstract void refreshOptions()`.
    pub refresh_options: Box<dyn Fn()>,
    /// Upstream `addEntry(Entry)`.
    pub add_entry: RefCell<Box<dyn FnMut()>>,
}

impl OptionListWidgetMixinHandle {
    /// Upstream constructor: `super(client, width, height, y, itemHeight)`
    /// (base state, engine port), with the injected hooks supplied.
    pub fn new(
        client: MinecraftClient,
        _width: i32,
        _height: i32,
        _y: i32,
        _item_height: i32,
        level_present: Rc<dyn Fn() -> bool>,
        refresh_options: Box<dyn Fn()>,
        add_entry: Box<dyn FnMut()>,
    ) -> Self {
        Self {
            override_flag: Cell::new(false),
            client,
            level_present,
            children: RefCell::new(Vec::new()),
            refresh_options,
            add_entry: RefCell::new(add_entry),
        }
    }

    /// Upstream the `@Inject(method = "refreshOptions", at = @At("TAIL"),
    /// remap = false)` body.
    pub fn on_refresh_options_tail(&self) {
        if !self.override_flag.get() {
            return;
        }

        for child in self.children.borrow().iter() {
            match child {
                OptionListChild::OptionEntry { controller, widget, duck } => {
                    if let (ControllerRef::LabelController(_), Some(duck)) = (controller, duck) {
                        let dimension = widget.get_dimension();
                        let level_present = self.level_present.clone();
                        duck.betterclouds_on_before_render(Rc::new(
                            move |self_entry, context, _, _, _, _, _, _, _, _| {
                                if !(level_present)() {
                                    return;
                                }
                                if !self_entry.is_viewable {
                                    return;
                                }
                                context.fill(
                                    dimension.x(),
                                    dimension.y(),
                                    dimension.x_limit(),
                                    dimension.y_limit(),
                                    0x6b000000u32 as i32,
                                );
                            },
                        ));
                    }
                }
                OptionListChild::GroupSeparatorEntry { duck } => {
                    if let Some(duck) = duck {
                        duck.betterclouds_set_y_padding(2);
                        let level_present = self.level_present.clone();
                        duck.betterclouds_on_before_render(Rc::new(
                            move |self_entry, context, x, y, entry_width, entry_height, _, _, _, _| {
                                if !(level_present)() {
                                    return;
                                }
                                if !self_entry.is_viewable {
                                    return;
                                }
                                context.fill(
                                    x,
                                    y + 3,
                                    x + entry_width + 1,
                                    y + entry_height - 2,
                                    0x6b000000u32 as i32,
                                );
                            },
                        ));
                    }
                }
                OptionListChild::Other => {}
            }
        }

        // Upstream: "I cannot believe that this works" — an anonymous empty
        // Entry appended as a 4px padding row.
        let mut padding = OptionListWidgetPaddingEntry;
        padding.set_height(4);
        (self.add_entry.borrow_mut())();
    }
}

impl CustomOptionListWidgetDuck for OptionListWidgetMixinHandle {
    fn betterclouds_apply_override(&mut self) {
        self.override_flag.set(true);
        (self.refresh_options)();
    }
}
