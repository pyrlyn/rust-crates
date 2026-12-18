---
title: rgba-png
tags:
  - rust-crates
  - module
---

# rgba-png

RGBA8 frames and PNG files: encode, decode any PNG to RGBA under an allocation cap, compare pixels with a threshold and build diff images. A frame is tightly packed, row-major, 4 bytes per pixel.

| | |
| --- | --- |
| Path | [`rust/rgba-png`](../../rust/rgba-png) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.99 |
| License | Apache-2.0 |
| Publishing | `publish = false`: not released to crates.io |

## Entry points

- `encode_png(width, height, rgba)`: frame to an RGBA8 PNG with an sRGB chunk.
- `decode_png(bytes)`: PNG to `(width, height, samples)` as stored.
- `read_png_header(bytes, cap)`: returns a `PngHeader`; `size()` before decoding, `decode_rgba()` widens other color types and depths to RGBA8.
- `channel_delta`, `differing_pixels`, `diff_image`: comparison helpers.

## Behavior and limits

- The root `AGENTS.md` describes it as shared by scull (image decoding) and slint-bindings (screenshot tests).

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `png`.

## Source and tests

- [`src/`](../../rust/rgba-png/src): `lib.rs`.
- [`tests/`](../../rust/rgba-png/tests): integration tests.
- Crate README: [`rust/rgba-png/README.md`](../../rust/rgba-png/README.md).

Back to [[Modules]].
