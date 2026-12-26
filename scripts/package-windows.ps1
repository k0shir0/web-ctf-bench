#Requires -Version 5.1
<#
.SYNOPSIS
Builds and packages the portable Windows x64 release ZIP.

.DESCRIPTION
Runs `cargo build --release --locked` (unless -SkipBuild), then stages the single
entry-point executable with the documentation and licenses it references and
writes `dist\web-ctf-bench-v<Version>-windows-x64.zip` plus a SHA-256 file.
The build uses the static MSVC runtime configured in `.cargo/config.toml`, so
the executable does not need the Visual C++ redistributable.
#>
[CmdletBinding()]
param(
    [string]$Version,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $Version) {
    $cargo = Get-Content (Join-Path $root "Cargo.toml") -Raw
    if ($cargo -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        throw "Cannot read the package version from Cargo.toml"
    }
    $Version = $Matches[1]
}

if (-not $SkipBuild) {
    # RUSTFLAGS overrides .cargo/config.toml, so restate the static CRT flag and
    # remap the builder's user profile out of dependency panic paths.
    $flags = @("-C", "target-feature=+crt-static")
    if ($env:USERPROFILE -and $env:USERPROFILE -notmatch '\s') {
        $flags += "--remap-path-prefix=$($env:USERPROFILE)=~"
    }
    $previousRustFlags = $env:RUSTFLAGS
    try {
        $env:RUSTFLAGS = $flags -join " "
        & cargo build --release --locked
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release --locked failed" }
    } finally {
        if ($null -eq $previousRustFlags) { Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue }
        else { $env:RUSTFLAGS = $previousRustFlags }
    }
}

$exe = Join-Path $root "target\release\web-ctf-bench.exe"
if (-not (Test-Path $exe)) { throw "Release executable not found at $exe" }

$name = "web-ctf-bench-v$Version-windows-x64"
$dist = Join-Path $root "dist"
$stage = Join-Path $dist $name
$zip = Join-Path $dist "$name.zip"
$sha = "$zip.sha256"

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null
Copy-Item $exe (Join-Path $stage "web-ctf-bench.exe")

# One executable plus the docs/licenses the README links to.
$files = @(
    "README.md",
    "CONTRIBUTING.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "benchmark-manifest.json",
    "skill\web-ctf-bench\SKILL.md",
    "docs\AGENT_PROMPT.md",
    "docs\DSH.md",
    "docs\architecture.md",
    "docs\reports.md",
    "docs\references.md",
    "docs\performance.md",
    "examples\example-report.html",
    "examples\example-report.json"
)
foreach ($file in $files) {
    $src = Join-Path $root $file
    if (-not (Test-Path $src)) { throw "Missing packaging input: $file" }
    $dest = Join-Path $stage $file
    New-Item -ItemType Directory -Path (Split-Path -Parent $dest) -Force | Out-Null
    Copy-Item $src $dest
}

if (Test-Path $zip) { Remove-Item $zip -Force }
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [System.IO.Compression.ZipFile]::Open($zip, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    # Forward-slash entry names for portable extraction.
    Get-ChildItem -Path $stage -Recurse -File | Sort-Object FullName | ForEach-Object {
        $relative = $_.FullName.Substring($stage.Length + 1).Replace('\', '/')
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $archive, $_.FullName, $relative, [System.IO.Compression.CompressionLevel]::Optimal
        ) | Out-Null
    }
} finally {
    $archive.Dispose()
}

$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -Path $sha -Value "$hash  $name.zip" -Encoding ASCII

$exeInfo = Get-Item (Join-Path $stage "web-ctf-bench.exe")
$zipInfo = Get-Item $zip
[pscustomobject]@{
    Version = $Version
    Executable = $exeInfo.FullName
    ExecutableBytes = $exeInfo.Length
    Zip = $zipInfo.FullName
    ZipBytes = $zipInfo.Length
    Sha256 = $hash
    Stage = $stage
}
