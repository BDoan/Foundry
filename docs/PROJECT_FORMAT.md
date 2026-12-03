# Project format (format_version 1)

Foundry's own files. Human-readable JSON, written the same way every time so Git diffs stay small.
Implemented in `crates/foundry-core` (`document.rs`, `primitive.rs`, `io.rs`).

## Folder

```
MyProject/
  project.json            Project: name, id, levels
  levels/<level-id>.json  one Level per file
```

Assets, materials, prefabs, components and exports folders arrive with their features (M2–M3).

## Units and axes

- **Metres.**
- **Right-handed, +Y up, -Z forward** (Bevy's and Kiln's convention). "Turned 90°" means a
  rotation about +Y; positive turns left seen from above.
- Rotations are unit quaternions saved as `[x, y, z, w]`.
- **glTF:** also right-handed, Y-up, metres, but a glTF model's front faces **+Z**. Import turns
  models 180° about Y so their front faces -Z; export turns them back.

## Writing rules (deterministic)

- Pretty JSON, 2-space indent, final newline.
- Struct fields in a fixed order; maps (components, unknown fields) sorted by key.
- Entities sorted by ID; floors by elevation, then ID; layers in the user's order.
- Floats in shortest exact form (`0.1`, never `0.10000000149011612`).
- Defaults are left out (`visible: true`, `locked: false`, empty lists).
- Save → load → save gives identical bytes (tested).

## Versions and unknown data

- Every file starts with `format_version`. This build writes and reads **1**.
- A **newer** version is refused with a clear message; it's never half-read and saved back with
  data missing.
- Fields this build doesn't know (at the level, on entities, floors, layers, levels in a project)
  are kept and written back unchanged.
- Components are stored by stable ID as raw JSON, so unknown components survive too.
- Migrations run one version at a time on load (`io::upgrade`), with a backup written first (M1).

## Level

```json
{
  "format_version": 1,
  "id": "…uuid…",
  "name": "Test Yard",
  "floors": [ { "id": "…", "name": "Ground", "elevation": 0.0, "height": 3.0 } ],
  "layers": [ { "id": "…", "name": "Cover", "locked": true } ],
  "entities": [ … ]
}
```

## Entity

```json
{
  "id": "…uuid…",
  "name": "North wall",
  "parent": "…uuid…",                     // optional; a group's id
  "transform": {
    "translation": [0.0, 0.0, -8.0],
    "rotation": [0.0, 0.0, 0.0, 1.0],
    "scale": [1.0, 1.0, 1.0]
  },
  "visible": false,                       // only when hidden
  "locked": true,                         // only when locked
  "floor": "…uuid…",                      // optional
  "layer": "…uuid…",                      // optional
  "primitive": { "type": "wall", "length": 10.0, "height": 3.0, "thickness": 0.2 },
  "tags": ["cover"],
  "components": { "blackfold.cover": { "height": "low" } }
}
```

No `primitive` = a group (an empty that holds children). Parents are references by ID, not
nesting, so a moved entity changes one line.

## Primitives (M1 set)

Every shape stands on its own origin: base at y = 0, centred on x and z. Directional shapes face
-Z. Meshes are rebuilt from these numbers and never saved.

| `type` | Fields | Notes |
|---|---|---|
| `box` | `size` [w, h, d] | |
| `plane` | `width`, `depth` | faces +Y |
| `cylinder` | `radius`, `height`, `segments` (3–128) | |
| `sphere` | `radius`, `segments` (3–128), `rings` (2–64) | rests on y = 0 |
| `ramp` | `width`, `height`, `depth` | high edge at -Z |
| `stairs` | `width`, `steps` (1–200), `rise`, `run` | solid; climbs toward -Z |
| `wall` | `length`, `height`, `thickness` | runs along X |
| `doorway` | `width`, `height`, `thickness`, `opening_width`, `opening_height` | opening centred, from the floor |

Lengths must be finite, above 0 and at most 10 km. UVs are in metres along each surface.
