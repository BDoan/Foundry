# Engine integration (Kiln)

Kiln is the owner's private engine layer on Bevy 0.20.1, tuned for the Fold 7. Foundry builds
against it at the commit in `KILN_REV` and never modifies it (Kiln fixes go through Kiln PRs the
owner merges). This page lists what Foundry uses, by module and behaviour.

## Pinned revision

`bd7afc1` (2026-11-30), the same commit Black Fold pins. Kiln at that commit: Bevy `=0.20.1`,
wgpu 30, edition 2024, Android via GameActivity (`android-game-activity`).

## Reused now (M0a)

| Kiln piece | What Foundry gets |
|---|---|
| `kiln::app` + `KilnPlugin` | Window, logging, Kiln's renderer setup (M0a uses the whole game setup; S4 narrows it) |
| `rig` | Main 3D camera without GPU-built (indirect) draws (broken on the Fold's Adreno), a UI camera that draws the scaled 3D image and the UI at native resolution, the sun |
| `render_scale`, `dynamic_res` | 3D below native resolution when needed, UI stays sharp |
| `quality`, `frame_cap`, `thermal`, `gpu_timing`, `cpu_timing`, `hud` | Presets, 60/120 Hz pacing, heat readings, frame timing on Kiln's HUD |
| `display` (`FoldState`, `Posture`) | Window size in dp and px, inner/cover screen guess, constant horizontal FOV |
| `rts` (`RtsPlugin`, `RtsCamera`, `RtsInput`) | Overhead camera: one-finger pan, pinch zoom, two-finger twist; taps with the ground point; box select |
| `touch_ui::GameButton` | UI nodes that own their touches (the camera ignores touches on them) |
| `procgen::tiling_texture` | Repeating textures with a CPU mip chain (the ground grid) |
| `lifecycle` (`AppPaused`) | Pause on background/unfocus |
| `capture` | Headless screenshots for CI (`KILN_CAPTURE`) |
| Android `MainActivity` (Java) | Loads `libfoundry.so`; an invisible text field for real soft-keyboard typing (`text_input::TextEntry`, keyboard height); preferred display mode for pacing |
| Sideload keystore | Stable APK signature |

## Planned reuse

| Kiln piece | Foundry use | When |
|---|---|---|
| `text_input::TextEntry` | Names and exact numbers in the inspector | S2 / M1 |
| `rts::RtsInput` taps and boxes | First selection pass (screen-distance picking) | M1 |
| `look` presets, `sky`, `sky_photo` | Lighting presets in the editor | M3 |
| `mesh_pack` | Large levels (automatic) | M2+ |
| `voxel` (feature) | Voxel previews and destruction authoring | M5 |
| `rules` (MarkovJunior-style grids) | Procedural layouts | M6 |
| `procgen`, `water`, `wind` | Terrain and decoration | M5 |

## Limits found so far

- `KilnPlugin` is one bundle built for games (touch pad buttons, third-person camera, cost probe).
  An editor wants a subset: spike S4 composes Foundry's own set from Kiln's individual plugins,
  and lists any piece that can't be used alone (that may need a Kiln PR).
- Kiln's renderer runs continuously; an idle editor should not (S4).
- Kiln doesn't read fold posture (flat vs half-open) or the hinge position; Foundry adds that in
  `FoundryActivity` (S6).
- winit gives no window insets on Android; Kiln's text field reports the keyboard height itself.
  System bar and cutout insets are still open (S2).
- Kiln's HUD labels the build "KILN <version>"; Foundry's own panel shows "Foundry <version>".
