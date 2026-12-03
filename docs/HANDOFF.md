# Foundry: session handoff

_Last updated: 2026-12-03 HST (session 1: **M0a, the build pipeline**). Read this first, then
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
- **Owner setup done** (2026-12-03): `KILN_TOKEN` secret (fine-grained, Kiln only, Contents
  read-only) added, Foundry made public. Obtainium entry: asked for, not yet confirmed.
- **Released:** `foundry-v0.1.3` (first APK; panel separators showed as empty boxes) and
  `foundry-v0.1.5` (PR #1: plain ASCII panel). APK ~95 MB (Black Fold's is ~100 MB: normal for
  Kiln apps). CI: APK build ~12–14 min, core tests ~1 min.
- **Checked here:** 19 core tests, 2 app tests (`cargo test -p foundry --lib`), `cargo check`
  (Kiln compiles warning-free), lavapipe captures `overview` and `room`: the room, doorway,
  pillars, cover, stairs, ramp and ball draw on the 1 m / 5 m grid with sun shadows; the panel
  reads cleanly after PR #1.
- **Next:** confirm the first APK installs via Obtainium and a second build updates over it
  (M0a's exit), then **M0b spike S1 (lifecycle)** with its checklist below.

## Device checklists

### M0a: first install (owner)

1. Obtainium → Add app → `https://github.com/BDoan/Foundry` → Include prereleases → Add → Install.
2. Open Foundry. Expect: a graybox room on a grid, Kiln's HUD top-left, the Foundry panel at the
   bottom with "Foundry 0.1.N" and "Kiln bd7afc1".
3. Drag, pinch, twist: the camera moves. Touches on the panel don't move it.
4. Fold the phone, use the cover screen, unfold again: still there, panel's Screen line changes.
5. Home, wait 10 s, come back: still there.
Record: build number, PASS/FAIL per step, anything odd (a screenshot helps).

### S1: lifecycle (next session builds what it needs, if anything)

1. Home and back, 20 times quickly.
2. Fold/unfold 20 times (with the app open on the inner screen first, then the cover screen).
3. Rotate the cover screen both ways; rotate the inner screen.
4. Split screen with another app, resize the divider.
5. Lock the phone for a minute, unlock.
6. Open the app switcher, swipe Foundry halfway, come back.
PASS = no crash, no black screen, camera where it was.

## Open issues

- Obtainium install of 0.1.3 and the update to 0.1.5 not yet confirmed by the owner.
- Bootstrap: the first commit and the CI fix after it went straight to `main` (empty repo, then
  no working build to protect; a PR build would have been cold-cached twice). From now on:
  branch → PR → merge when green.
- CI run 1 failed at "Check out Kiln" (no secret yet); run 2 (manual) failed because cargo-ndk
  sets its own `--message-format`. Fixed by filtering source lines from the log instead.
- Not yet seen on the phone: everything (no APK has been installed yet).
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
