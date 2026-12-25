<h1 align="center">Velorra</h1>
<p align="center">Velorra adds themed controls, native text editing, dialogs and virtual lists to Rust desktop apps built with GPUI.</p>

## Try the gallery

Use a Rust toolchain that supports the 2024 edition. On Linux, check the [native build dependencies](.woodpecker/checks.yaml). Run the [component gallery](examples/gallery.rs) from the repository root.

```sh
cargo run --locked --example gallery
```

Open **Data & Lists** to scroll through 10,000 rows, or switch themes while editing a note in **Inputs & Select**.

## Add Velorra to an app

With `velorra` checked out beside your app, add these entries to the app’s `Cargo.toml`. GPUI’s macros rely on both aliases. Match the exact GPUI versions in [Velorra’s manifest](Cargo.toml).

```toml
[dependencies]
velorra = { path = "../velorra" }
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["runtime_shaders", "font-kit", "x11", "wayland"] }
```

Follow the [gallery’s startup code](examples/gallery.rs#L744) to open your first window.

1. Start with `gpui_platform::application().with_assets(velorra::KitAssets)` to load the bundled icons.
2. Pass `velorra::window_options("My App")` to `cx.open_window`. Wrap your view in `velorra::Root::new(view, window, cx)` to host dialogs, sheets and toasts.
3. Await the task returned by `cx.open_window`.

## Optional features

- **`image-cache`** enables [`ImageCache`](src/images.rs). Pass a Tokio runtime handle to `image_source` for lazy loading with `gpui::img`. If you claim requests manually, create the loader future immediately and call `release_evicted(cx)` after completions. See [resource limits](docs/runtime-maintenance-2026-12-10.md).
- **`debug-bridge`** lets [the debug tool](tools/velorra-debug.py) control a running app. **Keep it disabled in production.** Check a release binary with `python3 tools/velorra-debug.py verify-release --bin path/to/binary`.

## License

Velorra 0.3.0 is [GPL-3.0-only](LICENSE). See [COPYRIGHT](COPYRIGHT) and [third-party notices](THIRD_PARTY_NOTICES.md) for project origins, earlier grants and the [licenses](licenses/) for GPUI and the bundled Lucide and Feather icons.
