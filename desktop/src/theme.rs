//! Design tokens from desktop/DESIGN.md. Light theme only.

use gpui::{hsla, point, px, rgb, rgba, BoxShadow, Hsla, Pixels, Rgba};

pub const FONT_UI: &str = "Inter";
pub const FONT_DISPLAY: &str = "Fraunces";

pub fn flame() -> Rgba {
    rgb(0xfa5d00)
}
pub fn flame_hover() -> Rgba {
    rgb(0xe15400)
}
pub fn marigold() -> Rgba {
    rgb(0xfee3b5)
}
pub fn parchment() -> Rgba {
    rgb(0xe3d6c5)
}
pub fn ink() -> Rgba {
    rgb(0x1d1e1c)
}
pub fn paper() -> Rgba {
    rgb(0xffffff)
}
pub fn cream() -> Rgba {
    rgb(0xfff8f1)
}
pub fn mist() -> Rgba {
    rgb(0xd9d9d9)
}
pub fn stone() -> Rgba {
    rgb(0x615f5c)
}
pub fn driftwood() -> Rgba {
    rgb(0x8e8b87)
}
pub fn bone() -> Rgba {
    rgb(0xc0bbb6)
}
pub fn smoke() -> Rgba {
    rgb(0xa5a19c)
}
pub fn flame_wash() -> Rgba {
    rgba(0xfa5d0014)
}

/// Heatmap ramp, level 0..4, from docs/architecture.md.
pub fn heat(level: u8) -> Rgba {
    rgb(match level {
        0 => 0xf3ebe2,
        1 => 0xfee3b5,
        2 => 0xfdb877,
        3 => 0xfb8a3c,
        _ => 0xfa5d00,
    })
}

pub const RADIUS_BUTTON: Pixels = px(16.);
pub const RADIUS_CARD: Pixels = px(20.);
pub const RADIUS_PILL: Pixels = px(999.);

pub const TEXT_CAPTION: Pixels = px(13.);
pub const TEXT_BODY: Pixels = px(15.);
pub const TEXT_SUBHEADING: Pixels = px(18.);
pub const TEXT_HEADING: Pixels = px(24.);
pub const TEXT_HEADING_LG: Pixels = px(28.);
pub const TEXT_DISPLAY: Pixels = px(48.);
pub const TEXT_COUNTDOWN: Pixels = px(112.);
pub const TEXT_COUNTDOWN_MINI: Pixels = px(40.);

pub const SIDEBAR_WIDTH: Pixels = px(216.);
pub const MAIN_WINDOW: (f32, f32) = (1120., 780.);
pub const MAIN_WINDOW_MIN: (f32, f32) = (980., 640.);
pub const MINI_WINDOW: (f32, f32) = (248., 124.);

/// `rgba(0,0,0,0.2) 0 1px 4px`: buttons.
pub fn shadow_sm() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(0., 0., 0., 0.2),
        offset: point(px(0.), px(1.)),
        blur_radius: px(4.),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// `rgba(250,166,0,0.25) 6px 4px 24px`: warm card glow.
pub fn shadow_card() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: Hsla::from(rgba(0xfaa60040)),
        offset: point(px(6.), px(4.)),
        blur_radius: px(24.),
        spread_radius: px(0.),
        inset: false,
    }]
}
