$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# SDK and SHA-256 from https://vulkan.lunarg.com/sdk/home. Do not substitute
# a newer installer without checking the matching vendor checksum and build.
$version = '1.4.350.0'
$expectedHash = '855b27ba05d2d8119c5114c5d4ff870ca38f2c632b11e1bb9923b9b7e6ecfe7b'
$installer = Join-Path $env:RUNNER_TEMP "vulkansdk-$version.exe"
$sdkRoot = Join-Path $env:RUNNER_TEMP "VulkanSDK-$version"
Invoke-WebRequest -Uri "https://sdk.lunarg.com/sdk/download/$version/windows/vulkan_sdk.exe?Human=true" -OutFile $installer
if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne $expectedHash) {
    throw 'LunarG Vulkan SDK checksum mismatch'
}
$sdkInstall = Start-Process -FilePath $installer -ArgumentList @(
    '--root', ('"{0}"' -f $sdkRoot), '--accept-licenses', '--default-answer', '--confirm-command', 'install'
) -Wait -PassThru
if ($sdkInstall.ExitCode -ne 0) { throw "Vulkan install failed: $($sdkInstall.ExitCode)" }
$shaderCompiler = Join-Path $sdkRoot 'Bin/glslc.exe'
& $shaderCompiler --version
if ($LASTEXITCODE -ne 0) { throw 'Vulkan shader compiler is not usable' }
Add-Content $env:GITHUB_ENV "VULKAN_SDK=$($sdkRoot.Replace('\', '/'))"
Add-Content $env:GITHUB_PATH (Join-Path $sdkRoot 'Bin')

# The pinned transcribe-cpp crate also needs a CMake CONFIG package for these
# headers. Use the vcpkg catalog provided by the hosted Windows image.
$vcpkg = Join-Path $env:VCPKG_INSTALLATION_ROOT 'vcpkg.exe'
& $vcpkg install spirv-headers:x64-windows
if ($LASTEXITCODE -ne 0) { throw 'vcpkg could not install SPIR-V Headers' }
$prefix = (Join-Path $env:VCPKG_INSTALLATION_ROOT 'installed/x64-windows').Replace('\', '/')
if ($env:CMAKE_PREFIX_PATH) { $prefix = "$prefix;$env:CMAKE_PREFIX_PATH" }
Add-Content $env:GITHUB_ENV "CMAKE_PREFIX_PATH=$prefix"

# Build.rs stages these DLLs alongside the executable rather than requiring a
# system-wide VC redist installation.
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vsRoot = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -ne 0 -or -not $vsRoot) { throw 'No Visual Studio C++ installation found' }
$vcVersion = (Get-Content -LiteralPath (Join-Path $vsRoot 'VC/Auxiliary/Build/Microsoft.VCRedistVersion.default.txt') -Raw).Trim()
$vc = Join-Path $vsRoot "VC/Redist/MSVC/$vcVersion/x64"
$crt = Get-ChildItem -LiteralPath $vc -Directory -Filter 'Microsoft.VC*.CRT' | Sort-Object Name | Select-Object -Last 1
$omp = Get-ChildItem -LiteralPath $vc -Directory -Filter 'Microsoft.VC*.OpenMP' | Sort-Object Name | Select-Object -Last 1
if (-not $crt -or -not $omp) { throw 'VC++ runtime or OpenMP redistributable unavailable' }
Add-Content $env:GITHUB_ENV "HANDY_VC_REDIST_DIRS=$($crt.FullName);$($omp.FullName)"
