# Embervale continuation notes

## Current release

Embervale is a Windows native Rust game using Bevy 0.15.3 to schedule its simulation and Macroquad/miniquad for input and rendering. The active source checkout is `work/native` on `codex/embervale-polish`; GitHub `main` receives the verified release commits. Check `git status` and the latest `TEAM/messages` before editing.

Version 0.4.0 adds a local Creative Build sandbox, a geometric valley terrain pass, and a three-character selection roster. The build mode uses three solid islands, a finite stock of stone, oak and rope pieces, adjacent placement, removal/refunds, a placement outline, and collision that supports walking, jumping and landing. It is a local prototype and does not save or synchronize building. `assets/valley/README.txt` records the two new CC0 texture sources.

The duel modes still use the existing authoritative 120 Hz world simulation. Reach, fishing-rod interruption, hotbar rebinding, animation choreography, parkour collision and internet relay checks were improved in the commits immediately before this release. The saved Auto-sprint switch (Z) requests the same forward sprint as holding Ctrl. The temporary Auto-run switch (N) also supplies a forward input. Keep them independent.

## Build and play

From `work/native` in PowerShell, initialize the portable toolchain if needed and build/test with the local rig assets:

```powershell
. .\tools\Use-WorkspaceRust.ps1
$env:EMBER_REQUIRE_SKINS = "1"
cargo test --release --locked
cargo build --release --locked
```

For the verified Windows package and multiplayer checks, run:

```powershell
. .\tools\Use-WorkspaceRust.ps1
.\Publish-Game.ps1 -Destination ..\..\outputs -LocalProfile -Internet
```

Play `m\outputs\Embervale.exe`. On the title screen choose **Creative Build**. WASD and mouse move and aim, Space jumps, 1–3 or scroll selects a material, right-click places and left-click removes. Hold either button to repeat. Use E for the material inventory, C to return to the first island and Esc for the menu. V switches between first person and rear chase in the sandbox. The three duel activities also support front view, internet rooms and chat.

## Best next improvements

1. Run and inspect the new `Creative-Build.png` capture at normal resolution. Check the block outline, held piece, island spacing, camera start point and exposed seams. Fix any scene or control mismatch before expanding the sandbox.
2. Let players save and reopen a local build. Add a bounded, versioned file format with validation before considering network building.
3. Move build state into the host-authoritative network protocol only after a basic place/remove/save flow is stable. Validate range, inventory, collision, packet rate, player capacity and disconnect cleanup on the host.
4. Improve terrain detail and lighting. The current valley is a hand-built height mesh with diffuse textures, procedural ridges, tree geometry and a lake. The downloaded normal maps are not currently used. Add a stable tangent or triplanar normal mapping path, more realistic tree silhouettes and shadows, then capture a side-by-side performance report.
5. Continue combat work from observable measurements: check sword ray and three metre reach while moving, sprint resets, rod interrupts, knockback height, bot spacing and latency over the relay path. Avoid balance changes without an in-game repro and a regression test.
6. Revisit the missing permanent public lobby, moderation, account system and production hosting only when the product and privacy policy are defined. Current online rooms are private invite rooms hosted by one player; the host has to remain online.

## Limitations to keep visible

- Creative Build is a single-player local prototype. It is not persistent, shared or a Bed Wars mode.
- The custom renderer is not a modern PBR pipeline. The landscape and animation pass are a foundation, not equivalent to Black Myth: Wukong or a large studio production.
- The GitHub source archive omits local Mixamo FBX files and baked rigs. Build from source with the matching local character pack or use the downloadable Windows release.
- Review ignored and untracked files before staging. During the last pass, `assets/favicon.svg`, `assets/keep/canopy.png`, `assets/keep/wall_normal.png` and `bake_canopy.py` were reserved for another contributor and were intentionally left untouched.
