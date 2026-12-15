# Dot-source this file in a workspace with a portable GNU toolchain.
# It changes this process only. A standard Rust installation does not need it.
$emberWork = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
foreach ($piece in 'rustup\toolchains','cargo\bin\cargo.exe','mingw\bin\windres.exe','libs\libshcore.a') {
    if (!(Test-Path -LiteralPath (Join-Path $emberWork $piece))) {
        throw "Incomplete portable toolchain at $emberWork (missing $piece). Use your installed toolchain instead."
    }
}
$env:RUSTUP_HOME = "$emberWork\rustup"
$env:CARGO_HOME = "$emberWork\cargo"
$binPaths = "$emberWork\cargo\bin;$emberWork\mingw\bin;"
if (!$env:Path.StartsWith($binPaths)) { $env:Path = $binPaths + $env:Path }
$env:WINAPI_NO_BUNDLED_LIBRARIES = "1"
$env:EMBER_LIBS = "$emberWork\libs"
$env:RUSTFLAGS = "-C link-self-contained=yes -C linker=rust-lld.exe"
