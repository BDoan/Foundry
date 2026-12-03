//! The editable scene document.
//!
//! A [`Level`] is a flat list of [`Entity`]s (parents are references by ID, not nesting, so a
//! file diffs line by line), plus its floors and layers. Fields this build doesn't know are kept
//! in `extra` and written back unchanged: a file saved by a newer Foundry loses nothing when an
//! older one opens and saves it.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{id::Id, primitive::Primitive};

/// The file format version this build writes. Bump it only with a migration in [`crate::io`].
pub const FORMAT_VERSION: u32 = 1;

/// Unknown fields, kept and written back as they were.
pub type Extra = BTreeMap<String, Value>;

/// Position, rotation and scale relative to the parent (or the level, without one).
/// Metres; rotation is a unit quaternion saved as `[x, y, z, w]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self { translation: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE }
    }
}

impl Transform {
    pub fn at(x: f32, y: f32, z: f32) -> Self {
        Self { translation: Vec3::new(x, y, z), ..Self::default() }
    }

    /// Turned about +Y (yaw) by `degrees`; positive turns left seen from above.
    pub fn turned(mut self, degrees: f32) -> Self {
        self.rotation = Quat::from_rotation_y(degrees.to_radians());
        self
    }

    /// Every number finite, the rotation close to unit length, no zero scale.
    pub fn is_valid(&self) -> bool {
        self.translation.is_finite()
            && self.rotation.is_finite()
            && (self.rotation.length() - 1.0).abs() < 1e-3
            && self.scale.is_finite()
            && self.scale.min_element().abs() > 1e-6
    }
}

/// One thing in a level: a shape, a group, and later a model, marker or light.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Id>,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub visible: bool,
    /// Locked entities can't be selected or moved in the viewport.
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<Id>,
    /// `None` = a group (an empty that holds children).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primitive: Option<Primitive>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Gameplay and engine components by stable component ID (`blackfold.spawn`, ...). Kept as
    /// raw JSON so unknown components survive.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Entity {
    pub fn primitive(name: &str, primitive: Primitive, transform: Transform) -> Self {
        Self::with_id(Id::new(), name, Some(primitive), transform)
    }

    pub fn group(name: &str, transform: Transform) -> Self {
        Self::with_id(Id::new(), name, None, transform)
    }

    pub fn with_id(id: Id, name: &str, primitive: Option<Primitive>, transform: Transform) -> Self {
        Self {
            id,
            name: name.to_string(),
            parent: None,
            transform,
            visible: true,
            locked: false,
            floor: None,
            layer: None,
            primitive,
            tags: Vec::new(),
            components: BTreeMap::new(),
            extra: Extra::new(),
        }
    }
}

/// A named storey: its floor's height and the height to the next one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Floor {
    pub id: Id,
    pub name: String,
    /// Metres above the level's origin (negative = basement).
    pub elevation: f32,
    /// Floor-to-floor height in metres.
    pub height: f32,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A named set of entities that can be hidden or locked together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: Id,
    pub name: String,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

/// One level: `levels/<id>.json` in a project folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub format_version: u32,
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floors: Vec<Floor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub entities: Vec<Entity>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Level {
    pub fn new(name: &str) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            id: Id::new(),
            name: name.to_string(),
            floors: Vec::new(),
            layers: Vec::new(),
            entities: Vec::new(),
            extra: Extra::new(),
        }
    }

    pub fn entity(&self, id: Id) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// Problems that would make this level unsafe to edit or export: duplicate IDs, missing or
    /// looping parents, broken transforms, impossible shape parameters. Empty = fine.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for e in &self.entities {
            if !seen.insert(e.id) {
                out.push(format!("duplicate id {}", e.id));
            }
        }
        for e in &self.entities {
            if !e.transform.is_valid() {
                out.push(format!("'{}' has an invalid transform", e.name));
            }
            if let Some(p) = &e.primitive {
                if let Err(why) = p.validate() {
                    out.push(format!("'{}': {why}", e.name));
                }
            }
            if let Some(parent) = e.parent {
                if self.entity(parent).is_none() {
                    out.push(format!("'{}' has a missing parent {}", e.name, parent));
                }
            }
            // Walk up the parents; more steps than entities means a loop.
            let mut at = e.parent;
            let mut steps = 0;
            while let Some(p) = at {
                if p == e.id || steps > self.entities.len() {
                    out.push(format!("'{}' is its own ancestor", e.name));
                    break;
                }
                at = self.entity(p).and_then(|x| x.parent);
                steps += 1;
            }
        }
        out
    }
}

/// A level listed in a project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LevelEntry {
    pub id: Id,
    pub name: String,
    /// Path inside the project folder, `/`-separated (`levels/<id>.json`).
    pub file: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `project.json`: the project's name and its levels. Assets, prefabs and materials come later.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format_version: u32,
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub levels: Vec<LevelEntry>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Project {
    pub fn new(name: &str) -> Self {
        Self { format_version: FORMAT_VERSION, id: Id::new(), name: name.to_string(), levels: Vec::new(), extra: Extra::new() }
    }
}

fn yes() -> bool {
    true
}

fn is_true(v: &bool) -> bool {
    *v
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::Primitive;

    #[test]
    fn problems_finds_duplicates_missing_parents_and_loops() {
        let mut level = Level::new("t");
        let a = Entity::group("a", Transform::default());
        let mut b = Entity::group("b", Transform::default());
        b.parent = Some(a.id);
        let mut a2 = a.clone();
        a2.name = "a again".into();
        level.entities = vec![a.clone(), b.clone()];
        assert!(level.problems().is_empty());

        level.entities.push(a2);
        assert!(level.problems().iter().any(|p| p.contains("duplicate")));

        let mut level = Level::new("t");
        let mut lost = Entity::group("lost", Transform::default());
        lost.parent = Some(Id::new());
        level.entities = vec![lost];
        assert!(level.problems().iter().any(|p| p.contains("missing parent")));

        let mut level = Level::new("t");
        let mut x = Entity::group("x", Transform::default());
        let mut y = Entity::group("y", Transform::default());
        x.parent = Some(y.id);
        y.parent = Some(x.id);
        level.entities = vec![x, y];
        assert!(level.problems().iter().any(|p| p.contains("own ancestor")));
    }

    #[test]
    fn problems_finds_bad_transforms_and_shapes() {
        let mut level = Level::new("t");
        let mut e = Entity::primitive("box", Primitive::default_box(), Transform::default());
        e.transform.scale = Vec3::new(1.0, 0.0, 1.0);
        level.entities.push(e);
        let mut e = Entity::primitive("bad", Primitive::Box { size: Vec3::new(-1.0, 1.0, 1.0) }, Transform::default());
        e.transform.translation.x = f32::NAN;
        level.entities.push(e);
        let p = level.problems();
        assert_eq!(p.iter().filter(|p| p.contains("invalid transform")).count(), 2, "{p:?}");
        assert!(p.iter().any(|p| p.contains("'bad'") && !p.contains("transform")), "{p:?}");
    }
}
