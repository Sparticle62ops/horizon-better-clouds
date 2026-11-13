//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.
//! Exact 1:1 translation of upstream renderdoc/CaptureManager.java.
//!

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use super::renderdoc;
use crate::better_clouds_static;
use crate::util::log_seam;

/// Upstream `LAUNCH_CONFIG_PATH`:
/// `BetterCloudsStatic.getDataDirectory().resolve("capture.conf")`.
pub fn launch_config_path() -> PathBuf {
    better_clouds_static::data_directory().join("capture.conf")
}

type Callback = Box<dyn FnOnce() + Send>;

fn callbacks() -> &'static Mutex<Vec<(u64, Callback)>> {
    static CELL: Mutex<Vec<(u64, Callback)>> = Mutex::new(Vec::new());
    &CELL
}

/// Upstream `frameIndex`.
static FRAME_INDEX: AtomicU64 = AtomicU64::new(0);

/// Upstream `capture(Consumer<RenderDoc.Capture> callback)`.
pub fn capture(callback: Box<dyn FnOnce(Option<renderdoc::Capture>) + Send>) {
    let capture_index = renderdoc::get_num_captures();
    renderdoc::trigger_capture();
    let frame = FRAME_INDEX.load(Ordering::SeqCst);
    callbacks().lock().unwrap().push((
        frame + 2,
        Box::new(move || callback(renderdoc::get_capture(capture_index))),
    ));
}

/// Upstream `writeLaunchConfig(LaunchConfig config)`, writing the three
/// properties through a java.util.Properties-style store.
pub fn write_launch_config(config: &LaunchConfig) -> std::io::Result<()> {
    let path = launch_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut file = std::fs::File::create(&path)?;
    // java.util.Properties.store writes the comment line and a date comment
    // line; the date line is omitted here (readers ignore comment lines).
    writeln!(file, "#RenderDoc Launch Configuration")?;
    writeln!(file, "load={}", config.load)?;
    writeln!(file, "once={}", config.once)?;
    writeln!(file, "expires={}", config.expires)?;
    Ok(())
}

/// Upstream `readLaunchConfig()`.
pub fn read_launch_config() -> LaunchConfig {
    let path = launch_config_path();
    if !path.exists() {
        return LaunchConfig::new(false, false, 0);
    }

    let parse = || -> Result<LaunchConfig, std::io::Error> {
        let file = std::fs::File::open(&path)?;
        let reader = BufReader::new(file);
        let mut load = String::from("false");
        let mut once = String::from("false");
        let mut expires = String::from("0");
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') || trimmed.starts_with('!') || trimmed.is_empty() {
                continue;
            }
            // java.util.Properties accepts key=value, key:value and bare
            // whitespace separators; upstream only ever writes '='.
            if let Some(eq) = trimmed.find('=') {
                let key = trimmed[..eq].trim().to_string();
                let value = trimmed[eq + 1..].trim().to_string();
                match key.as_str() {
                    "load" => load = value,
                    "once" => once = value,
                    "expires" => expires = value,
                    _ => {}
                }
            }
        }
        Ok(LaunchConfig::new(
            parse_boolean(&load),
            parse_boolean(&once),
            expires.parse::<i64>().unwrap_or(0),
        ))
    };
    match parse() {
        Ok(config) => config,
        Err(e) => {
            log_seam::named("betterclouds")
                .error(&format!("Failed to read RenderDoc launch configuration: {}", e));
            LaunchConfig::new(false, false, 0)
        }
    }
}

/// `Boolean.parseBoolean`: true only on a case-insensitive "true".
fn parse_boolean(s: &str) -> bool {
    s.eq_ignore_ascii_case("true")
}

/// Upstream `deleteLaunchConfig()`.
pub fn delete_launch_config() {
    let _ = std::fs::remove_file(launch_config_path());
}

/// Upstream `onSwapBuffers()`.
pub fn on_swap_buffers() {
    let idx = FRAME_INDEX.fetch_add(1, Ordering::SeqCst);
    let mut callbacks = callbacks().lock().unwrap();
    if callbacks.is_empty() {
        return;
    }
    // Upstream iterates with Iterator.remove(); drain the due entries in order.
    let mut i = 0;
    while i < callbacks.len() {
        if idx >= callbacks[i].0 {
            let (_, callback) = callbacks.remove(i);
            callback();
        } else {
            i += 1;
        }
    }
}

/// Upstream `record LaunchConfig(boolean load, boolean once, long expires)`.
pub struct LaunchConfig {
    pub load: bool,
    pub once: bool,
    pub expires: i64,
}

impl LaunchConfig {
    pub fn new(load: bool, once: bool, expires: i64) -> Self {
        LaunchConfig { load, once, expires }
    }

    /// Upstream `isExpired()`: `System.currentTimeMillis() >= expires`.
    pub fn is_expired(&self) -> bool {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        now_ms >= self.expires
    }
}
