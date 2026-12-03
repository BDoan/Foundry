//! Saving and loading. Files are pretty JSON with a stable layout, so the same level always
//! writes the same bytes and a change shows up as a small diff on GitHub:
//!
//! * object keys in a fixed order (struct fields in declaration order, maps sorted),
//! * entities sorted by ID, floors by elevation,
//! * 2-space indentation, one field per line, a final newline,
//! * floats in their shortest exact form (`0.1`, not `0.10000000149011612`).
//!
//! Loading checks `format_version` first. A file from a **newer** Foundry is refused with
//! [`LoadError::NewerFormat`] instead of being half-read and saved back with data missing.
//! Older versions go through the migrations here, one version at a time.

use serde_json::Value;

use crate::document::{FORMAT_VERSION, Level, Project};

#[derive(Debug)]
pub enum LoadError {
    /// Not JSON, or a field has the wrong shape.
    Invalid(String),
    /// No `format_version` at the top.
    NoVersion,
    /// Written by a newer Foundry than this one.
    NewerFormat { found: u64, supported: u32 },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Invalid(why) => write!(f, "not a valid Foundry file: {why}"),
            LoadError::NoVersion => write!(f, "not a Foundry file (no format_version)"),
            LoadError::NewerFormat { found, supported } => write!(
                f,
                "made by a newer Foundry (format {found}; this build reads up to {supported}). Update Foundry to open it."
            ),
        }
    }
}

impl std::error::Error for LoadError {}

/// The level as file text.
pub fn level_to_json(level: &Level) -> String {
    let mut level = level.clone();
    level.entities.sort_by_key(|e| e.id);
    level.floors.sort_by(|a, b| a.elevation.total_cmp(&b.elevation).then(a.id.cmp(&b.id)));
    to_text(&level)
}

pub fn level_from_json(text: &str) -> Result<Level, LoadError> {
    let value = upgrade(parse(text)?)?;
    serde_json::from_value(value).map_err(|e| LoadError::Invalid(e.to_string()))
}

pub fn project_to_json(project: &Project) -> String {
    to_text(project)
}

pub fn project_from_json(text: &str) -> Result<Project, LoadError> {
    let value = upgrade(parse(text)?)?;
    serde_json::from_value(value).map_err(|e| LoadError::Invalid(e.to_string()))
}

fn to_text<T: serde::Serialize>(v: &T) -> String {
    let mut s = serde_json::to_string_pretty(v).expect("documents always serialize");
    s.push('\n');
    s
}

fn parse(text: &str) -> Result<Value, LoadError> {
    serde_json::from_str(text).map_err(|e| LoadError::Invalid(e.to_string()))
}

/// Check the version and run migrations up to [`FORMAT_VERSION`].
fn upgrade(value: Value) -> Result<Value, LoadError> {
    let found = value.get("format_version").and_then(Value::as_u64).ok_or(LoadError::NoVersion)?;
    if found > FORMAT_VERSION as u64 {
        return Err(LoadError::NewerFormat { found, supported: FORMAT_VERSION });
    }
    if found == 0 {
        return Err(LoadError::Invalid("format_version 0 doesn't exist".into()));
    }
    // Version 1 is the first format: nothing to migrate yet. A future v1 -> v2 step goes here
    // and must set `format_version` to 2.
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document::{Entity, Transform},
        id::Id,
        primitive::Primitive,
        sample,
    };

    #[test]
    fn a_level_round_trips_exactly() {
        let level = sample::test_yard();
        let text = level_to_json(&level);
        let back = level_from_json(&text).unwrap();
        assert_eq!(level_to_json(&back), text, "save -> load -> save must give the same bytes");
        assert_eq!(back.entities.len(), level.entities.len());
    }

    #[test]
    fn saving_is_deterministic_whatever_the_entity_order() {
        let mut level = sample::test_yard();
        let a = level_to_json(&level);
        level.entities.reverse();
        assert_eq!(level_to_json(&level), a);
        assert!(a.ends_with('\n'));
        assert!(a.contains("\n  \"entities\": ["), "two-space pretty JSON");
    }

    #[test]
    fn floats_are_written_short() {
        let mut level = crate::document::Level::new("t");
        level.entities.push(Entity::with_id(
            Id::from_u128(1),
            "box",
            Some(Primitive::Box { size: glam::Vec3::new(0.1, 2.5, 0.3) }),
            Transform::at(1.1, 0.0, -0.7),
        ));
        let text = level_to_json(&level);
        assert!(text.contains("0.1,") && text.contains("-0.7"), "{text}");
        assert!(!text.contains("0.10000000"), "{text}");
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        let mut text = level_to_json(&sample::test_yard());
        // A field a newer build might add, at the level and on an entity.
        text = text.replacen("\"name\": \"Test Yard\"", "\"name\": \"Test Yard\",\n  \"weather\": {\"rain\": 0.5}", 1);
        text = text.replacen("\"name\": \"North wall\"", "\"name\": \"North wall\",\n      \"health\": 300", 1);
        let level = level_from_json(&text).unwrap();
        assert_eq!(level.extra["weather"]["rain"], 0.5);
        let wall = level.entities.iter().find(|e| e.name == "North wall").unwrap();
        assert_eq!(wall.extra["health"], 300);
        let again = level_to_json(&level);
        assert!(again.contains("\"weather\"") && again.contains("\"health\": 300"));
    }

    #[test]
    fn newer_and_versionless_files_are_refused() {
        let text = level_to_json(&sample::test_yard()).replacen("\"format_version\": 1", "\"format_version\": 99", 1);
        match level_from_json(&text) {
            Err(LoadError::NewerFormat { found: 99, .. }) => {}
            other => panic!("expected NewerFormat, got {other:?}"),
        }
        assert!(matches!(level_from_json("{\"name\": \"x\"}"), Err(LoadError::NoVersion)));
        assert!(matches!(level_from_json("not json"), Err(LoadError::Invalid(_))));
    }

    #[test]
    fn projects_round_trip() {
        let mut p = Project::new("Black Fold maps");
        p.levels.push(crate::document::LevelEntry {
            id: Id::from_u128(7),
            name: "Kessa".into(),
            file: "levels/00000000-0000-0000-0000-000000000007.json".into(),
            extra: Default::default(),
        });
        let text = project_to_json(&p);
        assert_eq!(project_from_json(&text).unwrap(), p);
    }
}
