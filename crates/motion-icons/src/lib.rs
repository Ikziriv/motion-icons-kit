//! Unified facade crate for `motion-icons-kit`.
//!
//! Add `motion-icons` to your `Cargo.toml` and enable only the target adapter
//! features you need:
//!
//! - `html` *(default)* — SSR & HTML builder (`MotionIcon`) for Axum, Actix-web, Rocket, Askama, Tera, Maud, HTMX
//! - `css` — Zero-JS scoped `@keyframes` CSS generator & SVG renderer
//! - `web` — Reactive props & scoped stylesheet helpers for Leptos, Dioxus, Yew, Sycamore, Tauri
//! - `native` — `#![no_std]` stateful `NativeIconPlayer` & `VectorCanvas` trait for Iced, egui, Bevy, GPUI, Slint
//! - `registry` — Enables `icons::ALL` and `icons::by_name(...)` dynamic lookup
//! - `full` — Enables all adapters and the icon registry

#![no_std]

pub use motion_icons_core as core;
pub use motion_icons_core::{
    icons, Easing, ElementMotion, IconData, Keyframe, MotionSpec, SvgElement, Transform2D, Trigger,
};

#[cfg(feature = "css")]
pub use motion_icons_css as css;

#[cfg(feature = "html")]
pub use motion_icons_html::{self as html, MotionIcon};

#[cfg(feature = "web")]
pub use motion_icons_web::{self as web, WebIconProps};

#[cfg(feature = "native")]
pub use motion_icons_native::{self as native, NativeIconPlayer, VectorCanvas};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_reexports_work() {
        let icon = icons::arrow_right();
        assert_eq!(icon.name, "arrow-right");
        assert_eq!(icon.motion.trigger, Trigger::Hover);
    }

    #[cfg(feature = "html")]
    #[test]
    fn html_reexport_works() {
        extern crate alloc;
        use alloc::string::ToString;
        let svg = MotionIcon::check().size(20).to_string();
        assert!(svg.contains(r#"data-mi-icon="check""#));
    }

    #[cfg(feature = "full")]
    #[test]
    fn all_33_icons_are_valid_across_adapters() {
        extern crate alloc;
        use alloc::string::ToString;

        assert_eq!(icons::ALL.len(), 33);

        for icon in icons::ALL {
            assert!(!icon.elements.is_empty(), "{} has no SVG elements", icon.name);
            assert!(icon.motion.duration_ms > 0, "{} has zero duration", icon.name);
            assert_eq!(icons::by_name(icon.name).map(|i| i.name), Some(icon.name));

            for track in icon.motion.elements {
                assert!(
                    track.element_index < icon.elements.len(),
                    "{}: element_index {} out of bounds (len {})",
                    icon.name,
                    track.element_index,
                    icon.elements.len()
                );
                assert!(!track.keyframes.is_empty(), "{} has empty keyframes", icon.name);
            }

            let generated_css = css::icon_css(icon);
            assert!(generated_css.contains("@keyframes mi-"), "{} missing keyframes", icon.name);

            let svg = MotionIcon::new(icon).size(24).to_string();
            assert!(svg.contains("<svg "), "{} invalid svg", icon.name);

            let mut player = NativeIconPlayer::new(icon);
            player.set_hovered(true);
            player.set_active(true);
            let _ = player.advance(0.016);
        }
    }
}
