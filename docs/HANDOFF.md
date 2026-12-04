# Foundry: session handoff

_Last updated: 2026-12-03 HST (session 3: **shadows cut off at the top of the screen, fixed**). Read this first, then
AGENTS.md. The plan is docs/ROADMAP.md; decisions are docs/DECISIONS.md._

## TL;DR for the next session

- **Session 1 (2026-12-03): M0a.** The owner approved the plan ("Go") after the feasibility
  research and the decision list (DECISIONS, 2026-12-03). Built:
  1. Workspace: `crates/foundry-core` (no Bevy/Kiln) + `app` (crate `foundry`), `KILN_REV` =
     `bd7afc1` (Black Fold's pin), Kiln at `./kiln` (gitignored), Cargo.lock seeded from Kiln's.
  2. `foundry-core`: `Id` (UUID), `Level`/`Entity`/`Floor`/`Layer`/`Project`, `Transform`
     (glam, metres, +Y up, -Z forward), 8 primitives (box, plane, cylinder, sphere, ramp, stairs,
     wall, doorway) with validation and mesh generation (`MeshData`: CCW, unit normals, UVs in
     metres), deterministic JSON save/load with `format_version`, unknown-field preservation,
     newer-format refusal; `sample::test_yard()` (fixed IDs, every shape). **19 tests pass.**
  3. App: `kiln::app` + `RtsPlugin` (view-only camera), `EditorDocument` resource holding the
     test yard, `level_view` (document → Bevy meshes, graybox colours, 1 m/5 m grid texture),
     `panel` (bottom panel: Foundry version, Kiln rev, commit, level, live screen size/scale/
     posture; a `GameButton` so its touches don't pan the camera). Capture shots `overview`, `room`.
  4. `android/`: own Gradle project; `FoundryActivity extends com.bdoan.kiln.MainActivity`
     (compiled from the Kiln checkout); app ID `com.bdoan.foundry`; productivity category, no
     mic permission; amber cube icon; Kiln's sideload key.
  5. CI: `tests.yml` (foundry-core, no secret), `android.yml` (APK, apksigner/package checks,
     pre-release on `main`, full release on `m*` tags, PR artifacts, `ci-logs` on failure).
  6. Docs: README, AGENTS, CLAUDE, ROADMAP (milestone checklist + timeline), DECISIONS,
     ARCHITECTURE, PROJECT_FORMAT, ANDROID_BUILD, TESTING, ENGINE_INTEGRATION,
     BLACK_FOLD_INTEGRATION, RELEASE_NOTES. COMMANDS, PERFORMANCE and USER_GUIDE arrive with
     their features (M1 / S4 / M1).
- **Session 2 (2026-12-03): first device test.** The owner installed 0.1.5 **directly from the
  release (they don't use Obtainium)** and sent a 1:51 screen recording. First-install checklist:
  all PASS (results below). They asked for no sound: "The music and sounds are unnecessary."
  New `app/src/quiet.rs` switches off Kiln's music pad, wind bed and button clicks at startup
  (+1 app test). Install docs now lead with the direct APK link.
- **Session 3 (2026-12-03): shadow cut-off.** The owner's 27 s recording of 0.1.7 (silent build,
  commit 38d7242): "something at the top of the screen cutting through the shadows when I move the
  camera". Cause: Kiln's RTS camera sets the sun's cascades for an overhead strategy view (they end
  at a fixed multiple of the zoom distance, ~14 m at 5 m zoom), but Foundry zooms to 3 m where the
  view is side-on and the top of the screen shows ground 25 m+ away or the horizon, so every shadow
  past that line vanished and the line moved with the camera. Not a Kiln bug (right for RTS games),
  so the fix is Foundry's: new `app/src/shadows.rs` runs after Kiln's camera and fits the span to
  the ground on screen (near = half the nearest ground in view, sharpest cascade still ends just past
  the focus, far = 10% past the farthest ground, capped at the preset's shadow distance, 110 m on
  High; never shorter than Kiln's own). +8 app tests (11 total) and a new capture shot `low`
  (before/after checked on lavapipe: in 0.1.7's span the ball and boxes 10-15 m away had no shadows).
- **Owner setup done** (2026-12-03): `KILN_TOKEN` secret (fine-grained, Kiln only, Contents
  read-only) added, Foundry made public. No Obtainium: the owner installs each APK directly.
- **Released:** `foundry-v0.1.3` (first APK; panel separators showed as empty boxes) and
  `foundry-v0.1.5` (PR #1: plain ASCII panel). APK ~95 MB (Black Fold's is ~100 MB: normal for
  Kiln apps). CI: APK build ~12–14 min, core tests ~1 min.
- **Checked here:** 19 core tests, 2 app tests (`cargo test -p foundry --lib`), `cargo check`
  (Kiln compiles warning-free), lavapipe captures `overview` and `room`: the room, doorway,
  pillars, cover, stairs, ramp and ball draw on the 1 m / 5 m grid with sun shadows; the panel
  reads cleanly after PR #1.
- **Next:** the owner checks the shadow fix (checklist below). The 0.1.7 video shows the silent
  build running; whether it installed as an update over 0.1.5 (M0a's exit) is still to confirm.
  Then **M0b spike S1 (lifecycle)** with its checklist below.

## Device checklists

### M0a: first install (owner)

1. Obtainium → Add app → `https://github.com/BDoan/Foundry` → Include prereleases → Add → Install.
2. Open Foundry. Expect: a graybox room on a grid, Kiln's HUD top-left, the Foundry panel at the
   bottom with "Foundry 0.1.N" and "Kiln bd7afc1".
3. Drag, pinch, twist: the camera moves. Touches on the panel don't move it.
4. Fold the phone, use the cover screen, unfold again: still there, panel's Screen line changes.
5. Home, wait 10 s, come back: still there.
Record: build number, PASS/FAIL per step, anything odd (a screenshot helps).

**Result, 0.1.5 (2026-12-03), all PASS:** 1 installed directly from the release (not Obtainium);
2 room, HUD and panel as expected (panel: 875x971 dp, 1968x2184 px, scale 2.25, unfolded);
3 pan, pinch (3 m to ~150 m) and twist all move the camera, a drag on the panel doesn't;
4 folding moved the app to the cover screen and it carried on (a fold stops Samsung's screen
recorder, so no video of it); 5 Home, 10 s, back: scene and camera kept.
Seen in the recording: Kiln's music loop and wind (now off); a steady 59 fps (VS60), render 75%
(1476x1638), GPU ~10 ms/frame (main ~5, SSAO ~2, bloom ~1) for 15 graybox objects; thermal
headroom 0.61 -> 0.87 and status T0 -> T1 within 1:42 of continuous 60 fps rendering. **That's
S4's baseline:** the High preset's SSAO/bloom and rendering when nothing moves cost heat for an
editor. Kiln's HUD shows `0.00M tris` (its counter doesn't count Foundry's meshes) and the
RTS camera can be zoomed right against a wall until it fills the screen (fine for M0; M1's
editor camera replaces it).

### M0a exit: update over 0.1.5 (owner)

1. Open the newest release's direct APK link, install it over 0.1.5 (no uninstall).
2. Open Foundry. Expect: panel shows the new build number, the test yard, **no music or sounds**
   (tap ALL/VS60/HIGH too: no click).
Record: build number, PASS/FAIL per step.

### Shadow fix (owner)

1. Install the new build over 0.1.7.
2. Pinch in all the way (the view tips toward the horizon) and pan and twist around the yard.
   Expect: the walls, boxes, ball, ramp and stairs keep their shadows out to the far side of the
   yard; no line sweeping across the top of the screen.
3. Pinch all the way out and back in: shadows stay put (no flicker as the zoom changes).
Record: build number, PASS/FAIL per step; a short recording if anything still cuts.

### S1: lifecycle (next session builds what it needs, if anything)

1. Home and back, 20 times quickly.
2. Fold/unfold 20 times (with the app open on the inner screen first, then the cover screen).
3. Rotate the cover screen both ways; rotate the inner screen.
4. Split screen with another app, resize the divider.
5. Lock the phone for a minute, unlock.
6. Open the app switcher, swipe Foundry halfway, come back.
PASS = no crash, no black screen, camera where it was.

## Open issues

- Shadow edges near the focus show a small stair-step (two offset edges) in the 0.1.7 video:
  probably shadow-map texels and the blend between two cascades. Cosmetic; S4 (editor render settings)
  decides the editor's shadow quality.
- The fitted shadow span assumes nothing visible lies below the ground under the camera. Basements
  (M2 floors) will need the lowest floor's height in `shadows.rs`.
- An update installing over a previous build is not yet seen on the phone (0.1.5 was a fresh
  install).
- Bevy's audio output stays open (silent) because Kiln adds its audio plugins unconditionally;
  closing it needs a configurable Kiln plugin set (S4).
- Bootstrap: the first commit and the CI fix after it went straight to `main` (empty repo, then
  no working build to protect; a PR build would have been cold-cached twice). From now on:
  branch → PR → merge when green.
- CI run 1 failed at "Check out Kiln" (no secret yet); run 2 (manual) failed because cargo-ndk
  sets its own `--message-format`. Fixed by filtering source lines from the log instead.
- Not yet seen on the phone: S1-S6, the silent build.
- Kiln's HUD says "KILN 0.1.N" with Foundry's build number (it reads the same `KILN_VERSION`).
  Harmless; S4's editor plugin set decides whether Kiln's HUD stays.
- The bottom panel sits 28 dp above the screen edge to clear the gesture bar; real insets come
  in S2/S6.

## How to check CI

See docs/ANDROID_BUILD.md ("Checking CI from a Claude session"). Release tags are
`foundry-v0.1.<run>`; direct APK link:
`https://github.com/BDoan/Foundry/releases/download/foundry-v0.1.<run>/foundry-0.1.<run>.apk`.

## Session log

- **1 (2026-12-03):** M0a pipeline (above). Runs: #1 failed (no secret yet), #2 failed
  (cargo-ndk vs `--message-format`), #3 released 0.1.3, #4 PR #1, #5 released 0.1.5.
- **2 (2026-12-03):** first device test of 0.1.5 (screen recording + answers): all PASS. Owner
  doesn't use Obtainium (docs updated). Editor made silent (`quiet.rs`). Local build needs
  Rust >= 1.97.1 (Bevy 0.20.1's minimum; CI's `stable` is newer).
- **3 (2026-12-03):** owner's 0.1.7 video: shadows cut off along a moving line at the top of the
  screen. Kiln's RTS shadow span is too short for the editor's close, side-on view; `shadows.rs`
  fits the span to what's on screen. 11 app + 19 core tests pass; lavapipe before/after captures.
