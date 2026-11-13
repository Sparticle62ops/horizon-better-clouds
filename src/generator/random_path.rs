//! Upstream `com.qendolin.betterclouds.generator.RandomPath` (exact 1:1).
//!
//! Upstream loads the bundled cloud path resource `/static/path.bin` through
//! the classloader; here the same bytes ship with the crate
//! (`generator/path.bin`) and `initialize()` parses them identically
//! (big-endian int32s, exactly `ByteBuffer.getInt()`'s default order). The
//! failure branch upstream logs through `BetterCloudsStatic.getLogger()` and
//! falls back to a straight `-x` path; the embedded resource cannot fail to
//! open here, but the fallback is kept and reached the same way the moment
//! the bytes fail to parse.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::sync::OnceLock;

use crate::generator_seams::minecraft_worldgen::{mth_frac, mth_floor};
use crate::util::log_seam;

/// Upstream `RandomPath.TICKS_PER_POINT`.
pub const TICKS_PER_POINT: i32 = 20;

/// Upstream `RandomPath.points` and `RandomPath.pathWrap` are public static
/// fields; `path` is private static. All three are populated by
/// `initialize()`.
struct RandomPathState {
    path: Vec<i32>,
    points: i64,
    path_wrap: i64,
}

static STATE: OnceLock<RandomPathState> = OnceLock::new();

fn state() -> &'static RandomPathState {
    STATE.get().expect("RandomPath.initialize() has not run")
}

/// Upstream `RandomPath.getPathSmooth(long ticks, float tickDelta, double
/// travelSpeed, int coordinateIndex)`.
fn get_path_smooth(ticks: i64, tick_delta: f32, travel_speed: f64, coordinate_index: i32) -> f64 {
    // Equal to (ticks + tickDelta) * speed / ticks, but for high values of
    // ticks, ticks + tickDelta = ticks due to precision loss, so we do it
    // like this instead (upstream comment).
    let x = f64::max(
        0.0,
        ticks as f64 * travel_speed / TICKS_PER_POINT as f64
            + tick_delta as f64 * travel_speed / TICKS_PER_POINT as f64,
    );

    let index = mth_floor(x);
    let delta = mth_frac(x);

    let p0 = get_point_coordinate(index, coordinate_index);
    let p1 = get_point_coordinate(index + 1, coordinate_index);
    let p2 = get_point_coordinate(index + 2, coordinate_index);
    let p3 = get_point_coordinate(index + 3, coordinate_index);

    catmull_rom_interpolate(p0, p1, p2, p3, delta)
}

/// Upstream `RandomPath.getPointCoordinate(long index, int coordinate)`.
fn get_point_coordinate(mut index: i32, coordinate: i32) -> f64 {
    let st = state();
    let wraps = (index as i64) / st.points;
    index -= (wraps * st.points) as i32;
    let mut value = st.path[(index.wrapping_mul(2).wrapping_add(coordinate)) as usize];
    if coordinate == 0 {
        // Java: value += (int) (pathWrap * wraps), int arithmetic wrapping.
        value = value.wrapping_add(((st.path_wrap.wrapping_mul(wraps)) as i32) as i32);
    }
    value as f64
}

/// Upstream `RandomPath.catmullRomInterpolate(double p0, double p1, double
/// p2, double p3, double t)`: Catmull-Rom spline formula.
fn catmull_rom_interpolate(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;

    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Upstream `RandomPath.getPathX(long ticks, float tickDelta, double
/// travelSpeed)`.
pub fn path_x(ticks: i64, tick_delta: f32, travel_speed: f64) -> f64 {
    get_path_smooth(ticks, tick_delta, travel_speed, 0)
}

/// Upstream `RandomPath.getPathZ(long ticks, float tickDelta, double
/// travelSpeed)`.
pub fn path_z(ticks: i64, tick_delta: f32, travel_speed: f64) -> f64 {
    get_path_smooth(ticks, tick_delta, travel_speed, 1)
}

/// Upstream `RandomPath.points` (public static field).
pub fn points() -> i64 {
    state().points
}

/// Upstream `RandomPath.pathWrap` (public static field).
pub fn path_wrap() -> i64 {
    state().path_wrap
}

/// Upstream `RandomPath.initialize()`.
pub fn initialize() {
    let logger = log_seam::named("betterclouds");
    // The bytes are big-endian int32s, exactly what the upstream
    // ByteBuffer.getInt() loop reads.
    const PATH_BIN: &[u8] = include_bytes!("path.bin");
    let mut path: Option<Vec<i32>> = Some(
        PATH_BIN
            .chunks_exact(4)
            .map(|c| i32::from_be_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
    );
    if path.is_none() {
        logger.error("Failed to open cloud path resource. name=/static/path.bin");
    }
    if path.is_none() {
        // Use fallback path that just moves in -x direction
        let fallback = vec![0i32; 16];
        let mut path_vec = fallback;
        let mut i = 0usize;
        while i < path_vec.len() {
            path_vec[i] = -(i as i32) * TICKS_PER_POINT;
            path_vec[i + 1] = 0;
            i += 2;
        }
        path = Some(path_vec);
    }

    let path = path.expect("path");
    let points = (path.len() / 2) as i64;
    let path_wrap =
        2i64 * (path[path.len() - 2] as i64) - (path[path.len() - 4] as i64);

    let _ = STATE.set(RandomPathState { path, points, path_wrap });
}
