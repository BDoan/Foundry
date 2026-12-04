//! Sun shadows that reach as far as the editor camera sees.
//!
//! Kiln's overhead camera (`kiln::rts`) sizes the sun's shadow cascades for a strategy game: they
//! start and end at fixed multiples of the camera's distance from its focus, which suits a camera
//! 30-100 m up looking down. Foundry lets the camera come down to 3 m and look across the level,
//! where the top of the screen shows ground far past that end. In 0.1.7 every shadow out there was
//! cut off along a line that moved with the camera (owner's video, 2026-12-03).
//!
//! After the camera moves, this replaces that span with one fitted to the screen: shadows start
//! short of the nearest ground in view and end past the farthest, capped at the quality preset's
//! own shadow distance (also where they end once the view reaches the horizon). The sharpest
//! cascade still ends just past the focus, as Kiln's does.
//!
//! Assumes nothing visible lies below the ground plane under the camera (true for every level
//! so far). Basements in M2 will need the lowest floor's height here.

use bevy::prelude::*;
use kiln::prelude::*;
use kiln::quality::{ShadowRange, ShadowSpan};

pub struct EditorShadowsPlugin;

impl Plugin for EditorShadowsPlugin {
    fn build(&self, app: &mut App) {
        // After Kiln places the camera (and writes its own span), before it hands the span to the sun.
        app.add_systems(Update, fit_shadows_to_view.after(KilnSet::Camera).before(KilnSet::Presentation));
    }
}

/// Where the ground plane shows on screen, as view depths (metres along the camera's forward axis,
/// the distance shadow cascades are measured in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundInView {
    /// Nearest ground in view (`INFINITY` if none is).
    pub nearest: f32,
    /// Farthest ground in view (`INFINITY` once the horizon is on screen).
    pub farthest: f32,
    /// Ground at the centre of the screen: the camera's focus (`None` if the centre misses it).
    pub centre: Option<f32>,
}

/// Measures [`GroundInView`] for a perspective camera at `eye` turned by `rotation` (looking down
/// its -Z), with vertical field of view `fov` (radians) and `aspect` = width / height, over flat
/// ground at height `ground_y`.
pub fn ground_in_view(eye: Vec3, rotation: Quat, fov: f32, aspect: f32, ground_y: f32) -> GroundInView {
    let tan_v = (fov * 0.5).tan();
    let tan_h = tan_v * aspect;
    // Along a ray whose view-space direction has z = -1, the parameter t is the view depth.
    let depth = |sx: f32, sy: f32| -> Option<f32> {
        let dir = rotation * Vec3::new(sx * tan_h, sy * tan_v, -1.0);
        let t = (ground_y - eye.y) / dir.y;
        (dir.y < 0.0 && t > 0.0 && t.is_finite()).then_some(t)
    };
    // Over a plane, depth on screen is smallest at a corner and grows without bound toward the
    // horizon, so the four corners decide both ends.
    let mut nearest = f32::INFINITY;
    let mut farthest = 0.0f32;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        match depth(sx, sy) {
            Some(t) => {
                nearest = nearest.min(t);
                farthest = farthest.max(t);
            }
            None => farthest = f32::INFINITY,
        }
    }
    if nearest == f32::INFINITY {
        farthest = f32::INFINITY;
    }
    GroundInView { nearest, farthest, centre: depth(0.0, 0.0) }
}

/// The shadow span for what's on screen. Kiln's span for this focus distance is the starting point:
/// its sharpest cascade's end is kept; the near end comes in to half the nearest ground in view (things
/// standing between the camera and that ground still get shadows); the far end moves to 10% past the
/// farthest ground in view, no farther than `cap` (or Kiln's own end, if that reaches farther).
pub fn fit_span(seen: GroundInView, cap: f32) -> Option<ShadowSpan> {
    let rts = kiln::rts::shadow_span(seen.centre?);
    let near = (seen.nearest * 0.5).min(rts.near).max(0.1);
    let far = (seen.farthest * 1.1).min(cap.max(rts.far)).max(near + 2.0);
    let first_far = rts.first_far.min(far * 0.5).max(near + 0.5);
    Some(ShadowSpan { near, first_far, far })
}

/// Same span within 8% at each end (no new cascades for a small zoom, as Kiln does).
fn close(a: ShadowSpan, b: ShadowSpan) -> bool {
    let near = |x: f32, y: f32| (x / y - 1.0).abs() <= 0.08;
    near(a.near, b.near) && near(a.first_far, b.first_far) && near(a.far, b.far)
}

fn fit_shadows_to_view(
    view: Res<RtsView>,
    ground: Res<Ground>,
    quality: Res<Quality>,
    mut range: ResMut<ShadowRange>,
    mut fitted: Local<Option<ShadowSpan>>,
) {
    let (_, rotation, eye) = view.transform.to_scale_rotation_translation();
    let aspect = view.screen.x / view.screen.y.max(1.0);
    let seen = ground_in_view(eye, rotation, view.fov, aspect, ground.height(eye.xz()));
    if let Some(span) = fit_span(seen, quality.shadow_distance()) {
        if !fitted.is_some_and(|old| close(old, span)) {
            *fitted = Some(span);
        }
    }
    // Every frame: Kiln's camera rewrites the range whenever its zoom changes by 8%.
    if fitted.is_some() && range.0 != *fitted {
        range.0 = *fitted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A camera `distance` from a focus on flat ground at the origin, looking down at `pitch_deg`.
    fn camera(distance: f32, pitch_deg: f32) -> (Vec3, Quat) {
        let pitch = pitch_deg.to_radians();
        let eye = Vec3::new(0.0, distance * pitch.sin(), distance * pitch.cos());
        let t = Transform::from_translation(eye).looking_at(Vec3::ZERO, Vec3::Y);
        (eye, t.rotation)
    }

    /// The Fold's inner screen (875x971 dp), Kiln's vertical field of view there is about 60 degrees.
    const FOV: f32 = 1.05;
    const ASPECT: f32 = 875.0 / 971.0;

    #[test]
    fn the_focus_is_at_the_centre() {
        let (eye, rot) = camera(20.0, 50.0);
        let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
        assert!((seen.centre.unwrap() - 20.0).abs() < 1e-3, "{seen:?}");
        assert!(seen.nearest < 20.0 && seen.farthest > 20.0, "{seen:?}");
    }

    #[test]
    fn zoomed_in_and_side_on_the_shadows_reach_the_top_of_the_screen() {
        // The 0.1.7 video: ~5 m from the focus at 36 degrees. The ground at the top of the screen is
        // ~25 m away; Kiln's span stopped at 14 m, so a line across the screen cut the shadows.
        let kiln_span = kiln::rts::shadow_span(5.0);
        let (eye, rot) = camera(5.0, 36.0);
        let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
        assert!(seen.farthest > kiln_span.far * 1.5, "{seen:?}");
        let span = fit_span(seen, 110.0).unwrap();
        assert!(span.far >= seen.farthest, "{span:?} {seen:?}");
        // The sharpest cascade still ends just past the focus.
        assert!((span.first_far - kiln_span.first_far).abs() < 1e-3, "{span:?}");
    }

    #[test]
    fn with_the_horizon_on_screen_the_shadows_reach_the_preset_distance() {
        let (eye, rot) = camera(4.0, 20.0);
        let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
        assert_eq!(seen.farthest, f32::INFINITY, "{seen:?}");
        assert_eq!(fit_span(seen, 110.0).unwrap().far, 110.0);
    }

    #[test]
    fn looking_down_the_shadows_end_just_past_the_farthest_ground() {
        let (eye, rot) = camera(30.0, 80.0);
        let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
        assert!(seen.farthest.is_finite(), "{seen:?}");
        let span = fit_span(seen, 110.0).unwrap();
        assert!(span.far >= seen.farthest && span.far <= seen.farthest * 1.1 + 1e-3, "{span:?} {seen:?}");
        assert!(span.near <= seen.nearest * 0.5 + 1e-3, "{span:?} {seen:?}");
    }

    #[test]
    fn far_out_the_shadows_reach_as_far_as_kilns_own() {
        // Zoomed all the way out the preset's distance is shorter than the view: keep Kiln's reach.
        let (eye, rot) = camera(150.0, 40.0);
        let span = fit_span(ground_in_view(eye, rot, FOV, ASPECT, 0.0), 110.0).unwrap();
        assert!(span.far >= kiln::rts::shadow_span(150.0).far, "{span:?}");
    }

    #[test]
    fn every_view_gives_ordered_bounds() {
        for d in [0.5, 3.0, 5.0, 12.0, 30.0, 80.0, 150.0] {
            for pitch in [5.0, 20.0, 36.0, 50.0, 62.0, 89.0] {
                for cap in [50.0, 110.0, 220.0] {
                    let (eye, rot) = camera(d, pitch);
                    let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
                    let span = fit_span(seen, cap).unwrap();
                    assert!(
                        span.near >= 0.1 && span.near < span.first_far && span.first_far < span.far,
                        "d {d} pitch {pitch} cap {cap}: {span:?} {seen:?}"
                    );
                    assert!(span.far.is_finite());
                }
            }
        }
    }

    #[test]
    fn looking_up_keeps_kilns_span() {
        let eye = Vec3::new(0.0, 2.0, 0.0);
        let rot = Transform::from_translation(eye).looking_at(Vec3::new(0.0, 10.0, -10.0), Vec3::Y).rotation;
        let seen = ground_in_view(eye, rot, FOV, ASPECT, 0.0);
        assert_eq!(seen.centre, None);
        assert_eq!(fit_span(seen, 110.0), None);
    }

    #[test]
    fn small_changes_keep_the_span() {
        let a = ShadowSpan { near: 1.0, first_far: 6.0, far: 110.0 };
        assert!(close(a, ShadowSpan { near: 1.05, first_far: 6.3, far: 105.0 }));
        assert!(!close(a, ShadowSpan { near: 1.0, first_far: 6.0, far: 60.0 }));
    }
}
