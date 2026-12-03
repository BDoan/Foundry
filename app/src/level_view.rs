//! The document drawn: one Bevy entity per document entity, meshes built from the primitives'
//! numbers, graybox materials by kind. A view only; the document stays the source of truth.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    math::Affine2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use foundry_core::{Id, MeshData, PrimitiveKind};

use crate::EditorDocument;

/// Marks a drawn entity with the document entity it shows (selection reads it from M1).
#[derive(Component, Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct LevelEntity(pub Id);

pub struct LevelViewPlugin;

impl Plugin for LevelViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_level);
    }
}

/// A Bevy mesh from core mesh data.
pub fn to_bevy_mesh(m: &MeshData) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.positions.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, m.normals.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, m.uvs.clone())
        .with_inserted_indices(Indices::U32(m.indices.clone()))
}

/// The ground's grid: a line every metre, a heavier one every 5 m (the texture spans 5 m).
fn grid_texture() -> Image {
    const CELLS: f32 = 5.0;
    kiln::procgen::tiling_texture(512, true, |uv| {
        let line = |v: f32, width: f32| -> f32 {
            let d = (v - v.round()).abs();
            if d < width { 1.0 } else { 0.0 }
        };
        let major = line(uv.x, 0.006).max(line(uv.y, 0.006));
        let minor = line(uv.x * CELLS, 0.02).max(line(uv.y * CELLS, 0.02));
        let base = 0.30;
        let v = if major > 0.0 { 0.62 } else if minor > 0.0 { 0.44 } else { base };
        [v, v, v * 1.02, 1.0]
    })
}

/// Graybox colours by shape kind: walls light, floors dark with the grid, cover and props
/// mid-tone blue-grey, stairs and ramps warm (walkable), the marker in Foundry's amber.
fn graybox_color(kind: PrimitiveKind) -> Color {
    match kind {
        PrimitiveKind::Wall | PrimitiveKind::Doorway => Color::srgb(0.72, 0.71, 0.69),
        PrimitiveKind::Plane => Color::WHITE,
        PrimitiveKind::Box => Color::srgb(0.47, 0.52, 0.58),
        PrimitiveKind::Cylinder => Color::srgb(0.58, 0.58, 0.60),
        PrimitiveKind::Stairs | PrimitiveKind::Ramp => Color::srgb(0.66, 0.58, 0.47),
        PrimitiveKind::Sphere => Color::srgb(0.91, 0.63, 0.23),
    }
}

fn spawn_level(
    mut commands: Commands,
    document: Res<EditorDocument>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let grid = images.add(grid_texture());
    let mut by_kind: HashMap<PrimitiveKind, Handle<StandardMaterial>> = HashMap::new();
    let mut material = |kind: PrimitiveKind| {
        by_kind
            .entry(kind)
            .or_insert_with(|| {
                let mut m = StandardMaterial {
                    base_color: graybox_color(kind),
                    perceptual_roughness: 0.92,
                    reflectance: 0.3,
                    ..default()
                };
                if kind == PrimitiveKind::Plane {
                    m.base_color_texture = Some(grid.clone());
                    // UVs are in metres; the grid texture covers 5 m.
                    m.uv_transform = Affine2::from_scale(Vec2::splat(1.0 / 5.0));
                }
                materials.add(m)
            })
            .clone()
    };

    let level = &document.level;
    let mut spawned: HashMap<Id, Entity> = HashMap::new();
    for e in &level.entities {
        let t = e.transform;
        let transform = Transform { translation: t.translation, rotation: t.rotation, scale: t.scale };
        let visibility = if e.visible { Visibility::Inherited } else { Visibility::Hidden };
        let mut cmd = commands.spawn((Name::new(e.name.clone()), LevelEntity(e.id), transform, visibility));
        if let Some(p) = &e.primitive {
            match p.validate() {
                Ok(()) => {
                    cmd.insert((Mesh3d(meshes.add(to_bevy_mesh(&p.mesh()))), MeshMaterial3d(material(p.kind()))));
                }
                Err(why) => warn!("not drawing '{}': {why}", e.name),
            }
        }
        spawned.insert(e.id, cmd.id());
    }
    // Parents after everything exists (the file's order is by ID, not by hierarchy).
    for e in &level.entities {
        if let (Some(parent), Some(&child)) = (e.parent.and_then(|p| spawned.get(&p)), spawned.get(&e.id)) {
            commands.entity(child).insert(ChildOf(*parent));
        }
    }
    info!("level '{}': {} entities drawn", level.name, spawned.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bevy_meshes_keep_every_vertex_and_triangle() {
        for kind in PrimitiveKind::ALL {
            let data = kind.default_primitive().mesh();
            let mesh = to_bevy_mesh(&data);
            assert_eq!(mesh.count_vertices(), data.vertex_count(), "{kind:?}");
            assert_eq!(mesh.indices().unwrap().len(), data.indices.len(), "{kind:?}");
        }
    }
}
