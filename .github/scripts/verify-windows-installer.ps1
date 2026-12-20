$ErrorActionPreference = 'Stop'

$root = Join-Path $env:CARGO_TARGET_DIR "$env:TARGET/release/bundle/nsis"
$installers = @(Get-ChildItem -LiteralPath $root -File -Filter '*-setup.exe')
if ($installers.Count -ne 1) { throw "Expected one NSIS installer, got $($installers.Count)" }
$installer = $installers[0]
if ($installer.VersionInfo.ProductName -ne 'Monteblanc') { throw 'Wrong installer product name' }
$version = (Get-Content -Raw -LiteralPath 'src-tauri/tauri.conf.json' | ConvertFrom-Json).version
if ($installer.VersionInfo.ProductVersion -ne $version) { throw 'Wrong installer product version' }

# Headless smoke only. Validate the actual packaged files, not the Cargo output.
# NSIS requires /D to be its final argument and has its own path parsing.
$installDir = Join-Path $env:RUNNER_TEMP ('Monteblanc smoke ' + [guid]::NewGuid().ToString('N'))
$setup = Start-Process -FilePath $installer.FullName -ArgumentList "/S /D=$installDir" -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "NSIS install failed: $($setup.ExitCode)" }
$exe = Join-Path $installDir 'monteblanc.exe'
foreach ($dll in 'transcribe.dll', 'ggml.dll', 'ggml-base.dll', 'ggml-vulkan.dll', 'msvcp140.dll', 'vcruntime140.dll', 'vcomp140.dll') {
    if (-not (Test-Path -LiteralPath (Join-Path $installDir $dll) -PathType Leaf)) {
        throw "Runtime library missing from installation: $dll"
    }
}
if (-not (Get-ChildItem -LiteralPath $installDir -File -Filter 'ggml-cpu*.dll')) {
    throw 'No CPU fallback backend was installed'
}
if (-not (Test-Path -LiteralPath (Join-Path $installDir 'resources/default_settings.json') -PathType Leaf)) {
    throw 'Packaged default settings are missing'
}

# PE machine type must be AMD64 (0x8664). NSIS itself may be 32-bit.
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
try {
    if ($reader.ReadUInt16() -ne 0x5a4d) { throw 'Expected an MZ executable' }
    $reader.BaseStream.Position = 0x3c
    $pe = $reader.ReadUInt32()
    $reader.BaseStream.Position = $pe
    if ($reader.ReadUInt32() -ne 0x00004550 -or $reader.ReadUInt16() -ne 0x8664) {
        throw 'Installed executable is not Windows x64'
    }
} finally {
    $reader.Dispose()
}

# The build SDK and Cargo output must not satisfy missing app-local imports.
$env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
$smoke = Start-Process -FilePath $exe -WorkingDirectory $installDir -ArgumentList '--help' -PassThru
if (-not $smoke.WaitForExit(30000)) {
    Stop-Process -Id $smoke.Id
    throw 'Packaged executable startup timed out'
}
$smoke.Refresh()
if ($smoke.ExitCode -ne 0) { throw "Packaged executable could not load: $($smoke.ExitCode)" }

New-Item -ItemType Directory -Path deliverables -Force | Out-Null
Copy-Item -LiteralPath $installer.FullName -Destination (Join-Path 'deliverables' $env:ASSET)
