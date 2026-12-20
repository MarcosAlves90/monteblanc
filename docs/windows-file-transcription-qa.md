# Windows file-transcription QA

This test runs the packaged speech worker in an isolated portable copy of
Monteblanc. It does not open the app UI or use the physical microphone, audio
devices, clipboard, existing settings, or a network inference service. The
default fixture synthesizes a sentence locally through Windows Speech and
writes 16 kHz mono 16-bit PCM WAV. Monteblanc transcribes the speech; it does
not translate it. After checking the recognized words, the script reports
model-load and inference times and removes its scratch installation.

## Run the test

1. Get the Windows x64 NSIS installer from a trusted build of this branch
   (the `monteblanc-windows-x64` artifact on GitHub Actions). Obtain the expected
   SHA-256 of the installer separately so an incorrect file cannot run.
2. Download a compatible model. For the default English fixture, use
   [Whisper tiny.en Q5_1 at the pinned whisper.cpp revision](https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-tiny.en-q5_1.bin).
   Its SHA-256 is
   `c77c5766f1cef09b6b7d47f21b546cbddd4157886b3b5d6d4f709e91e66c7c2b`.
3. From **Windows PowerShell 5.1**, in the repository root:

   ```powershell
   .\scripts\qa\windows-file-transcription.ps1 `
     -Installer 'C:\qa\Monteblanc-Windows-x64-setup.exe' `
     -InstallerSha256 '<expected installer SHA-256>' `
     -Model 'C:\qa\ggml-tiny.en-q5_1.bin' `
     -ModelSha256 'c77c5766f1cef09b6b7d47f21b546cbddd4157886b3b5d6d4f709e91e66c7c2b'
   ```

Success prints JSON with `passed: true`, the speech backend, and
the timing for each run. By default it does not print the transcript. Use
`-ShowTranscript` only with non-sensitive material. To compare a known device,
pass `-DeviceIndex` from the installed app's `--list-devices` output. Compare
the first inference separately from warmer runs.

## Test a local recording or a video you can use

There is no need to stream a video or open YouTube during a test. Use a local
file you own or have permission to use. Convert a short test segment to the
same WAV format with FFmpeg:

```powershell
ffmpeg -i 'C:\qa\authorized-video.mp4' -t 15 -vn -ac 1 -ar 16000 -c:a pcm_s16le 'C:\qa\fixture.wav'
```

Add `-AudioPath 'C:\qa\fixture.wav' -ExpectedText 'a short known phrase from the clip'`
to the command above. Use a multilingual model for Portuguese audio; the
English-only sample model is not appropriate. To generate Portuguese audio
without a clip, use `-VoiceCulture pt-BR -ExpectedText 'a Portuguese test sentence'`
with an installed Portuguese Windows voice and a verified multilingual model.
The comparison ignores punctuation, accents, and case, but checks the expected
word sequence. Use a short clip with clear speech and a unique phrase.

## What a pass proves

A pass exercises the actual Windows installer, local model discovery, the
native speech worker, file decoding, and transcription. This is not a
microphone, global shortcut, automatic paste, or AI rewrite test. To validate
those, use a separate interactive test with a virtual audio cable and a scratch
editor; that test does not require a physical microphone either.
