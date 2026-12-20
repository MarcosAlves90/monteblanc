#Requires -Version 5.1
<#
.SYNOPSIS
Tests a trusted Monteblanc Windows x64 installer using file input only.
.DESCRIPTION
Installs a temporary portable copy, runs the packaged transcription worker,
checks the recognized words, and deletes the copy. No microphone, user profile,
clipboard, default audio change, or post-processing service is used.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$InstallerSha256,
    [Parameter(Mandatory)][string]$Model,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ModelSha256,
    [string]$AudioPath,
    [string]$ExpectedText,
    [string]$VoiceCulture = 'en-US',
    [ValidateRange(1, 10)][int]$Repeat = 3,
    [ValidateRange(0, 99)][int]$DeviceIndex,
    [switch]$ShowTranscript
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Run this harness on Windows.' }
if (-not [Environment]::Is64BitOperatingSystem) { throw 'This harness requires 64-bit Windows.' }
if ($AudioPath -and [string]::IsNullOrWhiteSpace($ExpectedText)) {
    throw 'Supply -ExpectedText with -AudioPath so a nonempty but wrong transcript cannot pass.'
}
if ($VoiceCulture -ne 'en-US' -and -not $AudioPath -and [string]::IsNullOrWhiteSpace($ExpectedText)) {
    throw 'Supply -ExpectedText with a non-English -VoiceCulture; use a multilingual model.'
}

function Confirm-FileHash([string]$Path, [string]$Expected) {
    $f = Get-Item -LiteralPath $Path
    if ($f.PSIsContainer) { throw "Expected a file: $Path" }
    if ((Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash -ne $Expected) {
        throw "SHA-256 mismatch: $($f.Name)"
    }
    return $f.FullName
}

function Normalize-Words([string]$Text) {
    # Keep numbers and letters; ignore punctuation, case and diacritics.
    $s = $Text.Normalize([Text.NormalizationForm]::FormD).ToLowerInvariant()
    $s = [regex]::Replace($s, '\p{Mn}', '')
    return [regex]::Replace($s, '[^\p{L}\p{N}]+', ' ').Trim()
}

function Wait-ForCandidate($Process, [int]$TimeoutMs, [string]$Label) {
    # Windows PowerShell 5.1 can discard ExitCode for redirected processes
    # unless the native process handle is acquired while the process runs.
    $null = $Process.Handle
    if (-not $Process.WaitForExit($TimeoutMs)) {
        # Only clean up the process tree started by this harness.
        & "$env:SystemRoot\System32\taskkill.exe" /T /F /PID $Process.Id 2>$null | Out-Null
        throw "$Label exceeded its timeout."
    }
    $Process.Refresh()
    $exitCode = $Process.ExitCode
    if ($null -eq $exitCode) { throw "$Label did not report a process exit code." }
    if ($exitCode -ne 0) { throw "$Label failed with exit code $exitCode." }
}

$setup = Confirm-FileHash $Installer $InstallerSha256
$modelFile = Confirm-FileHash $Model $ModelSha256
$extension = [IO.Path]::GetExtension($modelFile).ToLowerInvariant()
if ($extension -notin '.bin', '.gguf') { throw 'Model must be a supported .bin or .gguf.' }

function Remove-ScratchDirectory([string]$Root, [string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force
    if (-not $item.PSIsContainer -or
        -not [string]::Equals($item.Parent.FullName, $Root, [StringComparison]::OrdinalIgnoreCase) -or
        $item.Name -cnotmatch '^monteblanc-file-qa-[a-f0-9]{32}$') {
        throw 'Refusing to delete an unexpected scratch directory.'
    }
    $pending = [System.Collections.Generic.Stack[System.IO.FileSystemInfo]]::new()
    $pending.Push($item)
    while ($pending.Count) {
        $entry = $pending.Pop()
        if (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw 'Refusing to delete a scratch tree that contains a reparse point.'
        }
        if ($entry -is [IO.DirectoryInfo]) {
            Get-ChildItem -LiteralPath $entry.FullName -Force | ForEach-Object { $pending.Push($_) }
        }
    }
    Remove-Item -LiteralPath $item.FullName -Recurse -Force -ErrorAction Stop
}

$tempRoot = (Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName.TrimEnd('\')
$work = Join-Path $tempRoot ('monteblanc-file-qa-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
try {
    $app = Join-Path $work 'app'
    # NSIS requires /D to be last and its path to be unquoted even with spaces.
    $installerProcess = Start-Process -FilePath $setup -ArgumentList "/S /PORTABLE /NS /D=$app" -WindowStyle Hidden -PassThru
    Wait-ForCandidate $installerProcess 120000 'Portable setup'
    $exe = Join-Path $app 'monteblanc.exe'
    $marker = Join-Path $app 'portable'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf) -or
        -not (Test-Path -LiteralPath $marker -PathType Leaf) -or
        (Get-Content -LiteralPath $marker -Raw).Trim() -ne 'Handy Portable Mode') {
        throw 'The installer did not create a portable Monteblanc profile. The app was not started.'
    }
    $models = Join-Path $app 'Data\models'
    New-Item -ItemType Directory -Path $models -Force | Out-Null
    Copy-Item -LiteralPath $modelFile -Destination (Join-Path $models "qa-speech$extension")
    $wav = Join-Path $work 'fixture.wav'

    if ($AudioPath) {
        $audio = Get-Item -LiteralPath $AudioPath
        if ($audio.PSIsContainer -or $audio.Extension -ne '.wav') { throw 'Expected a WAV file.' }
        Copy-Item -LiteralPath $audio.FullName -Destination $wav
    }
    else {
        if ($PSVersionTable.PSEdition -ne 'Desktop') {
            throw 'Use Windows PowerShell 5.1 for built-in speech synthesis, or supply a WAV file.'
        }
        Add-Type -AssemblyName System.Speech
        $speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
        try {
            $voice = $speaker.GetInstalledVoices() | Where-Object {
                $_.Enabled -and $_.VoiceInfo.Culture.Name -eq $VoiceCulture
            } | Select-Object -First 1
            if (-not $voice) { throw "No installed voice for $VoiceCulture. Supply a WAV instead." }
            $speaker.SelectVoice($voice.VoiceInfo.Name)
            $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(
                16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,
                [System.Speech.AudioFormat.AudioChannel]::Mono
            )
            $phrase = if ($ExpectedText) { $ExpectedText } else { 'The red mountain rises above the valley.' }
            $speaker.SetOutputToWaveFile($wav, $format)
            $speaker.Speak($phrase)
            $speaker.SetOutputToNull()
            if (-not $ExpectedText) { $ExpectedText = 'red mountain rises above the valley' }
        }
        finally { $speaker.Dispose() }
    }

    $expected = Normalize-Words $ExpectedText
    if (-not $expected) { throw 'Expected text must contain letters or digits.' }
    $arguments = "--transcribe-file `"$wav`" --model qa-speech --repeat $Repeat --json"
    if ($PSBoundParameters.ContainsKey('DeviceIndex')) { $arguments += " --device-index $DeviceIndex" }
    $stdout = Join-Path $work 'asr.jsonl'
    $stderr = Join-Path $work 'asr.stderr'
    $candidate = Start-Process -FilePath $exe -WorkingDirectory $app -ArgumentList $arguments `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr -WindowStyle Hidden -PassThru
    Wait-ForCandidate $candidate 180000 'Packaged file transcription'
    $line = Get-Content -LiteralPath $stdout -Encoding UTF8 | Where-Object {
        $_.TrimStart().StartsWith('{')
    } | Select-Object -Last 1
    if (-not $line) { throw 'The application emitted no transcription report.' }
    $result = $line | ConvertFrom-Json
    $actual = Normalize-Words $result.text
    if ($result.model -ne 'qa-speech' -or $result.audio_secs -le 0 -or
        @($result.transcribe_ms).Count -ne $Repeat -or
        -not (" $actual ".Contains(" $expected "))) {
        throw 'Unexpected transcription result. Check the model, input format and expected phrase.'
    }
    $report = [ordered]@{
        passed = $true
        input = if ($AudioPath) { 'local WAV' } else { 'synthetic speech' }
        installer_sha256 = $InstallerSha256.ToLowerInvariant()
        model_sha256 = $ModelSha256.ToLowerInvariant()
        backend = $result.bound_backend
        requested_device = $result.requested_device
        audio_seconds = $result.audio_secs
        load_ms = $result.load_ms
        transcribe_ms = @($result.transcribe_ms)
        best_realtime_factor = $result.rtf
    }
    if ($ShowTranscript) { $report['transcript'] = $result.text }
    [pscustomobject]$report | ConvertTo-Json -Depth 4
}
finally {
    Remove-ScratchDirectory $tempRoot $work
}
