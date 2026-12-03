# Android build

Everything runs on GitHub Actions (`.github/workflows/android.yml`); no computer is needed.

## What CI does

1. Checks out Foundry, then **Kiln** at the commit in `KILN_REV` into `./kiln` using the
   `KILN_TOKEN` secret (fine-grained token: Kiln only, Contents read-only).
2. Installs JDK 17 (Temurin), Rust stable with `aarch64-linux-android`, `cargo-ndk`; caches Rust
   (Swatinem/rust-cache) and Gradle.
3. `cargo ndk -t arm64-v8a -P 31 build --release --lib -p foundry` (log filtered: compiler
   messages keep file, line and text but not source lines, since Kiln is private) with
   `KILN_VERSION=0.1.<run>`, `FOUNDRY_KILN_REV`, `FOUNDRY_COMMIT` stamped in (shown on the panel).
4. Strips `libfoundry.so` for the APK; keeps the unstripped copy (gzipped) for crash addresses.
5. `android/gradlew assembleRelease -PkilnDir=… -PversionCode=<run> -PversionName=0.1.<run>`
   (retried up to 4 times for flaky Maven downloads).
6. Verifies: `apksigner verify`, `libfoundry.so` present, package `com.bdoan.foundry`.
7. Publishes: push to `main` → pre-release `foundry-v0.1.<run>`; tag `m*` → full release; PRs →
   a 7-day artifact. Notes start with the direct APK link.
8. On failure, the last 400 log lines go to the `ci-logs` branch.

## Android project (`android/`)

- AGP 8.4.0, Gradle 8.6, GameActivity 4.4.0, appcompat 1.6.1 (same as Kiln; Bevy 0.20.1's own
  Android example). compileSdk/targetSdk 34, minSdk 31, arm64-v8a only.
- `FoundryActivity` (`com.bdoan.foundry`) extends Kiln's `com.bdoan.kiln.MainActivity`, compiled
  from `kiln/android/app/src/main/java`. `BuildConfig` is generated in `com.bdoan.kiln` because
  MainActivity reads `BuildConfig.KILN_LIB` (= `foundry`).
- Manifest: handles orientation/size/density/keyboard config changes itself (fold and unfold
  don't restart it), `adjustNothing` soft input (Kiln reports the keyboard height instead),
  resizable, `fullUser` orientation, productivity category, no microphone permission.
- Signing: Kiln's sideload keystore from the private checkout (DECISIONS, 2026-12-03).

## Owner setup (one time, on the phone)

1. Fine-grained token: github.com → Settings → Developer settings → Fine-grained tokens →
   Generate. Repository access: only **Kiln**. Permissions: **Contents: Read-only**.
2. Foundry → Settings → Secrets and variables → Actions → New secret `KILN_TOKEN` = the token.
3. Nothing to install: each release's notes start with the direct APK link. (Obtainium works
   too, with **Include prereleases**; the owner installs directly.)

If the token expires, builds fail at "Check out Kiln": make a new token and replace the secret.

## Checking CI from a Claude session

```sh
git ls-remote origin | grep foundry-v      # a new tag = that build succeeded and was released
git fetch origin ci-logs && git show origin/ci-logs:README.md   # on failure: step outcomes
git show origin/ci-logs:build-rust.log     # also build-gradle.log, verify.log
```

The session's GitHub API access also works (`curl https://api.github.com/repos/BDoan/Foundry/actions/runs`).
