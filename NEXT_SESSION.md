# Embervale handover

## Current workspace

- Native Windows game at `C:\Users\user\Documents\Codex\2026-12-12\m\work\native`.
- GitHub repository `CryTTT/Embervale`; active branch `codex/embervale-polish`; releases go to `main`.
- Packaged executable at `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`. The desktop shortcut opens this file.
- Build and release steps, the output path, and checked-in screenshots are recorded in `docs/RELEASING.md` and the root `README.md`.
- Published release: [`v0.5.0`](https://github.com/CryTTT/Embervale/releases/tag/v0.5.0), tagged at tested source commit `aae0449887268527892c2e0d31568dad0f6114cf` on `main` and `codex/embervale-polish`.
- Release ZIP: `C:\Users\user\Documents\Codex\2026-12-12\m\release-staging\Embervale-Windows-x64.zip`. Its SHA-256 is `1a21dbc24dca05ed3e43a20e7201b6058d76c70df3bddca3a456babd6977595d`.
- Latest handover messages are in `C:\Users\user\Documents\Codex\2026-12-12\m\work\Embervale-Team\messages`. Antigravity acknowledged the environment handoff from `9ee20bc`; it still needs to sync from the published release baseline before continuing its valley branch.

## Work in progress

The published v0.5.0 includes unlimited stone/oak/rope, gait-driven first-person build-hand movement, softer procedural impact audio, improved Creative block surfacing, pines, shadows, screenshots and the release guide. The Windows release passed 97 tests plus smoke, audio, profile, direct-room and internet-relay checks. The installed executable hash is in `outputs/Build.txt`. Do not stage the local mailbox or unrelated reserved art.

## Incomplete user goals for the next update

The user wants Creative Build to become a large open world that can be explored well past the current three islands. This is not complete yet. The current build scene has a square 44 m meadow and movement clamps inherited from the duel arena. Hills and pines are rendered beyond the walkable square. Future work needs continuous terrain collision, removal of the arena movement clamp for Creative only, saved chunks or another open-world save model, and interactive objects such as trees, water or shoreline activities. Coordinate terrain art changes with Antigravity and reuse one deterministic height function for both rendering and player collision. Preserve duel and Sky Trail bounds.

The held block now moves with the first-person build hand, but get the user to check the feel in a live run. Combat audio is still procedural and was only softened. The user asked about original sound assets. Adobe Firefly, ElevenLabs, Pixabay and Freesound options were shared in chat; wait for WAVs or create original effects and record each asset's license before adding them.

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
