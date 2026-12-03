//! A small built-in graybox level: a room with a doorway, cover, stairs, a ramp and pillars,
//! one of each M1 shape. Fixed IDs, so its file never changes between builds.

use glam::Vec3;

use crate::{
    document::{Entity, Floor, Level, Transform},
    id::Id,
    primitive::Primitive,
};

const fn id(n: u128) -> Id {
    Id::from_u128(0xF0_0000 + n)
}

/// The test yard: about 24 x 24 m of ground with a 10 x 8 m room in the middle.
pub fn test_yard() -> Level {
    let mut level = Level::new("Test Yard");
    level.id = id(0);
    let ground = Floor { id: id(1), name: "Ground".into(), elevation: 0.0, height: 3.0, extra: Default::default() };
    let floor = ground.id;
    level.floors.push(ground);

    let wall = |length: f32| Primitive::Wall { length, height: 3.0, thickness: 0.2 };
    let mut add = |n: u128, name: &str, p: Primitive, t: Transform| {
        let mut e = Entity::with_id(id(n), name, Some(p), t);
        e.floor = Some(floor);
        level.entities.push(e);
    };

    add(10, "Ground", Primitive::Plane { width: 24.0, depth: 24.0 }, Transform::default());

    add(20, "North wall", wall(10.0), Transform::at(0.0, 0.0, -8.0));
    add(21, "West wall", wall(8.0), Transform::at(-5.0, 0.0, -4.0).turned(90.0));
    add(22, "East wall", wall(8.0), Transform::at(5.0, 0.0, -4.0).turned(90.0));
    add(23, "South wall (left)", wall(4.0), Transform::at(-3.0, 0.0, 0.0));
    add(24, "South wall (right)", wall(4.0), Transform::at(3.0, 0.0, 0.0));
    add(
        25,
        "Doorway",
        Primitive::Doorway { width: 2.0, height: 3.0, thickness: 0.2, opening_width: 1.2, opening_height: 2.2 },
        Transform::default(),
    );

    add(30, "Pillar (west)", Primitive::Cylinder { radius: 0.35, height: 3.0, segments: 24 }, Transform::at(-2.0, 0.0, -4.0));
    add(31, "Pillar (east)", Primitive::Cylinder { radius: 0.35, height: 3.0, segments: 24 }, Transform::at(2.0, 0.0, -4.0));

    add(40, "Cover (long)", Primitive::Box { size: Vec3::new(2.4, 1.0, 0.6) }, Transform::at(-3.0, 0.0, 4.0));
    add(41, "Cover (short)", Primitive::Box { size: Vec3::new(1.2, 1.0, 0.6) }, Transform::at(2.5, 0.0, 5.0).turned(30.0));
    add(42, "Crate", Primitive::Box { size: Vec3::splat(1.0) }, Transform::at(4.0, 0.0, 3.0).turned(15.0));

    add(50, "Stairs", Primitive::Stairs { width: 1.5, steps: 8, rise: 0.175, run: 0.3 }, Transform::at(8.0, 0.0, -4.0));
    add(51, "Ramp", Primitive::Ramp { width: 2.0, height: 1.2, depth: 4.0 }, Transform::at(-8.0, 0.0, -4.0));
    add(60, "Marker ball", Primitive::Sphere { radius: 0.4, segments: 24, rings: 12 }, Transform::at(0.0, 0.0, 7.0));
    level
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::PrimitiveKind;

    #[test]
    fn the_test_yard_is_clean_and_uses_every_shape() {
        let level = test_yard();
        assert!(level.problems().is_empty(), "{:?}", level.problems());
        for kind in PrimitiveKind::ALL {
            assert!(
                level.entities.iter().any(|e| e.primitive.as_ref().map(|p| p.kind()) == Some(kind)),
                "{kind:?} missing"
            );
        }
        assert_eq!(test_yard(), level, "the sample must be the same every time");
    }
}
