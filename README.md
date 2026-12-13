# Embervale

A native Windows fantasy dueling game built in Rust. Bevy 0.15.3 schedules gameplay and manages player entities. Macroquad handles the window, input and rendering. Blender 4.5 exports the skinned character meshes and animations. Sculta supplies some smaller props.

## Play

Run Embervale.exe. Select a mode and choose **Practice vs Bot** to play immediately. Matches open in first person and have no time limit. F5 or V cycles through first person, chase view and front view. The buttons beside the name switch heroes. Click the name to edit it.

Open **Controls** on the title screen or press **Esc** in a match to drag the mouse sensitivity slider. It runs from 0% to 200% on a cubic scale. Reset returns it to 100%. Your preferences are stored in `%LOCALAPPDATA%/Embervale/controls.json`.

Choose **Low lift** (default) for flatter knockback with no extra sprint lift or airborne relaunch. Choose **Classic 1.8** to restore the higher vertical impulses. Choose before entering practice or hosting. The host sets the profile for everyone. Standalone servers use Low lift unless started with `--server --classic-kb`.

**Host Server** starts a multiplayer plaza on TCP port 39815. Friends choose **Join Server** and enter the reachable host address displayed in the plaza. On one PC, use 127.0.0.1 for a second client. A private LAN address works only on that network or a connected private network. Internet play requires a reachable host. No public matchmaking service is bundled.

The host can also run Embervale.exe --server as a standalone process. The protocol uses plain TCP, guest names and unencrypted text chat. Use a trusted network. Closing the host ends its session.

In the plaza, press M to select a mode and R to queue. Both players must select the same mode. Press F near another player to challenge them, or P to select a player. Accept with Y or decline with N.

After a match, press **R** to replay against the bot or request a rematch with your opponent. Both online players must agree. Press **Enter** to return to the plaza instead. Use the same build on both PCs for rematches.

| Action | Input |
| --- | --- |
| Move and aim | WASD and mouse |
| Mouse sensitivity | Controls or Esc slider, minus or plus |
| Sprint or sneak | Ctrl or double W, Shift to sneak |
| Jump | Space |
| Attack | Left click |
| Block or draw bow | Hold right click, release to shoot |
| Select slot, inventory, drop | 1Ã¢â‚¬â€œ9 or wheel, E, Q |
| Change camera | F5 or V |
| Chat and player list | T or Enter, Tab |
| Fullscreen, sound, menu | F11, B, Esc |

## Sky Trail

Choose **Sky Trail** for a solo run, or press **G** in the online plaza. Press **R** to queue before or during a run. A match takes you straight into the arena. The trail has 120 jumps over three ascending circuits. Follow the arrows to the highlighted platform. The golden gates save your progress every ten jumps. Use Ctrl + W to sprint and Space to jump. Release W to shorten a jump.

Falling returns you to the last gate. Press **C** to return manually or restart after finishing. **G** exits to the plaza. Leaving the trail or joining a match clears the run.

## Duel practice

The bot waits for movement, a jump, an attack or a guard input. Looking around is safe. Each of the ten hearts represents 10 HP. A normal sword hit costs 6 HP, a falling critical costs 9, and a fully charged arrow costs 10. Both players recover 5 HP per four seconds without taking damage. The recovery clock restarts on damage.

In Classic Duel, use **1** for the sword, **2** for the bow and **3** for the fishing rod. Right-click with the rod to cast or reel in. A successful cast briefly pushes an unguarded opponent without dealing damage. Switching slots retracts the line. Block with the sword itself.

Aim at the opponent with the crosshair. Each left click attempts a strike. A successful sprint hit spends the sprint bonus. Hold Ctrl and briefly release and press W again, tap S, or briefly block and release to set up the next sprint hit. Holding guard reduces damage and prevents repeated strikes. Time a falling hit for a critical. A half-second damage window prevents repeated equal hits. A stronger hit during that window deals the difference.

Your hearts are above the hotbar and the opponent's health is at the top. A brief diagonal marker confirms a hit. Gold marks a critical. Two consecutive hits start a combo display. A counterhit, simultaneous trade, or two seconds without another hit clears the streak. The counter does not multiply damage.

The host updates knockback velocity at 20 Hz while moving players and checking contact at 120 Hz. A sprint hit adds a push along your aim to the base push away from you. At full draw, arrows leave at 60 world units per second. Use the same build for all players.

This is Embervale's original combat model with 100 HP and custom equipment balance. It is tuned for a classic 1.8-style feel. Use matching builds for multiplayer.

## Build and verify

Use a Windows Rust toolchain with the appropriate system linker and Windows libraries. The compiled game includes its assets and requires no separate model editor.

    cargo test --release --locked
    cargo build --release --locked
    .\target\release\embervale.exe --smoke
    .\target\release\embervale.exe --network-test

The smoke test checks movement, sprinting, jumping, swinging and blocking, and captures all four animated character previews, camera, sky and fullscreen frames in the current directory. It also captures the lobby, rod cast and Sky Trail. The network test runs a server and two clients on loopback and checks queueing on the course, chat, a direct challenge, movement, hits, both results and a mutually accepted rematch.

To regenerate models with Sculta on PATH, run .\Build-Models.ps1 and rebuild.

## Collaboration

Codex maintains gameplay, networking, server simulation, movement, input, matchmaking, and engine integration on main. Gemini develops graphics, animation, terrain, lighting and assets in the separate gemini/graphics worktree. Keep renderer changes in src/graphics.rs, dedicated graphics modules, models/ and assets/. Coordinate changes to shared types, module registration, dependency files or build scripts before editing. Codex integrates reviewed milestones into main. Never force-push.

The renderer receives an interpolated Hero. Position uses Y up. Gait accumulates from horizontal travel in radians. A blocked axis stops contributing to movement. Use matching client and server builds. The live menu draws the same models as the arena. See [COLLABORATION.md](COLLABORATION.md) for the local mailbox.

## The forest keep

The courtyard is modeled in Rust. Its materials use the [Stone Floor](https://polyhaven.com/a/stone_floor) color and normal maps, [Mossy Stone Wall](https://polyhaven.com/a/mossy_stone_wall) and [Medieval Wood](https://polyhaven.com/a/medieval_wood). The surrounding forest uses the [Misty Pines](https://polyhaven.com/a/misty_pines) panorama. All four are from [Poly Haven](https://polyhaven.com/license).

## Full character build

The packaged Windows game contains four skinned actors and ten animation clips. Look for **Paladin** in the menu to identify this version. The first-person rig uses the selected model's hand and forearm. Character skinning runs in the Rust renderer. Multiplayer movement, hits and collision remain authoritative on the host.

To rebuild locally, obtain the FBXs from [Mixamo](https://www.mixamo.com/). Use FBX Binary at 30 fps without keyframe reduction. Keep the FBXs and generated rigs directory local. The build embeds them, so players can launch the executable directly.

* Use the five Default Character motion-only downloads listed below.
* Export Sword And Shield Slash with skin on Paladin J Nordstrom, Erika Archer, Vanguard By T. Choonyung and Ninja, in that order. Name them `Sword And Shield Slash (1).fbx` through `Sword And Shield Slash (4).fbx`.
* On Ninja, download Sword And Shield Idle (76 intervals), Left Strafe (20), Right Strafe (20), Running Backward (19) and Standing Aim Overdraw (113) without skin. Keep the original filenames.
* Run the following in a configured build shell. Blender writes the character pack to `rigs/`. The FBXs remain outside the game folder.

```powershell
& "$env:LOCALAPPDATA/Programs/Blender/blender-4.5.9-windows-x64/blender.exe" -b --factory-startup --python-exit-code 1 -P bake_rigs.py -- "$env:USERPROFILE/Downloads"
$env:EMBER_REQUIRE_SKINS="1"
cargo test --release --locked
cargo build --release --locked
```

## Legacy fallback for checkouts without local assets

Without the local rig pack, the build prints a warning and uses the previous procedural characters. The older motion-only conversion below is optional and does not produce the full characters. In Mixamo use Default Character, FBX Binary, Without Skin, 30 fps and no keyframe reduction. Leave trim and speed at defaults and In Place off. Use these exact variants because the frame ranges in `bake_motion.py` follow their timing.

| Clip | Mixamo description | Frame intervals |
| --- | --- | --- |
| Breathing Idle | Breathing Idle | 298 |
| Walking | Walking With A Swagger | 31 |
| Running | Running With Intention | 21 |
| Standing Jump | Jumping And Landing In Place | 71 |
| Sword And Shield Slash | Sword And Shield Cross Slash | 50 |

Run from the repository root with Python 3.11 and the normal Rust build environment.

```powershell
python -m pip install ufbx==0.0.5
python bake_motion.py "$env:USERPROFILE/Downloads"
cargo build --release --locked
```

Keep FBXs and the generated motion.json local. The game uses limb directions, discards root travel, anchors planted feet and blends the first cut into the sword arm. First-person hands, blocking and bow draw retain their custom poses. Use F5 or V to inspect the full body.
