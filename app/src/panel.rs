//! The build and diagnostics panel along the bottom (plain ASCII only: Bevy's built-in font has
//! no middle dot or multiplication sign): which Foundry and Kiln this is, the
//! screen and fold state, and what this build can do. Touches on it never move the camera
//! (it's a Kiln `GameButton`, so the camera's gestures skip it).

use bevy::{prelude::*, text::FontSize, window::PrimaryWindow};
use kiln::prelude::*;

use crate::{EditorDocument, COMMIT, KILN_REV};

/// Foundry's accent (warm amber).
pub const AMBER: Color = Color::srgb(0.91, 0.63, 0.23);
/// Panel surface (dark charcoal).
pub const CHARCOAL: Color = Color::srgba(0.10, 0.10, 0.11, 0.90);
pub const TEXT: Color = Color::srgb(0.86, 0.86, 0.84);
pub const TEXT_DIM: Color = Color::srgb(0.60, 0.60, 0.58);

#[derive(Component)]
struct ScreenLine;

pub struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_panel).add_systems(Update, update_screen_line.in_set(KilnSet::Presentation));
    }
}

fn text(s: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

fn short(rev: Option<&str>) -> String {
    rev.map(|r| r.chars().take(7).collect()).unwrap_or_else(|| "local".into())
}

/// "Foundry 0.1.12" in CI builds, "Foundry (local build)" otherwise.
pub fn version_label(version: Option<&str>) -> String {
    match version {
        Some(v) => format!("Foundry {v}"),
        None => "Foundry (local build)".into(),
    }
}

fn spawn_panel(mut commands: Commands, version: Res<BuildVersion>, document: Res<EditorDocument>) {
    let build = format!(
        "{}  |  Kiln {}  |  commit {}  |  Bevy 0.20.1",
        version_label(version.0),
        short(KILN_REV),
        short(COMMIT)
    );
    let level = format!("Level: {}  |  {} objects", document.level.name, document.level.entities.len());
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(16),
                bottom: px(28),
                max_width: px(720),
                padding: UiRect::axes(px(14), px(10)),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(CHARCOAL),
            GameButton::default(),
            GlobalZIndex(50),
        ))
        .with_children(|p| {
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Baseline, ..default() })
                .with_children(|row| {
                    row.spawn(text("FOUNDRY", 20.0, AMBER));
                    row.spawn(text("Milestone 0: build pipeline test", 13.0, TEXT_DIM));
                });
            p.spawn(text(build, 13.0, TEXT));
            p.spawn(text(level, 13.0, TEXT));
            p.spawn((ScreenLine, text("Screen: ...", 13.0, TEXT)));
            p.spawn(text("View only: drag to pan, pinch to zoom, twist to turn. Editing arrives in M1.", 12.0, TEXT_DIM));
        });
}

/// Window size in dp and pixels, scale, and Kiln's fold reading, refreshed twice a second.
fn update_screen_line(
    time: Res<Time<Real>>,
    mut wait: Local<f32>,
    fold: Res<FoldState>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut line: Single<&mut Text, With<ScreenLine>>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.5;
    let posture = match fold.posture {
        Posture::Unfolded => "unfolded (inner screen)",
        Posture::CoverLandscape => "cover screen, landscape",
        Posture::CoverPortrait => "cover screen, portrait",
    };
    line.0 = format!(
        "Screen: {:.0}x{:.0} dp ({}x{} px)  |  scale {:.2}  |  {}",
        window.width(),
        window.height(),
        window.physical_width(),
        window.physical_height(),
        window.scale_factor(),
        posture
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_read_well() {
        assert_eq!(version_label(Some("0.1.7")), "Foundry 0.1.7");
        assert_eq!(version_label(None), "Foundry (local build)");
        assert_eq!(short(Some("bd7afc1296c57fa8")), "bd7afc1");
        assert_eq!(short(None), "local");
    }
}
