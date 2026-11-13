//! Upstream `generator/ChunkedGenerator.java` (Qendolin/better-clouds,
//! MPL-2.0), 1:1: the task pipeline (queued/running/completed/swapped), the
//! chunked sample-point generation with the two-map point cache, `Task`,
//! `Point`, `SamplePoints`, `DummyCache`, `ChunkCache` and `ChunkIndex`.
//!
//! Threading seams, documented: upstream runs `Task#run` on the common
//! ForkJoin pool via `CompletableFuture.runAsync` and guards the pipeline
//! fields with `synchronized(this)` on the generator plus
//! `wait`/`notify` on each task's monitor. The port keeps the same state
//! machine and the same block/lock boundaries; background execution is a
//! plain spawned thread, and the accesses upstream performs on the
//! generator fields from the worker thread without the generator monitor
//! (the `Task#run` body) are guarded by the same port lock, which is
//! invisible to the observable behavior. The task-completion callback
//! wraps `run` in `catch_unwind` to reproduce the `whenComplete` error
//! branch. Upstream `cancel()` can wait forever if cancellation lands
//! after the runner's last cancellation check; the port's wait predicate
//! also observes the completed flag, so a lost race wakes instead of
//! hanging.
//!
//! Upstream reads the live `ConfigManager.instance()` inside
//! `Sampler`'s constructor; the ported `Sampler` takes its options at
//! construction, so `refresh` uses the freshest task's options.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::Config;
use crate::generator::random_path;
use crate::generator::sampler::Sampler;
use crate::generator_seams::aabb::Aabb;
use crate::generator_seams::minecraft_worldgen::mth_floor;
use crate::util::log_seam::NamedLogger;

/// Upstream `BetterCloudsStatic.IS_DEV` (a build-mode constant there).
pub use crate::better_clouds_static::IS_DEV;

fn log() -> NamedLogger {
    crate::config_seams::log()
}

/// Java `Math.floorDiv(int, int)`.
fn floor_div_i32(a: i32, b: i32) -> i32 {
    let q = a / b;
    if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q }
}

/// Java `Math.ceilDiv(int, int)` (= `-floorDiv(-a, b)`).
fn ceil_div_i32(a: i32, b: i32) -> i32 {
    -floor_div_i32(-a, b)
}

/// Upstream `Mth.ceil(float)` ((int) Math.ceil).
fn mth_ceil_f32(v: f32) -> i32 {
    let i = v as i32;
    if v > i as f32 { i + 1 } else { i }
}

/// Upstream `Mth.floor(float)` (int-valued floor of the f32 arithmetic).
fn mth_floor_f32(v: f32) -> i32 {
    mth_floor(v as f64)
}

/// Upstream `Util.getMillis()`.
fn util_get_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Upstream `Point(float x, float y, float z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Upstream private `record SamplePoints(AABB bounds, ObjectArrayList<AABB>
/// points)`.
#[derive(Clone, Debug)]
pub struct SamplePoints {
    pub bounds: Option<Aabb>,
    pub points: Vec<Aabb>,
}

/// The point cache seam: upstream `DummyCache` / `ChunkCache` behind one
/// enum. `get` returns `None` for the upstream null default value.
enum PointCache {
    Dummy,
    Chunk(ChunkCache),
}

impl PointCache {
    fn get(&mut self, key: i64) -> Option<SamplePoints> {
        match self {
            PointCache::Dummy => None,
            PointCache::Chunk(c) => c.get(key),
        }
    }

    fn put(&mut self, key: i64, value: SamplePoints) {
        if let PointCache::Chunk(c) = self {
            c.put(key, value);
        }
    }

    fn swap(&mut self) {
        if let PointCache::Chunk(c) = self {
            c.swap();
        }
    }

    fn clear(&mut self) {
        if let PointCache::Chunk(c) = self {
            c.clear();
        }
    }
}

/// Insertion-ordered map standing in for
/// `it.unimi.dsi.fastutil.longs.Long2ObjectLinkedOpenHashMap` (the port's
/// `Vec<(key, value)>` keeps first-at-front insertions and last eviction,
/// which is all the LRU-like behavior the cache relies on).
struct OrderedMap {
    entries: Vec<(i64, SamplePoints)>,
}

impl OrderedMap {
    fn new() -> Self {
        OrderedMap { entries: Vec::new() }
    }

    fn remove(&mut self, key: i64) -> Option<SamplePoints> {
        self.entries
            .iter()
            .position(|(k, _)| *k == key)
            .map(|pos| self.entries.remove(pos).1)
    }

    fn contains_key(&self, key: i64) -> bool {
        self.entries.iter().any(|(k, _)| *k == key)
    }

    /// Upstream `putAndMoveToFirst(long, V)`.
    fn put_and_move_to_first(&mut self, key: i64, value: SamplePoints) {
        self.entries.retain(|(k, _)| *k != key);
        self.entries.insert(0, (key, value));
    }

    /// Upstream `removeLast()`.
    fn remove_last(&mut self) {
        self.entries.pop();
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Upstream `ChunkCache`: LRU-like cache with two maps so new entries don't
/// erase old entries that would have been future cache hits.
struct ChunkCache {
    capacity: usize,
    read_map: OrderedMap,
    write_map: OrderedMap,
}

impl ChunkCache {
    fn new(capacity: usize) -> Self {
        ChunkCache {
            capacity,
            read_map: OrderedMap::new(),
            write_map: OrderedMap::new(),
        }
    }

    fn get(&mut self, key: i64) -> Option<SamplePoints> {
        let value = self.read_map.remove(key);
        if value.is_some() {
            self.put(key, value.clone().unwrap());
        } else if IS_DEV && self.write_map.contains_key(key) {
            log().warn(&format!(
                "Same position accessed twice? {}, {}",
                (key >> 32) as i32,
                key as i32
            ));
        }
        value
    }

    fn put(&mut self, key: i64, value: SamplePoints) {
        self.write_map.put_and_move_to_first(key, value);
        if self.write_map.len() > self.capacity {
            self.write_map.remove_last();
        }
    }

    fn swap(&mut self) {
        std::mem::swap(&mut self.read_map, &mut self.write_map);
        self.write_map.clear();
    }

    fn clear(&mut self) {
        self.read_map.clear();
        self.write_map.clear();
    }
}

/// Upstream `static final class ChunkIndex`.
#[derive(Clone, Debug)]
pub struct ChunkIndex {
    start: i32,
    count: i32,
    bounds: Aabb,
    cached_bounds: Option<Aabb>,
    last_clouds_height: f32,
    last_size_xz: f32,
    last_size_y: f32,
}

impl ChunkIndex {
    pub fn new(start: i32, count: i32, bounds: Aabb) -> Self {
        ChunkIndex {
            start,
            count,
            bounds,
            cached_bounds: None,
            last_clouds_height: 0.0,
            last_size_xz: 0.0,
            last_size_y: 0.0,
        }
    }

    pub fn bounds(&mut self, clouds_height: f32, size_xz: f32, size_y: f32) -> Aabb {
        if clouds_height == self.last_clouds_height
            && size_xz == self.last_size_xz
            && size_y == self.last_size_y
        {
            if let Some(cached) = self.cached_bounds {
                return cached;
            }
        }
        let cached = self
            .bounds
            .move_(0.0, clouds_height as f64, 0.0)
            .inflate(size_xz as f64, size_y as f64, size_xz as f64);
        self.cached_bounds = Some(cached);
        self.last_clouds_height = clouds_height;
        self.last_size_xz = size_xz;
        self.last_size_y = size_y;
        cached
    }

    pub fn start(&self) -> i32 {
        self.start
    }

    pub fn count(&self) -> i32 {
        self.count
    }
}

static NEXT_TASK_ID: AtomicU32 = AtomicU32::new(1);
static CACHE_HIT: AtomicI32 = AtomicI32::new(0);
static CACHE_MISS: AtomicI32 = AtomicI32::new(0);

/// Upstream `private static class Task`.
pub struct Task {
    id: u32,
    chunk_x: i32,
    chunk_z: i32,
    options: Config,
    cloudiness: f32,
    ran: AtomicBool,
    cancelled: AtomicBool,
    completed: AtomicBool,
    chunks: Mutex<Vec<ChunkIndex>>,
    /// The task monitor's `wait`/`notify` pair.
    cancel_signalled: Mutex<bool>,
    cancel_cv: Condvar,
    start_time: AtomicU64,
}

impl Task {
    fn new(chunk_x: i32, chunk_z: i32, options: Config, cloudiness: f32) -> Arc<Self> {
        Arc::new(Task {
            id: NEXT_TASK_ID.fetch_add(1, Ordering::SeqCst),
            chunk_x,
            chunk_z,
            options,
            cloudiness,
            ran: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
            completed: AtomicBool::new(false),
            chunks: Mutex::new(Vec::new()),
            cancel_signalled: Mutex::new(false),
            cancel_cv: Condvar::new(),
            start_time: AtomicU64::new(0),
        })
    }

    /// Upstream `Task.cancel()`: mark cancelled, wake a previous waiter, and
    /// (first caller only) wait for the runner to acknowledge.
    pub fn cancel(&self) {
        let mut signalled = self.cancel_signalled.lock().unwrap();
        if self.completed.load(Ordering::SeqCst) {
            return;
        }
        if self.cancelled.swap(true, Ordering::SeqCst) {
            *signalled = true;
            self.cancel_cv.notify_all();
            return;
        }
        log().warn(&format!("Generator task #{} cancelled", self.id));
        // Upstream `wait()`: releases the monitor until the runner's notify().
        while !*signalled && !self.completed.load(Ordering::SeqCst) {
            signalled = self.cancel_cv.wait(signalled).unwrap();
        }
    }

    fn signal_cancel(&self) {
        let mut signalled = self.cancel_signalled.lock().unwrap();
        *signalled = true;
        self.cancel_cv.notify_all();
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn completed(&self) -> bool {
        self.completed.load(Ordering::SeqCst)
    }

    pub fn chunk_x(&self) -> i32 {
        self.chunk_x
    }

    pub fn chunk_z(&self) -> i32 {
        self.chunk_z
    }

    pub fn options(&self) -> &Config {
        &self.options
    }

    pub fn cloudiness(&self) -> f32 {
        self.cloudiness
    }

    /// Upstream returns the live list; the port clones under the same lock.
    pub fn chunks(&self) -> Vec<ChunkIndex> {
        self.chunks.lock().unwrap().clone()
    }

    pub fn ran(&self) -> bool {
        self.ran.load(Ordering::SeqCst)
    }

    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    pub fn elapsed_ms(&self, now: u64) -> u64 {
        let start = self.start_time.load(Ordering::SeqCst);
        if start == 0 {
            return 0;
        }
        now.saturating_sub(start)
    }

    /// Upstream `Task.run()`, executed on the background thread.
    fn run(self: &Arc<Self>, gen: &ChunkedGenerator) {
        // synchronized (this): ran/cancelled gate
        if self.ran.swap(true, Ordering::SeqCst) || self.cancelled.load(Ordering::SeqCst) {
            return;
        }
        self.start_time
            .store(util_get_millis(), Ordering::SeqCst);

        let distance = self.options.block_distance();
        let spacing = self.options.spacing;
        let chunk_size = self.options.chunk_size;

        // relative sample-grid range centered around this task's origin chunk
        // (Java int/float division: both operands promote to float)
        let grid_min = -mth_floor_f32(distance as f32 / spacing);
        let grid_max = mth_ceil_f32(distance as f32 / spacing);

        // relative sample-grid chunks generated for this task
        let chunk_min = floor_div_i32(grid_min, chunk_size) * chunk_size;
        let chunk_max = ceil_div_i32(grid_max, chunk_size) * chunk_size;

        // global/world sample-grid origin of this task's origin chunk
        let grid_origin_x = mth_floor_f32((self.chunk_x * chunk_size) as f32 / spacing);
        let grid_origin_z = mth_floor_f32((self.chunk_z * chunk_size) as f32 / spacing);

        gen.points.lock().unwrap().write.clear();
        CACHE_HIT.store(0, Ordering::SeqCst);
        CACHE_MISS.store(0, Ordering::SeqCst);

        let mut cloud_count = 0i32;

        // The outer loop generates chunks
        let mut chunk_x = chunk_min;
        while chunk_x < chunk_max {
            let mut chunk_z = chunk_min;
            while chunk_z < chunk_max {
                let chunk_cloud_index = cloud_count;

                let global_chunk_x = chunk_x + grid_origin_x;
                let global_chunk_z = chunk_z + grid_origin_z;
                let cache_key = cache_hash(
                    floor_div_i32(global_chunk_x, chunk_size),
                    floor_div_i32(global_chunk_z, chunk_size),
                );

                let sample_points = {
                    let mut sc = gen.sampler_cache.lock().unwrap();
                    match sc.1.get(cache_key) {
                        Some(sp) => {
                            CACHE_HIT.fetch_add(1, Ordering::SeqCst);
                            sp
                        }
                        None => {
                            CACHE_MISS.fetch_add(1, Ordering::SeqCst);
                            let sp = self.gen_sample_points(
                                &sc.0,
                                chunk_x,
                                chunk_z,
                                grid_min,
                                grid_max,
                                grid_origin_x,
                                grid_origin_z,
                                spacing,
                            );
                            sc.1.put(cache_key, sp.clone());
                            sp
                        }
                    }
                };

                {
                    let mut pts = gen.points.lock().unwrap();
                    for point in &sample_points.points {
                        pts.write.push(Point {
                            x: (point.min_x - (self.chunk_x * chunk_size) as f64) as f32,
                            y: point.min_y as f32,
                            z: (point.min_z - (self.chunk_z * chunk_size) as f64) as f32,
                        });
                    }
                }
                cloud_count += sample_points.points.len() as i32;

                if chunk_cloud_index != cloud_count {
                    if let Some(bounds) = sample_points.bounds {
                        self.chunks.lock().unwrap().push(ChunkIndex::new(
                            chunk_cloud_index,
                            cloud_count - chunk_cloud_index,
                            bounds,
                        ));
                    }
                }

                if self.cancelled.load(Ordering::SeqCst) {
                    // synchronized (this): notify(); return;  (no swap)
                    self.signal_cancel();
                    return;
                }

                chunk_z += chunk_size;
            }
            chunk_x += chunk_size;
        }

        {
            let mut pts = gen.points.lock().unwrap();
            let p = &mut *pts;
            std::mem::swap(&mut p.read, &mut p.write);
        }
        gen.sampler_cache.lock().unwrap().1.swap();
        self.completed.store(true, Ordering::SeqCst);
        // Release a cancel() waiter that lost the race with the final check
        // (upstream's wait() would never be notified in that case).
        self.signal_cancel();
    }

    /// Upstream `Task.genSamplePoints(...)`.
    #[allow(clippy::too_many_arguments)]
    fn gen_sample_points(
        &self,
        sampler: &Sampler,
        chunk_x: i32,
        chunk_z: i32,
        grid_min: i32,
        grid_max: i32,
        grid_origin_x: i32,
        grid_origin_z: i32,
        spacing: f32,
    ) -> SamplePoints {
        // Relative sample-grid bounds for this chunk, clipped to the task range
        let chunk_grid_min_x = chunk_x.max(grid_min);
        let chunk_grid_min_z = chunk_z.max(grid_min);
        let chunk_grid_max_x = (chunk_x + self.options.chunk_size).min(grid_max);
        let chunk_grid_max_z = (chunk_z + self.options.chunk_size).min(grid_max);

        // global/world sample-grid chunk position for a stable cache key:
        // chunkX + gridOriginX, chunkZ + gridOriginZ.

        let mut bounds: Option<Aabb> = None;

        let mut points: Vec<Aabb> = Vec::with_capacity(100);

        let mut grid_x = chunk_grid_min_x;
        while grid_x < chunk_grid_max_x {
            let mut grid_z = chunk_grid_min_z;
            while grid_z < chunk_grid_max_z {
                // global/world sample-grid coordinates
                let global_grid_x = grid_x + grid_origin_x;
                let global_grid_z = grid_z + grid_origin_z;

                if self.options.sparsity > 0.0
                    && Sampler::hash_to_float(
                        sampler.get_seed(),
                        &[b'G' as i32, global_grid_x, global_grid_z],
                    ) < self.options.sparsity
                {
                    grid_z += 1;
                    continue;
                }

                // global/world block coordinates sampled from the cloud noise field
                let sample_x = mth_floor_f32(global_grid_x as f32 * spacing);
                let sample_z = mth_floor_f32(global_grid_z as f32 * spacing);

                let value = sampler.sample(
                    sample_x,
                    sample_z,
                    self.cloudiness,
                    self.options.fuzziness,
                    self.options.sampling_scale,
                );
                if value <= 0.0 {
                    grid_z += 1;
                    continue;
                }

                for pass in 0..=1i32 {
                    let mut cloud_height = value * value * self.options.y_range;

                    // the second pass is used to "fill the cloud void" as described in
                    // https://github.com/Qendolin/better-clouds/issues/262
                    // so the cube is placed below the normal cloud y range, like this:
                    if pass == 1 {
                        cloud_height *= -0.3;
                    }

                    // global/world block coordinates for cached sample points
                    let x = (sample_x as f32)
                        + sampler.random_offset_x(sample_x, sample_z, pass)
                            * self.options.random_placement
                            * spacing;
                    let y = cloud_height;
                    let z = (sample_z as f32)
                        + sampler.random_offset_z(sample_x, sample_z, pass)
                            * self.options.random_placement
                            * spacing;

                    let point_aabb = Aabb::new(x as f64, y as f64, z as f64, x as f64, y as f64, z as f64);
                    bounds = Some(match bounds {
                        Some(b) => b.minmax(&point_aabb),
                        None => point_aabb,
                    });
                    points.push(point_aabb);

                    if value < 1.0 - self.options.bottom_sparsity {
                        break;
                    }
                }

                grid_z += 1;
            }
            grid_x += 1;
        }

        SamplePoints { bounds, points }
    }
}

/// Upstream `public long cacheHash(int x, int z)`.
pub fn cache_hash(x: i32, z: i32) -> i64 {
    ((x as i64) << 32) | ((z as i64) & 0xffffffff)
}

struct PointsPair {
    read: Vec<Point>,
    write: Vec<Point>,
}

/// The generator's `synchronized` field block.
struct State {
    queue_cache_clear: bool,
    origin_x: f64,
    origin_z: f64,
    last_cloud_ticks: i64,
    last_client_ticks: i64,
    last_tick_increment: f32,
    queued: Option<Arc<Task>>,
    running: Option<Arc<Task>>,
    completed: Option<Arc<Task>>,
    swapped: Option<Arc<Task>>,
}

/// Upstream `public class ChunkedGenerator implements AutoCloseable`.
pub struct ChunkedGenerator {
    seed: i64,
    state: Arc<Mutex<State>>,
    points: Mutex<PointsPair>,
    /// Upstream keeps `sampler` and `pointCache` as plain fields; the worker
    /// thread holds this lock across its generation loop (see the threading
    /// note in the module docs).
    sampler_cache: Mutex<(Sampler, PointCache)>,
}

impl ChunkedGenerator {
    /// Upstream `new ChunkedGenerator(long seed)`; upstream reads
    /// `ConfigManager.instance()` internally, the port takes the options.
    pub fn new(seed: i64, options: &Config) -> Self {
        let sampler = Sampler::new(seed, options);

        // ChunkedGenerator#Task#run uses -floor(dist / spacing) for gridMin and
        // ceil(dist / spacing) for gridMax
        // so the correct math is to ceil half of the grid width and multiply by two *after* the ceil call
        let half_grid_width = mth_ceil_f32(
            options.block_distance() as f32 / options.spacing / options.chunk_size as f32,
        );
        let default_capacity = half_grid_width * half_grid_width * 4; // = pow(halfGridWidth * 2, 2)
        let point_cache = if options.use_sampler_caching {
            PointCache::Chunk(ChunkCache::new(default_capacity as usize))
        } else {
            PointCache::Dummy
        };

        ChunkedGenerator {
            seed,
            state: Arc::new(Mutex::new(State {
                queue_cache_clear: false,
                origin_x: 0.0,
                origin_z: 0.0,
                last_cloud_ticks: 0,
                last_client_ticks: 0,
                last_tick_increment: 1.0,
                queued: None,
                running: None,
                completed: None,
                swapped: None,
            })),
            points: Mutex::new(PointsPair {
                read: Vec::new(),
                write: Vec::new(),
            }),
            sampler_cache: Mutex::new((sampler, point_cache)),
        }
    }

    fn floor_cloud_chunk(coord: f64, chunk_size: i32) -> i32 {
        mth_floor(coord / chunk_size as f64)
    }

    /// Upstream `public boolean canGenerate()`.
    pub fn can_generate(&self) -> bool {
        self.state.lock().unwrap().queued.is_some()
    }

    /// Upstream `public boolean canSwap()`.
    pub fn can_swap(&self) -> bool {
        let st = self.state.lock().unwrap();
        st.completed.is_some() && st.swapped.as_ref().map(|t| t.id()) != st.completed.as_ref().map(|t| t.id())
    }

    /// Upstream `public boolean canRender()`.
    pub fn can_render(&self) -> bool {
        self.state.lock().unwrap().swapped.is_some()
    }

    /// Upstream `public List<ChunkIndex> chunks()`.
    pub fn chunks(&self) -> Vec<ChunkIndex> {
        match &self.state.lock().unwrap().swapped {
            None => Vec::new(),
            Some(t) => t.chunks(),
        }
    }

    /// Upstream returns the live `readPoints` list; the port clones it.
    pub fn points(&self) -> Vec<Point> {
        self.points.lock().unwrap().read.clone()
    }

    pub fn origin_x(&self) -> f64 {
        self.state.lock().unwrap().origin_x
    }

    pub fn origin_z(&self) -> f64 {
        self.state.lock().unwrap().origin_z
    }

    pub fn render_origin_x(&self, camera_x: f64) -> f64 {
        let st = self.state.lock().unwrap();
        match &st.swapped {
            None => 0.0,
            Some(t) => {
                (t.chunk_x * t.options.chunk_size) as f64 - camera_x + st.origin_x
            }
        }
    }

    pub fn render_origin_z(&self, camera_z: f64) -> f64 {
        let st = self.state.lock().unwrap();
        match &st.swapped {
            None => 0.0,
            Some(t) => {
                (t.chunk_z * t.options.chunk_size) as f64 - camera_z + st.origin_z
            }
        }
    }

    /// Upstream `public Config config()` (null when nothing swapped).
    pub fn config(&self) -> Option<Config> {
        self.state
            .lock()
            .unwrap()
            .swapped
            .as_ref()
            .map(|t| t.options.clone())
    }

    /// Upstream `public boolean generating()`.
    pub fn generating(&self) -> bool {
        self.state.lock().unwrap().running.is_some()
    }

    /// Upstream `public boolean queueCacheClear` (a public mutable field).
    pub fn queue_cache_clear(&self) -> bool {
        self.state.lock().unwrap().queue_cache_clear
    }

    pub fn set_queue_cache_clear(&self, value: bool) {
        self.state.lock().unwrap().queue_cache_clear = value;
    }

    /// Upstream `close()` / `clear()`.
    pub fn close(&self) {
        self.clear();
    }

    pub fn clear(&self) {
        // Cancel in upstream's order, outside the state lock (the runner's
        // completion callback needs it). cancel() waits for the runner to
        // acknowledge, exactly like upstream's monitor wait.
        let (queued, swapped, completed, running) = {
            let mut st = self.state.lock().unwrap();
            (
                st.queued.take(),
                st.swapped.take(),
                st.completed.take(),
                st.running.take(),
            )
        };
        if let Some(t) = queued {
            t.cancel();
        }
        if let Some(t) = swapped {
            t.cancel();
        }
        if let Some(t) = completed {
            t.cancel();
        }
        if let Some(t) = running {
            t.cancel();
        }
        let mut pts = self.points.lock().unwrap();
        pts.read.clear();
        pts.write.clear();
    }

    /// Upstream `public void update(Vector3d camera, long cloudTicks, long
    /// clientTicks, float tickDelta, Config options, float cloudiness)`;
    /// upstream only reads `camera.x`/`camera.z`, passed separately here.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &self,
        camera_x: f64,
        camera_z: f64,
        cloud_ticks: i64,
        client_ticks: i64,
        tick_delta: f32,
        options: &Config,
        cloudiness: f32,
    ) {
        let log = log();
        let mut st = self.state.lock().unwrap();

        st.origin_x = random_path::path_x(
            cloud_ticks,
            tick_delta * st.last_tick_increment,
            options.travel_speed as f64,
        );
        st.origin_z = random_path::path_z(
            cloud_ticks,
            tick_delta * st.last_tick_increment,
            options.travel_speed as f64,
        );

        if client_ticks != st.last_client_ticks {
            st.last_tick_increment = (cloud_ticks - st.last_cloud_ticks) as f32;
            st.last_cloud_ticks = cloud_ticks;
            st.last_client_ticks = client_ticks;
        }

        let world_origin_x = camera_x - st.origin_x;
        let world_origin_z = camera_z - st.origin_z;

        let chunk_x = Self::floor_cloud_chunk(world_origin_x, options.chunk_size);
        let chunk_z = Self::floor_cloud_chunk(world_origin_z, options.chunk_size);

        let update_geometry;
        if st.queued.is_some() || st.running.is_some() || st.completed.is_some() {
            let prev_task = st
                .queued
                .clone()
                .or_else(|| st.running.clone())
                .or_else(|| st.completed.clone())
                .unwrap();
            let prev_chunk_x = prev_task.chunk_x();
            let prev_chunk_z = prev_task.chunk_z();
            let chunk_changed =
                (prev_chunk_x - chunk_x).abs() + (prev_chunk_z - chunk_z).abs() > 2;
            let options_changed = options != prev_task.options();
            let prev_cloudiness = prev_task.cloudiness();
            let cloudiness_changed = (cloudiness * 100.0f32).ceil() != (prev_cloudiness * 100.0f32).ceil();

            if options_changed || cloudiness_changed {
                log.debug(&format!(
                    "{} changed, updating geometry",
                    if options_changed { "Configuration" } else { "Cloudiness" }
                ));
                st.queue_cache_clear = true;
            }
            update_geometry = chunk_changed || options_changed || cloudiness_changed;
        } else {
            log.info("No tasks, updating geometry");
            update_geometry = true;
        }

        if update_geometry {
            // Upstream: new Task(chunkX, chunkZ, new Config(options), cloudiness, this)
            st.queued = Some(Task::new(chunk_x, chunk_z, options.clone(), cloudiness));
        }
    }

    /// Upstream `public void generate()`.
    pub fn generate(self: &Arc<Self>) {
        let log = log();
        let (queued, queue_cache_clear) = {
            let mut st = self.state.lock().unwrap();
            if st.queued.is_none() {
                log.warn("generate called with no queued task");
                return;
            }
            let queued = st.queued.take().unwrap();
            if let Some(running) = &st.running {
                running.cancel();
            }
            st.running = Some(queued.clone());
            let clear = st.queue_cache_clear;
            if clear {
                st.queue_cache_clear = false;
            }
            (queued, clear)
        };

        if queue_cache_clear {
            self.refresh(&queued.options);
        }

        if queued.ran() {
            log.warn(&format!("Queued generator task #{} already ran", queued.id()));
        }

        let gen = Arc::clone(self);
        let bound_task = Arc::clone(&queued);
        thread::spawn(move || {
            // Upstream: CompletableFuture.runAsync(runningTask::run) with the
            // throwable routed to the whenComplete error branch.
            let throwable = catch_unwind(AssertUnwindSafe(|| bound_task.run(&gen)));
            let mut st = gen.state.lock().unwrap();
            if throwable.is_err() {
                log.error(&format!("Generator task #{} ran with error", bound_task.id()));
            }

            if st.running.as_ref().map(|t| t.id()) != Some(bound_task.id()) {
                let running_id = st
                    .running
                    .as_ref()
                    .map(|t| t.id().to_string())
                    .unwrap_or_else(|| "null".to_string());
                if bound_task.completed() {
                    log.warn(&format!(
                        "Generator task #{} completed but task #{} was expected",
                        bound_task.id(),
                        running_id
                    ));
                } else if !bound_task.cancelled() && throwable.is_ok() {
                    log.warn(&format!(
                        "Generator task #{} ran without error, completion or cancellation",
                        bound_task.id()
                    ));
                }
            } else if bound_task.completed() {
                st.completed = st.running.clone();
                st.running = None;
            } else if !bound_task.cancelled() && throwable.is_ok() {
                log.warn(&format!(
                    "Generator task #{} ran without error, completion or cancellation",
                    bound_task.id()
                ));
            }
        });
    }

    /// Upstream `private void refresh()`; upstream rebuilds the sampler from
    /// the live config, the port uses the freshest task's options (see the
    /// module docs).
    fn refresh(&self, options: &Config) {
        let mut sc = self.sampler_cache.lock().unwrap();
        sc.1.clear();
        sc.0 = Sampler::new(self.seed, options);
    }

    /// Upstream `public void swap()`.
    pub fn swap(&self) {
        let log = log();
        let mut st = self.state.lock().unwrap();
        if st.completed.is_none() {
            log.warn("swap called with no completed task");
            return;
        }
        if st.swapped.as_ref().map(|t| t.id()) == st.completed.as_ref().map(|t| t.id()) {
            log.warn("swap called with swapped task");
            return;
        }
        st.swapped = st.completed.clone();
    }
}
