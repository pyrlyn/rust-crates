---
title: speech-capture
tags:
  - rust-crates
  - module
---

# speech-capture

Everything between a sound source and a speech-to-text engine: microphone capture, audio file decode, resampling to 16 kHz mono and an energy voice-activity detector, with optional whisper.cpp transcription.

| | |
| --- | --- |
| Path | [`rust/speech-capture`](../../rust/speech-capture) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Recorder::start(max)` and `stop()`: record the default microphone into memory.
- `InputDevice::find(name)` and `start(sink)`; `OutputDevice::find(name)` and `start(source)`; `input_device()`.
- `decode_audio(path)` (feature `decode`): wav, flac, ogg, mp3, aac or mp4 to mono 16 kHz samples with an `AudioProbe`; also `pcm_sha256`, `pcm_to_wav_bytes`.
- `resample_to_16k`, `resample_mono`, `TARGET_SAMPLE_RATE`.
- `energy_vad(samples, rate)`: the speech spans of a clip, as `VadSpan`s.
- `Transcriber::load(model)` and `transcribe(pcm, language)` (feature `whisper`).

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `decode` | yes | `dep:hound`, `dep:serde`, `dep:sha2`, `dep:symphonia` |
| `whisper` | no | `dep:whisper-rs` |

## Behavior and limits

- On Linux, building needs the ALSA headers (`libasound2-dev`); CI installs them.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `cpal`, `hound`, `ringbuf`, `rubato`, `serde`, `sha2`, `symphonia`, `thiserror`, `tracing`, `whisper-rs`.

## Source and tests

- [`src/`](../../rust/speech-capture/src): `capture.rs`, `decode.rs`, `error.rs`, `input.rs`, `lib.rs`, `output.rs`, `resample.rs`, `stream.rs`, `transcribe.rs`, `vad.rs`.
- Crate README: [`rust/speech-capture/README.md`](../../rust/speech-capture/README.md).
- Changelog: [`rust/speech-capture/CHANGELOG.md`](../../rust/speech-capture/CHANGELOG.md).

Back to [[Modules]].
