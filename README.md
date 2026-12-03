# Foundry

**Shape worlds. Build games.** A touch-first 3D level editor for Android, made for the
Samsung Galaxy Z Fold 7, and the level editor for the Kiln engine and its games (first: Black Fold).

> **Status: Milestone 0** (build pipeline and device experiments). The app installs, draws a
> built-in graybox level from its document and shows build and screen diagnostics. Editing
> arrives in Milestone 1. See [docs/ROADMAP.md](docs/ROADMAP.md).

## Install on the phone

1. Install [Obtainium](https://github.com/ImranR98/Obtainium).
2. Add app → `https://github.com/BDoan/Foundry` → turn on **Include prereleases** → Add.
3. Install. Obtainium offers every new build after that.

Or download the APK from the newest [release](https://github.com/BDoan/Foundry/releases).

## How it's built

- **Rust** core (`crates/foundry-core`): the level document, primitives, meshes and save files,
  with no engine in it.
- **Kiln / Bevy 0.20.1** for drawing, touch, fold awareness and Android plumbing (`app/`).
- **GitHub Actions** builds and signs the ARM64 APK on every change; no computer needed.

Docs: [architecture](docs/ARCHITECTURE.md) · [roadmap](docs/ROADMAP.md) ·
[decisions](docs/DECISIONS.md) · [file format](docs/PROJECT_FORMAT.md) ·
[Android build](docs/ANDROID_BUILD.md) · [testing](docs/TESTING.md) ·
[handoff](docs/HANDOFF.md)

Kiln (the engine) is a private repository; Foundry's CI checks it out with a read-only token.

## License

MIT OR Apache-2.0 (Foundry's own code). Kiln is not covered by this repository.
