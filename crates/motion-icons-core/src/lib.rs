//! Zero-dependency, `no_std`-compatible core types and timeline evaluator
//! for `motion-icons-kit`.
//!
//! Every icon is exposed as an individual `const` and helper function in
//! [`icons`] so linkers and `wasm-opt` can dead-code-eliminate unused icons.

#![no_std]

pub mod icons;

/// How an icon animation is triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trigger {
    /// Plays when the user hovers or focuses the parent/icon.
    Hover,
    /// Plays once when the icon mounts or enters the DOM.
    Mount,
    /// Loops continuously (e.g., loaders and spinners).
    Loop,
    /// Driven explicitly by application state (`data-state="active"` or native `active: bool`).
    Controlled,
}

impl Trigger {
    /// Returns the canonical lowercase string used in HTML `data-trigger` attributes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Mount => "mount",
            Self::Loop => "loop",
            Self::Controlled => "controlled",
        }
    }
}

/// Easing curve for keyframe interpolation and CSS generation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Easing {
    /// Constant speed (`linear`).
    Linear,
    /// Slow start, fast end (`ease-in`).
    EaseIn,
    /// Fast start, smooth deceleration (`ease-out`).
    EaseOut,
    /// Smooth acceleration and deceleration (`ease-in-out`).
    EaseInOut,
    /// Custom cubic-bezier control points `(x1, y1, x2, y2)`.
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Returns the CSS timing-function string for this easing curve.
    #[must_use]
    pub const fn as_css(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::EaseIn => "cubic-bezier(0.42, 0.0, 1.0, 1.0)",
            Self::EaseOut => "cubic-bezier(0.0, 0.0, 0.2, 1.0)",
            Self::EaseInOut => "cubic-bezier(0.42, 0.0, 0.58, 1.0)",
            Self::CubicBezier(_, _, _, _) => "ease-out",
        }
    }

    /// Evaluates the easing curve at normalized progress `t` in `[0.0, 1.0]`.
    #[must_use]
    pub fn evaluate(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => cubic_bezier_y(0.42, 0.0, 1.0, 1.0, t),
            Self::EaseOut => cubic_bezier_y(0.0, 0.0, 0.2, 1.0, t),
            Self::EaseInOut => cubic_bezier_y(0.42, 0.0, 0.58, 1.0, t),
            Self::CubicBezier(x1, y1, x2, y2) => cubic_bezier_y(x1, y1, x2, y2, t),
        }
    }
}

/// Evaluates a 1D cubic Bezier curve `y(t)` by solving `x(u) = t` with bisection.
fn cubic_bezier_y(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    let mut u = t;

    for _ in 0..14 {
        let x = sample_bezier(x1, x2, u);
        if (x - t).abs() < 1e-4 {
            break;
        }
        if x < t {
            lo = u;
        } else {
            hi = u;
        }
        u = f32::midpoint(lo, hi);
    }

    sample_bezier(y1, y2, u)
}

#[inline]
fn sample_bezier(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

/// A static SVG geometric primitive inside an icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SvgElement {
    /// `<path d="..." />`
    Path {
        /// SVG path data string.
        d: &'static str,
    },
    /// `<circle cx="..." cy="..." r="..." />`
    Circle {
        /// Center X coordinate.
        cx: f32,
        /// Center Y coordinate.
        cy: f32,
        /// Radius.
        r: f32,
    },
    /// `<rect x="..." y="..." width="..." height="..." rx="..." />`
    Rect {
        /// Top-left X coordinate.
        x: f32,
        /// Top-left Y coordinate.
        y: f32,
        /// Width.
        width: f32,
        /// Height.
        height: f32,
        /// Corner radius.
        rx: f32,
    },
    /// `<line x1="..." y1="..." x2="..." y2="..." />`
    Line {
        /// Start X coordinate.
        x1: f32,
        /// Start Y coordinate.
        y1: f32,
        /// End X coordinate.
        x2: f32,
        /// End Y coordinate.
        y2: f32,
    },
}

/// A single keyframe in an element's animation timeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe {
    /// Normalized offset in `[0.0, 1.0]`.
    pub offset: f32,
    /// Horizontal translation in SVG viewBox units.
    pub translate_x: Option<f32>,
    /// Vertical translation in SVG viewBox units.
    pub translate_y: Option<f32>,
    /// Rotation in degrees around the icon's transform origin.
    pub rotate_deg: Option<f32>,
    /// Uniform scale factor (`1.0` = identity).
    pub scale: Option<f32>,
    /// Opacity in `[0.0, 1.0]`.
    pub opacity: Option<f32>,
    /// Normalized stroke draw length in `[0.0, 1.0]` (for `pathLength="1"`).
    pub path_length: Option<f32>,
}

impl Keyframe {
    /// Creates an empty keyframe at `offset`.
    #[must_use]
    pub const fn at(offset: f32) -> Self {
        Self {
            offset,
            translate_x: None,
            translate_y: None,
            rotate_deg: None,
            scale: None,
            opacity: None,
            path_length: None,
        }
    }
}

/// Motion keyframes bound to a specific [`SvgElement`] index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementMotion {
    /// Zero-based index into [`IconData::elements`].
    pub element_index: usize,
    /// Ordered keyframes (`offset` ascending from `0.0` to `1.0`).
    pub keyframes: &'static [Keyframe],
}

/// Declarative animation specification for an icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionSpec {
    /// Default activation trigger.
    pub trigger: Trigger,
    /// Default animation duration in milliseconds.
    pub duration_ms: u32,
    /// Default easing curve.
    pub easing: Easing,
    /// Transform origin in viewBox coordinates `[x, y]`.
    pub origin: [f32; 2],
    /// Per-element motion tracks.
    pub elements: &'static [ElementMotion],
}

/// Complete static definition of a motion icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconData {
    /// Kebab-case icon identifier (e.g. `"arrow-right"`).
    pub name: &'static str,
    /// SVG viewBox `[min_x, min_y, width, height]`.
    pub view_box: [f32; 4],
    /// Static SVG primitives.
    pub elements: &'static [SvgElement],
    /// Declarative motion specification.
    pub motion: MotionSpec,
}

/// Evaluated transform and paint state for a single SVG element at a point in time.
///
/// Used by native Rust GUI adapters (Iced, egui, Bevy, GPUI) to render frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvaluatedFrame {
    /// Horizontal translation in viewBox units.
    pub translate_x: f32,
    /// Vertical translation in viewBox units.
    pub translate_y: f32,
    /// Rotation in degrees around [`MotionSpec::origin`].
    pub rotate_deg: f32,
    /// Uniform scale factor.
    pub scale: f32,
    /// Opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Normalized visible stroke fraction in `[0.0, 1.0]`.
    pub path_length: f32,
}

impl Default for EvaluatedFrame {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotate_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
            path_length: 1.0,
        }
    }
}

/// 2D affine transformation matrix `[a, b, c, d, tx, ty]` mapping `(x, y)` to
/// `(a*x + c*y + tx, b*x + d*y + ty)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    /// Matrix entries `[a, b, c, d, tx, ty]`.
    pub matrix: [f32; 6],
}

impl Transform2D {
    /// Identity transform.
    pub const IDENTITY: Self = Self {
        matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };

    /// Applies this transform to a 2D point `(x, y)`.
    #[must_use]
    pub fn transform_point(self, x: f32, y: f32) -> [f32; 2] {
        let [m00, m10, m01, m11, tx, ty] = self.matrix;
        [m00 * x + m01 * y + tx, m10 * x + m11 * y + ty]
    }
}

impl EvaluatedFrame {
    /// Computes the 2D affine matrix for this frame around `origin` in viewBox coordinates.
    #[must_use]
    pub fn to_transform_2d(self, origin: [f32; 2]) -> Transform2D {
        let [ox, oy] = origin;
        let (sin_r, cos_r) = if self.rotate_deg.abs() <= f32::EPSILON {
            (0.0, 1.0)
        } else {
            sin_cos_f32(self.rotate_deg.to_radians())
        };
        let a = cos_r * self.scale;
        let b = sin_r * self.scale;
        let c = -sin_r * self.scale;
        let d = cos_r * self.scale;

        // Translate to origin, scale+rotate, translate back, then apply frame translation.
        let tx = ox + self.translate_x - (a * ox + c * oy);
        let ty = oy + self.translate_y - (b * ox + d * oy);

        Transform2D {
            matrix: [a, b, c, d, tx, ty],
        }
    }
}

/// `no_std` sine and cosine via range reduction + 9th-order Taylor polynomial.
fn sin_cos_f32(rad: f32) -> (f32, f32) {
    use core::f32::consts::{FRAC_PI_2, PI, TAU};
    let mut x = rad % TAU;
    if x > PI {
        x -= TAU;
    } else if x < -PI {
        x += TAU;
    }
    (sin_reduced(x), sin_reduced(x + FRAC_PI_2))
}

fn sin_reduced(mut x: f32) -> f32 {
    use core::f32::consts::{FRAC_PI_2, PI};
    if x > FRAC_PI_2 {
        x = PI - x;
    } else if x < -FRAC_PI_2 {
        x = -PI - x;
    }
    let x2 = x * x;
    x * (1.0 - x2 * (1.0 / 6.0 - x2 * (1.0 / 120.0 - x2 * (1.0 / 5040.0 - x2 / 362_880.0))))
}

/// Evaluates an element's [`EvaluatedFrame`] at `elapsed_ms` for native renderers.
#[must_use]
pub fn evaluate_element_at(
    spec: &MotionSpec,
    element_index: usize,
    elapsed_ms: f32,
    reduced_motion: bool,
) -> EvaluatedFrame {
    if reduced_motion || spec.duration_ms == 0 {
        return EvaluatedFrame::default();
    }

    let Some(track) = spec.elements.iter().find(|e| e.element_index == element_index) else {
        return EvaluatedFrame::default();
    };

    if track.keyframes.is_empty() {
        return EvaluatedFrame::default();
    }

    #[allow(clippy::cast_precision_loss)]
    let duration = spec.duration_ms as f32;
    let raw_t = if spec.trigger == Trigger::Loop {
        (elapsed_ms % duration) / duration
    } else {
        (elapsed_ms / duration).clamp(0.0, 1.0)
    };
    let t = spec.easing.evaluate(raw_t);

    EvaluatedFrame {
        translate_x: sample_prop(track.keyframes, t, 0.0, |k| k.translate_x),
        translate_y: sample_prop(track.keyframes, t, 0.0, |k| k.translate_y),
        rotate_deg: sample_prop(track.keyframes, t, 0.0, |k| k.rotate_deg),
        scale: sample_prop(track.keyframes, t, 1.0, |k| k.scale),
        opacity: sample_prop(track.keyframes, t, 1.0, |k| k.opacity),
        path_length: sample_prop(track.keyframes, t, 1.0, |k| k.path_length),
    }
}

fn sample_prop(
    keyframes: &[Keyframe],
    t: f32,
    default: f32,
    extract: fn(&Keyframe) -> Option<f32>,
) -> f32 {
    let mut prev: Option<(f32, f32)> = None;
    let mut next: Option<(f32, f32)> = None;

    for kf in keyframes {
        if let Some(val) = extract(kf) {
            if kf.offset <= t {
                prev = Some((kf.offset, val));
            } else if next.is_none() {
                next = Some((kf.offset, val));
            }
        }
    }

    match (prev, next) {
        (Some((t0, v0)), Some((t1, v1))) => {
            let span = t1 - t0;
            if span <= f32::EPSILON {
                v1
            } else {
                v0 + (v1 - v0) * ((t - t0) / span)
            }
        }
        (Some((_, v0)), None) => v0,
        (None, Some((_, v1))) => v1,
        (None, None) => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_arrow_right_timeline() {
        let icon = icons::arrow_right();
        let early = evaluate_element_at(&icon.motion, 0, 60.0, false);
        assert!(early.translate_x > 1.0 && early.translate_x <= 3.0);

        let end = evaluate_element_at(&icon.motion, 0, 300.0, false);
        assert!((end.translate_x - 0.0).abs() < 1e-3);
    }

    #[test]
    fn reduced_motion_returns_identity() {
        let icon = icons::bell();
        let frame = evaluate_element_at(&icon.motion, 0, 112.5, true);
        assert_eq!(frame, EvaluatedFrame::default());
        assert_eq!(
            frame.to_transform_2d(icon.motion.origin),
            Transform2D::IDENTITY
        );
    }

    #[test]
    fn transform_2d_preserves_origin_on_rotation() {
        let frame = EvaluatedFrame {
            rotate_deg: 90.0,
            ..EvaluatedFrame::default()
        };
        let t = frame.to_transform_2d([12.0, 12.0]);
        let pivot = t.transform_point(12.0, 12.0);
        assert!((pivot[0] - 12.0).abs() < 1e-4);
        assert!((pivot[1] - 12.0).abs() < 1e-4);
    }
}
