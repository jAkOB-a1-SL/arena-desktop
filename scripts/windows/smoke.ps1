param([Parameter(Mandatory)][ValidateSet('msi','exe')]$Kind)
$ErrorActionPreference = 'Stop'
if ($env:HOST_KIND -ne 'github-hosted' -or $env:GITHUB_ACTIONS -ne 'true') {
    throw 'Only run this installation test on a disposable GitHub-hosted runner.'
}
$version = (Get-Content package.json -Raw | ConvertFrom-Json).version
$file = Get-Item "artifacts/windows/Arena-Desktop-$version-x64.$Kind"
$hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
if ((Get-Content artifacts/windows/SHA256SUMS) -cnotcontains "$hash  $($file.Name)") { throw 'Invalid installer digest' }
$profileRoot = Join-Path $env:LOCALAPPDATA 'app.arenadesktop.client'
if (Test-Path $profileRoot) { throw 'Expected a fresh Windows profile' }

function Run-Installer($Path, $Arguments) {
    $process = Start-Process -FilePath $Path -ArgumentList $Arguments -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "Installer exited with $($process.ExitCode)" }
}

if ($Kind -eq 'msi') {
    Run-Installer 'msiexec.exe' "/i `"$($file.FullName)`" /qn /norestart"
    $installRoot = $env:ProgramFiles
} else {
    Run-Installer $file.FullName '/S'
    $installRoot = $env:LOCALAPPDATA
}
$directory = Join-Path $installRoot 'Arena Desktop'
$binary = Get-Item "$directory/arena-desktop.exe"
$shortcuts = @(foreach ($folder in 'Programs','CommonPrograms') {
    Get-ChildItem ([Environment]::GetFolderPath($folder)) -Filter 'Arena Desktop.lnk' -Recurse -File
})
if ($shortcuts.Count -eq 0) { throw 'No Start Menu shortcut' }
if ($binary.VersionInfo.ProductName -ne 'Arena Desktop') { throw 'Incorrect executable metadata' }
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class SmokeWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hwnd, int x, int y, int w, int h, bool repaint);
}
'@
function Read-Size($Handle) {
    $rect = [SmokeWindow+Rect]::new()
    if (![SmokeWindow]::GetWindowRect($Handle, [ref]$rect)) { throw 'Cannot measure the window' }
    return "$($rect.Right - $rect.Left)x$($rect.Bottom - $rect.Top)"
}

foreach ($attempt in 1..2) {
    $app = Start-Process $binary.FullName -PassThru
    $limit = (Get-Date).AddSeconds(75)
    do {
        Start-Sleep -Milliseconds 400
        $app.Refresh()
        if ($app.HasExited -or (Get-Date) -gt $limit) { throw "Browser startup $attempt failed" }
    } until ($app.MainWindowHandle -ne 0 -and $app.MainWindowTitle -eq 'Arena Desktop' -and $app.Responding)
    if ($attempt -eq 1) {
        if (![SmokeWindow]::MoveWindow($app.MainWindowHandle, 24, 24, 900, 640, $true)) { throw 'Resize failed' }
    }
    Start-Sleep -Seconds 1
    if ((Read-Size $app.MainWindowHandle) -ne '900x640') { throw "Unexpected window size on launch $attempt" }
    if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000) -or $app.ExitCode -ne 0) { throw 'Unclean shutdown' }
    foreach ($profile in 'shell','site') {
        if (!(Test-Path "$profileRoot/$profile" -PathType Container)) { throw "Missing $profile profile" }
    }
}

$marker = "$profileRoot/site/ci-retention-check.txt"
Set-Content -LiteralPath $marker -Value 'retain'
if ($Kind -eq 'msi') {
    Run-Installer 'msiexec.exe' "/x `"$($file.FullName)`" /qn /norestart"
} else {
    Run-Installer "$directory/uninstall.exe" '/S'
}
if (Test-Path $binary.FullName) { throw 'Application executable remains after uninstall' }
foreach ($shortcut in $shortcuts) {
    if (Test-Path $shortcut.FullName) { throw 'Start Menu shortcut remains after uninstall' }
}
if ((Get-Content -LiteralPath $marker) -ne 'retain') { throw 'Uninstall removed the site profile' }
