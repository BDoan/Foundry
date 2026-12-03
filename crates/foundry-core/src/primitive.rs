//! Parametric shapes. They stay editable: the file keeps the numbers (width, step count...), and
//! the mesh is rebuilt from them ([`Primitive::mesh`]); it is never saved.
//!
//! Every shape stands on its own origin: its base is at y = 0, centred on x and z (so "drop to
//! floor" and grid snapping just work), and anything with a direction faces **-Z** (forward):
//! ramps and stairs climb toward -Z. Walls run along X.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::geometry::MeshData;

/// The M1 shape set (8 of the 22 planned; the rest arrive in M2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Primitive {
    /// A box, width (x) x height (y) x depth (z).
    Box { size: Vec3 },
    /// A flat rectangle facing up (floors, ground).
    Plane { width: f32, depth: f32 },
    Cylinder { radius: f32, height: f32, segments: u32 },
    Sphere { radius: f32, segments: u32, rings: u32 },
    /// A wedge climbing `height` over `depth` toward -Z.
    Ramp { width: f32, height: f32, depth: f32 },
    /// Solid stairs climbing toward -Z: `steps` steps of `rise` up and `run` deep.
    Stairs { width: f32, steps: u32, rise: f32, run: f32 },
    /// A wall `length` long along X.
    Wall { length: f32, height: f32, thickness: f32 },
    /// A wall piece with a centred opening from the floor up.
    Doorway { width: f32, height: f32, thickness: f32, opening_width: f32, opening_height: f32 },
}

/// The shape kinds, for the asset library and menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrimitiveKind {
    Box,
    Plane,
    Cylinder,
    Sphere,
    Ramp,
    Stairs,
    Wall,
    Doorway,
}

impl PrimitiveKind {
    pub const ALL: [PrimitiveKind; 8] = [
        PrimitiveKind::Box,
        PrimitiveKind::Plane,
        PrimitiveKind::Cylinder,
        PrimitiveKind::Sphere,
        PrimitiveKind::Ramp,
        PrimitiveKind::Stairs,
        PrimitiveKind::Wall,
        PrimitiveKind::Doorway,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PrimitiveKind::Box => "Box",
            PrimitiveKind::Plane => "Plane",
            PrimitiveKind::Cylinder => "Cylinder",
            PrimitiveKind::Sphere => "Sphere",
            PrimitiveKind::Ramp => "Ramp",
            PrimitiveKind::Stairs => "Stairs",
            PrimitiveKind::Wall => "Wall",
            PrimitiveKind::Doorway => "Doorway",
        }
    }

    /// The shape a fresh placement gets: sizes in metres that read well at Black Fold's scale.
    pub fn default_primitive(self) -> Primitive {
        match self {
            PrimitiveKind::Box => Primitive::default_box(),
            PrimitiveKind::Plane => Primitive::Plane { width: 4.0, depth: 4.0 },
            PrimitiveKind::Cylinder => Primitive::Cylinder { radius: 0.5, height: 2.0, segments: 24 },
            PrimitiveKind::Sphere => Primitive::Sphere { radius: 0.5, segments: 24, rings: 12 },
            PrimitiveKind::Ramp => Primitive::Ramp { width: 2.0, height: 1.0, depth: 3.0 },
            PrimitiveKind::Stairs => Primitive::Stairs { width: 1.5, steps: 8, rise: 0.175, run: 0.28 },
            PrimitiveKind::Wall => Primitive::Wall { length: 4.0, height: 3.0, thickness: 0.2 },
            PrimitiveKind::Doorway => {
                Primitive::Doorway { width: 2.0, height: 3.0, thickness: 0.2, opening_width: 1.0, opening_height: 2.1 }
            }
        }
    }
}

impl Primitive {
    pub fn default_box() -> Self {
        Primitive::Box { size: Vec3::ONE }
    }

    pub fn kind(&self) -> PrimitiveKind {
        match self {
            Primitive::Box { .. } => PrimitiveKind::Box,
            Primitive::Plane { .. } => PrimitiveKind::Plane,
            Primitive::Cylinder { .. } => PrimitiveKind::Cylinder,
            Primitive::Sphere { .. } => PrimitiveKind::Sphere,
            Primitive::Ramp { .. } => PrimitiveKind::Ramp,
            Primitive::Stairs { .. } => PrimitiveKind::Stairs,
            Primitive::Wall { .. } => PrimitiveKind::Wall,
            Primitive::Doorway { .. } => PrimitiveKind::Doorway,
        }
    }

    /// Whether these numbers make a real shape. The command system refuses edits that fail this.
    pub fn validate(&self) -> Result<(), String> {
        const MAX: f32 = 10_000.0;
        let len = |name: &str, v: f32| -> Result<(), String> {
            if !v.is_finite() || v <= 0.0 || v > MAX {
                Err(format!("{name} must be between 0 and {MAX} m (is {v})"))
            } else {
                Ok(())
            }
        };
        let count = |name: &str, v: u32, min: u32, max: u32| -> Result<(), String> {
            if v < min || v > max { Err(format!("{name} must be {min} to {max} (is {v})")) } else { Ok(()) }
        };
        match *self {
            Primitive::Box { size } => {
                len("width", size.x)?;
                len("height", size.y)?;
                len("depth", size.z)
            }
            Primitive::Plane { width, depth } => {
                len("width", width)?;
                len("depth", depth)
            }
            Primitive::Cylinder { radius, height, segments } => {
                len("radius", radius)?;
                len("height", height)?;
                count("segments", segments, 3, 128)
            }
            Primitive::Sphere { radius, segments, rings } => {
                len("radius", radius)?;
                count("segments", segments, 3, 128)?;
                count("rings", rings, 2, 64)
            }
            Primitive::Ramp { width, height, depth } => {
                len("width", width)?;
                len("height", height)?;
                len("depth", depth)
            }
            Primitive::Stairs { width, steps, rise, run } => {
                len("width", width)?;
                count("steps", steps, 1, 200)?;
                len("step rise", rise)?;
                len("step depth", run)
            }
            Primitive::Wall { length, height, thickness } => {
                len("length", length)?;
                len("height", height)?;
                len("thickness", thickness)
            }
            Primitive::Doorway { width, height, thickness, opening_width, opening_height } => {
                len("width", width)?;
                len("height", height)?;
                len("thickness", thickness)?;
                len("opening width", opening_width)?;
                len("opening height", opening_height)?;
                if opening_width >= width {
                    return Err("the opening must be narrower than the wall".into());
                }
                if opening_height >= height {
                    return Err("the opening must be lower than the wall".into());
                }
                Ok(())
            }
        }
    }

    /// The shape's mesh, in its own space (base at y = 0). Call only on a valid primitive.
    pub fn mesh(&self) -> MeshData {
        let mut m = MeshData::default();
        match *self {
            Primitive::Box { size } => {
                m.add_box(Vec3::new(-size.x / 2.0, 0.0, -size.z / 2.0), Vec3::new(size.x / 2.0, size.y, size.z / 2.0));
            }
            Primitive::Plane { width, depth } => {
                let (x, z) = (width / 2.0, depth / 2.0);
                m.add_quad(
                    [Vec3::new(-x, 0.0, z), Vec3::new(x, 0.0, z), Vec3::new(x, 0.0, -z), Vec3::new(-x, 0.0, -z)],
                    Vec3::Y,
                );
            }
            Primitive::Cylinder { radius, height, segments } => m.add_cylinder(radius, height, segments),
            Primitive::Sphere { radius, segments, rings } => m.add_sphere(radius, segments, rings),
            Primitive::Ramp { width, height, depth } => m.add_wedge(width, height, depth),
            Primitive::Stairs { width, steps, rise, run } => {
                let front = steps as f32 * run / 2.0;
                let x = width / 2.0;
                for i in 0..steps {
                    let i = i as f32;
                    m.add_box(
                        Vec3::new(-x, 0.0, front - (i + 1.0) * run),
                        Vec3::new(x, (i + 1.0) * rise, front - i * run),
                    );
                }
            }
            Primitive::Wall { length, height, thickness } => {
                m.add_box(
                    Vec3::new(-length / 2.0, 0.0, -thickness / 2.0),
                    Vec3::new(length / 2.0, height, thickness / 2.0),
                );
            }
            Primitive::Doorway { width, height, thickness, opening_width, opening_height } => {
                let (w, o, t) = (width / 2.0, opening_width / 2.0, thickness / 2.0);
                m.add_box(Vec3::new(-w, 0.0, -t), Vec3::new(-o, height, t));
                m.add_box(Vec3::new(o, 0.0, -t), Vec3::new(w, height, t));
                m.add_box(Vec3::new(-o, opening_height, -t), Vec3::new(o, height, t));
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_is_valid_and_builds_a_closed_looking_mesh() {
        for kind in PrimitiveKind::ALL {
            let p = kind.default_primitive();
            assert_eq!(p.kind(), kind);
            p.validate().unwrap_or_else(|e| panic!("{kind:?}: {e}"));
            let m = p.mesh();
            m.check().unwrap_or_else(|e| panic!("{kind:?}: {e}"));
            let (min, _) = m.bounds().unwrap();
            assert!(min.y.abs() < 1e-5, "{kind:?} should stand on y = 0, min y {}", min.y);
        }
    }

    #[test]
    fn bounds_match_the_parameters() {
        let (min, max) = Primitive::Box { size: Vec3::new(2.0, 3.0, 4.0) }.mesh().bounds().unwrap();
        assert_eq!(min, Vec3::new(-1.0, 0.0, -2.0));
        assert_eq!(max, Vec3::new(1.0, 3.0, 2.0));

        let stairs = Primitive::Stairs { width: 1.0, steps: 10, rise: 0.2, run: 0.3 };
        let (min, max) = stairs.mesh().bounds().unwrap();
        assert!((max.y - 2.0).abs() < 1e-5);
        assert!((max.z - min.z - 3.0).abs() < 1e-5);

        let (_, max) = Primitive::Sphere { radius: 2.0, segments: 16, rings: 8 }.mesh().bounds().unwrap();
        assert!((max.y - 4.0).abs() < 1e-4);
    }

    #[test]
    fn stairs_and_ramps_climb_toward_minus_z() {
        let m = Primitive::Ramp { width: 1.0, height: 1.0, depth: 2.0 }.mesh();
        let top = m.positions.iter().copied().map(Vec3::from).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        assert!(top.z < 0.0, "the high edge should be at -Z, got {top}");

        let m = Primitive::Stairs { width: 1.0, steps: 4, rise: 0.25, run: 0.5 }.mesh();
        let top = m.positions.iter().copied().map(Vec3::from).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        assert!(top.z < 0.0);
    }

    #[test]
    fn validation_rejects_impossible_shapes() {
        assert!(Primitive::Box { size: Vec3::new(0.0, 1.0, 1.0) }.validate().is_err());
        assert!(Primitive::Cylinder { radius: 1.0, height: 1.0, segments: 2 }.validate().is_err());
        assert!(Primitive::Plane { width: f32::INFINITY, depth: 1.0 }.validate().is_err());
        let door = Primitive::Doorway { width: 1.0, height: 3.0, thickness: 0.2, opening_width: 1.2, opening_height: 2.0 };
        assert!(door.validate().is_err());
    }

    #[test]
    fn primitives_save_with_a_type_tag() {
        let json = serde_json::to_string(&Primitive::Wall { length: 4.0, height: 3.0, thickness: 0.2 }).unwrap();
        assert_eq!(json, r#"{"type":"wall","length":4.0,"height":3.0,"thickness":0.2}"#);
    }
}
