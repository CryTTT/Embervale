# Embervale

[**Download the Windows game**](https://github.com/CryTTT/Embervale/releases/latest/download/Embervale-Windows-x64.zip) · [All releases and checksums](https://github.com/CryTTT/Embervale/releases)

Extract the ZIP, open the Embervale folder and double-click **Embervale.exe**. The Windows x64 release includes the full characters, animations, game audio and arena. The GitHub **Code → Download ZIP** option is for developers and contains source files only.

A native Windows fantasy dueling game built in Rust. Bevy 0.15.3 schedules gameplay and manages player entities. Macroquad handles the window, input and rendering. Blender 4.5 exports the skinned character meshes and animations. Sculta supplies some smaller props.

## Play

Open **Embervale.exe** and check the build number next to Quit. Choose a duel mode, a practice level and **Practice duel**. The bot waits until you move, jump, attack or guard. Looking around is safe. Select **Explore lobby** to practice movement without an opponent. Matches have no time limit.

| Action | Input |
| --- | --- |
| Move and aim | WASD and mouse |
| Toggle auto-sprint | **Z**, the **Auto-sprint** button on the title screen, **Controls** or **Esc**. Hold W to sprint, release to stop. The setting is saved. |
| Toggle auto-run | Press N in play or on pause. S backs up and W + S stops. Releasing both resumes the run. Respawning, switching activities or starting a round clears it. |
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

**Auto-sprint (Z)** works like holding Ctrl while moving forward, including diagonal movement. Sneaking, guarding, drawing a bow and the brief recovery after a hit still apply. It works in the lobby, on Sky Trail, in Creative Build and in duels. **Auto-run (N)** also holds forward for you. Switch it off if you want to stop when you release W.

**Import 1.8 settings** reads local camera preferences on request. It converts sensitivity, field of view, inversion, view bobbing, dynamic FOV and the J sprint binding. **Use custom** switches back to your earlier controls. The two profiles are stored separately in `%LOCALAPPDATA%\Embervale\controls.json`. The game does not send these settings to other players. Run `Embervale.exe --match-1.8` to refresh the imported profile from legacy local settings.

### Duel practice

Classic starts with **1** for the sword, **2** for the fishing rod and **3** for the bow. Press **E** in the lobby or a duel. Drag items, click two slots, or hover over an item and press a number to move it. Press **E** to close. Each mode remembers your order on this computer. The wheel cycles through occupied slots. A rod contact interrupts movement without dealing damage. In the other modes the primary item is in slot **1**. New profiles start on **Duelist**. Press **Esc** during a practice match to change difficulty without losing progress. The bot has the same health, damage and movement rules as you. Each swing must pass the normal aiming test and a shorter horizontal distance limit, measured between the two players at impact.

| Practice level | Sword distance limit | Windup before contact |
| --- | ---: | ---: |
| Rookie | 2.48 m | 202 ms |
| Duelist | 2.64 m | 174 ms |
| Veteran | 2.84 m | 141 ms |
| Pro | 2.90 m | 133 ms |

Step away during the windup to make a swing miss. In practice, **Last hit** compares your most recent contact with the rival's. Each sword distance is measured from the attacker's eyes to the first point on the selection box at impact. The shared limit is 3.00 m. The gap between the two centres can be larger, especially after knockback. Ranged hits appear by name.

Aim the crosshair at the other player. Each click tests the eye ray against their selection box within three metres. A sprint hit spends forward momentum. Holding the sprint key resumes sprinting on the next movement tick. Double-tap sprinting requires another tap after a sprint hit. Releasing and pressing W also helps control distance. The server advances movement at 120 Hz with 20 Hz reference timings. **Low lift** gives a short backward step with about 27 cm of lift and no extra launch on a midair hit. **Classic 1.8** uses stronger vertical impulses. Choose a profile before practice or hosting. The host decides in multiplayer.

The red bars show your health at the lower left and the opponent's at the top. Each player starts with 100 HP. Normal sword strikes deal 6, falling criticals 9, and a full bow shot 10. After a hit there is a half-second damage window. A stronger hit during that window only deals its excess. Players recover 5 HP after four seconds without damage and every four seconds thereafter. Two consecutive hits start a combo display. A counterhit, simultaneous trade or two seconds without another hit ends the streak. Combos do not multiply damage.

The results compare both players' damage, clean hits, longest combo and equipment-specific actions. A partial follow-up can increase total damage without adding a new combo hit. Embervale uses original characters, arenas and balance. A local control match cannot reproduce a remote server's latency or combat plugins.

### Play together over the internet

Everyone should use the same version. Download the release ZIP, extract it, and start **Embervale.exe**. Both players need an internet connection that can reach the room relays. The host does not need to configure a router or share an IP address.

1. The host opens **Host online** from the main menu. Leave Embervale open while friends are playing.
2. Copy the private invite from the room screen. Send it directly to each friend you trust.
3. Friends choose **Join online**, press **Paste invite** or Ctrl+V, then choose **Connect**. They can paste the code into the field if clipboard access is unavailable.
4. After everyone appears in the plaza, press **T** to chat, **P** to see players or **F** to challenge the nearest player. Press **R** to queue for the selected duel. A player must accept a direct challenge with **Y**.

Anyone who has the private invite can join the room while its host is running the game. Keep the invite private. Up to 16 players can be in a room. Closing the host game ends the room, and its next invite is different. Embervale has no account system or permanent public lobby. Network play requires the game to reach the public Iroh relay service. Connection speed and availability depend on each player's internet and that service. The game tests direct peer connections first and relays traffic when needed. The connection status and round-trip time are shown in the plaza.

### LAN or direct address

Choose **LAN** from the main menu to host an unlisted local server or enter its address. Embervale uses TCP port 39815 by default. The address 127.0.0.1 works for a second copy on the same computer. A private LAN address works on the same network. To host a public direct TCP server, allow inbound TCP port 39815 on the host firewall and router, then share the public address and port. Windows may ask permission the first time a host opens its server. Only allow the game on a network you trust. Direct LAN chat is not encrypted. For internet play between friends, the invite flow avoids manual port forwarding.

### Sky Trail

Choose **Sky Trail** or press **G** in the lobby. Follow the arrows through 120 jumps with a checkpoint every ten. **C** returns you to the latest checkpoint or restarts after the finish. Falling keeps your queue. Joining a match or pressing **G** to return to the plaza ends your run.

### Creative Build

Select **Creative Build** on the title screen. Stone, oak and rope-bound blocks are unlimited. Build bridges, stack walls or fill the marked islands. Placement is limited by the size of the local build area, not by an item count.

| Action | Input |
| --- | --- |
| Place a cube | **Right-click** the top, side or underside of a nearby surface. You can also build on the meadow. |
| Break a cube | **Left-click** a block you placed. The foundations and meadow are permanent. Block supply stays unlimited. |
| Build or break repeatedly | Hold the corresponding button. Each edit uses the face under your crosshair. |
| Choose material | **1–3**, mouse wheel, or **E** for the material inventory. Each material shows **∞**. |
| Undo / redo | **U** / **Y** or the pause menu. Up to 64 edits are remembered while the game is open. |
| Start over | **Esc → Clear build… → Clear all blocks**. Undo also restores a cleared build. |
| Return to the starting island | **C** or **Esc → Return to island** |
| Switch camera | **V** or **F5** alternates between first person and rear chase while building. |

To build a level bridge, turn around to face the island you're standing on and hold **Shift + S** until you stop at the edge. Look almost straight down at the exposed side. When **Level bridge** appears, keep backing up and hold **right-click**. Aiming at the top face builds upward instead. A green outline shows the next one-metre cube. Red means the position is blocked, beyond the boundary or out of stock. You can reach up to five metres. Building is local to this computer.

Creative autosaves after you place, remove, undo, redo or clear blocks. Open **Creative Build** again to continue. One local build is stored at `%LOCALAPPDATA%\Embervale\creative.json`. Close the game before copying that file to back it up or transferring it to another PC. Save warnings appear below the material count and in the pause menu. If the file is unreadable or has been changed by a second copy of the game, the game keeps your edits in memory and preserves the file on disk. Creative builds are single-player. Internet duels and chat use separate rooms.

### Screenshots from the Windows build

These captures come from the executable build, not concept art. Their full-size versions live at `docs/screenshots/` and are included in the Git repository.

![Starting island with unlimited materials and the placement preview](docs/screenshots/creative-build.png)

![A seven-block oak bridge between two solid islands](docs/screenshots/creative-bridge.png)

![Creative pause menu with auto-sprint and build controls](docs/screenshots/creative-menu.png)

![First-person duel with the character's animated hand and sword](docs/screenshots/duel-first-person.png)

## Build the game from source

### Play from the GitHub release

Use the **Windows x64 ZIP** under [Releases](https://github.com/CryTTT/Embervale/releases/latest). GitHub's **Code → Download ZIP** is only the game source. The Windows game is included in a separate release asset. Extract the download before launching it. The release includes the full character rigs and animation clips, icon, fonts, textures and sky as part of the game. A Rust toolchain, Blender and Mixamo files are not required to play.

### Build from source

The game targets Windows x64. Install the Rust toolchain version 1.91 or later, Visual Studio C++ build tools or an equivalent Windows linker, and the native Windows audio development libraries required by CPAL. Run all commands from the native game directory. To recreate the detailed character build, obtain the local Mixamo assets and bake the character pack as described below. Players can use the GitHub release without obtaining these build assets.

From a Windows PowerShell with the toolchain and required native libraries configured, run the packaging script.

~~~powershell
.\Publish-Game.ps1 -Destination .\dist -LocalProfile
~~~

The script requires the character pack listed below. It runs the release checks and captures the game before replacing the destination copy. It tests both LAN combat profiles and hashes the resulting executable. `-LocalProfile` adds a camera-profile check, and `-Internet` checks a two-client relay room. See [the release guide](docs/RELEASING.md) for the Git commands and exact paths.

To check an internet invite, relay connection and full online duel before you package, add the PowerShell switch **-Internet**. That test disables direct network paths and checks the private invite, plaza chat, match challenge, sword contact, final score, rematch and disconnect. The public relay must be reachable. The resulting test does not create a public room or publish an invite. The script saves its screenshots and verification files under target/package-check. Windows releases bundle the skinned asset pack, so the packaged release script checks embedded assets. If the output audio device is unavailable, the game still runs silently.

Individual diagnostics are **--smoke**, **--test-profile**, **--network-test**, **--online-test**, **--internet-test**, **--audio-test** and **--benchmark**. Run them in a writable directory. **--internet-test** verifies real Iroh relaying with direct paths disabled. **--online-test** also permits direct connections. The benchmark records gameplay frame times in **bench-report.txt**. **--capture-demo** writes a scripted 15 second, 1280 by 720 recording at 30 fps and a stereo WAV track. Allow about 1.7 GB for its intermediate recording. Build-Models.ps1 requires Sculta on PATH to regenerate the original prop models.



Iroh encrypts peer traffic end to end. The game host still runs the simulation and can read plaza chat. Internet connections first attempt a direct path. This can reveal your public IP address to other room participants. If traffic travels through an Iroh relay, that relay can observe connection metadata such as participant IP addresses, connection times and data volume. The game does not send voice chat. Player names are unverified and this game does not provide moderation. Share private invites only with people you trust, and avoid posting personal information in chat. See [Iroh privacy details](https://docs.iroh.computer/deployment/security-privacy) and [Iroh relay service information](https://www.iroh.computer/blog/v1).

## How it works

The game uses Rust and Bevy for its simulation and player entities, Macroquad and miniquad for the window and rendering, and Blender-baked glTF character rigs for the release actors. Solo practice and each host run the same 120 Hz combat simulation. An online host makes the official decisions about movement, hits, items, damage, match state and rematches, then streams the world to connected players. Participants send controls rather than positions. A room allows up to 16 players and rejects more than 320 control packets per second from one client. The guest applies remote snapshots for smooth display.

The invite is a private room code. It contains an endpoint key, a relay choice and an independent random room secret. The online transport uses encrypted QUIC. The invite expires when its room closes. A separate optional LAN mode uses TCP port 39815. The release is Windows x64.

## Environment and character credits

The original courtyard and valley terrain are modeled in Rust. Environment textures use [Stone Floor](https://polyhaven.com/a/stone_floor), [Mossy Stone Wall](https://polyhaven.com/a/mossy_stone_wall), [Medieval Wood](https://polyhaven.com/a/medieval_wood), [Alps Field](https://polyhaven.com/a/alps_field), [Kloppenheim 06 Pure Sky](https://polyhaven.com/a/kloppenheim_06_puresky), [Aerial Grass Rock](https://polyhaven.com/a/aerial_grass_rock) and [Rock Face 03](https://polyhaven.com/a/rock_face_03), available under the [Poly Haven CC0 license](https://polyhaven.com/license). The diffuse textures and their source links are documented in `assets/valley/README.txt`.

The game presents three selectable Mixamo characters with shared animation clips. Adobe's [Mixamo FAQ](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) describes permitted use in personal, commercial and nonprofit projects. Keep the asset downloads for your own build. Font attributions and Rust dependency licenses are included in the Windows ZIP under Licenses. The repository's root assets include the font license files.

## Build the full character pack

On a machine using the portable Windows GNU toolchain in this project's parent folder, run `. .\tools\Use-WorkspaceRust.ps1` from the repository in each new PowerShell session before using Cargo or Publish-Game. This loads the matching Rust, MinGW and import libraries just for that shell. If you use an installed Rust toolchain, skip this step.

A checkout without local rig files can still compile, but it uses the procedural fallback characters. The released ZIP includes four skinned actors and ten animation clips, already baked into its executable. The GitHub source archive omits Mixamo character files and the locally generated rig pack. This keeps these asset downloads out of the repository.

Obtain FBXs from [Mixamo](https://www.mixamo.com/) using an Adobe ID. Their downloads are free. Use FBX Binary at 30 fps without keyframe reduction. Keep the FBXs and generated rigs directory local. Players downloading the game do not need to install Blender or Mixamo.

* Use the five Default Character motion-only downloads listed below.
* Export Sword And Shield Slash with skin on Paladin J Nordstrom, Erika Archer, Vanguard By T. Choonyung and Ninja, in that order. Name them Sword And Shield Slash (1).fbx through Sword And Shield Slash (4).fbx.
* On Ninja, download Sword And Shield Idle (76 intervals), Left Strafe (20), Right Strafe (20), Running Backward (19) and Standing Aim Overdraw (113) without skin. Keep the original filenames.
* Run the following in a configured build shell. Blender writes the character pack to rigs/. The FBXs remain outside the game folder.

~~~
powershell
& "$env:LOCALAPPDATA/Programs/Blender/blender-4.5.9-windows-x64/blender.exe" -b --factory-startup --python-exit-code 1 -P bake_rigs.py -- "$env:USERPROFILE/Downloads"
$env:EMBER_REQUIRE_SKINS="1"
cargo test --release --locked
cargo build --release --locked
~~~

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

## Troubleshooting

**The relay cannot be reached.** Check that Embervale is allowed to connect to the internet on your active network. Some school, workplace, guest and restricted networks block peer connection services. Try another trusted network if you can. Copy a fresh invite after the host has a room open.

**The invite is invalid or the versions differ.** Both players should extract the same current Windows release ZIP and run the included Embervale.exe. Ask the host to copy and resend the code from the active room screen. Closing the host game ends the invite.

**Ctrl+V does not paste.** Click Paste invite. You can also type or paste the full invite into the field, then select Connect.

**The audio device is unavailable.** Embervale can still run silently. Press B to toggle game sound.

For connection problems that continue on more than one trusted network, attach the game version and the displayed connection error to a GitHub issue. Do not include a private invite, chat log or home IP address.
