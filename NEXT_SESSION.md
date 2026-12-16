# Embervale — Anti Gravity project handover

**Updated:** 2026-12-17
**Purpose:** Give the next Anti Gravity/Codex session enough context to continue the actual native game, preserve concurrent work, build and play it, push source changes to GitHub, and publish a verified Windows release.

## 1. Start here

Embervale is a native Windows multiplayer medieval duel game in Rust. It takes inspiration from *Minecraft Java 1.8.9* for PvP behavior and from polished fantasy action games for its presentation. The user wants it to become a social mini-game server with a roaming lobby, online challenges/chat, duels, a waiting parkour course, Creative Build, first- and third-person cameras, fullscreen, and a substantially more polished visual and animation finish.

The authoritative source checkout is:

`C:\Users\user\Documents\Codex\2026-12-12\m\work\native`

GitHub remote: `https://github.com/CryTTT/Embervale.git`
Current Codex branch: `codex/embervale-polish` at `e47c81479a5c03e90696e43535457c059b42ffc1` (pushed; eight commits ahead of `origin/main`).
Current `origin/main`: `99c6f628306a43bd3c4cf85ede8e93134785ee5d`.
Latest **public GitHub release**: `v0.5.0`, source commit `aae0449887268527892c2e0d31568dad0f6114cf`.
The local 0.6.0 build is newer than that release, but is **not a published release**.

Read these first:

1. `README.md` — player controls, modes, online play, build and asset instructions.
2. `docs/MINECRAFT_1_8_PVP_AND_AAA_GAP.md` — what is currently close to 1.8.9, known differences, and a ranked PvP/visual roadmap.
3. `docs/RELEASING.md` — Windows package, verification and GitHub publisher workflow (the version/release status section still describes v0.5.0 and should be updated as part of the next real release).
4. `TEAM/README.md` and the latest `TEAM/messages/*.md` — local coordination with Anti Gravity. The mailbox is **not** version-controlled or automatically synced to other machines; it does not substitute for a Git push.

## 2. Do not confuse the two graphics work areas

The Codex source branch above contains the currently built terrain, pine stands, shadows and valley lake visual. The latest local executable was built from this branch. It includes the modeled arrows and recent audio/combat changes described below.

Anti Gravity also has a separate Git worktree:

`C:\Users\user\.codex\worktrees\gemini-graphics\Embervale`

It is on `gemini/graphics`, HEAD `989dbee5d2bd590b180cb7e4f86e903cddfcdb11`. It has **uncommitted edits** in `src/graphics/valley.rs` and `src/graphics/valley.frag` (last inspected diff: 848 insertions and 133 deletions). These are meaningful, in-progress landscape changes and are not in the latest Codex executable. Preserve them. Do not reset, clean, overwrite, cherry-pick blindly, or stage them from the Codex worktree. Inspect the graphics worktree's own `git status` and diff before editing it. Its `origin/gemini/graphics` tracking point is stale; it reports 46 commits ahead of that tracking point, while its HEAD is only two commits beyond the current `origin/main` ancestry. Compare actual commit IDs before pushing or merging.

The two lines need an explicit integration pass. Codex terrain gameplay uses `src/build.rs::terrain_height(Vec2)` and `WORLD_RADIUS = 143m`; the Codex valley visual mesh reaches 144m. The Antigravity work has its own terrain profile in `valley.rs` and had rendered land to 144m. Agree on one height function/API and ensure visible ground, movement, collisions, block placement and shadows agree before merging. The desired world reach mentioned by the user is around 512m; current bounds are not that large. Keep duel and Sky Trail limits separate from Creative/world bounds.

`TEAM/messages/20261215-175515-194-Codex-terrain-api.md`, `TEAM/messages/20261215-180821-437-Codex-terrain-sync.md`, and `TEAM/messages/20261215-181045-078-Codex-main-update.md` are useful historical terrain coordination notes. The latest Codex update in the mailbox is `20261216-181600-720-Codex-7a5d3921.md`. Re-confirm current ownership with Anti Gravity before shared renderer edits; a mailbox note alone does not prove they received it.

There are also untracked/reserved files in the Codex checkout: `assets/favicon.svg`, `assets/keep/canopy.png`, `assets/keep/wall_normal.png`, `assets/valley/aerial_grass_rock_nor_gl.png`, `assets/valley/rock_face_03_nor_gl.png`, and `bake_canopy.py`. Review and explicitly coordinate these before adding them. Do not run `git add .`; do not stage the `TEAM` junction.

## 3. Latest code, executable and validation status

Latest source commit: `e47c814` — **Replace arrow primitives with modeled projectiles**.
Latest local player executable: `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`
SHA-256: `8EF87D80E096487D47E9602819F857A498BEC8EF53292ABD1C7F93C876648BF4`
Build report: `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Build.txt`
Build command recorded there: `cargo build --release --locked`. It succeeded without warnings. **Automated tests and gameplay smoke were not run on this exact latest build.** Do not describe this binary as release-verified or publish it as-is.

Native Cargo output, when built normally, is `native\target\release\embervale.exe`. The desktop shortcut targets `outputs\Embervale.exe`. The public release ZIP and executable are v0.5.0; its SHA and tested details are recorded in `docs/RELEASING.md`. The README screenshots under `docs/screenshots/` are real Windows gameplay captures, but they are from an earlier verified build and do not show/validate every 0.6.0 change. The most recent output directory is `C:\Users\user\Documents\Codex\2026-12-12\m\outputs`.

Checked-in captures (v0.5.0 verified package; useful visual references, **not** proof of the current 0.6.0 changes):

| Capture | Exact repository path |
|---|---|
| Creative island/build preview | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-build.png` |
| Seven-block bridge | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-bridge.png` |
| Creative pause menu | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-menu.png` |
| First-person duel | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\duel-first-person.png` |

![Creative Build capture](docs/screenshots/creative-build.png)

![Creative bridge capture](docs/screenshots/creative-bridge.png)

![Creative menu capture](docs/screenshots/creative-menu.png)

![First-person duel capture](docs/screenshots/duel-first-person.png)

Recent Codex commits on the branch, after `origin/main`:

- `e481e43` Replace procedural effects with generated sounds
- `806b2eb` Restore audio spatialization constant
- `0df24a5` Quiet sword swing and document 1.8 graphics gap
- `986a515` Align duel hitboxes and audio with Minecraft 1.8
- `71f8169` Remove fishing rod delay and retain hit arrows
- `dfa5fe5` Reduce sword swing cue volume further
- `17be200` Hide local embedded arrows in first person
- `e47c814` Replace arrow primitives with modeled projectiles

## 4. Current game systems and honest limits

### Gameplay and controls

- Native 3D game, first-person, rear chase and front-facing view (F5/V); fullscreen (F11); mouse sensitivity 0–200%, FOV controls and fixed FOV.
- WASD/mouse; Space jump; left Shift sneak; left Ctrl or double-tap W sprint; Z toggles saved auto-sprint; N toggles auto-run. Menu controls and settings are in `README.md`.
- Lobby roam, text chat, player list, player challenges and queueing. A long Sky Trail course has 120 jumps with checkpoints every ten.
- Practice duels offer Rookie, Duelist, Veteran and Pro bots. There are sword, rod and bow items; users can reorder inventory with drag/drop, slot numbers or swaps. Current default Classic kit uses sword, fishing rod and bow.
- Creative Build offers unlimited stone/oak/rope, local autosave, 64-step undo/redo, block place/remove and first-/third-person build views. It is still locally bounded, not infinite Minecraft terrain; saves live at `%LOCALAPPDATA%\Embervale\creative.json` and do not sync online. Trees have no trunk collision/chopping; the lake is currently visual and not a swimming system.

### Online play

- Online multiplayer is private host-and-invite rooms, not a permanent public server browser. Anyone with the private invite can join while the host is running; up to 16 participants. Host closes => room ends. Players should use the same build/protocol.
- Iroh 1.7 encrypted QUIC networking attempts direct peer connections, then relays. Host runs the authoritative simulation; clients send input/control and interpolate snapshots. The current wire protocol is `EV04` (includes embedded arrow state); old protocol builds may not interoperate.
- Lobby has **text** chat. There is no voice chat, accounts, moderation service, permanent global lobby, or managed dedicated server. LAN/direct mode uses TCP 39815; direct internet hosting requires firewall/router setup. For regular friends' online play use the invite relay flow.
- Private invites contain access material. Do not post them publicly. Direct connectivity can expose public IPs to participants; Iroh relay metadata also exists. README has the privacy detail.

### Minecraft 1.8.9 PvP direction and current work

The user says Minecraft Java **1.8.x/1.8.9 combat is the source of truth**, not Minecraft's pixel art. The local installed 1.8.9 jar/source method mapping was already checked; research notes and source links are in `docs/MINECRAFT_1_8_PVP_AND_AAA_GAP.md`. Keep visual/animation improvements independent from tick-level hit rules.

Recent implemented points: no 1.9 attack meter; sword selection uses a 0.6×1.8 player box and 3.0m eye-ray reach with no extra padding; 0.5s hurt resistance/excess-only stronger damage; Classic profile keeps 1.8 sprint knockback and permits sprint + critical together; sprint cancels after hit; sword guard rather than shields; fishing rod has no artificial 0.65s recast delay; arrow impact position is stored in victim-local coordinates for 10 seconds, follows the victim, stays visible on opponents and on the local player in third-person, but is hidden on the local body in first-person. Multiplayer protocol is EV04.

The current minigame deliberately differs in endurance: 100 HP, sword 6 damage (falling crit 9), full bow 10, regen 5 HP after 4 seconds idle, no match timer. That choice was made to let players fight longer; do not call it vanilla health parity. Remaining work includes measured 20 TPS movement acceleration/friction, sprint re-entry/jump impulse, armor and directional guard math, hurt-resistance edge cases, rod impulse, bow gravity/spread/damage, impact/recovery behavior, and per-tick comparison against a controlled 1.8.9 duel. Do not “fix” vertical knockback based on a visual guess—the user previously objected strongly to excessive upward launch. Keep any non-vanilla low-lift profile clearly optional.

### Sound and projectile status

The user supplied 18 WAVs. The game assets are in `assets/audio/` and the mapping/processing details are in `assets/audio/README.md`. Swing gain is currently `0.004`; the player-jump event is not emitted. The user previously complained the swing and jump were too loud, so test the actual current executable and adjust only from actual playback. Do not replace sounds with a loud looping attack cue.

Arrow placeholders were replaced with original OBJ pieces under `models/`: `arrow_shaft.obj`, `arrow_head.obj`, `arrow_fletching.obj`, `arrow_nock.obj`. `src/graphics.rs` applies separate wood/steel/feather/nock materials. This built successfully but the user has not confirmed whether the arrow now looks realistic enough; check in first-/third-person actual gameplay. The opponent should show embedded arrows; the local player's arrows should only be visible in third person.

### Art and animation target

The user wants grounded medieval realism and a polished high-end action-game feel (citing Zelda: Breath of the Wild, Sekiro and Black Myth: Wukong), with a small cast (roughly 2–3 selectable heroes), clearly animated opponents, shadows, a much larger arena and non-janky hit reactions. This is an aspirational quality bar, not a claim that current output matches AAA production. Preserve readable silhouettes and gameplay clarity. Near-term priority: stable locomotion blend (idle/start/stop/strafe/sprint), foot planting, jump/land, guard, varied sword arcs, directional hit recoil and smooth recovery; verify that visual animation never delays or alters combat hit registration. Improve model materials/anatomy, environment detail, contact shadows and lighting with same-angle before/after captures.

## 5. Engine, renderer and code map

Crate: `embervale`, version `0.6.0`, Rust 2021 edition. `Cargo.toml` and `Cargo.lock` are source-of-truth dependency manifests.

- **Bevy 0.15.3** (default features disabled): ECS/game entities and simulation scheduling. This is not currently a Bevy-rendered game.
- **Macroquad 0.4.14 / miniquad**: native window, input, camera, meshes, shaders and scene rendering. Most graphics are custom Rust mesh generation and GLSL files.
- **Iroh 1.7.0 + Tokio**: invite-based online networking and relays; TLS uses `tls-ring`.
- **CPAL 0.16**: audio output; sound assets are embedded from `assets/audio`.
- `serde`, `serde_json`, `postcard`, `lz4_flex`, `glam` and supporting crates: settings/save/network formats/math/compression.

Useful source map:

| Area | Files |
|---|---|
| startup/state | `src/main.rs`, `src/game.rs`, `src/title.rs`, `src/ui.rs` |
| duel/movement/items/AI | `src/game.rs`, `src/game/bot.rs`, `src/game/events.rs`, `src/aim.rs`, `src/hotbar.rs` |
| online/network | `src/online.rs`, `src/net.rs`, `src/net/server.rs`, `src/net/wire.rs`, `src/net/invite.rs`, `src/net/check.rs` |
| build world/save | `src/build.rs`, `src/build/save.rs`, `src/platforms.rs`, `src/course.rs` |
| scene/character rendering | `src/graphics.rs`, `src/graphics/characters.rs`, `rig.rs`, `motion.rs`, `choreography.rs`, `action.rs`, `stance.rs`, `gear.rs`, `viewarm.rs`, `contact.rs`, `shadow.rs`, `sky.rs`, `valley.rs` and adjacent shader files |
| audio/settings | `src/audio.rs`, `src/audio/mixer.rs`, `src/settings.rs` |
| images/model sources | `assets/`, `models/`, generated/local `rigs/` |

## 6. Models, Blender, Mixamo and Sculta

### Characters and animation

The shipped character system is currently Blender-baked Mixamo skeletal data. The release embeds four skinned actors and ten animation clips; the game menu offers a smaller selectable cast. The source exporter is `bake_rigs.py`; Blender is a **build-time content tool**, not required to play a shipped ZIP. Local Blender noted in the README: `C:\Users\user\AppData\Local\Programs\Blender\blender-4.5.9-windows-x64\blender.exe` (Blender 4.5.9). The generated `rigs/` folder contains `actor1.json`…`actor4.json`, `clips.json`, skin maps and detail maps; it is local/ignored source content, not committed Mixamo FBX. A checkout without the local rig pack compiles to procedural fallback actors; the full release pipeline requires `EMBER_REQUIRE_SKINS=1`.

Original FBXs were downloaded from Mixamo (Adobe ID/login may be needed). The root README has the exact animation names, frame ranges, order and export settings. In brief: four `Sword And Shield Slash (n)` skinned character exports (Paladin J Nordstrom, Erika Archer, Vanguard By T. Choonyung, Ninja), five motion-only base clips, plus Ninja idle/strafe/backward/aim clips. Use FBX Binary at 30 fps, no keyframe reduction. Keep downloaded FBXs local; do not commit or redistribute them. The README links Mixamo's usage FAQ. Blender converts bone/mesh coordinates, bakes four weighted mesh influences and materials, normal/specular detail, and sampled animation frames into the runtime rig JSON and PNGs.

Build the rigs in PowerShell (from `native`, with exact FBXs in Downloads as listed in README):

```powershell
& "$env:LOCALAPPDATA/Programs/Blender/blender-4.5.9-windows-x64/blender.exe" -b --factory-startup --python-exit-code 1 -P bake_rigs.py -- "$env:USERPROFILE/Downloads"
$env:EMBER_REQUIRE_SKINS = '1'
cargo build --release --locked
```

If Blender or Mixamo assets are unavailable, keep the baked local data if already present, or use procedural fallback for ordinary source builds. Do not invent missing FBX names; follow the README's table.

### Props and environment assets

`models/*.sculta` are small Sculta text sources. `Build-Models.ps1` runs `sculta eval --strict --out models/<name>.obj` for each source; install Sculta and make `sculta` available on PATH only if regenerating those props. The game loads the generated OBJ assets. Sculta, Blender, and the FBX downloads are not needed to launch the release. Original arrow-part OBJ models are also kept in `models/`.

Terrain, pines and much of the architecture are generated by Rust in Macroquad rather than authored as a Blender scene. Valley diffuse texture credits/URLs are in `assets/valley/README.txt`; Poly Haven sources use CC0. README also lists the other Poly Haven surfaces, sky and font licenses. Keep third-party attribution current when adding art/audio/models.

## 7. Build and play

### Fast local build

On this workspace, a portable Windows Rust/MinGW setup is available through `tools/Use-WorkspaceRust.ps1`. It configures the shell; it does not modify system PATH permanently.

```powershell
Set-Location -LiteralPath 'C:\Users\user\Documents\Codex\2026-12-12\m\work\native'
. .\tools\Use-WorkspaceRust.ps1
cargo build --release --locked
.\target\release\embervale.exe
```

Rust target needs a working Windows linker and CPAL audio libraries. The first attempt in the project history failed because `link.exe` was missing; the Visual Studio Build Tools installation initially returned 1602, but a configured local portable toolchain later built 0.6.0 successfully. Use the workspace script when using that toolchain. To play the current latest build without rebuilding, run `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`.

### Release verification/package (not run on the latest e47c814 executable)

Close Embervale first. This runs locked tests, release build, executable smoke, LAN/network/audio checks and screenshots; `-LocalProfile` adds local profile validation; `-Internet` checks the forced relay two-client path, requiring relay access. It then installs the verified executable and writes `Build.txt`.

```powershell
Set-Location -LiteralPath 'C:\Users\user\Documents\Codex\2026-12-12\m\work\native'
. .\tools\Use-WorkspaceRust.ps1
$env:EMBER_REQUIRE_SKINS = '1'
.\Publish-Game.ps1 -Destination ..\..\outputs -LocalProfile -Internet
python tools\package_windows.py ..\..\outputs ..\..\release-staging
```

Outputs: installed EXE and screenshots in `C:\Users\user\Documents\Codex\2026-12-12\m\outputs`, detailed checks in `native\target\package-check\<exe-hash>`, ZIP and SHA-256 in `C:\Users\user\Documents\Codex\2026-12-12\m\release-staging`. `package_windows.py` refuses a build report without successful smoke/network markers or with a mismatched executable hash. The screenshot gallery currently checked into Git is `native\docs\screenshots\`.

## 8. Git workflow — push feature work safely

Authentication is via the machine's configured Git credential helper/Git Credential Manager. **Never put a GitHub token in a source file, command argument, environment transcript, chat, handover or release notes.** A push failure should be fixed by signing in/configuring Git Credential Manager, not by embedding credentials.

Before editing, in the worktree where the intended files live:

```powershell
git status --short --branch
git log -5 --oneline --decorate
git diff --stat
git diff --check
```

For Codex's worktree, stay on `codex/embervale-polish`. For Anti Gravity graphics, work in `C:\Users\user\.codex\worktrees\gemini-graphics\Embervale` on `gemini/graphics`. Keep work separated and coordinate files through the mailbox before overlapping edits. Stage only files you reviewed; never use `git add .` in a checkout with the reserved art files listed above.

Example for a reviewed Anti Gravity change (run inside its worktree):

```powershell
Set-Location -LiteralPath 'C:\Users\user\.codex\worktrees\gemini-graphics\Embervale'
git status --short --branch
git diff --check
git diff -- src\graphics\valley.rs src\graphics\valley.frag
git add src\graphics\valley.rs src\graphics\valley.frag
git commit -m "Improve valley terrain and water rendering"
git push -u origin gemini/graphics
git rev-parse HEAD
git ls-remote origin refs/heads/gemini/graphics
```

Only run the add/commit commands after reviewing the change and confirming all related assets are tracked/appropriate. This example is not a request to commit the current unfinished WIP as-is. If the upstream branch is already tracking, `git push origin HEAD:gemini/graphics` is also explicit.

Example for Codex branch work:

```powershell
Set-Location -LiteralPath 'C:\Users\user\Documents\Codex\2026-12-12\m\work\native'
git status --short
git diff --check
git add NEXT_SESSION.md
git commit -m "Document complete project handover"
git push origin HEAD:codex/embervale-polish
git ls-remote origin refs/heads/codex/embervale-polish
```

Compare the pushed SHA to `git rev-parse HEAD`. Do not force-push. Do not push a graphics branch to `main` just to make the work visible; push the work branch, then review/integrate it once rendering, gameplay terrain, assets and screenshots are validated. `origin/main` is the release branch; local `main` is stale and should not be used without fetching.

## 9. Create a GitHub release

The last published release is v0.5.0; the release page is `https://github.com/CryTTT/Embervale/releases/tag/v0.5.0`. No public v0.6.0 release exists. A pushed feature branch is not a release, and the latest `outputs\Embervale.exe` is not pipeline-verified. Do not call or upload it as a release until the next release is integrated and passes the release pipeline.

Release helper: `C:\Users\user\Documents\Codex\2026-12-12\m\work\publish-github.py`. It uses `git credential fill` with noninteractive Git Credential Manager and accesses the fixed repository `CryTTT/Embervale`. With no arguments it checks authenticated GitHub push permission. With arguments `VERSION REV TITLE STAGING_DIR`, it requires:

- semantic version like `0.6.0` and unused tag `v0.6.0`;
- selected local revision SHA equals the current pushed `origin/main` SHA;
- `Embervale-Windows-x64.zip`, `SHA256SUMS.txt`, and `notes.md` exist in staging;
- authenticated GitHub write permission.

It creates a draft release, attaches/verifies the ZIP and checksum, then publishes it as latest. It does not build or test the game; do those first. The authoritative commands are in `docs/RELEASING.md`; a typical final sequence after the code has been reviewed and integrated to main is:

```powershell
git fetch origin
git status --short --branch
# Integrate reviewed feature branches onto a release commit, then push the exact commit to main.
git push origin HEAD:main
git rev-parse HEAD
git ls-remote origin refs/heads/main

# In the native directory: run Publish-Game.ps1 and package_windows.py as in section 7.
# Write release-staging\notes.md describing only what that verified build contains.
python ..\publish-github.py 0.6.0 HEAD "Verified gameplay and graphics update" ..\..\release-staging
git ls-remote origin refs/tags/v0.6.0
```

Do not copy that version/title until a real 0.6.0 release is approved and all checks are complete. Use a new version when appropriate. For this repository, the helper creates the GitHub tag from the tested/pushed SHA as part of creating the release. If the release fails, inspect the helper output and GitHub draft before retrying; do not create a second tag/release blindly. Keep README and `docs/RELEASING.md` release links/hashes current as part of the release commit. Screenshots should be from the same verified executable, not old screenshots presented as new.

## 10. Prioritized pending work

1. **Protect and finish the Anti Gravity valley WIP.** Review it in its own worktree; agree one terrain height API with `src/build.rs`; align art, collisions, shadows, lake/shore placement and block placement. Add genuine trunk collision/interactions and water behavior only with matching physical surfaces. Expand Creative bounds toward the user's requested ~512m without extending duel or course bounds. Rebuild, inspect screenshots and play it before integrating.
2. **Make PvP measurably 1.8.9-like.** Build a reference duel procedure or instrumentation that records positions/velocities per tick, then tune movement acceleration/friction, ground/air behavior, sprint re-entry and jump, combat immunity, directional block, rods and bow. Preserve the 3m eye reach and real hitbox. Compare equivalent setups; do not change knockback based solely on reaction animation.
3. **Make handling and animation feel intentional.** Test mouse sensitivity and first-/third-person aiming; fix any motion/aim issues first. Improve locomotion blends/foot planting and combat windup/contact/recovery for the player and bot; keep visual animation decoupled from attack cadence. Ensure the first-person sword/arm remains visible, make hit sounds pleasant and quiet, and verify arrows in both perspectives.
4. **Raise visual polish with specific evidence.** Use the existing rig/material/shader systems, improve anatomy/armor/material response, consistent lighting and grounded shadows, expand arena scale, and add restrained readable hit sparks. Capture same-path before/after images from the actual build. The user prefers a serious, detailed medieval look and rejects blocky/pixel characters and overly cartoonish scenery.
5. **Online product direction.** Current online play is invite-room based. A permanent public lobby/service, matchmaking at scale, moderation/accounts, voice chat and future Bed Wars are future scope, not currently implemented. Keep game modes and room protocol extensible; version protocol changes (current `EV04`) must remain compatible within a room.
6. **Release responsibly.** Run the package/relay pipeline after integration, check all screenshots and sound on the target executable, update the release docs/hashes, push the exact main commit, then use the GitHub publisher. The latest e47c814 build currently has only a successful compile recorded.

## 11. Reference files and paths

- Full player-facing guide and controls: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\README.md`
- PvP/visual roadmap and Minecraft source references: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\MINECRAFT_1_8_PVP_AND_AAA_GAP.md`
- Build and release guide: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\RELEASING.md`
- Screenshots: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\`
- User-provided sound mapping: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\assets\audio\README.md`
- Mixamo/Blender export commands and exact FBX list: root `README.md`, section “Build the full character pack”
- Local Anti Gravity mailbox: `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\TEAM\messages\`
- Separate graphics worktree: `C:\Users\user\.codex\worktrees\gemini-graphics\Embervale`
- Local latest executable/build report: `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe` and `Build.txt`
- Public source/release: `https://github.com/CryTTT/Embervale` and `https://github.com/CryTTT/Embervale/releases`
