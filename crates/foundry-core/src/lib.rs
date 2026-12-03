//! # foundry-core
//!
//! Foundry's editable scene document, kept apart from anything that draws it. No Bevy, no Kiln:
//! the editor app turns this document into meshes and entities, and the future level loader
//! crate reads the same files without the editor.
//!
//! * [`id`]: stable entity, floor and layer IDs (UUIDs, never Bevy's temporary entity numbers).
//! * [`document`]: a [`Level`] and its [`Entity`]s, floors and layers; a [`Project`].
//! * [`primitive`]: the parametric shapes and their editable numbers.
//! * [`geometry`]: plain mesh data built from a primitive (positions, normals, UVs, triangles).
//! * [`io`]: deterministic, Git-friendly JSON save and load, with format versions.
//! * [`sample`]: a small built-in graybox level.
//!
//! Units and axes (docs/PROJECT_FORMAT.md): metres, right-handed, **+Y up**, **-Z forward**
//! (Bevy's and Kiln's convention). glTF models face +Z and are turned at import/export.

pub mod document;
pub mod geometry;
pub mod id;
pub mod io;
pub mod primitive;
pub mod sample;

pub use document::{Entity, Floor, Layer, Level, LevelEntry, Project, Transform, FORMAT_VERSION};
pub use geometry::MeshData;
pub use id::Id;
pub use io::{LoadError, level_from_json, level_to_json, project_from_json, project_to_json};
pub use primitive::{Primitive, PrimitiveKind};
