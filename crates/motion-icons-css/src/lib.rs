//! Zero-JS CSS keyframe generator and accessible inline SVG renderer.
//!
//! Designed to work identically in:
//! - Pure SSR backends (Axum, Actix-web, Rocket, Maud, Askama, Tera, HTMX)
//! - WASM web frameworks (Leptos, Dioxus, Yew, Sycamore)
//! - Tauri desktop webviews

use core::fmt::Write as _;
use motion_icons_core::{IconData, Keyframe, SvgElement, Trigger};

/// Options for rendering an icon to an inline `<svg>` element.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderOptions<'a> {
    /// Width and height in pixels (default: `24`).
    pub size: u32,
    /// SVG stroke width (default: `2.0`).
    pub stroke_width: f32,
    /// Stroke color (default: `"currentColor"`).
    pub color: &'a str,
    /// Optional trigger override; `None` uses the icon's default trigger.
    pub trigger: Option<Trigger>,
    /// Controlled active state (sets `data-mi-state="active"` when `true`).
    pub active: bool,
    /// Optional duration override in milliseconds (`--mi-duration`).
    pub duration_ms: Option<u32>,
    /// Optional CSS classes (e.g. Tailwind utilities like `"size-6 text-emerald-500"`).
    pub class: Option<&'a str>,
    /// Optional accessible label. When `None`, `aria-hidden="true"` is emitted.
    pub label: Option<&'a str>,
}

impl Default for RenderOptions<'_> {
    fn default() -> Self {
        Self {
            size: 24,
            stroke_width: 2.0,
            color: "currentColor",
            trigger: None,
            active: false,
            duration_ms: None,
            class: None,
            label: None,
        }
    }
}

/// Returns the base CSS rules shared by all motion icons, including
/// `prefers-reduced-motion: reduce` support.
#[must_use]
pub const fn base_css() -> &'static str {
    r"/* motion-icons-kit base stylesheet */
.mi-icon {
  display: inline-block;
  vertical-align: middle;
  flex-shrink: 0;
  overflow: visible;
}

.mi-icon [data-mi-el] {
  transform-box: view-box;
  will-change: transform, opacity;
}

@media (prefers-reduced-motion: reduce) {
  .mi-icon,
  .mi-icon [data-mi-el] {
    animation: none !important;
    transition: none !important;
    stroke-dashoffset: 0 !important;
  }
}
"
}

/// Generates scoped CSS `@keyframes` and trigger rules for a single [`IconData`].
#[must_use]
pub fn icon_css(icon: &IconData) -> String {
    let mut out = String::new();
    let name = icon.name;
    let [ox, oy] = icon.motion.origin;
    let default_dur = icon.motion.duration_ms;
    let default_ease = icon.motion.easing.as_css();

    for track in icon.motion.elements {
        let idx = track.element_index;
        let kf_name = format!("mi-{name}-{idx}");

        let _ = writeln!(out, "@keyframes {kf_name} {{");
        for kf in track.keyframes {
            let pct = (kf.offset * 100.0).round();
            let _ = writeln!(out, "  {pct}% {{");
            write_keyframe_props(&mut out, kf);
            let _ = writeln!(out, "  }}");
        }
        let _ = writeln!(out, "}}");

        let _ = writeln!(
            out,
            r#".mi-icon[data-mi-icon="{name}"] [data-mi-el="{idx}"] {{"#
        );
        let _ = writeln!(out, "  transform-origin: {ox}px {oy}px;");
        let has_path_len = track.keyframes.iter().any(|k| k.path_length.is_some());
        if has_path_len {
            let _ = writeln!(out, "  stroke-dasharray: 1;");
        }
        let _ = writeln!(out, "}}");

        // Trigger rules
        let _ = writeln!(
            out,
            r#".mi-icon[data-mi-icon="{name}"][data-mi-trigger="hover"]:hover [data-mi-el="{idx}"],
.mi-trigger:hover .mi-icon[data-mi-icon="{name}"][data-mi-trigger="hover"] [data-mi-el="{idx}"],
.mi-icon[data-mi-icon="{name}"][data-mi-trigger="mount"] [data-mi-el="{idx}"],
.mi-icon[data-mi-icon="{name}"][data-mi-trigger="controlled"][data-mi-state="active"] [data-mi-el="{idx}"] {{
  animation: {kf_name} var(--mi-duration, {default_dur}ms) var(--mi-ease, {default_ease}) both;
}}
.mi-icon[data-mi-icon="{name}"][data-mi-trigger="loop"] [data-mi-el="{idx}"] {{
  animation: {kf_name} var(--mi-duration, {default_dur}ms) var(--mi-ease, {default_ease}) infinite;
}}"#
        );
    }

    out
}

fn write_keyframe_props(out: &mut String, kf: &Keyframe) {
    let mut transforms = Vec::new();
    if let Some(tx) = kf.translate_x {
        transforms.push(format!("translateX({tx}px)"));
    }
    if let Some(ty) = kf.translate_y {
        transforms.push(format!("translateY({ty}px)"));
    }
    if let Some(deg) = kf.rotate_deg {
        transforms.push(format!("rotate({deg}deg)"));
    }
    if let Some(s) = kf.scale {
        transforms.push(format!("scale({s})"));
    }
    if !transforms.is_empty() {
        let _ = writeln!(out, "    transform: {};", transforms.join(" "));
    }
    if let Some(opacity) = kf.opacity {
        let _ = writeln!(out, "    opacity: {opacity};");
    }
    if let Some(len) = kf.path_length {
        let offset = (1.0 - len).clamp(0.0, 1.0);
        let _ = writeln!(out, "    stroke-dashoffset: {offset};");
    }
}

/// Renders an [`IconData`] as an accessible, CSS-animated inline `<svg>` string.
#[must_use]
pub fn render_svg(icon: &IconData, opts: &RenderOptions<'_>) -> String {
    let mut out = String::with_capacity(512);
    let [vx, vy, vw, vh] = icon.view_box;
    let trigger = opts.trigger.unwrap_or(icon.motion.trigger);
    let state = if opts.active { "active" } else { "idle" };

    let class_attr = match opts.class {
        Some(c) if !c.is_empty() => format!("mi-icon {c}"),
        _ => "mi-icon".to_string(),
    };

    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="{vx} {vy} {vw} {vh}" fill="none" stroke="{color}" stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round" class="{class}" data-mi-icon="{name}" data-mi-trigger="{trigger}" data-mi-state="{state}""#,
        size = opts.size,
        color = escape_attr(opts.color),
        sw = opts.stroke_width,
        class = escape_attr(&class_attr),
        name = icon.name,
        trigger = trigger.as_str(),
    );

    if let Some(dur) = opts.duration_ms {
        let _ = write!(out, r#" style="--mi-duration: {dur}ms;""#);
    }

    match opts.label {
        Some(label) => {
            let _ = write!(out, r#" role="img" aria-label="{}">"#, escape_attr(label));
        }
        None => {
            out.push_str(r#" aria-hidden="true">"#);
        }
    }

    for (idx, el) in icon.elements.iter().enumerate() {
        let has_path_len = icon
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

    out.push_str("</svg>");
    out
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use motion_icons_core::icons;

    #[test]
    fn renders_accessible_svg() {
        let svg = render_svg(icons::arrow_right(), &RenderOptions::default());
        assert!(svg.contains(r#"data-mi-icon="arrow-right""#));
        assert!(svg.contains(r#"aria-hidden="true""#));
        assert!(svg.contains(r#"data-mi-el="0""#));

        let labeled = render_svg(
            icons::check(),
            &RenderOptions {
                label: Some("Saved"),
                active: true,
                ..Default::default()
            },
        );
        assert!(labeled.contains(r#"role="img" aria-label="Saved""#));
        assert!(labeled.contains(r#"pathLength="1""#));
    }

    #[test]
    fn generates_css_with_reduced_motion() {
        assert!(base_css().contains("prefers-reduced-motion: reduce"));
        let css = icon_css(icons::bell());
        assert!(css.contains("@keyframes mi-bell-0"));
        assert!(css.contains("transform-origin: 12px 4px;"));
    }
}
