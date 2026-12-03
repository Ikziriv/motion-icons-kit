//! Ergonomic SSR & HTML builder adapter for `motion-icons-kit`.
//!
//! Works with **Axum**, **Actix-web**, **Rocket**, **Askama**, **Tera**,
//! **Maud**, and **HTMX** via `std::fmt::Display`.
//!
//! ```rust
//! use motion_icons_html::{MotionIcon, Trigger};
//!
//! let html = MotionIcon::arrow_right()
//!     .size(20)
//!     .class("text-emerald-500")
//!     .trigger(Trigger::Hover)
//!     .to_string();
//! assert!(html.contains(r#"data-mi-icon="arrow-right""#));
//! ```

use core::fmt;
pub use motion_icons_core::{IconData, Trigger, icons};
pub use motion_icons_css::{RenderOptions, base_css, icon_css};

/// Fluent HTML builder for rendering a motion icon in any SSR/HTML stack.
#[derive(Debug, Clone)]
pub struct MotionIcon<'a> {
    icon: &'static IconData,
    opts: RenderOptions<'a>,
}

impl<'a> MotionIcon<'a> {
    /// Creates a new [`MotionIcon`] builder from a static [`IconData`] reference.
    #[must_use]
    pub fn new(icon: &'static IconData) -> Self {
        Self {
            icon,
            opts: RenderOptions::default(),
        }
    }

    /// Sets the width and height in pixels (default: `24`).
    #[must_use]
    pub const fn size(mut self, size: u32) -> Self {
        self.opts.size = size;
        self
    }

    /// Sets the SVG `stroke-width` (default: `2.0`).
    #[must_use]
    pub const fn stroke_width(mut self, stroke_width: f32) -> Self {
        self.opts.stroke_width = stroke_width;
        self
    }

    /// Sets the stroke color (default: `"currentColor"`).
    #[must_use]
    pub const fn color(mut self, color: &'a str) -> Self {
        self.opts.color = color;
        self
    }

    /// Overrides the icon's default animation [`Trigger`].
    #[must_use]
    pub const fn trigger(mut self, trigger: Trigger) -> Self {
        self.opts.trigger = Some(trigger);
        self
    }

    /// Sets `data-mi-state="active"` when `true` (for [`Trigger::Controlled`]).
    #[must_use]
    pub const fn active(mut self, active: bool) -> Self {
        self.opts.active = active;
        self
    }

    /// Overrides the animation duration in milliseconds (`--mi-duration`).
    #[must_use]
    pub const fn duration_ms(mut self, duration_ms: u32) -> Self {
        self.opts.duration_ms = Some(duration_ms);
        self
    }

    /// Adds CSS classes (e.g. Tailwind utilities like `"size-5 text-sky-500"`).
    #[must_use]
    pub const fn class(mut self, class: &'a str) -> Self {
        self.opts.class = Some(class);
        self
    }

    /// Sets an accessible `aria-label` and `role="img"` (removes `aria-hidden`).
    #[must_use]
    pub const fn label(mut self, label: &'a str) -> Self {
        self.opts.label = Some(label);
        self
    }

    /// Renders the inline `<svg>` markup to a `String`.
    #[must_use]
    pub fn render(&self) -> String {
        motion_icons_css::render_svg(self.icon, &self.opts)
    }
}

mod constructors;

impl fmt::Display for MotionIcon<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_renders_expected_attributes() {
        let html = MotionIcon::heart()
            .size(32)
            .color("#e11d48")
            .trigger(Trigger::Controlled)
            .active(true)
            .duration_ms(500)
            .class("inline-block")
            .label("Favorite")
            .to_string();

        assert!(html.contains(r#"width="32" height="32""#));
        assert!(html.contains(r##"stroke="#e11d48""##));
        assert!(html.contains(r#"data-mi-trigger="controlled""#));
        assert!(html.contains(r#"data-mi-state="active""#));
        assert!(html.contains(r#"style="--mi-duration: 500ms;""#));
        assert!(html.contains(r#"class="mi-icon inline-block""#));
        assert!(html.contains(r#"role="img" aria-label="Favorite""#));
    }
}
