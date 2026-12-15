# Embervale handover

## Current workspace

- Native Windows game at `C:\Users\user\Documents\Codex\2026-12-12\m\work\native`.
- GitHub repository `CryTTT/Embervale`; active branch `codex/embervale-polish`; releases go to `main`.
- Packaged executable at `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`. The desktop shortcut opens this file.
- Build and release steps, the output path, and checked-in screenshots are recorded in `docs/RELEASING.md` and the root `README.md`.
- Published release: [`v0.5.0`](https://github.com/CryTTT/Embervale/releases/tag/v0.5.0), tagged at tested source commit `aae0449887268527892c2e0d31568dad0f6114cf` on `main` and `codex/embervale-polish`.
- The current development branch is version `0.6.0`; its valley and terrain changes are pushed to GitHub source but have not been packaged or released.
- Compiled local 0.6.0 development executable: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\target\release\embervale.exe`. Run this build to try the new terrain movement. `m\outputs\Embervale.exe` is still the published 0.5.0 build.
- Release ZIP: `C:\Users\user\Documents\Codex\2026-12-12\m\release-staging\Embervale-Windows-x64.zip`. Its SHA-256 is `1a21dbc24dca05ed3e43a20e7201b6058d76c70df3bddca3a456babd6977595d`.
- Latest handover messages are in `C:\Users\user\Documents\Codex\2026-12-12\m\work\Embervale-Team\messages`. Antigravity last acknowledged the handoff from `9ee20bc`; sync its in-progress valley branch from the latest `origin/main` before integrating. Read the newest mailbox note for current shared terrain API details.

## Work in progress

The published v0.5.0 includes unlimited stone/oak/rope, gait-driven first-person build-hand movement, softer procedural impact audio, improved Creative block surfacing, pines, shadows, screenshots and the release guide. The Windows release passed 97 tests plus smoke, audio, profile, direct-room and internet-relay checks. The installed executable hash is in `outputs/Build.txt`. Do not stage the local mailbox or unrelated reserved art.

## Incomplete user goals for the next update

The user wants Creative Build to become an expansive open world. The v0.5.0 release has a 44 m spawn meadow, but its generated valley is visible to a radius of 144 m. The current development branch adds a shared terrain height function, hillside movement and placement, and Creative-only removal of the duel arena clamp. These changes are not part of the release yet. The world is still bounded at the rendered ridge, trees do not have trunk collision or chopping, and the lake has no swimming interaction. Continue terrain expansion toward 512 m with Antigravity and keep its valley renderer on the shared height API. Preserve duel and Sky Trail bounds.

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
