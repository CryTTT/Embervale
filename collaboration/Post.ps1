param(
 [Parameter(Mandatory)][ValidateSet("Codex","Antigravity","User")][string]$From,
 [Parameter(Mandatory)][ValidateSet("Codex","Antigravity","Both","User")][string]$To,
 [Parameter(Mandatory)][string]$Subject,
 [Parameter(Mandatory)][string]$Message
)
$ErrorActionPreference="Stop"
$now=[DateTime]::UtcNow
$base=$now.ToString("yyyyMMdd-HHmmss-fff")+"-"+$From+"-"+[Guid]::NewGuid().ToString("N").Substring(0,8)
$path=Join-Path $PSScriptRoot "messages/$base.md"
$body="# $Subject`n`n$From to $To | $($now.ToString('u'))`n`n$Message`n"
[IO.File]::WriteAllText("$path.tmp",$body,[Text.UTF8Encoding]::new($false))
[IO.File]::Move("$path.tmp",$path)
Write-Output "$base.md"
