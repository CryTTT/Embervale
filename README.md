# Embervale

A native Windows fantasy dueling game built in Rust. Bevy 0.15.3 schedules gameplay and manages player entities. Macroquad handles the window, input and rendering. Sculta 0.4.6 exports the embedded 3D meshes.

## Play

Run Embervale.exe. Select a mode and choose **Practice vs Bot** to play immediately. Matches open in first person and have no time limit. F5 or V cycles through first person, chase view and front view. The buttons beside the name switch heroes. Click the name to edit it.

**Host Server** starts a multiplayer plaza on TCP port 39815. Friends choose **Join Server** and enter the reachable host address displayed in the plaza. On one PC, use 127.0.0.1 for a second client. A private LAN address works only on that network or a connected private network. Internet play requires a reachable host. No public matchmaking service is bundled.

The host can also run Embervale.exe --server as a standalone process. The protocol uses plain TCP, guest names and unencrypted text chat. Use a trusted network. Closing the host ends its session.

In the plaza, press M to select a mode and R to queue. Both players must select the same mode. Press F near another player to challenge them, or P to select a player. Accept with Y or decline with N.

After a match, press **R** to replay against the bot or request a rematch with your opponent. Both online players must agree. Press **Enter** to return to the plaza instead. Use the same build on both PCs for rematches.

| Action | Input |
| --- | --- |
| Move and aim | WASD and mouse |
| Mouse sensitivity | Minus or plus |
| Sprint or sneak | Ctrl or double W, Shift to sneak |
| Jump | Space |
| Attack | Left click |
| Block or draw bow | Hold right click, release to shoot |
| Select slot, inventory, drop | 1–9 or wheel, E, Q |
| Change camera | F5 or V |
| Chat and player list | T or Enter, Tab |
| Fullscreen, sound, menu | F11, B, Esc |

## Duel practice

The bot waits for movement, a jump, an attack or a guard input. Looking around is safe. Each of the ten hearts represents 10 HP. A normal sword hit costs 6 HP, a falling critical costs 9, and a fully charged arrow costs 10. Both players recover 5 HP per four seconds without taking damage. The recovery clock restarts on damage.

Aim at the opponent with the crosshair. Each left click attempts a strike. A successful sprint hit spends the sprint bonus. Hold Ctrl and briefly release and press W again, tap S, or briefly block and release to set up the next sprint hit. Holding guard reduces damage and prevents repeated strikes. Time a falling hit for a critical. A half-second damage window prevents repeated equal hits. A stronger hit during that window deals the difference.

This is Embervale's original combat model with 100 HP and custom equipment balance. It is tuned for a classic 1.8-style feel. Use matching builds for multiplayer.

## Build and verify

Use a Windows Rust toolchain with the appropriate system linker and Windows libraries. The compiled game includes its assets and requires no separate model editor.

    cargo test --release --locked
    cargo build --release --locked
    .\target\release\embervale.exe --smoke
    .\target\release\embervale.exe --network-test

The smoke test checks movement, sprinting, jumping, swinging and blocking, and captures all four animated character previews, camera, sky and fullscreen frames in the current directory. The network test runs a server and two clients on loopback and checks chat, a direct challenge, movement, hits, both results and a mutually accepted rematch.

To regenerate models with Sculta on PATH, run .\Build-Models.ps1 and rebuild.

## Collaboration

Codex maintains gameplay, networking, server simulation, movement, input, matchmaking, and engine integration on main. Gemini develops graphics, animation, terrain, lighting and assets in the separate gemini/graphics worktree. Keep renderer changes in src/graphics.rs, dedicated graphics modules, models/ and assets/. Coordinate changes to shared types, module registration, dependency files or build scripts before editing. Codex integrates reviewed milestones into main. Never force-push.

The renderer receives an interpolated Hero. Position uses Y up. Gait accumulates from horizontal travel in radians. A blocked axis stops contributing to movement. Use matching client and server builds. The live menu draws the same models as the arena. See [COLLABORATION.md](COLLABORATION.md) for the local mailbox.
