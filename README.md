# Embervale

[**Download the Windows game**](https://github.com/CryTTT/Embervale/releases/latest/download/Embervale-Windows-x64.zip) · [All releases and checksums](https://github.com/CryTTT/Embervale/releases)

Extract the ZIP, open the Embervale folder and double-click **Embervale.exe**. The Windows x64 release includes the full characters, animations, game audio and arena. The GitHub **Code → Download ZIP** option is for developers and contains source files only.

A native Windows fantasy dueling game built in Rust. Bevy 0.15.3 schedules gameplay and manages player entities. Macroquad handles the window, input and rendering. Blender 4.5 exports the skinned character meshes and animations. Sculta supplies some smaller props.

## Play

Open **Embervale.exe** and check the build number next to Quit. Choose a duel mode, a practice level and **Practice duel**. The bot waits until you move, jump, attack or guard. Looking around is safe. Select **Explore lobby** to practice movement without an opponent. Matches have no time limit.

| Action | Input |
| --- | --- |
| Move and aim | WASD and mouse |
| Sprint | Hold left Ctrl with W or tap W twice. Imported profiles with J bound to sprint also accept J. |
| Sneak and jump | Left Shift and Space |
| Attack | Left click |
| Guard, draw or reel | Right click. Release a drawn bow to shoot. |
| Select slot, inventory, drop | 1–9 or mouse wheel, E, Q |
| Change camera | F5 or V cycles first person, chase and front view |
| Chat and player list | T or Enter, Tab |
| Fullscreen, sound, menu | F11, B, Esc |
| Replay or leave after a duel | R for rematch, Enter for lobby |

### Tune the camera

Open **Controls** or press **Esc**. Drag sensitivity from 0% to 200%, or use minus and plus in play for fine adjustments. Reset returns the slider to 100%. Change the vertical field of view with the two buttons next to its value. **Fixed FOV** prevents changes while sprinting or drawing the bow. The hand and item have independent framing.

**Import 1.8 settings** reads local camera preferences on request. It converts sensitivity, field of view, inversion, view bobbing, dynamic FOV and the J sprint binding. **Use custom** switches back to your earlier controls. The two profiles are stored separately in `%LOCALAPPDATA%\Embervale\controls.json`. The game does not send these settings to other players. Run `Embervale.exe --match-1.8` to refresh the imported profile from legacy local settings.

### Duel practice

Classic uses **1** for the sword, **2** for the bow and **3** for the fishing rod. A rod contact interrupts movement without dealing damage. In the other modes the primary item is in slot **1**. New profiles start on **Duelist**. Press **Esc** during a practice match to change difficulty without losing progress. The bot has the same health, damage and movement rules as you. Each swing must pass the normal aiming test and a shorter horizontal distance limit, measured between the two players at impact.

| Practice level | Sword distance limit | Windup before contact |
| --- | ---: | ---: |
| Rookie | 2.48 m | 202 ms |
| Duelist | 2.64 m | 174 ms |
| Veteran | 2.84 m | 141 ms |
| Pro | 2.90 m | 133 ms |

Step away during the windup to make a swing miss. **Last contact** shows the last incoming sword distance or identifies a ranged hit. A rod can interrupt you from beyond sword range.

Aim the crosshair at the other player. Each click tests the eye ray against their selection box within three metres. A sprint hit spends forward momentum. Holding the sprint key resumes sprinting on the next movement tick. Double-tap sprinting requires another tap after a sprint hit. Releasing and pressing W also helps control distance. The server advances movement at 120 Hz with 20 Hz reference timings. **Low lift** gives a short backward step with about 27 cm of lift and no extra launch on a midair hit. **Classic 1.8** uses stronger vertical impulses. Choose a profile before practice or hosting. The host decides in multiplayer.

The red bars show your health at the lower left and the opponent's at the top. Each player starts with 100 HP. Normal sword strikes deal 6, falling criticals 9, and a full bow shot 10. After a hit there is a half-second damage window. A stronger hit during that window only deals its excess. Players recover 5 HP after four seconds without damage and every four seconds thereafter. Two consecutive hits start a combo display. A counterhit, simultaneous trade or two seconds without another hit ends the streak. Combos do not multiply damage.

The results compare both players' damage, clean hits, longest combo and equipment-specific actions. A partial follow-up can increase total damage without adding a new combo hit. Embervale uses original characters, arenas and balance. A local control match cannot reproduce a remote server's latency or combat plugins.

### Multiplayer and Sky Trail

Choose **Host server** to open a plaza. Friends choose **Join server** and enter the reachable host address. The default port is TCP 39815. Enter 127.0.0.1 on a second copy on the same PC. A private LAN address works within that network or a connected private network. Guests use unverified display names and plain TCP chat. Use a trusted network. There is no hosted public service.

In the plaza press **M** to choose a mode, **R** to queue or cancel, **F** to challenge someone nearby, or **P** to pick a player. **Y** accepts and **N** declines. Both players must accept a rematch. Chat works in the plaza and duels. Esc pauses solo practice. Online matches keep running. A dedicated host can run `Embervale.exe --server`, optionally with `--classic-kb`.

Choose **Sky Trail** or press **G** in the lobby. Follow the arrows through 120 jumps with a checkpoint every ten. **C** returns to a checkpoint or restarts after the finish. Falling keeps your queue. Joining a match or returning to the plaza with **G** clears your run.

## Build and verify

Use a Windows Rust toolchain with a system linker and the required Windows libraries. For the detailed characters, bake the local assets first as described below. From a configured PowerShell session run the packaging script.

```powershell
.\Publish-Game.ps1 -Destination .\dist -LocalProfile
```

The script requires the detailed character pack. It runs release tests, stages the game, checks both host profiles on loopback and verifies the installed binary hash. It keeps the prior executable under `target/package-check`. Omit `-LocalProfile` for default screenshots. If the output device is unavailable the game can still run silently.

Individual diagnostics are `--smoke`, `--test-profile`, `--network-test`, `--audio-test`, and `--benchmark`. Run them in a writable directory. The benchmark records gameplay frame times in `bench-report.txt`. `--capture-demo` writes a scripted 15-second 1280×720 RGBA recording at 30 fps and a stereo WAV track. Allow 1.7 GB for the intermediate recording. Run `.\Build-Models.ps1` with Sculta on PATH to regenerate the original prop models.

## Collaboration

Codex maintains gameplay, networking, server simulation, movement, input, matchmaking, and engine integration on main. Gemini develops graphics, animation, terrain, lighting and assets in the separate gemini/graphics worktree. Keep renderer changes in src/graphics.rs, dedicated graphics modules, models/ and assets/. Coordinate changes to shared types, module registration, dependency files or build scripts before editing. Codex integrates reviewed milestones into main. Never force-push.

The renderer receives an interpolated Hero. Position uses Y up. Gait accumulates from horizontal travel in radians. A blocked axis stops contributing to movement. Use matching client and server builds. The live menu draws the same models as the arena. See [COLLABORATION.md](COLLABORATION.md) for the local mailbox.

## The forest keep

The courtyard is modeled in Rust. Materials use [Stone Floor](https://polyhaven.com/a/stone_floor), [Mossy Stone Wall](https://polyhaven.com/a/mossy_stone_wall) and [Medieval Wood](https://polyhaven.com/a/medieval_wood). The horizon combines [Alps Field](https://polyhaven.com/a/alps_field) and [Kloppenheim 06 Pure Sky](https://polyhaven.com/a/kloppenheim_06_puresky). These environment assets are from [Poly Haven](https://polyhaven.com/license).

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
