# motion-icons-kit

**33 motion-animated icons for Rust — zero runtime dependencies, linker tree-shakeable, and `#![no_std]`-ready.**

![motion-icons-kit landing page](docs/screenshots/landing.png)

`motion-icons-kit` pairs static SVG geometry with declarative motion timelines so the same 33 icons work across **SSR HTML backends** (Axum, Actix-web, Rocket, Askama, Tera, Maud, HTMX), **WASM & webview apps** (Leptos, Dioxus, Yew, Sycamore, Tauri), and **native Rust GUIs** (Iced, egui, Bevy, GPUI, Slint).

---

## Key Features

- **Tree-Shakeable by Default:** Every icon is a standalone `const` and `const fn` in `motion-icons-core`. Unused icons are dead-code eliminated by the Rust linker and `wasm-opt`.
- **Zero-JS CSS Engine:** `motion-icons-css` generates scoped `@keyframes` animating compositor-friendly properties (`transform`, `opacity`, `stroke-dashoffset`).
- **Deterministic Native Player:** `motion-icons-native` (`#![no_std]`) evaluates 2D affine matrices (`Transform2D`) around each icon's pivot for custom vector canvases.
- **Accessible Out of the Box:** Automatically emits `aria-hidden="true"` or `role="img"` + `aria-label`, and honors `prefers-reduced-motion: reduce`.
- **Single Facade or Modular Crates:** Install the unified `motion-icons` crate with feature flags, or depend directly on individual subcrates.

---

## Workspace & Crate Architecture

| Crate | Purpose | `no_std` |
| --- | --- | --- |
| [`motion-icons`](crates/motion-icons/Cargo.toml) | Unified facade crate with additive feature flags | Yes (`native` / core) |
| [`motion-icons-core`](crates/motion-icons-core/Cargo.toml) | Static `IconData`, `SvgElement`, `MotionSpec`, and `Transform2D` evaluator | Yes |
| [`motion-icons-css`](crates/motion-icons-css/Cargo.toml) | Scoped `@keyframes` generator and accessible inline `<svg>` renderer | No |
| [`motion-icons-html`](crates/motion-icons-html/Cargo.toml) | Fluent `Display`-based `MotionIcon` builder for SSR & HTML templates | No |
| [`motion-icons-web`](crates/motion-icons-web/Cargo.toml) | Reactive `WebIconProps` and `scoped_stylesheet` helpers for WASM/Tauri | No |
| [`motion-icons-native`](crates/motion-icons-native/Cargo.toml) | Stateful `NativeIconPlayer` and `VectorCanvas` trait for native GUIs | Yes |
| [`xtask`](xtask/Cargo.toml) | Zero-dep codegen CLI, static preview builder, and local dev server | — |

### Feature Flags (`motion-icons`)

| Feature | Default | Enables |
| --- | --- | --- |
| `html` | Yes | `motion-icons-html` + `motion-icons-css` |
| `css` | via `html`/`web` | `motion-icons-css` |
| `web` | No | `motion-icons-web` + `motion-icons-css` |
| `native` | No | `motion-icons-native` (`#![no_std]` compatible) |
| `registry` | No | `icons::ALL` slice and `icons::by_name(...)` lookup |
| `full` | No | All adapters + `registry` |

---

## Installation & Usage

Add `motion-icons` to your `Cargo.toml`:

```toml
# SSR / HTML backends (default)
motion-icons = "0.1"

# WASM / Tauri webviews
motion-icons = { version = "0.1", default-features = false, features = ["web"] }

# Native / #![no_std] GUIs
motion-icons = { version = "0.1", default-features = false, features = ["native"] }
```

### SSR & HTML (`Axum`, `Actix-web`, `Askama`, `Tera`, `Maud`, `HTMX`)

```rust
use motion_icons::{MotionIcon, Trigger};

let icon_svg = MotionIcon::arrow_right()
    .size(20)
    .stroke_width(1.75)
    .class("text-zinc-100")
    .trigger(Trigger::Hover)
    .to_string();
```

Include the generated stylesheet (`motion_icons::css::base_css()` + `icon_css(...)`, or `dist/motion-icons.css`) in your HTML `<head>`. Wrap parent buttons/cards with `.mi-trigger` to animate hover icons when hovering anywhere on the parent element.

### WASM & Tauri (`Leptos`, `Dioxus`, `Yew`, `Sycamore`)

```rust
use motion_icons::web::{WebIconProps, icons, scoped_stylesheet};

let css = scoped_stylesheet(&[icons::arrow_right(), icons::check()]);
let mut props = WebIconProps::new(icons::check());
props.active = true;
let inner = props.inner_svg();
```

### Native Rust GUIs (`Iced`, `egui`, `Bevy`, `GPUI`, `Slint`)

```rust
use motion_icons::{NativeIconPlayer, icons};

let mut player = NativeIconPlayer::new(icons::arrow_right());
player.set_hovered(true);

// In your frame loop:
let needs_repaint = player.advance(dt_secs);
// player.draw(&mut your_vector_canvas, 24.0);
```

---

## Icon Catalog (33 Icons)

![motion-icons-kit 33 icons gallery](docs/screenshots/gallery.png)

| Category | Icons (`Trigger` · Duration) |
| --- | --- |
| **Navigation & Arrows** | `arrow-left` (`hover` · 300ms), `arrow-right` (`hover` · 300ms), `arrow-up` (`hover` · 300ms), `chevron-down` (`hover` · 300ms), `external-link` (`hover` · 320ms) |
| **Actions & Editing** | `copy` (`hover` · 320ms), `download` (`hover` · 350ms), `plus` (`hover` · 350ms), `refresh-cw` (`hover` · 500ms), `search` (`hover` · 360ms), `trash` (`hover` · 350ms), `upload` (`hover` · 350ms), `x` (`hover` · 320ms) |
| **Status & Feedback** | `alert-triangle` (`hover` · 400ms), `bell` (`hover` · 450ms), `check` (`mount` · 350ms), `check-circle` (`mount` · 420ms), `info` (`hover` · 340ms), `loader` (`loop` · 900ms), `sparkles` (`loop` · 1800ms), `zap` (`hover` · 340ms) |
| **Controls & Toggles** | `eye` (`hover` · 360ms), `lock` (`controlled` · 300ms), `moon` (`hover` · 450ms), `settings` (`hover` · 500ms), `sun` (`loop` · 8000ms), `unlock` (`hover` · 320ms) |
| **Communication & Media** | `bookmark` (`controlled` · 340ms), `heart` (`hover` · 350ms), `mail` (`hover` · 340ms), `play` (`hover` · 320ms), `send` (`hover` · 360ms), `volume-2` (`hover` · 380ms) |

---

## Authoring Custom Icons & Codegen

Every icon lives in `icons/` as a pair of files:
- `icons/<name>.svg` — 24×24 stroke SVG using `<path>`, `<circle>`, `<rect>`, or `<line>` primitives.
- `icons/<name>.motion.json` — declarative timeline (`trigger`, `duration_ms`, `easing`, `origin`, and per-element `keyframes` for `translate_x`, `translate_y`, `rotate_deg`, `scale`, `opacity`, `path_length`).

Regenerate Rust constants, `MotionIcon` constructors, CSS, the landing page, and the gallery:

```sh
cargo xtask generate
```

Preview the interactive playground and gallery locally:

```sh
cargo xtask serve 4173
# Open http://127.0.0.1:4173 or http://127.0.0.1:4173/gallery.html
```

Customize brand CSS variables without editing generated HTML by modifying [`dist/theme.css`](dist/theme.css).

---

## Verification & Deployment

Run the full test suite, feature-matrix checks, and strict Clippy lints:

```sh
cargo test --workspace
cargo test -p motion-icons --features full
cargo check -p motion-icons --no-default-features --features native
cargo clippy --workspace --all-targets -- -D warnings
```

The generated `dist/` directory (`index.html`, `gallery.html`, `motion-icons.css`, `theme.css`) is completely self-contained and ready for static hosting on **GitHub Pages**, **Cloudflare Pages**, or **Netlify**.

## License

Dual-licensed under MIT or Apache-2.0.
