# Testing

## Automated

| What | Where | Runs in CI |
|---|---|---|
| IDs, document validation (duplicates, missing parents, loops, bad transforms/shapes) | `foundry-core` | tests.yml |
| Save/load: exact round trip, deterministic bytes, short floats, unknown fields kept, newer formats refused | `foundry-core::io` | tests.yml |
| Primitives: defaults valid, meshes outward-facing with unit normals, bounds match parameters, stand on y = 0, climb toward -Z | `foundry-core::primitive`, `geometry` | tests.yml |
| Document → Bevy mesh conversion; panel labels; shadow span fitted to the view (side-on, top-down, horizon, ordered bounds) | `app` | local (needs Kiln) |
| The app compiles for Android, APK signed, library and package present | android.yml | every APK build |

Local commands (Kiln at `./kiln`, checked out at `KILN_REV`):

```sh
cargo test -p foundry-core
cargo check -p foundry
cargo test -p foundry --lib    # Linux deps: pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

Screenshots on a machine without a GPU (lavapipe): install `mesa-vulkan-drivers xvfb`, then
`KILN_CAPTURE=shots xvfb-run -s "-screen 0 1280x1024x24" cargo run -p foundry --profile capture`
writes `shots/overview.png`, `shots/room.png` and `shots/low.png` (zoomed in, looking across the yard:
every box, the ball and the room must have shadows). Screenshots don't replace the phone.

## On the Fold 7 (the owner)

Every milestone and spike has a numbered checklist in HANDOFF. Record PASS/FAIL there with the
build number shown on the panel. Things only the phone can confirm: fold/unfold and resume
survival, keyboard behaviour on both screens, gizmo accuracy with fingers, idle heat and battery,
process-death recovery, a new build installing over the old one.
