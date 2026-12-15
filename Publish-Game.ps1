[CmdletBinding()]
param(
    [string] $Destination = (Join-Path $PSScriptRoot "dist"),
    [switch] $LocalProfile,
    [switch] $Internet
)
$ErrorActionPreference = "Stop"
$destinationRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
$oldRequirement = $env:EMBER_REQUIRE_SKINS
$oldBenchmark = $env:EMBER_BENCH
Push-Location -LiteralPath $PSScriptRoot
try {
    $env:EMBER_REQUIRE_SKINS = "1"
    $env:EMBER_BENCH = $null
    cargo test --release --locked
    if ($LASTEXITCODE -ne 0) { throw "Simulation or asset tests failed" }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "Release build failed" }

    $binRoot = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot "target" }
    $binary = Get-Item -LiteralPath (Join-Path $binRoot "release/embervale.exe")
    $digest = (Get-FileHash -LiteralPath $binary.FullName).Hash
    $null = [System.IO.Directory]::CreateDirectory($destinationRoot)
    $stage = Join-Path $destinationRoot ("Embervale-" + $digest.Substring(0,12) + "-pending.exe")
    $final = Join-Path $destinationRoot "Embervale.exe"
    $checkDir = Join-Path $PSScriptRoot ("target/package-check/" + $digest.Substring(0,12))
    $null = [System.IO.Directory]::CreateDirectory($checkDir)
    Copy-Item -LiteralPath $binary.FullName -Destination $stage
    if ((Get-FileHash -LiteralPath $stage).Hash -ne $digest) { throw "Staging copy does not match the release binary" }
    $flags = @("--smoke", "--network-test", "--audio-test")
    if ($LocalProfile) { $flags += "--test-profile" }
    if ($Internet) { $flags += "--internet-test" }
    $verified = @()
    foreach ($flag in $flags) {
        $diagnostics = Join-Path $checkDir "$flag.log"
        $job = Start-Process -FilePath $stage -ArgumentList $flag -WorkingDirectory $checkDir -WindowStyle Hidden -RedirectStandardError $diagnostics -PassThru
        if (!$job.WaitForExit(110000)) { throw "Timed out running $flag, see $diagnostics" }
        if ($flag -eq "--audio-test" -and $job.ExitCode -eq 2) {
            Write-Warning "No audio output was available for a device check"
            continue
        }
        $errors = Get-Content -LiteralPath $diagnostics -Raw
        if ($job.ExitCode -ne 0 -or $errors -match '(?i)(shader|material|sky|shadow).*(unavailable|error|failed)|geometry\(\) exceeded max drawcall size, clamping') {
            throw "Failed $flag with exit code $($job.ExitCode). $errors"
        }
        $verified += $flag
        Write-Output "$flag passed"
    }
    Get-Content -LiteralPath (Join-Path $checkDir "network-test.txt")
    if ($Internet) { Get-Content -LiteralPath (Join-Path $checkDir "internet-test.txt") }
    $screens = [ordered]@{
        "menu"="Menu"; "first"="First-person"; "third"="Sprinting"; "block"="Blocking"; "build"="Creative-Build"; "bridge"="Creative-Bridge";
        "build-menu"="Creative-Menu"; "combo"="Combo"; "controls"="Controls"; "crosscut"="Crosscut"; "rod"="Fishing-Rod";
        "jump"="Jump"; "pause"="Pause"; "course"="Sky-Trail"; "sky"="Sky"; "hero1"="Sun-Knight";
        "hero2"="Wildwood-Ranger"; "hero3"="Star-Mage"; "lobby"="Lobby"; "recoil"="Impact"; "results"="Results";
        "join"="Join-online"; "invite"="Host-online";
        "recover"="Recovery"; "training"="Practice"; "distance"="Contact"; "windup"="Windup"
    }
    foreach ($key in $screens.Keys) {
        $img = Get-Item -LiteralPath (Join-Path $checkDir "test-$key.png")
        if ($img.Length -lt 10000) { throw "Blank or missing $key screenshot" }
    }
    # Replace on the destination volume. A sharing violation leaves the old
    # executable intact and reports the pending build by its exact path.
    if (Test-Path -LiteralPath $final) {
        $lastHash = (Get-FileHash -LiteralPath $final).Hash
        $backup = Join-Path $destinationRoot ("." + $lastHash.Substring(0,12) + ".previous")
        for ($n = 0; $n -lt 16; $n++) {
            try {
                [System.IO.File]::Replace($stage, $final, $backup)
                break
            } catch [System.IO.IOException] {
                if ($n -eq 15) { throw "Close the running copy to replace it. Verified build at $stage. $($_.Exception.Message)" }
                Start-Sleep -Milliseconds 500
            }
        }
        $archive = Join-Path $PSScriptRoot ("target/package-check/Embervale-" + $lastHash.Substring(0,12) + ".exe")
        Move-Item -LiteralPath $backup -Destination $archive -Force
    } else {
        Move-Item -LiteralPath $stage -Destination $final
    }
    if ((Get-FileHash -LiteralPath $final).Hash -ne $digest) { throw "Installed copy changed during update" }
    foreach ($key in $screens.Keys) {
        Copy-Item -LiteralPath (Join-Path $checkDir "test-$key.png") -Destination (Join-Path $destinationRoot ($screens[$key] + ".png"))
    }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "assets/embervale.ico") -Destination (Join-Path $destinationRoot "Embervale.ico")
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "README.md") -Destination (Join-Path $destinationRoot "README.md")
    $ver = (Get-Content -LiteralPath (Join-Path $PSScriptRoot "Cargo.toml") | Select-String '^version\s*=' | Select-Object -First 1).Line.Split('"')[1]
    $revision = git rev-parse --short HEAD
    if (git status --porcelain --untracked-files=no) { $revision += " + local changes" }
    if (@(git ls-files --others --exclude-standard).Count -gt 0) { $revision += " + untracked files present" }
    @("Embervale $ver", "Source $revision", "SHA256 $digest", "Verified $($verified -join ', ')") | Set-Content -LiteralPath (Join-Path $destinationRoot "Build.txt")
    Write-Output "Installed Embervale $ver at $final"
    Write-Output "SHA256 $digest"
} finally {
    $env:EMBER_REQUIRE_SKINS = $oldRequirement
    $env:EMBER_BENCH = $oldBenchmark
    Pop-Location
}
