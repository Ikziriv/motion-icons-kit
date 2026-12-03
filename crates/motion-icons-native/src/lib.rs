//! Stateful animation player and [`VectorCanvas`] trait for native Rust GUIs
//! (**Iced**, **egui**, **GPUI**, **Bevy**, **Slint**, **Makepad**).
//!
//! Implement [`VectorCanvas`] for your toolkit's 2D painter/canvas (~25 lines)
//! and drive [`NativeIconPlayer::advance`] from your frame loop or subscription.

#![no_std]

pub use motion_icons_core::{
    EvaluatedFrame, IconData, SvgElement, Transform2D, Trigger, evaluate_element_at, icons,
};

/// Paint state passed to [`VectorCanvas`] draw calls for each SVG primitive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaintContext {
    /// 2D affine transform in viewBox coordinates, including rotation/scale around origin.
    pub transform: Transform2D,
    /// Uniform scale from viewBox units to target pixel size.
    pub view_scale: f32,
    /// Element opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Normalized stroke trim length in `[0.0, 1.0]`.
    pub path_length: f32,
}

/// Backend-agnostic 2D vector drawing surface for native Rust GUI toolkits.
pub trait VectorCanvas {
    /// Draws an SVG `<path d="..." />` primitive.
    fn draw_path(&mut self, d: &'static str, ctx: PaintContext);
    /// Draws an SVG `<circle />` primitive.
    fn draw_circle(&mut self, cx: f32, cy: f32, r: f32, ctx: PaintContext);
    /// Draws an SVG `<rect />` primitive.
    fn draw_rect(&mut self, x: f32, y: f32, width: f32, height: f32, rx: f32, ctx: PaintContext);
    /// Draws an SVG `<line />` primitive.
    fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, ctx: PaintContext);
}

/// Stateful timeline player for a single [`IconData`] in a native GUI widget.
#[derive(Debug, Clone)]
pub struct NativeIconPlayer {
    icon: &'static IconData,
    trigger: Trigger,
    elapsed_ms: f32,
    playing: bool,
    hovered: bool,
    reduced_motion: bool,
}

impl NativeIconPlayer {
    /// Creates a new player using the icon's default [`Trigger`].
    ///
    /// `Mount` and `Loop` icons start playing immediately.
    #[must_use]
    pub const fn new(icon: &'static IconData) -> Self {
        let trigger = icon.motion.trigger;
        let playing = matches!(trigger, Trigger::Mount | Trigger::Loop);
        Self {
            icon,
            trigger,
            elapsed_ms: 0.0,
            playing,
            hovered: false,
            reduced_motion: false,
        }
    }

    /// Overrides the activation [`Trigger`].
    #[must_use]
    pub const fn with_trigger(mut self, trigger: Trigger) -> Self {
        self.trigger = trigger;
        self.playing = matches!(trigger, Trigger::Mount | Trigger::Loop);
        self
    }

    /// Enables or disables reduced motion (snaps all elements to identity).
    pub const fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }

    /// Notifies the player of pointer hover state (for [`Trigger::Hover`]).
    pub fn set_hovered(&mut self, hovered: bool) {
        if self.trigger != Trigger::Hover {
            self.hovered = hovered;
            return;
        }
        if hovered && !self.hovered {
            self.elapsed_ms = 0.0;
            self.playing = true;
        }
        self.hovered = hovered;
    }

    /// Sets controlled active state (for [`Trigger::Controlled`]).
    pub fn set_active(&mut self, active: bool) {
        if self.trigger == Trigger::Controlled {
            if active && !self.playing {
                self.elapsed_ms = 0.0;
            }
            self.playing = active;
        }
    }

    /// Restarts the animation from `t = 0`.
    pub const fn replay(&mut self) {
        self.elapsed_ms = 0.0;
        self.playing = true;
    }

    /// Advances the animation by `dt_secs`.
    ///
    /// Returns `true` if the animation is still active and the host UI should
    /// schedule another repaint.
    pub fn advance(&mut self, dt_secs: f32) -> bool {
        if self.reduced_motion || !self.playing {
            return false;
        }

        self.elapsed_ms += dt_secs.max(0.0) * 1000.0;
        #[allow(clippy::cast_precision_loss)]
        let duration = self.icon.motion.duration_ms as f32;

        if self.trigger == Trigger::Loop {
            if duration > 0.0 {
                self.elapsed_ms %= duration;
            }
            return true;
        }

        if self.elapsed_ms >= duration {
            self.elapsed_ms = duration;
            self.playing = false;
            return false;
        }

        true
    }

    /// Returns `true` while the animation is actively advancing.
    #[must_use]
    pub const fn is_playing(&self) -> bool {
        self.playing && !self.reduced_motion
    }

    /// Evaluates a single element's [`EvaluatedFrame`] at the current timestamp.
    #[must_use]
    pub fn frame_for(&self, element_index: usize) -> EvaluatedFrame {
        evaluate_element_at(
            &self.icon.motion,
            element_index,
            self.elapsed_ms,
            self.reduced_motion,
        )
    }

    /// Draws all elements of the icon onto a [`VectorCanvas`] scaled to `size_px`.
    pub fn draw<C: VectorCanvas>(&self, canvas: &mut C, size_px: f32) {
        let [_, _, vw, vh] = self.icon.view_box;
        let max_dim = vw.max(vh).max(1.0);
        let view_scale = size_px / max_dim;

        for (idx, el) in self.icon.elements.iter().enumerate() {
            let frame = self.frame_for(idx);
            let ctx = PaintContext {
                transform: frame.to_transform_2d(self.icon.motion.origin),
                view_scale,
                opacity: frame.opacity,
                path_length: frame.path_length,
            };
            match *el {
                SvgElement::Path { d } => canvas.draw_path(d, ctx),
                SvgElement::Circle { cx, cy, r } => canvas.draw_circle(cx, cy, r, ctx),
                SvgElement::Rect {
                    x,
                    y,
                    width,
                    height,
                    rx,
                } => canvas.draw_rect(x, y, width, height, rx, ctx),
                SvgElement::Line { x1, y1, x2, y2 } => canvas.draw_line(x1, y1, x2, y2, ctx),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct RecordingCanvas {
        paths: usize,
        last_tx: f32,
    }

    impl VectorCanvas for RecordingCanvas {
        fn draw_path(&mut self, _d: &'static str, ctx: PaintContext) {
            self.paths += 1;
            self.last_tx = ctx.transform.matrix[4];
        }
        fn draw_circle(&mut self, _cx: f32, _cy: f32, _r: f32, _ctx: PaintContext) {}
        fn draw_rect(
            &mut self,
            _x: f32,
            _y: f32,
            _w: f32,
            _h: f32,
            _rx: f32,
            _ctx: PaintContext,
        ) {
        }
        fn draw_line(&mut self, _x1: f32, _y1: f32, _x2: f32, _y2: f32, _ctx: PaintContext) {}
    }

    #[test]
    fn hover_player_advances_and_stops() {
        let mut player = NativeIconPlayer::new(icons::arrow_right());
        assert!(!player.is_playing());

        player.set_hovered(true);
        assert!(player.is_playing());
        assert!(player.advance(0.06));

        let mut canvas = RecordingCanvas {
            paths: 0,
            last_tx: 0.0,
        };
        player.draw(&mut canvas, 48.0);
        assert_eq!(canvas.paths, 2);
        assert!(canvas.last_tx > 1.0);

        // Advance past 300ms duration -> stops cleanly
        assert!(!player.advance(0.30));
        assert!(!player.is_playing());
    }

    #[test]
    fn loop_player_continues_indefinitely() {
        let mut player = NativeIconPlayer::new(icons::loader());
        assert!(player.is_playing());
        assert!(player.advance(1.5));
        assert!(player.is_playing());
    }
}
