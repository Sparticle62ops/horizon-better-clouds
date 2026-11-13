//! Upstream `mixin/provider/EffectTintProvider.java`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::minecraft_seam::{ClientLevel, FogData, Minecraft, Vec3};
use crate::util::{clamp_f32, lerp_f32, DEG_TO_RAD};

/// Upstream `org.joml.Vector3f` surface this class uses.
#[derive(Clone, Copy, Debug)]
pub struct Vec3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3f {
    fn splat(v: f32) -> Vec3f {
        Vec3f { x: v, y: v, z: v }
    }
    fn dot(&self, o: Vec3f) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    fn lerp(&mut self, other: Vec3f, t: f32) {
        self.x += (other.x - self.x) * t;
        self.y += (other.y - self.y) * t;
        self.z += (other.z - self.z) * t;
    }
}

/// Upstream `public static final Vector3f Y`.
pub const Y: Vec3f = Vec3f { x: 0.299, y: 0.587, z: 0.114 };

/// Upstream `getEffectTint(Minecraft client, FogData fog, float tickDelta, Vector3d cameraPos)`.
pub fn get_effect_tint(
    client: &Minecraft,
    fog: &FogData,
    tick_delta: f32,
    camera_pos: Vec3,
) -> Vec3f {
    if client.level().is_none() || client.player().is_none() {
        return Vec3f { x: 1.0, y: 1.0, z: 1.0 };
    }

    let level = client.level().unwrap();
    let mut cloud_color = get_clouds_color(&level, tick_delta, camera_pos);
    gamma_to_linear(&mut cloud_color);

    let cloud_base_luma = cloud_color.dot(Y);
    let cloud_base_chroma =
        if cloud_base_luma < 0.0001 { Vec3f::splat(1.0) } else { Vec3f { x: cloud_color.x / cloud_base_luma, y: cloud_color.y / cloud_base_luma, z: cloud_color.z / cloud_base_luma } };

    let mut cloud_luma = cloud_base_luma;
    let moon = clamp_f32(-cos_deg(get_sun_angle_radians(&level, camera_pos)), -0.25, 0.25) * 2.0 + 0.5;
    cloud_luma += moon * 0.65;

    // CrY - Chroma and Luma
    let mut cry = Vec4f { x: cloud_base_chroma.x, y: cloud_base_chroma.y, z: cloud_base_chroma.z, w: cloud_luma };

    // Upstream `if (fog != null)` (fog is always non-null through this seam).
    {
        let fog_color = Vec3f { x: fog.color[0], y: fog.color[1], z: fog.color[2] };
        composite_color(fog_color, &mut cry);
    }

    cry.w *= 1.0 / 0.9777; // The new calculation produces slightly darker clouds, this is a 'fix'
    cry.w = clamp_f32(cry.w, 0.0, 2.0);

    let saturation = powf(cry.w, 1.0 / 2.2);
    let gray = Vec3f::splat(cry.w);
    let mut desaturated = Vec3f { x: cry.x, y: cry.y, z: cry.z };
    desaturated.x = desaturated.x * saturation + gray.x * (1.0 - saturation);
    desaturated.y = desaturated.y * saturation + gray.y * (1.0 - saturation);
    desaturated.z = desaturated.z * saturation + gray.z * (1.0 - saturation);

    let mut result = Vec3f { x: desaturated.x * cry.w, y: desaturated.y * cry.w, z: desaturated.z * cry.w };
    result.x = result.x.min(1.0);
    result.y = result.y.min(1.0);
    result.z = result.z.min(1.0);
    linear_to_gamma(&mut result);

    // Upstream: if (client.player != null && client.player.hasEffect(NIGHT_VISION))
    if let Some(player) = client.player() {
        if player.has_effect_night_vision() {
            let min = min_component(&result);
            let scale = lerp_f32(crate::minecraft_seam::night_vision_scale(&player, tick_delta), 1.0, min);
            result.x /= scale;
            result.y /= scale;
            result.z /= scale;
        }
    }
    result
}

/// Upstream `compositeColor(Vector3f color, Vector4f cry)`.
pub fn composite_color(color: Vec3f, cry: &mut Vec4f) {
    let mut color = color;
    gamma_to_linear(&mut color);

    let luma = color.dot(Y);
    let chroma = if luma < 0.0001 { Vec3f::splat(1.0) } else { Vec3f { x: color.x / luma, y: color.y / luma, z: color.z / luma } };

    cry.x = sqrt(chroma.x * cry.x);
    cry.y = sqrt(chroma.y * cry.y);
    cry.z = sqrt(chroma.z * cry.z);
    cry.w = square(sqrt(luma) + sqrt(cry.w)) / 4.0;
}

/// Upstream `getCloudsColor(ClientLevel world, float tickDelta, Vector3d cameraPos)`.
pub fn get_clouds_color(world: &ClientLevel, tick_delta: f32, camera_pos: Vec3) -> Vec3f {
    // this is from ClientWorld#getCloudsColor
    let mut color = Vec3f { x: 1.0, y: 1.0, z: 1.0 };
    let rain = world.get_rain_level(tick_delta);
    color.lerp(Vec3f::splat(color.dot(Y) * 0.6), rain * 0.95);

    let sky = get_sun_angle_degrees(world, camera_pos) / 360.0;

    let mut sun = cos_deg(sky * (std::f32::consts::PI * 2.0)) * 2.0 + 0.5;
    sun = clamp_f32(sun, 0.0, 1.0);
    color.x *= sun * 0.9 + 0.1;
    color.y *= sun * 0.9 + 0.1;
    color.z *= sun * 0.85 + 0.15;

    let thunder = world.get_thunder_level(tick_delta);
    color.lerp(Vec3f::splat(color.dot(Y) * 0.2), thunder * 0.95);

    color
}

/// Upstream `gammaToLinear(Vector3f color)`.
pub fn gamma_to_linear(color: &mut Vec3f) {
    color.x = powf(color.x, 2.2);
    color.y = powf(color.y, 2.2);
    color.z = powf(color.z, 2.2);
}

/// Upstream `linearToGamma(Vector3f color)`.
pub fn linear_to_gamma(color: &mut Vec3f) {
    color.x = powf(color.x, 1.0 / 2.2);
    color.y = powf(color.y, 1.0 / 2.2);
    color.z = powf(color.z, 1.0 / 2.2);
}

/// Upstream `getSunAngleDegrees(ClientLevel world, Vector3d cameraPos)`.
pub fn get_sun_angle_degrees(world: &ClientLevel, camera_pos: Vec3) -> f32 {
    world.sun_angle_at(camera_pos)
}

/// Upstream `getSunAngleRadians(ClientLevel world, Vector3d cameraPos)`.
pub fn get_sun_angle_radians(world: &ClientLevel, camera_pos: Vec3) -> f32 {
    get_sun_angle_degrees(world, camera_pos) * DEG_TO_RAD
}

// --- joml/Mth float seams (same math the Java uses) ---

#[derive(Clone, Copy, Debug)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

fn sqrt(x: f32) -> f32 {
    // Mth.sqrt is (float) Math.sqrt
    x.sqrt()
}

fn square(x: f32) -> f32 {
    x * x
}

fn powf(x: f32, p: f32) -> f32 {
    // (float) Math.pow
    (x as f64).powf(p as f64) as f32
}

fn cos_deg(radians: f32) -> f32 {
    (radians as f64).cos() as f32
}

fn min_component(v: &Vec3f) -> f32 {
    v.x.min(v.y).min(v.z)
}


