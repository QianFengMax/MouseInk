<#
.SYNOPSIS
    MouseInk local build script (ARM64 / x64)
.DESCRIPTION
    Sets up MSVC + Windows SDK environment, builds the Rust core and the .NET UI,
    copies mouseink_core.dll into Dist. Much faster than CI (incremental ~30s).
.EXAMPLE
    .\build-local.ps1
    .\build-local.ps1 -Arch x64
    .\build-local.ps1 -SkipRust
#>
param(
    [ValidateSet('arm64','x64')]
    [string]$Arch = 'arm64',
    [switch]$SkipRust,
    [switch]$SkipApp
)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$msvcRoot = Get-ChildItem 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC' -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | Select-Object -First 1
if (-not $msvcRoot) { throw 'MSVC not found. Install VS Build Tools C++ workload.' }
$msvc = $msvcRoot.FullName

$sdkRoot = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\Lib' -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | Select-Object -First 1
if (-not $sdkRoot) { throw 'Windows SDK not found.' }
$sdkVer = $sdkRoot.Name
$sdk = 'C:\Program Files (x86)\Windows Kits\10'

if ($Arch -eq 'arm64') {
    $target  = 'aarch64-pc-windows-msvc'
    $hostBin = 'Hostx64\arm64'
    $libDirs = @("$msvc\lib\arm64", "$msvc\lib\onecore\arm64")
    $sdkLib  = @("$sdk\Lib\$sdkVer\um\arm64", "$sdk\Lib\$sdkVer\ucrt\arm64")
} else {
    $target  = 'x86_64-pc-windows-msvc'
    $hostBin = 'Hostx64\x64'
    $libDirs = @("$msvc\lib\x64", "$msvc\lib\onecore\x64")
    $sdkLib  = @("$sdk\Lib\$sdkVer\um\x64", "$sdk\Lib\$sdkVer\ucrt\x64")
}

$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { throw 'Rust not installed (cargo missing).' }

$env:PATH = "$env:USERPROFILE\.cargo\bin;$msvc\bin\$hostBin;" + $env:PATH
$env:LIB = ($libDirs + $sdkLib) -join ';'
$env:INCLUDE = "$msvc\include;$sdk\Include\$sdkVer\um;$sdk\Include\$sdkVer\ucrt"
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
$env:DOTNET_NOLOGO = '1'

Write-Host "=== MouseInk local build ($Arch) ===" -ForegroundColor Cyan
Write-Host "MSVC: $msvc"
Write-Host "SDK : $sdkVer"
Write-Host ''

$total = [Diagnostics.Stopwatch]::StartNew()

if (-not $SkipRust) {
    Write-Host '[1/2] Rust core...' -ForegroundColor Yellow
    $sw = [Diagnostics.Stopwatch]::StartNew()
    & $cargo build --release --manifest-path crates/mouseink-core/Cargo.toml --target $target -j 4
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    Write-Host ("      OK  " + [math]::Round($sw.Elapsed.TotalSeconds, 1) + 's') -ForegroundColor Green

    New-Item -ItemType Directory -Force -Path Dist | Out-Null
    Copy-Item "target\$target\release\mouseink_core.dll" Dist -Force
}

if (-not $SkipApp) {
    Write-Host '[2/2] WinUI3 app...' -ForegroundColor Yellow
    $sw = [Diagnostics.Stopwatch]::StartNew()
    & 'C:\Program Files\dotnet\dotnet.exe' build app/MouseInk.App/MouseInk.App.csproj `
        -c Release -p:Platform=$Arch -r "win-$Arch" `
        -p:WindowsAppSDKSelfContained=false -p:SelfContained=false -m:1 --no-restore
    if ($LASTEXITCODE -ne 0) { throw 'App build failed' }
    Write-Host ("      OK  " + [math]::Round($sw.Elapsed.TotalSeconds, 1) + 's') -ForegroundColor Green
}

$total.Stop()
Write-Host ''
Write-Host ('=== done in ' + [math]::Round($total.Elapsed.TotalSeconds, 1) + 's ===') -ForegroundColor Cyan