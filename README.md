# Better Clouds (Horizon Rust port)

Exact 1:1 Rust translation of [Better Clouds](https://github.com/Qendolin/better-clouds)
(upstream Java, MPL-2.0), master @d6c33c0 (fix(b3d): make sure render pass is not closed),
by Qendolin. Carries the upstream MPL-2.0 license and credit.

Ported for the Horizon client by sparticle. Upstream credit: Qendolin.

The bundle inlines the ported module tree into one `runtime.rs` (compile-equivalent;
`generator/path.bin` is inlined as a byte literal in place of `include_bytes!`).

Known seams (engine-stage, none are Horizon API gaps): the renderdoc full port
(upstream `RenderDoc.java`/`RenderDocLoader.java`) is pending and rides the seam
surface; CategoryTab/PlaceholderTab config-GUI widgets ride the tab-handle seam;
the mixin carrier splice, ConfigManager serialized config load, EventHooks/ModLoader
backend resolution and `PresetLoader.ALL_PRESETS` resource population wire in at
engine stage.

## Packaging

The registry package is the source-only `.hmod`: `horizon-mod.toml`, `Cargo.toml`,
`src/lib.rs` and `src/runtime.rs`, deterministically zipped (fixed dates and
modes, deflate). `src/runtime.rs` is the packaged bundle: the ported module tree
inlined into one file, with the crate-internal `crate::` paths rewritten to the
harness splice path (`crate::game::better_clouds`, the `[[native.module]]` row
in `horizon-mod.toml`), so the imports resolve under the generator's nesting.
The `src/` module tree is the readable form the bundle was inlined from.

Pinned to Horizon f00125f61f794aaa3d4e950d301f353b35b6ee3d and horizon-mixins
e59da9094f0c2fdda6c627fe9eff22dec6a906f0.
