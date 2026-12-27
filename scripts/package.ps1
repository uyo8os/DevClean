param([switch]$CheckOnly)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$v = (Get-Content -Raw package.json | ConvertFrom-Json).version
$tauri = (Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json).version
$cargo = [regex]::Match((Get-Content -Raw src-tauri/Cargo.toml),'(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
if ($v -notmatch '^\d+\.\d+\.\d+$' -or $v -ne $cargo -or $v -ne $tauri) { throw "Version mismatch $v $cargo $tauri" }
if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -cne "v$v") { throw 'Tag mismatch' }
if ($CheckOnly) { return }
$base = "DevClean-v$v-windows-x64"
$out = 'src-tauri/target/release'
$nsis = @(Get-ChildItem "$out/bundle/nsis/*_$($v)_x64-setup.exe")
if ($nsis.Count -ne 1) { throw 'Expected exactly one NSIS installer' }
New-Item -ItemType Directory -Force release,.local/portable | Out-Null
Copy-Item "$out/devclean.exe" .local/portable/DevClean.exe
Set-Content .local/portable/portable.flag $v
Compress-Archive -Force -Path .local/portable/DevClean.exe,.local/portable/portable.flag -DestinationPath "release/$base-portable.zip"
Copy-Item $nsis[0].FullName "release/$base-setup.exe"
Get-FileHash "release/$base-portable.zip","release/$base-setup.exe" -Algorithm SHA256 | ForEach-Object {
    "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)"
} | Set-Content release/SHA256SUMS.txt -Encoding ascii
