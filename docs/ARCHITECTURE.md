# Architecture

```
              ┌────────────────────────── app (crate `foundry`) ──────────────────────────┐
 touches ───▶ │ input & tools (M1) ──▶ commands (M1) ──▶ EditorDocument ──▶ level_view      │ ──▶ Kiln/Bevy
              │                                         (foundry-core Level)  (meshes)      │     renderer
              │ panel / UI                                                                  │
              └─────────────────────────────────────────────────────────────────────────────┘
                                   ▲ save / load (JSON)
                                   │
                         crates/foundry-core  (no Bevy, no Kiln)
                         Id · Level · Entity · Floor · Layer · Project · Primitive · MeshData · io
```

## Layers

1. **`foundry-core`**: the document and everything that must be testable without a GPU or a
   phone: stable IDs, the scene data, parametric primitives and their meshes, validation,
   deterministic save/load and migrations. Plain Rust plus `serde`, `glam`, `uuid`. The future
   level-loader crate for games reuses it (or a subset) without the editor.
2. **`app`**: the Android/desktop app. Holds the document in the `EditorDocument` resource and
   draws it (`level_view`: one Bevy entity per document entity, tagged `LevelEntity(Id)`). From M1,
   tools turn touches into **commands**; only commands change the document; the view is updated
   from what changed.
3. **Kiln** (private, pinned): rendering (render-scaled 3D with a native-resolution UI camera,
   quality presets, sky and sun), fold awareness, frame pacing, dynamic resolution, thermal
   readings, the overhead camera and its gestures, the Android text field, lifecycle pause.
4. **Android layer**: `FoundryActivity` (Java) extends Kiln's `MainActivity`. Foundry adds fold
   posture (S6) and the Storage Access Framework picker (M1) here.

## Rules that keep it honest

- The document is the only source of truth. Bevy entities are a view.
- Saved data uses UUIDs; Bevy `Entity` numbers never leave a running app.
- Editor overlays (grid, gizmos, selection outlines) are never part of the document or exports.
- Everything that changes the document goes through a validated command (M1) so manual edits,
  macros, generators and AI edits share one path, one undo history, one validation.

## Current state (M0a)

The app runs Kiln's full game setup with its RTS camera (view-only), draws the built-in test
yard from `foundry_core::sample::test_yard()` and shows a build/screen panel. Spike S4 replaces
Kiln's game setup with an editor plugin set. See HANDOFF for what has been seen on the phone.
