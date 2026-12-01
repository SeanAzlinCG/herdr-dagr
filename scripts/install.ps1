# Herdr install-time build for Windows. This fork always builds the checked-out
# source with Cargo (build.ps1 checks for it); it never downloads release binaries.
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'build.ps1')
exit $LASTEXITCODE
