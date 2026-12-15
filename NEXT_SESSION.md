# Embervale handover

## Current workspace

- Native Windows game at `C:\Users\user\Documents\Codex\2026-12-12\m\work\native`.
- GitHub repository `CryTTT/Embervale`; active branch `codex/embervale-polish`; releases go to `main`.
- Packaged executable at `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`. The desktop shortcut opens this file.
- Build and release steps, the output path, and checked-in screenshots are recorded in `docs/RELEASING.md` and the root `README.md`.
- Latest shared code commit: `62be89c` (`Release Embervale 0.5.0`), pushed to `main` and `codex/embervale-polish`. The 0.5.0 GitHub release is still pending its clean package, smoke checks and uploaded tag.

## Work in progress

The v0.5.0 source commit replaces the last 64 stone/oak/rope inventory caps with unlimited supply, adds a gait-driven first-person build hand, softens combat impact audio, improves Creative island and cube surfacing, and adds gameplay screenshots and the release guide. A release is not published until its clean package passes the release checks and GitHub has tag `v0.5.0`. Do not stage the TEAM junction or unrelated reserved art.

## Explicit user goals after this release

The user wants Creative Build to become a large open world that can be explored well past the current three islands. This is not complete yet. The current build scene has a square 44 m meadow and movement clamps inherited from the duel arena. Hills and pines are rendered beyond the walkable square. Future work needs continuous terrain collision, removal of the arena movement clamp for Creative only, saved chunks or another open-world save model, and interactive objects such as trees, water or shoreline activities. Coordinate terrain art changes with Antigravity and reuse one deterministic height function for both rendering and player collision. Preserve duel and Sky Trail bounds.

The user also wants the held block to track the first-person hand correctly while moving, lower-irritation combat audio, and useful free sound creation options. Current code animates the hand and block together with the gait, and softens the procedural hit mix. A test with real movement and direct user listening is still needed. Adobe Firefly currently offers a free daily allowance and WAV export for sound-effect generation. Check current terms before shipping its output. Do not include downloaded sounds without recording their creator and license.

## Creative Build controls and save

- Right-click places a cube on the targeted face. Left-click breaks only player-placed cubes.
- WASD and mouse move and aim, Space jumps, Shift allows a careful walk to ledges, 1–3 or wheel selects Stone, Oak or Rope, E opens the material picker.
- The HUD says unlimited for each type. The build region is still spatially bounded pending the open-world work above.
- C returns to the start. E or Escape closes the material screen. V/F5 switches first/rear view. Z toggles persistent auto-sprint. N toggles temporary auto-run. U/Y undo/redo.
- Local build saves to `%LOCALAPPDATA%\Embervale\creative.json`. The current format is validated, bounded to the present build region, and does not synchronize online. Undo keeps 64 edits in memory.

## Implementation notes

The application uses Rust, Bevy 0.15.3 for simulation scheduling and Macroquad/miniquad for input and rendering. Creative collision and placement share solid cubic deck bounds. Internet duels remain private host-and-invite rooms over the relay. There is no persistent public lobby or permanent server.

Previously measured at 1280×720 on Intel Iris Xe: a fixed 839-frame duel averaged 16.71 ms and ran at 59.9 FPS after spatial view culling, compared with 27.58 ms and 36.3 FPS before. Treat this as a single-machine reference, not a cross-device guarantee.

## Antigravity ownership

See the latest `TEAM/messages/*.md` handover. Antigravity owns `src/graphics/valley.rs`, `src/graphics/valley.frag`, `assets/valley/` and new `assets/world/` visual work on its own branch. Codex owns gameplay, Creative saves, input and UI, screenshots, package and release. Do not edit the other agent's branch or merge into main without coordinating here.

## Package command

```powershell
Set-Location -LiteralPath 'C:\Users\user\Documents\Codex\2026-12-12\m\work\native'
. .\tools\Use-WorkspaceRust.ps1
$env:EMBER_REQUIRE_SKINS = '1'
.\Publish-Game.ps1 -Destination ..\..\outputs -LocalProfile -Internet
```

Read `docs/RELEASING.md` before creating a tag. It documents `tools/package_windows.py`, the upload script in the parent checkout, the staging folder and exact release URLs.
