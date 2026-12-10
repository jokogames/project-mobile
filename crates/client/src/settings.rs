//! Persisted graphics settings. Rendering is deliberately minimal for now (flat
//! colors, no lighting or post-processing): stability on entry-level phones comes
//! before looks.

use crate::lang::t;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::view::Msaa;

use crate::game::camera::MainCamera;
use crate::storage::data_dir;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    /// OpenGL ES instead of Vulkan (Android; applied on restart).
    pub gl: bool,
}

impl Graphics {
    fn path() -> std::path::PathBuf {
        data_dir().join("graphics.txt")
    }

    pub fn load() -> Self {
        let text = std::fs::read_to_string(Self::path()).unwrap_or_default();
        Graphics { gl: text.lines().any(|l| l.trim() == "gl") }
    }

    pub fn save(&self) {
        let _ = std::fs::write(Self::path(), if self.gl { "gl\n" } else { "vulkan\n" });
    }

    pub fn backend_label(&self) -> &'static str {
        if self.gl { t("Engine: OpenGL ES", "Moteur : OpenGL ES") } else { t("Engine: Vulkan", "Moteur : Vulkan") }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, setup_camera);
    }
}

/// Simplest possible camera: no HDR, no MSAA, no tonemapping.
fn setup_camera(mut commands: Commands, cams: Query<Entity, Added<MainCamera>>) {
    for cam in &cams {
        commands.entity(cam).insert((Msaa::Off, Tonemapping::None, DebandDither::Disabled));
    }
}
