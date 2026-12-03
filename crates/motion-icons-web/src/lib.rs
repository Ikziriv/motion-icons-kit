//! Reactive prop, attribute, and style helpers for WASM & Tauri web frameworks
//! (**Leptos**, **Dioxus**, **Yew**, **Sycamore**).
//!
//! Instead of re-building an entire `<svg>` string on every reactive signal
//! change, reactive frameworks can render the static inner primitives once and
//! bind only `data-mi-state` / `style` / `class` reactively.

use core::fmt::Write as _;
pub use motion_icons_core::{IconData, SvgElement, Trigger, icons};
pub use motion_icons_css::{RenderOptions, base_css, icon_css};

/// Reactive props shared across Leptos, Dioxus, Yew, and Sycamore components.
#[derive(Debug, Clone, PartialEq)]
pub struct WebIconProps {
    /// Icon definition.
    pub icon: &'static IconData,
    /// Width and height in pixels (default: `24`).
    pub size: u32,
    /// SVG `stroke-width` (default: `2.0`).
    pub stroke_width: f32,
    /// Stroke color (default: `"currentColor"`).
    pub color: String,
    /// Optional trigger override.
    pub trigger: Option<Trigger>,
    /// Reactive active state (`data-mi-state="active"` when `true`).
    pub active: bool,
    /// Optional duration override in milliseconds.
    pub duration_ms: Option<u32>,
    /// Optional CSS classes (e.g. Tailwind utilities).
    pub class: Option<String>,
    /// Optional accessible label (`role="img"` + `aria-label`).
    pub label: Option<String>,
}

impl WebIconProps {
    /// Creates default props for `icon`.
    #[must_use]
    pub fn new(icon: &'static IconData) -> Self {
        Self {
            icon,
            size: 24,
            stroke_width: 2.0,
            color: "currentColor".to_string(),
            trigger: None,
            active: false,
            duration_ms: None,
            class: None,
            label: None,
        }
    }

    /// Returns the resolved `viewBox` attribute string (e.g. `"0 0 24 24"`).
    #[must_use]
    pub fn view_box_attr(&self) -> String {
        let [x, y, w, h] = self.icon.view_box;
        format!("{x} {y} {w} {h}")
    }

    /// Returns the resolved `class` attribute (`"mi-icon ..."`).
    #[must_use]
    pub fn class_attr(&self) -> String {
        match &self.class {
            Some(c) if !c.is_empty() => format!("mi-icon {c}"),
            _ => "mi-icon".to_string(),
        }
    }

    /// Returns the resolved `data-mi-trigger` value.
    #[must_use]
    pub fn trigger_attr(&self) -> &'static str {
        self.trigger.unwrap_or(self.icon.motion.trigger).as_str()
    }

    /// Returns the resolved `data-mi-state` value (`"active"` or `"idle"`).
    #[must_use]
    pub const fn state_attr(&self) -> &'static str {
        if self.active { "active" } else { "idle" }
    }

    /// Returns an optional inline `style` attribute (`--mi-duration: ...ms;`).
    #[must_use]
    pub fn style_attr(&self) -> Option<String> {
        self.duration_ms.map(|ms| format!("--mi-duration: {ms}ms;"))
    }

    /// Renders only the inner SVG primitives (`<path>`, `<circle>`, etc.)
    /// for frameworks that mount `<svg>` natively (Leptos `view!`, Dioxus `rsx!`, Yew `html!`).
    #[must_use]
    pub fn inner_svg(&self) -> String {
        let mut out = String::with_capacity(256);
        for (idx, el) in self.icon.elements.iter().enumerate() {
            let has_path_len = self
                .icon
                .motion
                .elements
                .iter()
                .find(|t| t.element_index == idx)
                .is_some_and(|t| t.keyframes.iter().any(|k| k.path_length.is_some()));

            match el {
                SvgElement::Path { d } => {
                    if has_path_len {
                        let _ = write!(out, r#"<path data-mi-el="{idx}" pathLength="1" d="{d}" />"#);
                    } else {
                        let _ = write!(out, r#"<path data-mi-el="{idx}" d="{d}" />"#);
                    }
                }
                SvgElement::Circle { cx, cy, r } => {
                    let _ = write!(
                        out,
                        r#"<circle data-mi-el="{idx}" cx="{cx}" cy="{cy}" r="{r}" />"#
                    );
                }
                SvgElement::Rect {
                    x,
                    y,
                    width,
                    height,
                    rx,
                } => {
                    let _ = write!(
                        out,
                        r#"<rect data-mi-el="{idx}" x="{x}" y="{y}" width="{width}" height="{height}" rx="{rx}" />"#
                    );
                }
                SvgElement::Line { x1, y1, x2, y2 } => {
                    let _ = write!(
                        out,
                        r#"<line data-mi-el="{idx}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" />"#
                    );
                }
            }
        }
        out
    }

    /// Renders the full `<svg>...</svg>` element.
    #[must_use]
    pub fn render_svg(&self) -> String {
        motion_icons_css::render_svg(
            self.icon,
            &RenderOptions {
                size: self.size,
                stroke_width: self.stroke_width,
                color: &self.color,
                trigger: self.trigger,
                active: self.active,
                duration_ms: self.duration_ms,
                class: self.class.as_deref(),
                label: self.label.as_deref(),
            },
        )
    }
}

/// Builds a scoped `<style>` bundle containing [`base_css`] plus the CSS for
/// only the icons your app actually uses (ideal for WASM/Tauri `<head>` injection).
#[must_use]
pub fn scoped_stylesheet(used_icons: &[&IconData]) -> String {
    let mut out = String::from(base_css());
    out.push('\n');
    for icon in used_icons {
        out.push_str(&icon_css(icon));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn props_compute_reactive_attributes() {
        let mut props = WebIconProps::new(icons::check());
        props.active = true;
        props.class = Some("size-5 text-emerald-500".to_string());
        props.duration_ms = Some(400);

        assert_eq!(props.state_attr(), "active");
        assert_eq!(props.trigger_attr(), "mount");
        assert_eq!(props.class_attr(), "mi-icon size-5 text-emerald-500");
        assert_eq!(props.style_attr().as_deref(), Some("--mi-duration: 400ms;"));
        assert!(props.inner_svg().contains(r#"pathLength="1""#));
    }

    #[test]
    fn scoped_stylesheet_includes_only_requested_icons() {
        let css = scoped_stylesheet(&[icons::heart()]);
        assert!(css.contains("@keyframes mi-heart-0"));
        assert!(!css.contains("@keyframes mi-bell-0"));
    }
}
