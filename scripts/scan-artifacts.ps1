#Requires -Version 5.1
<#
.SYNOPSIS
Scans tracked files and release ZIPs for run flags, credentials, and local paths.

.DESCRIPTION
Checks every tracked repository file and, unless -SkipDist is given, every ZIP
under dist\ (extracted to a temporary folder and scanned file by file,
including the executable). Exits non-zero if any pattern matches.
#>
[CmdletBinding()]
param(
    [switch]$SkipDist
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# This scanner is the only file allowed to contain the patterns themselves.
$self = "scripts/scan-artifacts.ps1"
$patterns = [ordered]@{
    "run-flag-shape"   = 'WCB\{[0-9a-f]{48}\}'
    "private-key"      = '-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----'
    "github-token"     = 'gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{22,}'
    "api-key"          = '(?<![A-Za-z0-9])sk-[A-Za-z0-9_-]{20,}|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9-]{10,}'
    "local-user-path"  = '(?i)C:\\Users\\(?!<)[^\\\s"'']+\\'
}

$findings = New-Object System.Collections.Generic.List[string]

function Scan-Text {
    param([string]$Label, [string]$Text)
    foreach ($name in $patterns.Keys) {
        $matches = [regex]::Matches($Text, $patterns[$name])
        if ($matches.Count -gt 0) {
            $sample = $matches[0].Value
            if ($sample.Length -gt 24) { $sample = $sample.Substring(0, 24) + "..." }
            $findings.Add("${Label}: $name ($($matches.Count) match(es), first: $sample)")
        }
    }
}

function Scan-File {
    param([string]$FullName, [string]$Label)
    $bytes = [System.IO.File]::ReadAllBytes($FullName)
    # Latin-1 maps every byte to a char, so binary files can be scanned too.
    $text = [System.Text.Encoding]::GetEncoding(28591).GetString($bytes)
    Scan-Text -Label $Label -Text $text
}

# 1. Tracked repository files.
$tracked = & git ls-files
if ($LASTEXITCODE -ne 0) { throw "git ls-files failed" }
$scanned = 0
foreach ($relative in $tracked) {
    if ($relative -eq $self) { continue }
    $full = Join-Path $root $relative
    if (-not (Test-Path -LiteralPath $full)) { continue }
    Scan-File -FullName $full -Label $relative
    $scanned++
}
Write-Output "Scanned $scanned tracked files."

# 2. Release ZIPs and their extracted contents.
if (-not $SkipDist) {
    $dist = Join-Path $root "dist"
    $zips = @()
    if (Test-Path $dist) {
        $zips = @(Get-ChildItem -Path $dist -Filter "*.zip" -File)
    }
    if ($zips.Count -eq 0) {
        Write-Output "No dist\*.zip files found; skipped archive scan."
    }
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    foreach ($zip in $zips) {
        $extract = Join-Path ([System.IO.Path]::GetTempPath()) ("wcb-scan-" + [guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Path $extract -Force | Out-Null
        try {
            [System.IO.Compression.ZipFile]::ExtractToDirectory($zip.FullName, $extract)
            $entries = @(Get-ChildItem -Path $extract -Recurse -File)
            foreach ($entry in $entries) {
                $rel = $entry.FullName.Substring($extract.Length + 1).Replace('\', '/')
                Scan-File -FullName $entry.FullName -Label "$($zip.Name)!$rel"
            }
            Write-Output "Scanned $($entries.Count) entries in $($zip.Name)."
        } finally {
            Remove-Item $extract -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

if ($findings.Count -gt 0) {
    Write-Output "FINDINGS:"
    $findings | ForEach-Object { Write-Output "  $_" }
    exit 1
}
Write-Output "No run flags, credentials, or local user paths found."
exit 0
