# Roadmap

Working vertical slices; every step ends in an APK the owner tests on the Fold 7. Effort is in
work sessions (one focused Claude session ending in a CI-built APK). The estimates have no
published precedent: treat them as relative sizes. Dates assume ~5–6 sessions a week from
2026-12-03 and will move (holidays, Bevy 0.21 around early 2027, Kiln and Black Fold work).

| Phase | Sessions | Target |
|---|---|---|
| M0a pipeline | 2–4 | first week of December 2026 |
| M0b device experiments | 6–12 | mid to late December 2026 |
| M1 first usable graybox editor | 15–30 | early January to early February 2027 |
| M2 construction toolkit | 20–40 | February to March 2027 |
| M3 materials, assets, Black Fold export | 20–35 + Black Fold loader | March to May 2027 |
| M4 GitHub publishing | 8–15 | by about late May 2027 |
| M5–M7 | months each | re-plan after M3 |

Legend: `[x]` done and seen on the phone · `[~]` built, waiting for the phone · `[ ]` not started.

## M0a — Pipeline

- [~] Repo skeleton: workspace (`foundry-core`, `app`), `KILN_REV`, docs, AGENTS/CLAUDE
- [~] `foundry-core`: IDs, Level/Entity/Floor/Layer/Project, 8 primitives with meshes,
      deterministic JSON with versions and unknown-field preservation (19 tests)
- [~] App: Kiln + overhead camera, the test yard drawn from its document, build/screen panel
- [~] Android project: FoundryActivity on Kiln's MainActivity, own manifest and icon
- [~] CI: core tests; APK build, signature/package checks, pre-releases, milestone releases
- [x] Owner: `KILN_TOKEN` secret, repo public (2026-12-03)
- [x] First APK on the phone: 0.1.5 installed from its release (the owner installs directly, not
      through Obtainium); first-install checklist all PASS (2026-12-03)
- [x] Editor is silent: Kiln's music, wind and button clicks off (owner, 2026-12-03)
- [ ] The next build installs over 0.1.5 without losing data (M0a's exit)

## M0b — Device experiments (spikes)

Each spike gets a numbered phone checklist and a PASS/FAIL entry in HANDOFF.

- [ ] **S1 Lifecycle**: Home and back ×20, fold/unfold ×20, rotate, split screen, lock screen.
      Nothing crashes, goes black or loses the camera. (Bevy issue #25682 reports a resume panic on
      a Samsung Adreno phone; Kiln's games are the evidence so far that it doesn't hit here.)
- [ ] **S2 Keyboard**: a text field (Kiln `TextEntry`) and a number field; the keyboard never
      covers the field, Done/Enter submits, suggestions and swipe typing work, both screens.
- [ ] **S3 Touch gizmo**: a large screen-space move/rotate/scale gizmo; tap and drag accuracy
      with fingers measured on the inner and cover screens.
- [ ] **S4 Editor app setup and idle cost**: an editor-specific Kiln plugin set; render only when
      something changes; idle GPU/battery/heat compared with continuous rendering.
- [ ] **S5 Process death**: autosave to app-private storage plus a session file (camera,
      selection, mode, undo history); test with Developer options → "Don't keep activities".
- [ ] **S6 Fold posture**: Jetpack WindowManager `FoldingFeature` (flat / half-open, hinge bounds)
      through FoundryActivity to Rust; layout reacts to tabletop posture.

## M1 — First usable graybox editor

- [ ] Project browser: new, open, recent, rename, duplicate, delete-to-archive; autosave
- [ ] SAF export/import of a project folder
- [ ] Perspective and top-down orthographic views of the same document; view presets; grid; axes
- [ ] Touch camera: two-finger orbit/pan/pinch, one-finger select; double-tap to focus
- [ ] Shape library (8 primitives); tap-to-place and drag-to-place with grid/surface snapping
- [ ] Selection; touch gizmo for move/rotate/scale; world/local; snapping increments 0.01–50 m
- [ ] Inspector: name, transform, primitive parameters, exact numbers (scrub or type)
- [ ] Hierarchy with groups; rename, duplicate, delete
- [ ] Command system: validated commands, undo/redo, compound transactions, drag coalescing,
      bounded history that survives process death (docs/COMMANDS.md arrives with it)
- [ ] Unfolded layout (side panels) and folded layout (bottom sheet); fullscreen viewport
- [ ] Version and diagnostics screen
- [ ] Sample graybox level; docs/USER_GUIDE.md
- [ ] Acceptance: the 16 checks in the master spec §39 on the Fold, and a 47 m test-yard blockout
      built entirely on the phone that survives a kill and restart

## M2 — Construction toolkit

- [ ] The other 14 primitives (hemisphere, capsule, cone, pyramid, prism, torus, wedge, arch,
      pipe, floor, ceiling, column, window frame, cuboid presets)
- [ ] Walls (drawn), rectangular and polygon rooms, corridors, floors and ceilings
- [ ] Door and window insertion, wall junctions, stairs generator
- [ ] Multiple floors: active floor, hide/ghost/isolate, elevation; layers
- [ ] Tile painting; prefabs (nested, linked, overrides); duplicate/array tools; align and measure
- [ ] Acceptance: recreate Black Fold's Kessa 200 m blockout

## M3 — Materials, assets and game integration

- [ ] Simple materials (base colour, texture, metallic, roughness, emissive, tiling); presets
- [ ] glTF/GLB import (with the +Z → -Z turn); texture import
- [ ] Lighting and Kiln look presets
- [ ] Component registry with schemas; Black Fold component pack
- [ ] Export validation (refuse or flag what Black Fold can't run: see BLACK_FOLD_INTEGRATION)
- [ ] Standalone loader crate + fixtures; Black Fold loads a Foundry single-floor map
      (needs a data-driven map loader in Black Fold: separate, authorized work)

## M4 — GitHub publishing

- [ ] Sign-in (GitHub App device flow; token in Android Keystore) or a pasted fine-grained PAT
- [ ] Pick repo, branch, folder; preview changes; commit to a new branch; open a PR
- [ ] Conflict detection by base commit; never force-push; Actions status and release links

## M5–M7 (re-plan after M3)

Terrain and large worlds, voxel generation and destruction authoring, procedural generation,
CSG and mesh editing, downloadable assets, analytics import, optional MCP relay and wireless link,
material graphs, animation, visual scripting, gameplay preview, plugins, layout customization.
