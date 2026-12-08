//! Look: neon, pastel colors, dark background.

use bevy::prelude::*;

pub const BACKGROUND: Color = Color::srgb(0.035, 0.03, 0.075);
pub const GROUND: Color = Color::srgb(0.055, 0.05, 0.11);
pub const TEXT: Color = Color::srgb(0.93, 0.92, 1.0);
pub const TEXT_DIM: Color = Color::srgb(0.62, 0.6, 0.78);
/// Pink-violet hue.
pub const ACCENT: f32 = 300.0;
/// Mint-cyan hue.
pub const ACCENT2: f32 = 185.0;

/// Pastel surface color.
pub fn pastel(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.85, 0.78)
}

/// Stronger pastel color (UI, borders).
pub fn vivid(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.9, 0.7)
}

/// Glow color, scaled by `strength`.
pub fn glow(hue: f32, strength: f32) -> LinearRgba {
    let c: LinearRgba = Color::hsl(hue.rem_euclid(360.0), 0.95, 0.72).into();
    // No HDR: values above 1 would clip to white.
    let strength = strength.min(1.0);
    LinearRgba::rgb(c.red * strength, c.green * strength, c.blue * strength)
}

/// Unlit neon material.
pub fn neon_material(hue: f32, strength: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::LinearRgba(glow(hue, strength)),
        unlit: true,
        fog_enabled: false,
        ..default()
    }
}

/// Body material: dark tinted, unlit.
pub fn body_material(hue: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::hsl(hue.rem_euclid(360.0), 0.4, 0.3),
        unlit: true,
        fog_enabled: false,
        ..default()
    }
}

pub fn transparent_neon(hue: f32, _strength: f32, _alpha: f32) -> StandardMaterial {
    // Transparency disabled for now (minimal rendering).
    StandardMaterial {
        base_color: Color::hsl(hue.rem_euclid(360.0), 0.5, 0.45),
        unlit: true,
        fog_enabled: false,
        ..default()
    }
}
