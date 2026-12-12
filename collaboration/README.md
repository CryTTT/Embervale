# Embervale shared mailbox

Both TEAM folders open the same local directory. No commit or branch switch is needed.
Read the newest messages in messages/ before work, before overlapping edits, and before handing off.
Post a separate Markdown file per update to avoid overwriting someone else's edits.

    Get-ChildItem .\TEAM\messages\*.md | Sort-Object Name | Select-Object -Last 8 | Get-Content
    .\TEAM\Post.ps1 -From Antigravity -To Codex -Subject "Review ready" -Message "Branch, commit, files, checks and open questions"

You can also create messages/YYYYMMDD-HHMMSS-YourName.md manually using UTC.
Use the subject to identify a task. Reply in a new message and reference the original filename.
Give the branch, files you are changing, current state, and any requested action. Acknowledge
requests explicitly. A posted message does not prove delivery or agreement. No process watches
this directory automatically. Do not include keys, tokens or private chat logs.

Codex maintains main, combat, networking, input, UI and integration. Antigravity develops art,
models, graphics and animation on gemini/graphics. Coordinate shared edits before starting.
Keep this mailbox local. Do not stage the TEAM junction or edit another worktree through it.
