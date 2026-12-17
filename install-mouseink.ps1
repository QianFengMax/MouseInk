<#
.SYNOPSIS
    MouseInk 下载安装脚本
.DESCRIPTION
    从 GitHub Actions 拉取最新 arm64 构建产物，解压安装并启动。
.PARAMETER RunId
    可选：指定 GitHub Actions 运行号。省略则自动取最新成功构建。
.PARAMETER InstallDir
    可选：安装目录。
.PARAMETER NoStart
    可选：安装后不自动启动。
.EXAMPLE
    .\install-mouseink.ps1
    .\install-mouseink.ps1 -RunId 49981606723
    .\install-mouseink.ps1 -NoStart
#>
param(
    [string]$RunId,
    [string]$InstallDir = "C:\Users\sheng\AIWORK\MouseInk\Install",
    [switch]$NoStart
)

$ErrorActionPreference = 'Stop'
$repo = 'QianFengMax/MouseInk'
$arch = 'arm64'
$work = Join-Path $env:LOCALAPPDATA 'Temp\opencode'
New-Item -ItemType Directory -Force -Path $work | Out-Null

Write-Host "=== MouseInk install ===" -ForegroundColor Cyan
Write-Host "repo: $repo  arch: $arch"

if (-not $RunId) {
    Write-Host ""
    Write-Host "[1/5] find latest successful build..." -ForegroundColor Yellow
    $runs = gh run list --repo $repo --workflow build.yml --limit 10 --json databaseId,status,conclusion | ConvertFrom-Json
    $ok = $runs | Where-Object { $_.conclusion -eq 'success' } | Select-Object -First 1
    if (-not $ok) { throw "no successful build found; specify -RunId" }
    $RunId = $ok.databaseId
}
Write-Host "run id: $RunId"

Write-Host ""
Write-Host "[2/5] query artifacts..." -ForegroundColor Yellow
$arts = (gh api "repos/$repo/actions/runs/$RunId/artifacts" | ConvertFrom-Json).artifacts
$art = $arts | Where-Object { $_.name -eq "MouseInk-$arch" }
if (-not $art) {
    Write-Host "available:" -ForegroundColor Red
    $arts | ForEach-Object { Write-Host "  $($_.name)" }
    throw "artifact MouseInk-$arch not found"
}
Write-Host "artifact: $($art.name)  id=$($art.id)  size=$([math]::Round($art.size_in_bytes/1MB,1))MB"

Write-Host ""
Write-Host "[3/5] downloading..." -ForegroundColor Yellow
$zip = Join-Path $work "MouseInk-$arch.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
$token = gh auth token
$url = "https://api.github.com/repos/$repo/actions/artifacts/$($art.id)/zip"
$downloaded = $false
for ($i = 1; $i -le 5; $i++) {
    Write-Host "  try $i ..." -NoNewline
    & curl.exe -sS -L --ssl-no-revoke -H "Authorization: Bearer $token" -H 'Accept: application/vnd.github+json' -H 'User-Agent: gh' --max-time 300 -o $zip $url 2>$null
    $size = (Get-Item $zip -ErrorAction SilentlyContinue).Length
    if ($size -eq $art.size_in_bytes) {
        Write-Host " OK $([math]::Round($size/1MB,1))MB" -ForegroundColor Green
        $downloaded = $true
        break
    }
    Write-Host " retry"
    Start-Sleep -Seconds 3
}
if (-not $downloaded) { throw "download failed (size mismatch)" }

Write-Host ""
Write-Host "[4/5] install to $InstallDir ..." -ForegroundColor Yellow
Get-Process -Name 'MouseInk.App' -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

$tmpOut = Join-Path $work "MouseInk-extract"
if (Test-Path $tmpOut) { Remove-Item $tmpOut -Recurse -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::ExtractToDirectory($zip, $tmpOut)

if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force -ErrorAction SilentlyContinue }
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item "$tmpOut\*" $InstallDir -Recurse -Force

$need = @('MouseInk.App.exe','MouseInk.App.dll','MouseInk.App.pri','MainWindow.xbf','mouseink_core.dll')
foreach ($n in $need) {
    $p = Join-Path $InstallDir $n
    if (Test-Path $p) { Write-Host "  OK  $n" -ForegroundColor Green }
    else { throw "missing critical file: $n" }
}

if ($NoStart) {
    Write-Host ""
    Write-Host "[5/5] skip launch (-NoStart)" -ForegroundColor Yellow
} else {
    Write-Host ""
    Write-Host "[5/5] launching..." -ForegroundColor Yellow
    Remove-Item (Join-Path $InstallDir 'core.log'),(Join-Path $InstallDir 'startup.log') -Force -ErrorAction SilentlyContinue
    $proc = Start-Process -FilePath (Join-Path $InstallDir 'MouseInk.App.exe') -WorkingDirectory $InstallDir -PassThru
    Start-Sleep -Seconds 8
    $proc.Refresh()
    if ($proc.HasExited) {
        Write-Host "  launch failed (exit 0x$('{0:X8}' -f $proc.ExitCode))" -ForegroundColor Red
        Get-Content (Join-Path $InstallDir 'startup.log') -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Last 10
        throw "launch failed"
    }
    Write-Host "  running pid=$($proc.Id)" -ForegroundColor Green
}

Write-Host ""
Write-Host "=== done ===" -ForegroundColor Cyan
Write-Host "install dir: $InstallDir"
$cfg = Join-Path $env:APPDATA 'MouseInk\MouseInc.json'
if (Test-Path $cfg) {
    $j = [System.IO.File]::ReadAllText($cfg, [Text.Encoding]::UTF8) | ConvertFrom-Json
    Write-Host "config: $cfg"
    Write-Host "  gestures=$(($j.Gestures | Measure-Object).Count) rules=$(($j.MatchGlobal | Measure-Object).Count) hotkeys=$(($j.Hotkeys | Measure-Object).Count)"
}
Write-Host ""
Write-Host "usage:" -ForegroundColor Cyan
Write-Host "  - double-click tray icon to open settings"
Write-Host "  - hold RIGHT mouse button, draw shape, release to trigger"
Write-Host "    UP=copy  DOWN=paste  RIGHT=forward  LEFT=back"
Write-Host "    DOWN-RIGHT=close  UP then DOWN-RIGHT=maximize"