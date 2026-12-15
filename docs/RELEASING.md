# Build and release Embervale

## Published Windows release

- Download: [Embervale-Windows-x64.zip](https://github.com/CryTTT/Embervale/releases/download/v0.5.0/Embervale-Windows-x64.zip) · [SHA-256 file](https://github.com/CryTTT/Embervale/releases/download/v0.5.0/SHA256SUMS.txt) · [release page](https://github.com/CryTTT/Embervale/releases/tag/v0.5.0)
- Tagged source commit: `aae0449887268527892c2e0d31568dad0f6114cf` (`v0.5.0`). The native release pipeline passed 97 Rust tests, local networking, audio, profile and forced-relay internet checks.
- ZIP SHA-256: `1a21dbc24dca05ed3e43a20e7201b6058d76c70df3bddca3a456babd6977595d`.
- Local executable: `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe`; executable SHA-256: `9327f2d66ed232de6b567e24a0503aa72987341fb6abb9964d6b321ce17f133c`.

Creative still uses the island-sized walkable area. Expansive terrain and interactive world features remain in progress.

The native game source is checked out at `C:\Users\user\Documents\Codex\2026-12-12\m\work\native`. The active working branch is `codex/embervale-polish`. The release is pushed to GitHub's `main` branch in `CryTTT/Embervale`.

## Where to find the files

| File | Workspace path | Purpose |
| --- | --- | --- |
| README | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\README.md` | Player controls, multiplayer, Creative Build and build instructions |
| This guide | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\RELEASING.md` | Build, package and publish |
| Creative screenshot | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-build.png` | On-island first-person gameplay |
| Bridge screenshot | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-bridge.png` | Third-person view after the seven-block crossing |
| Build menu screenshot | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\creative-menu.png` | Creative pause menu |
| First-person duel | `C:\Users\user\Documents\Codex\2026-12-12\m\work\native\docs\screenshots\duel-first-person.png` | Animated first-person sword combat |
| Installed game | `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale.exe` | Windows x64 executable; the desktop shortcut points here |
| Output package | `C:\Users\user\Documents\Codex\2026-12-12\m\outputs\Embervale-Windows-x64.zip` | Portable release ZIP |
| Staged upload and hashes | `C:\Users\user\Documents\Codex\2026-12-12\m\release-staging\` | Verified ZIP, checksums and release notes |

The screenshots are captures from the native smoke run: Creative at 1264×761 and first-person combat at 1280×720. The same run checks first person, movement, collision, the level bridge and the pause menu. The PNGs are committed in `docs/screenshots`, so GitHub displays them in the README.

## Build on Windows

The checked-in local toolchain script is convenient in the existing workspace. From PowerShell:

```powershell
Set-Location -LiteralPath 'C:\Users\user\Documents\Codex\2026-12-12\m\work\native'
. .\tools\Use-WorkspaceRust.ps1
$env:EMBER_REQUIRE_SKINS = '1'
.\Publish-Game.ps1 -Destination ..\..\outputs -LocalProfile -Internet
```

This runs the locked Rust release tests, links the Windows executable, checks LAN and internet multiplayer, captures the game screens and audio, hashes the executable, and installs it at `....outputs\Embervale.exe`. A replacement is staged and checked before an existing installed game is replaced. Keep the game closed during replacement. A normal developer install can run `cargo build --release --locked` from this directory. The binary is `target\release\embervale.exe`.

The portable Windows ZIP is assembled from the checked executable, icon, README and third-party notices:

```powershell
python tools\package_windows.py ..\..\outputs ..\..\release-staging
```

The release ZIP contains the executable, required licenses and build report. It does not package the Git source tree or the optional screenshot gallery. The gallery is committed alongside the source.

## Push and publish a GitHub release

The release is uploaded through Git itself and the checked-in GitHub release script. The script uses Git's configured credential helper. Do not place a personal access token in a command, file or release note.

1. Inspect the intended source changes and verify their generated screenshots.
2. Commit the release source, README, release guide and selected screenshots.
3. Push the tested commit to `main` and the working branch.
4. Run the Windows package check and create release notes from the verified build report.
5. Publish a tag and attach the ZIP and SHA-256 file.

These commands show the Git operations:

```powershell
git status --short
git diff --check
git add Cargo.toml Cargo.lock README.md NEXT_SESSION.md docs\RELEASING.md docs\screenshots src\audio.rs src\build.rs src\build\save.rs src\graphics.rs src\graphics\keep.rs src\graphics\rig.rs src\graphics\craft.glsl src\graphics\toon.frag src\graphics\toon.rs src\main.rs
git commit -m "Release Embervale 0.5.0"
git push origin HEAD:codex/embervale-polish HEAD:main
git ls-remote origin refs/heads/main
```

The workspace also contains collaboration notes and reserved art files. Review `git status --short` and stage only the release files you intend to publish. Do not stage the local `TEAM` junction or other contributors' untracked art.

The repository's release publisher is one level above the game source at `C:\Users\user\Documents\Codex\2026-12-12\m\work\publish-github.py`. It confirms that the selected commit matches the pushed `main` SHA, uploads a draft, verifies its attached ZIP and SHA-256 file, then publishes it as the latest release.

```powershell
@'
Creative Build adds unlimited stone, oak and rope blocks, autosaving, undo and redo, direct bridge placement, pine valley visuals and shadows. Auto-sprint has an in-game toggle. The release includes screenshots under docs/screenshots and verified multiplayer checks.

Download the Windows x64 ZIP, extract Embervale, and launch Embervale.exe. Build instructions and actual workspace paths are in docs/RELEASING.md. See the source README for controls and screenshots.
'@ | Set-Content -LiteralPath ..\..\release-staging\notes.md -Encoding utf8

python ..\publish-github.py 0.5.0 HEAD "Creative Build and valley visuals" ..\..\release-staging
git ls-remote origin refs/heads/main refs/tags/v0.5.0
```

GitHub release URL:

`https://github.com/CryTTT/Embervale/releases/tag/v0.5.0`

Direct download:

`https://github.com/CryTTT/Embervale/releases/download/v0.5.0/Embervale-Windows-x64.zip`

## Character source files

The built game includes the baked character data. Rebuilding those assets from the original downloaded animation files requires Blender 4.5 and the licensed local Mixamo exports described under **Building the character pack** in the root README. Playing the Windows release does not require Blender, a Mixamo account or a model download.
