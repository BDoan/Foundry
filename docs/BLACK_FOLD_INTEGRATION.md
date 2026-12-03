# Black Fold integration

Black Fold (BDoan/Black_Fold, private) is Foundry's first target game: a top-down military
shooter on Kiln. Foundry reads it as a reference only. This page records what the game can load
today and what Foundry must check before exporting. Full component definitions come in M3, from
the game's source at that time.

## What the game has (read 2026-12-03, Black Fold session 11, Kiln pin `bd7afc1`)

- Maps are **built in Rust code**, not loaded from files: the 47 m test yard and Old Town Kessa
  at four spacings (200, 300, 300+ with extra cover, 400 m), picked on the pick screen.
- A map gives the game: bounds (a square half-size), War Zone spawn and respawn, raid spawn,
  extraction exits (name, position, radius, seconds, flare), loot crates with tiers 1–5, guard
  patrol beats (with veterans), ordered War Zone objectives, rival entry points, a rich zone,
  named districts, ring-road centre lines and width, vehicle pads, lane centre lines, and the
  pieces it draws.
- Pieces have a kind (wall, sill/window, low wall, stall, crate, crate stack, barrier, sandbags,
  container, tree, tower, statue, fountain, headstone, stub), a **2D centre and size**, and an
  optional building number (buildings fade together when the camera is behind them).
- Collision and cover are **axis-aligned 2D rectangles with a height** (smoke blocks sight only).
  Navigation is a ground grid built from those rectangles.
- Houses: 3 m walls, 0.4 m thick, 1.6 m doors, 1.4 m windows with 1 m sills, no roofs yet.

## What that means for export (M3)

A Foundry level can be loaded by Black Fold, once it has a data-driven map loader, only within this
subset. The exporter **refuses or flags** anything outside it; it never flattens or approximates:

| Foundry has | Black Fold today | Export |
|---|---|---|
| Boxes, walls, doorways on the ground | 2D rectangles + height | OK if rotation is a multiple of 90° |
| Any other rotation | not supported | flagged (needs rotated colliders in the game) |
| Cylinders, spheres, ramps, stairs | not walkable / no shape | flagged, or exported as a box blocker only if the owner opts in per object |
| Several floors, bridges, basements | ground plane only | flagged (needs 3D navigation) |
| Voxel/destruction settings | planned in the game | metadata only, flagged as not yet functional |

The Foundry → Black Fold loop also needs work in Black Fold itself (a map loader that reads the
exported file); that is a separate, owner-authorized task, planned for M3.
