param([string]$Directory = "$PSScriptRoot/../release")
$ErrorActionPreference = 'Stop'
$v = (Get-Content -Raw "$PSScriptRoot/../package.json" | ConvertFrom-Json).version
$base = "DevClean-v$v-windows-x64"
$names = @("$base-portable.zip", "$base-setup.exe")
$checksums = @(Get-Content "$Directory/SHA256SUMS.txt")
if ($checksums.Count -ne 2) { throw 'Expected two SHA-256 entries' }
foreach ($name in $names) {
    $hash = (Get-FileHash -LiteralPath "$Directory/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($checksums -cnotcontains "$hash  $name") { throw "Checksum mismatch for $name" }
}
$archive = [IO.Compression.ZipFile]::OpenRead((Resolve-Path "$Directory/$base-portable.zip").Path)
try {
    $exe = $archive.GetEntry('DevClean.exe')
    $marker = $archive.GetEntry('portable.flag')
    if ($archive.Entries.Count -ne 2 -or !$exe -or !$marker) { throw 'Unexpected portable ZIP contents' }
    $reader = [IO.StreamReader]::new($marker.Open())
    try {
        if ($reader.ReadToEnd().Trim() -cne $v) { throw 'Invalid portable version' }
    } finally { $reader.Dispose() }
    $stream = $exe.Open()
    try {
        $packed = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash
    } finally { $stream.Dispose() }
    $built = (Get-FileHash "$PSScriptRoot/../src-tauri/target/release/devclean.exe").Hash
    if ($packed -ne $built) { throw 'Portable EXE differs from the release build' }
} finally { $archive.Dispose() }
$installer = Get-FileHash "$PSScriptRoot/../src-tauri/target/release/bundle/nsis/*_$($v)_x64-setup.exe"
if ($installer.Hash -ne (Get-FileHash "$Directory/$base-setup.exe").Hash) { throw 'NSIS installer mismatch' }
Write-Output "DevClean v$v ZIP contents, executables and SHA-256 verified"
