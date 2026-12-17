$ErrorActionPreference = 'Stop'
$version = (Get-Content package.json -Raw | ConvertFrom-Json).version
if ($version -notmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') { throw 'Expected stable version' }
if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -cne "v$version") { throw 'Version tag mismatch' }
$bundle = 'src-tauri/target/x86_64-pc-windows-msvc/release/bundle'
$destination = 'artifacts/windows'
New-Item -ItemType Directory -Path $destination | Out-Null
$checksums = foreach ($pattern in 'msi/*.msi', 'nsis/*-setup.exe') {
    $files = @(Get-ChildItem "$bundle/$pattern" -File)
    if ($files.Count -ne 1 -or $files[0].Length -eq 0) { throw "Expected one $pattern" }
    $name = "Arena-Desktop-$version-x64$($files[0].Extension)"
    Copy-Item -LiteralPath $files[0].FullName -Destination "$destination/$name"
    $digest = (Get-FileHash "$destination/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
    "$digest  $name"
}
[IO.File]::WriteAllText("$destination/SHA256SUMS", ($checksums -join "`n") + "`n", [Text.Encoding]::ASCII)
