# Decisions

A dated log. The owner's own words in quotes where possible. Newest last.

## 2026-12-03: the plan (after the feasibility research)

The owner answered the research report's decision list ("1–4 Yes, 5–15 Default") and three
follow-ups. In short:

| # | Topic | Decision |
|---|---|---|
| 1 | M1 scope | A reduced first editor (ROADMAP, M1). Floors, layers and prefab fields exist in the save format from day 1; their tools come in M2. |
| 2 | Order | Device experiments (M0b spikes S1–S6) before features. |
| 3 | UI | Bevy UI + Feathers (Bevy 0.20). bevy_egui only for diagnostics. A native Android UI overlay only if the keyboard spike fails. |
| 4 | Android code | A small Android layer is fine. **Written in Java, not Kotlin** (see below). |
| 5 | Kiln coupling | Foundry pins Kiln by commit (`KILN_REV`). `foundry-core` has no Bevy or Kiln. Kiln changes go through Kiln PRs. |
| 5a | Kiln fixes | "Open a Kiln PR": if a phone test shows a bug that must be fixed in Kiln, Claude opens a Kiln PR for the owner to merge. Black Fold's pin is untouched. |
| 6 | Visibility | Foundry is **public** (unmetered build minutes; Obtainium needs no token). Kiln stays private. |
| 6a | Merging | "Merge when CI passes": every green `main` build is a pre-release; broken builds are reverted. |
| 7 | Format | Deterministic pretty JSON, one file per level, UUIDs, `format_version`, unknown fields kept, explicit migrations. BSN and GLB are export targets only. |
| 8 | Axes | Metres, right-handed, +Y up, -Z forward (Bevy/Kiln). glTF turned at import/export. |
| 9 | Storage | App-private storage; Storage Access Framework for import/export/backups; no broad storage permission. |
| 10 | Releases | `main` → pre-release; milestone tags (`m0`, `m1`...) → full release. |
| 11 | Cover screen in M1 | View, select and inspect only. |
| 12 | Black Fold | M3, single-floor maps; needs a data-driven map loader in Black Fold (separate, authorized task). |
| 13 | GitHub auth (M4) | Personal GitHub App with device flow; token in Android Keystore. Fallback: a fine-grained PAT. |
| 14 | Claude / MCP | Deferred. "Git as the bus": Claude edits level JSON in PRs; Foundry pulls and validates. |
| 15 | Assets | Poly Haven (with credit) and ambientCG in-app in M6; Kenney and Quaternius by manual import; provenance per asset. |
| 16 | Stylus | Dropped: the owner's Fold 7 (latest One UI) has no S Pen support. Bluetooth mouse/keyboard: best effort. |
| 17 | Pace | Daily sessions (5+ a week), each ending in an APK to test. |

## 2026-12-03: after the first device test (0.1.5)

- **No sound.** "The music and sounds are unnecessary." Foundry switches off Kiln's music pad,
  wind bed and button clicks at startup (`app/src/quiet.rs`). Closing Bevy's audio output
  altogether waits for S4's editor plugin set.
- **Direct installs.** "I installed 0.1.5 directly. I don't use Obtainium." Releases keep working
  with Obtainium, but every release message gives the direct APK link, and update tests mean
  installing the new APK over the old one.

## 2026-12-03: M0a technical choices (Claude)

- **Kiln revision: `bd7afc1`**, the commit Black Fold pins. Levels authored in Foundry then draw
  with the same engine build the game uses; Kiln's newer commits (parallax self-shadowing,
  occlusion ramps) aren't needed by the editor yet. Move it on purpose.
- **Build like Black Fold**: Kiln checked out at `./kiln` with the `KILN_TOKEN` secret, path
  dependency, `cargo-ndk` + Gradle, same tool versions (AGP 8.4, GameActivity 4.4.0, NDK latest,
  JDK 17, minSdk 31, targetSdk 34). Proven on this phone by Kiln's games.
- **Foundry has its own Gradle project** instead of Kiln's shared wrapper, so it can have its own
  activity, manifest and icon. It compiles Kiln's `MainActivity.java` from the checkout and
  `FoundryActivity` extends it, so Kiln's text field (soft keyboard with suggestions and swipe
  typing, keyboard height), frame pacing and lifecycle work unchanged. The generated `BuildConfig`
  keeps Kiln's namespace (`com.bdoan.kiln`) because MainActivity reads it; the app ID is
  `com.bdoan.foundry`.
- **Java instead of Kotlin** for the Android layer: Kiln's activity is Java, and adding the Kotlin
  Gradle plugin buys nothing for ~100–300 lines. Same role as decision 4.
- **Signing with Kiln's sideload key** (from the private checkout). No new secret for the owner,
  and the same key every build so updates install over each other. The key file never enters
  this public repo. If Kiln ever goes public, or before Foundry stores GitHub tokens (M4), move to
  a Foundry-only key held in Actions secrets (an update across keys needs a reinstall, so do it
  before M4, with a project export first).
- **Not a "game"**: no `isGame`/game category (Samsung's Game Launcher and its game tuning leave
  Foundry alone), no microphone permission.
- **M0a draws with Kiln's full game setup plus its overhead (RTS) camera.** It's the known-good
  path on the Fold. Spike S4 replaces it with an editor-specific plugin set (render only on
  change, no game HUD buttons) once each piece is understood.
- **Public logs**: the Rust build log drops the source-code lines of compiler messages (file,
  line and message stay), so Kiln's code never appears in this public repo's Actions logs.
  (`--message-format=short` was the first try; cargo-ndk sets its own format.)
- **Tests split**: `tests.yml` runs `foundry-core`'s tests with no secret (the app member is left
  out of the workspace for that run); `android.yml` compiles the app.
