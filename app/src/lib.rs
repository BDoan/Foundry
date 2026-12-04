//! # Foundry (the app)
//!
//! The editor app: Kiln/Bevy draws, `foundry-core` holds the document. This crate only turns
//! the document into things on screen and touches into edits; it never stores level data in
//! Bevy entities (they're a view, rebuilt from the document).
//!
//! **Milestone 0 build.** What's here: the pinned Kiln engine with its overhead camera (drag to
//! pan, pinch to zoom, twist to rotate), the built-in test-yard level drawn from its document,
//! and a panel with the build, screen and fold information. Editing arrives in M1
//! (docs/ROADMAP.md); nothing on screen pretends to edit yet.
//!
//! Modules: `level_view` (document -> meshes), `panel` (build and diagnostics panel), `quiet`
//! (switches off Kiln's music, wind and button clicks: an editor makes no noise), `shadows` (the
//! sun's shadows reach as far as the camera sees, not just a strategy game's view).

mod level_view;
mod panel;
mod quiet;
mod shadows;

use bevy::prelude::*;
use foundry_core::Level;
use kiln::prelude::*;

/// The Kiln commit this build was made with (CI stamps `FOUNDRY_KILN_REV` from `KILN_REV`).
pub const KILN_REV: Option<&str> = option_env!("FOUNDRY_KILN_REV");
/// The Foundry commit (CI stamps `FOUNDRY_COMMIT`).
pub const COMMIT: Option<&str> = option_env!("FOUNDRY_COMMIT");

/// The level being edited: the one source of truth. Everything drawn comes from here.
#[derive(Resource)]
pub struct EditorDocument {
    pub level: Level,
}

pub struct FoundryPlugin;

impl Plugin for FoundryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BuildVersion(kiln::build_version!()))
            .insert_resource(EditorDocument { level: foundry_core::sample::test_yard() })
            .add_plugins((
                level_view::LevelViewPlugin,
                panel::PanelPlugin,
                quiet::QuietPlugin,
                shadows::EditorShadowsPlugin,
            ))
            .add_systems(Startup, capture_shots);
    }
}

/// CI screenshots (`KILN_CAPTURE=shots`): the yard from above, from the side, and from low down.
fn capture_shots(mut shots: ResMut<CaptureShots>) {
    shots.0.push(CaptureShot::gameplay("overview"));
    shots.0.push(CaptureShot::fixed("room", Vec3::new(9.0, 7.0, 12.0), Vec3::new(0.0, 1.0, -3.0)));
    // Zoomed right in, looking across the yard: the boxes, ball and room further off keep their
    // shadows (0.1.7 cut every shadow past a fixed multiple of the zoom distance: a line across the screen).
    shots.0.push(CaptureShot::fixed("low", Vec3::new(10.0, 1.5, 11.0), Vec3::new(7.5, 0.2, 8.0)));
}

#[bevy_main]
pub fn main() {
    let mut camera = RtsCamera::default();
    camera.focus = Vec2::new(0.0, -1.0);
    camera.distance = 30.0;
    camera.min_distance = 3.0;
    camera.max_distance = 150.0;
    camera.bounds = Rect::new(-250.0, -250.0, 250.0, 250.0);
    kiln::app("Foundry", Look::daylight()).add_plugins(RtsPlugin { camera }).add_plugins(FoundryPlugin).run();
}
