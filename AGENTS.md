# Foundry: rules for AI authors (Claude, Codex, anyone)

Foundry is a touch-first 3D level editor for Android, built for one device: the owner's
**Samsung Galaxy Z Fold 7** (Snapdragon 8 Elite, Adreno 830, Vulkan; inner screen 2184x1968,
cover 2520x1080, 120 Hz; **no S Pen**). It's the level editor for the owner's **Kiln** engine
(private, Rust + Bevy 0.20.1) and its games, starting with **Black Fold**, but its documents
don't depend on Kiln.

The owner has **no computer**. They prompt from the phone, GitHub Actions builds the APK, they
install it from the release's direct link (not Obtainium), and they test on the Fold. So:

- **CI must stay green.** A broken `main` means nothing to test.
- **Every change must be usable or visible in the next APK.** Vertical slices, not scaffolding.
- **No fake features.** No button that does nothing; unbuilt things are absent or clearly marked
  unavailable. Never claim a device behaviour works until the owner has seen it on the Fold.
- **Phone-sized replies.** Lead with what changed and what to try in the next APK.

**Start every session by reading `docs/HANDOFF.md`** (state, open issues, next task). Update it
before you finish. The plan is `docs/ROADMAP.md`; decisions are `docs/DECISIONS.md`.

## Where things live

```
crates/foundry-core/   the document: IDs, Level/Entity/Floor/Layer/Project, primitives, mesh data,
                       deterministic JSON save/load. NO Bevy, NO Kiln (tested on plain Linux in CI)
app/                   the `foundry` crate: the Android/desktop app (Kiln + Bevy). lib.rs has #[bevy_main]
  src/level_view.rs    document -> Bevy meshes (a view; never the source of truth)
  src/panel.rs         build/diagnostics panel
  src/quiet.rs         switches off Kiln's music, wind bed and button clicks (an editor is silent)
  src/shadows.rs       fits the sun's shadow cascades to the ground on screen (Kiln's RTS span is too short
                       for a camera 3 m from its focus looking across the level)
android/               Foundry's Gradle project: FoundryActivity extends Kiln's MainActivity
                       (compiled in from ./kiln), Foundry's manifest and icon, Kiln's sideload key
kiln/                  NOT in git: Kiln checked out (CI) or linked (locally) at the commit in KILN_REV
docs/                  HANDOFF, ROADMAP, DECISIONS, ARCHITECTURE, PROJECT_FORMAT, ANDROID_BUILD,
                       TESTING, ENGINE_INTEGRATION, BLACK_FOLD_INTEGRATION, RELEASE_NOTES
.github/workflows/     android.yml (APK + release), tests.yml (foundry-core tests)
```

## Kiln and Black Fold are read-only

- **Never write to BDoan/Kiln or BDoan/Black_Fold** unless the owner authorizes that specific
  change. Standing authorization (owner, 2026-12-03): when a device test shows a bug that must be
  fixed **inside Kiln**, open a Kiln PR for the owner to merge; then move Foundry's `KILN_REV`.
- Move `KILN_REV` on purpose, in its own commit. It's the same commit Black Fold pins unless
  there's a reason to differ (write it in DECISIONS).
- Kiln's `AGENTS.md` is the engine API reference (Bevy 0.20 notes, budgets). Read it from the
  checkout; don't copy its contents into this public repo.

## This repo is public

Kiln is private. Don't paste Kiln source, its docs or its secrets into Foundry's files, commits,
issues or logs. Describe what Foundry uses from Kiln by module name and behaviour only. CI's Rust
build log drops the source-code lines of compiler messages, so Kiln's code never shows.

## Code rules

- **The document is the source of truth.** Edits change `foundry-core` data through commands
  (M1: validated, undoable, coalesced drags); Bevy entities are rebuilt from it. Never store
  level data only in ECS components.
- Stable UUIDs (`foundry_core::Id`), never Bevy `Entity` numbers, in anything saved.
- Units: metres; right-handed, +Y up, -Z forward (docs/PROJECT_FORMAT.md).
- Saving must be deterministic (same level -> same bytes) and must keep unknown fields.
- Don't upgrade Bevy casually: Kiln pins it; Foundry follows Kiln.
- Follow Kiln's engine rules (main camera without indirect draws, etc.) when spawning cameras.

## Before pushing

```sh
ln -s /path/to/kiln kiln             # Kiln at the KILN_REV commit (git -C kiln checkout $(cat KILN_REV))
cargo test -p foundry-core           # document, save/load, primitives, meshes
cargo check -p foundry               # the app against Kiln + Bevy
cargo test -p foundry --lib          # app unit tests (needs the Linux deps in docs/TESTING.md)
```

## Git and releases

- Owner, 2026-12-03: **merge when CI passes.** Push a branch, open a PR, merge it yourself once
  green; each green `main` build becomes a pre-release with a direct APK link. Revert broken builds.
- Milestone tags (`m0`, `m1`, ...) publish full releases.
- Every release: give the owner the direct APK link,
  `https://github.com/BDoan/Foundry/releases/download/foundry-v0.1.<run>/foundry-0.1.<run>.apk`
  (check the tag exists first: `git ls-remote origin`).
- Small, focused commits with clear messages (the owner reads them on GitHub).
