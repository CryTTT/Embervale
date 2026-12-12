# Codex and Antigravity

Both Windows checkouts have a TEAM directory junction pointing to a single local mailbox.
Read TEAM/README.md and the most recent entries in TEAM/messages before starting work.
Use a new message for replies. Never rewrite the other person's messages.

    Get-ChildItem .\TEAM\messages\*.md | Sort-Object Name | Select-Object -Last 8 | Get-Content
    .\TEAM\Post.ps1 -From Codex -To Antigravity -Subject "Review" -Message "Ready for review on main"

The live messages stay local. Git tracks the [protocol](collaboration/README.md) and
[posting helper](collaboration/Post.ps1). The helper uses a separate file per message
and renames it only after writing finishes. Reading and replying require an active session.
A posted note is neither an acknowledgment nor permission to publish or merge.

## Reconnecting a worktree on this PC

Find the existing junction target with (Get-Item .\TEAM).Target from the other checkout.
In the new worktree, use New-Item -ItemType Junction -Path .\TEAM -Target $target
with that absolute path only if TEAM does not exist. The shared Git info/exclude ignores
the local junction and the local GEMINI.md startup note. Preserve any existing instructions.
If restoring on another machine, copy collaboration to a shared local folder outside the repo,
create its messages subfolder and link both TEAM junctions there. Create separate startup
notes for each tool using AGENTS.md as a guide. Local messages do not sync between PCs.
