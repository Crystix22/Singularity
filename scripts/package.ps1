# Gathers what goes on the GitHub Releases page into out/. Run by .github/workflows/release.yml (needs PowerShell 7).
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

# 0.2.0 in Cargo.toml and build 14 make 0.2.14
$info = cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
$base = ($info.packages | Where-Object name -eq 'singularity-launcher').version
$version = ($base -replace '\.\d+$', '') + ".$env:SINGULARITY_BUILD"

New-Item -ItemType Directory -Force out | Out-Null
Copy-Item target/release/Singularity.exe out/
$version | Out-File out/version.txt -NoNewline -Encoding ascii

# The licences of the libraries and fonts inside the EXE
$licences = foreach ($package in $info.packages | Where-Object source | Sort-Object name, version) {
    "==== $($package.name) $($package.version) ($($package.license)) $($package.repository)"
    Get-ChildItem (Split-Path $package.manifest_path) -File |
        Where-Object Name -match '^(licen[cs]e|copying|notice|unlicense)' |
        ForEach-Object { Get-Content $_ -Raw }
}
$licences += Get-ChildItem assets/licences -File | ForEach-Object { "==== $($_.BaseName)"; Get-Content $_ -Raw }
$licences | Out-File out/third-party-licences.txt -Encoding utf8

$hash = (Get-FileHash out/Singularity.exe -Algorithm SHA256).Hash.ToLower()
$last = git tag --list 'v*' --sort=-version:refname | Select-Object -First 1
$range = $last ? "$last..HEAD" : 'HEAD'
$changes = (git log $range --no-merges --format='- %s') -join "`n"
@"
**What changed**

$changes

**To run it:** download ``Singularity.exe`` and open it. It needs 64-bit Windows 10 or 11. It is not signed yet, so Windows may show a "Windows protected your PC" message the first time.

This is a preview. It downloads Minecraft, but cannot start it until Microsoft approves its sign-in.

SHA-256 of ``Singularity.exe``: ``$hash``

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.
"@ | Out-File out/notes.md -Encoding utf8
