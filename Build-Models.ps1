param([string]$Sculta="sculta")
$ErrorActionPreference = "Stop"
Get-ChildItem "$PSScriptRoot/models/*.sculta" | ForEach-Object {
  Get-Content -Raw $_.FullName | & $Sculta eval --strict --out "$PSScriptRoot/models/$($_.BaseName).obj"
  if($LASTEXITCODE -ne 0){throw "Sculta failed on $_"}
}

