//! The Minecraft client seam the rendering classes touch (upstream
//! `net.minecraft.client.*`): opaque level/client handles and the entry
//! points CloudRenderer and CloudRenderCoordinator call. Real values land
//! with the engine-integration stage.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `net.minecraft.world.level.material.FogType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogType {
    None,
    Water,
    Lava,
    PowderSnow,
}

/// Upstream `net.minecraft.client.renderer.fog.FogData` (opaque to the port).
#[derive(Clone, Copy, Debug)]
pub struct FogData {
    /// Upstream `fog.color` (Vector3f) as rgb floats.
    pub color: [f32; 3],
}

impl Default for FogData {
    fn default() -> Self {
        FogData { color: [0.0, 0.0, 0.0] }
    }
}

/// Upstream `net.minecraft.client.renderer.culling.Frustum` (opaque).
/// Upstream `net.minecraft.client.renderer.culling.Frustum` surface
/// (prepare offsets the frustum; isVisible tests world AABBs). Cell-carried
/// origin so render()'s shared &Frustum reference can still call prepare.
#[derive(Clone)]
pub struct Frustum {
    origin: std::cell::Cell<(f64, f64, f64)>,
}

impl Default for Frustum {
    fn default() -> Self {
        Frustum { origin: std::cell::Cell::new((0.0, 0.0, 0.0)) }
    }
}

impl Frustum {
    /// Upstream `frustum.prepare(x, y, z)`.
    pub fn prepare(&self, x: f64, y: f64, z: f64) {
        self.origin.set((x, y, z));
    }

    /// Upstream `frustum.isVisible(AABB)`.
    pub fn is_visible(&self, _aabb: &crate::generator_seams::aabb::Aabb) -> bool {
        false
    }
}

/// Upstream `net.minecraft.world.phys.Vec3` / `org.joml.Vector3d`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }
}

/// Upstream `required/WorldMixin.java` shadow fields on the level.
#[derive(Clone, Copy, Debug, Default)]
pub struct LevelRainState {
    pub o_rain_level: f32,
    pub rain_level: f32,
    pub o_thunder_level: f32,
    pub thunder_level: f32,
}

fn level_rain_states() -> &'static std::sync::Mutex<std::collections::HashMap<u64, LevelRainState>> {
    static CELL: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<u64, LevelRainState>>> =
        std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// Upstream `net.minecraft.client.multiplayer.ClientLevel` (engine handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientLevel(pub u64);

impl ClientLevel {
    /// Upstream `level.dimensionTypeRegistration().unwrapKey()` (the registry key id).
    pub fn dimension_type_registration(&self) -> Option<crate::config::DimensionKey> {
        Some("minecraft:overworld".to_string())
    }

    fn rain_state(&self) -> LevelRainState {
        *level_rain_states()
            .lock()
            .unwrap()
            .get(&self.0)
            .unwrap_or(&LevelRainState::default())
    }

    /// Injector for the shadowed rain/thunder fields (carrier wiring, tests).
    pub fn set_rain_state(&self, state: LevelRainState) {
        level_rain_states().lock().unwrap().insert(self.0, state);
    }

    /// Upstream `world.getRainLevel(tickDelta)`:
    /// `Mth.lerp(tickDelta, oRainLevel, rainLevel)`.
    pub fn get_rain_level(&self, tick_delta: f32) -> f32 {
        let s = self.rain_state();
        crate::util::lerp_f32(tick_delta, s.o_rain_level, s.rain_level)
    }

    /// Upstream `world.getThunderLevel(tickDelta)`:
    /// `Mth.lerp(tickDelta, oThunderLevel, thunderLevel)`.
    pub fn get_thunder_level(&self, tick_delta: f32) -> f32 {
        let s = self.rain_state();
        crate::util::lerp_f32(tick_delta, s.o_thunder_level, s.thunder_level)
    }

    /// Upstream mixin `required/WorldMixin.betterclouds$getOriginalRainGradient`
    /// — exact upstream body, including the swapped field naming:
    /// `prev = oThunderLevel; return Mth.lerp(delta, prev, thunderLevel) *
    /// betterclouds$getOriginalThunderGradient(delta);`
    pub fn get_original_rain_gradient(&self, delta: f32) -> f32 {
        let s = self.rain_state();
        crate::util::lerp_f32(delta, s.o_thunder_level, s.thunder_level)
            * self.get_original_thunder_gradient(delta)
    }

    /// Upstream mixin `required/WorldMixin.betterclouds$getOriginalThunderGradient`
    /// — exact upstream body: `prev = oRainLevel; return
    /// Mth.lerp(delta, prev, rainLevel);`
    pub fn get_original_thunder_gradient(&self, delta: f32) -> f32 {
        let s = self.rain_state();
        crate::util::lerp_f32(delta, s.o_rain_level, s.rain_level)
    }

    /// Upstream mixin duck `betterclouds$biomeSeed()`.
    pub fn biome_seed(&self) -> i64 {
        0
    }

    /// Upstream `level.environmentAttributes().getValue(EnvironmentAttributes.CLOUD_HEIGHT, pos)`.
    pub fn cloud_height_at(&self, _pos: Vec3) -> f32 {
        192.0
    }

    /// Upstream `level.getDefaultClockTime()` (the fallback day-time path).
    pub fn default_clock_time(&self) -> i64 {
        0
    }

    /// Upstream `timeline.getCurrentTicks(level.clockManager())` and
    /// `timeline.periodTicks()` for `Timelines.OVERWORLD_DAY`; the port
    /// folds the lookup into one call, `None` = period absent.
    pub fn overworld_day_ticks(&self) -> Option<i64> {
        None
    }
}

/// Upstream `com.mojang.blaze3d.pipeline.RenderTarget` color/depth views.
#[derive(Clone, Copy, Debug)]
pub struct RenderTarget {
    pub color_texture_view: Option<crate::rendering::blaze3d::renderpearl::GpuTextureView>,
    pub depth_texture_view: Option<crate::rendering::blaze3d::renderpearl::GpuTextureView>,
}

/// Upstream `Minecraft.getInstance()` surface CloudRenderer reads.
/// Upstream `net.minecraft.client.OptionInstance<T>` surface.
pub struct OptionInstance<T> {
    pub initial_value: T,
    pub value: T,
}

impl<T: Clone> OptionInstance<T> {
    /// Upstream `OptionInstance.get()`.
    pub fn get(&self) -> T {
        self.value.clone()
    }

    /// Upstream the runtime `SimpleOptionAccessor` mixin accessor
    /// `<T> T getInitialValue()`.
    pub fn get_initial_value(&self) -> T {
        self.initial_value.clone()
    }
}

/// Upstream `net.minecraft.client.Options` surface (CloudSettingMixin shadows
/// the `cloudStatus` OptionInstance).
pub struct Options {
    pub cloud_status: OptionInstance<CloudStatus>,
}

impl Options {
    /// Upstream `Options.getCloudStatus()`, wrapped by CloudSettingMixin.
    pub fn get_cloud_status(&self) -> CloudStatus {
        self.cloud_status.get()
    }
}

pub struct Minecraft;

impl Minecraft {
    /// Upstream `Minecraft#clientTickCount` shadow (MinecraftMixin.afterTick).
    pub fn client_tick_count(&self) -> i64 {
        0
    }

    /// Upstream `Minecraft#getResourceManager()` (MinecraftMixin.
    /// reloadBetterCloudsRenderer).
    pub fn resource_manager(&self) -> Option<String> {
        None
    }
}

impl Minecraft {
    pub fn get_instance() -> Minecraft {
        Minecraft
    }

    /// Upstream `client.level`.
    pub fn level(&self) -> Option<ClientLevel> {
        None
    }

    /// Upstream `client.gameRenderer.mainCamera().getFluidInCamera()`.
    pub fn fluid_in_camera(&self) -> FogType {
        FogType::None
    }

    /// Upstream `client.gameRenderer.mainRenderTarget()`.
    pub fn main_render_target(&self) -> RenderTarget {
        RenderTarget { color_texture_view: None, depth_texture_view: None }
    }
}

/// Upstream `EnvironmentAttributes.CLOUD_HEIGHT`.
pub const CLOUD_HEIGHT: &str = "minecraft:cloud_height";

/// Upstream `net.minecraft.world.level.MoonPhase`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoonPhase {
    Full,
    WaxingGibbous,
    FirstQuarter,
    WaningGibbous,
    ThirdQuarter,
    WaningCrescent,
    New,
    WaxingCrescent,
}

impl MoonPhase {
    pub fn index(&self) -> usize {
        match self {
            MoonPhase::Full => 0,
            MoonPhase::WaxingGibbous => 1,
            MoonPhase::FirstQuarter => 2,
            MoonPhase::WaningGibbous => 3,
            MoonPhase::ThirdQuarter => 4,
            MoonPhase::WaningCrescent => 5,
            MoonPhase::New => 6,
            MoonPhase::WaxingCrescent => 7,
        }
    }
}

/// Upstream `net.minecraft.world.level.dimension.DimensionType.MOON_BRIGHTNESS_PER_PHASE`.
pub const MOON_BRIGHTNESS_PER_PHASE: [f32; 8] = [1.0, 0.6, 0.375, 0.25, 0.125, 0.25, 0.375, 0.6];

/// Upstream `EnvironmentAttributes.SUN_ANGLE`.
pub const SUN_ANGLE: &str = "minecraft:sun_angle";

impl ClientLevel {
    /// Upstream `level.environmentAttributes().getValue(EnvironmentAttributes.SUN_ANGLE, pos)`.
    pub fn sun_angle_at(&self, _pos: Vec3) -> f32 {
        0.0
    }

    /// Upstream `level.environmentAttributes().getValue(EnvironmentAttributes.MOON_PHASE, pos)`.
    pub fn moon_phase_at(&self, _pos: Vec3) -> MoonPhase {
        MoonPhase::Full
    }
}

/// Upstream `net.minecraft.client.player.LocalPlayer` surface (EffectTintProvider reads).
#[derive(Clone, Copy, Debug)]
pub struct Player(pub u64);

impl Player {
    /// Upstream `player.hasEffect(MobEffects.NIGHT_VISION)`.
    pub fn has_effect_night_vision(&self) -> bool {
        false
    }
}

/// Upstream `GameRenderer.nightVisionScale(player, tickDelta)`.
pub fn night_vision_scale(_player: &Player, _tick_delta: f32) -> f32 {
    0.0
}

impl Minecraft {
    /// Upstream `client.player`.
    pub fn player(&self) -> Option<Player> {
        None
    }
}

/// Upstream `net.minecraft.util.Mth.frac(float)` (x - floor(x), in float).
pub fn frac(x: f32) -> f32 {
    x - x.floor()
}

/// Upstream `Math.floorMod(long, long)` on u64 values.
pub fn floor_mod_u64(x: u64, y: u64) -> u64 {
    (x.rem_euclid(y) + y) % y
}

/// Upstream `net.minecraft.client.CloudStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudStatus {
    Off,
    Fast,
    Fancy,
}

impl Default for Minecraft {
    fn default() -> Self {
        Minecraft
    }
}

/// Upstream `net.minecraft.resources.Identifier` (the port keeps resource
/// keys in their string form).
pub struct Identifier(pub String);

impl Identifier {
    /// Upstream `Identifier.tryParse(String)` (null on invalid; the port
    /// treats a value without ':' as unparseable).
    pub fn try_parse(value: &str) -> Option<Identifier> {
        if value.contains(':') {
            Some(Identifier(value.to_string()))
        } else {
            None
        }
    }
}

/// Upstream `net.minecraft.resources.ResourceKey` (`DimensionKey` is the
/// string form the config stores).
pub struct ResourceKeyHandle(pub String);

impl ResourceKeyHandle {
    /// Upstream `ResourceKey.create(Registries.DIMENSION_TYPE, id)`.
    pub fn create_dimension_type(id: Identifier) -> ResourceKeyHandle {
        ResourceKeyHandle(id.0)
    }
}

/// Upstream `BuiltinDimensionTypes.OVERWORLD.identifier().toString()`.
pub const OVERWORLD_IDENTIFIER: &str = "minecraft:overworld";
