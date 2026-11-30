# Still-image boundary

`still` exposes four formats, validated quality, effort and sample layouts. Codec settings, parser state and zenpixels storage are private. `optimizer` selects verified bytes without filesystem effects; `publication` owns file transactions. Unrelated zune library operations remain available.

The product scope is a still-image CLI for JPEG, PNG, WebP and AVIF on macOS ARM64 and Linux ARM64/x86-64. Windows, animation and other formats are outside that scope. Keep the operation-first CLI and preserve unrelated public library contracts. Production codecs may use permissively licensed native code (C/C++, FFI, upstream SIMD/assembly) built from vendored, pinned sources recorded in [VENDOR.md](VENDOR.md); copyleft code never enters the production graph. The native WebP encoder baseline is vendored libwebp under the campaign in [roadmap.md#campaign-native-webp-competitiveness](roadmap.md#campaign-native-webp-competitiveness); the pure-Rust Webpkit lane remains independent for browser use, compatibility at the WebP dimension edge and experiments. Do not add a plugin registry, server or persistent cache to this pipeline.

## Source and contract map

| Boundary | Source | Contract |
| --- | --- | --- |
| Arguments, planning, workers and reporting | `src/cli/command.rs`, `src/runtime.rs` | [CLI](CLI.md) |
| Decode, encode, sample layouts and color | `src/still.rs`, `src/still/` | [Color](COLOR.md), [AVIF](AVIF.md) |
| Candidate selection and fidelity | `src/optimizer.rs`, `src/perceptual.rs` | [Optimization](OPTIMIZATION.md), [scoring](SCORING.md) |
| Filesystem transactions and cancellation | `src/publication.rs`, `src/cancellation.rs` | [CLI file and shutdown behavior](CLI.md) |
| Retained library operations and helpers | `src/operations/`, `src/limits.rs`, `src/error.rs`, `src/exit.rs` | Public Rust API documentation |
| Regression fixtures and measurement | `tests/`, `benches/`, `examples/benchmark.rs` | [Behavior matrix](../tests/parity.md), [benchmarks](../BENCHMARKS.md) |
| Packaging and distribution | `scripts/package-source`, `scripts/package-release.py` | [Release](RELEASE.md), [provenance](PROVENANCE.md) |

The CLI uses `SystemBudget` for admission. The retained `LimitSet`, `ImgError` and `RunState` APIs serve library callers; they do not define the current CLI's fixed still-image limits or reporting path.

zenpixels and zencodec retain the shared pixel-descriptor, metadata and resource-limit types. A local format enum keeps implementation traits out of the public API. PixelBuffer carries native interleaved 16-bit samples. No registry or generalized pipeline is needed.

JPEG decoding uses zune-jpeg 0.5.15. JPEG encoding uses vendored jpegli from libjxl 0.11.1, with progressive level 2 and 4:4:4 color. Fast, balanced and best use the same settings; quality is rounded and clamped to 1–100. Gray remains single-component. Cancellation is checked before encoding, between scanline batches and before finishing; jpegli itself is not interruptible. Four-component CMYK/YCCK, non-eight-bit JPEG, MPF auxiliary images, HDR gain-map signaling, trailing payloads and application metadata after scan start are refused. A bounded marker walker distinguishes entropy stuffing/restarts from real markers across progressive scans; this closes base-image extraction and late-profile/orientation loss. Inspection still reports declared precision, multi-image/HDR signals and metadata headers. Same-format lossless JPEG is an optimizer-owned byte copy.

PNG decoding uses png 0.18.1 with eight- and sixteen-bit layouts and CRC-checked, size-bounded ancillary chunks. Encoding uses the vendored OxiPNG 10.2.1 with libdeflate 1.26: effort fast, balanced and best map to OxiPNG preset 0, preset 0 with libdeflate level 8, and preset 2. Lossless reductions are limited to ones that keep the decoded samples, the declared bit depth (no 16-to-8 reduction), hidden RGB under zero alpha (alpha optimization off), and RGB color signaling (no grayscale reduction when ICC, cICP or another color chunk is present). Score search bisects palette size until the passing and failing sizes are adjacent and then stops, as AVIF search does with qindex; on 48 RGB and RGBA PNGs at scores 80, 90 and 95 this halved wall time (0.48x) with identical bytes in 142 of 144 cases and at most 0.4% larger in the others. Direct quality maps to 2–256 palette entries via quantette 0.6.0 (Oklab, Wu/kmeans, Floyd–Steinberg dithering, single-threaded) and refuses grayscale sources, nonopaque alpha, 16-bit samples and wide-gamut inputs it cannot represent. Ancillary chunks are bounded and CRC-checked; unsafe-to-copy or layout-sensitive chunks require strip before rewriting. CICP is written on encode, read as decode color authority, and reported by describe.

WebP decoding uses image-webp 0.2.4 (image-rs) for container inspection, animation rejection and metadata. On x86-64, still VP8 first decodes through vendored libwebp into the validated packed RGB or RGBA output buffer. If native decoding fails, image-webp handles the input as before. VP8L and other architectures continue to use image-webp for frame decoding. Encoding uses vendored libwebp 1.6.0 through the ownership-safe `codecs/libwebp-sys` shim. Lossless fast, balanced and best map to libwebp lossless levels 1, 6 and 9; lossy fast, balanced and best map to methods 4, 5 and 6 at the requested quality. The shim imports tightly packed RGB or RGBA samples, uses exact lossless compression, preserves exact lossless alpha in lossy mode, embeds ICC, EXIF and XMP through libwebp mux, forwards cooperative cancellation through libwebp's progress hook, and uses libwebp's threaded encoder. Webpkit remains the pure-Rust and experimental encoder lane. The 16,384-pixel edge is an open compatibility gap: Webpkit can emit VP8L there, but the image-webp production decoder rejects that dimension, so the edge is not a qualified round-trip path. High-depth reduction is refused. AVIF's decoder is a bounded unsafe C shim over vendored dav1d 1.5.4 (BSD-2-Clause, 8- and 16-bit templates, upstream ARM and x86 assembly enabled; [integration](codecs/dav1d-integration.md)); encoding uses vendored libavif 1.4.2 and libaom 3.13.1 (BSD-2-Clause), with speed 8 for Fast and 6 for Balanced and Best, which embeds EXIF only, so common-sRGB AVIF candidates drop ICC in favor of NCLX signaling and XMP-bearing candidates are refused. [Color](COLOR.md) and [scoring](SCORING.md) own preparation and fidelity rules.

The still-image boundary sets ceilings of 16,384 pixels per side, 16,777,216 pixels total, 128 MiB compressed input/output and 8 MiB decoded metadata. PNG inspection and decoding count retained ancillary chunks together with expanded compressed text and ICC data before probing. CLI admission reserves each image's compressed input before reading it, then grows the reservation to the working set while holding a single admission lock, so jobs waiting for memory hold none that is uncounted. Scored and quality work reserves 112 bytes/pixel with the fast SSIMULACRA2 reference (160 with a declared alpha channel, which keeps two references), or 72 (80 with alpha) with the compact reference when the fast reservation does not fit in the memory free at admission (scores are identical). WebP and automatic selection keep 256, and lossless work reserves less, plus compressed buffers per active image. Fast scored WebP-to-WebP optimization uses the compact reference on inputs of at least 4 Mi pixels. Comparison applies the same two tiers to the larger input plus both compressed buffers before decoding. Library callers choose with `Request::scoring_memory`. These reservations are not measured RSS claims.

Publication opens each directory component with O_NOFOLLOW. New files use exclusive staging and atomic no-clobber publication. In-place callers must open a `ReplacementSource`, which takes a nonblocking exclusive parent-directory lock before opening the source and holds it until the source is dropped. Only that type authorizes `Destination::Replace`. Cooperating processes conflict when writing any files in the same directory; CLI jobs in the same batch serialize by directory. An in-place job must have exclusive ownership against external writers: a forced external atomic save between the source identity check and rename was overwritten, and another identity check cannot make the rename conditional. File data and parent directory are synced; later errors identify committed output. RAII removes only owned unpublished staging files. New staging files start owner-only (0600); in-place publication copies source permissions.

Destination keys honor APFS case and Unicode collation without changing actual native path bytes. Output subtree exclusion uses directory IDs. macOS rejects invalid UTF-8 filenames with EILSEQ; Linux's real native-byte success case passes. JSON rejects such paths before writes.

## Development checks

Use the pinned nightly, kache and a repository-local TMPDIR. Do not run formatters.

```sh
mkdir -p .work/tmp
TMPDIR="$PWD/.work/tmp" RUSTC_WRAPPER=kache cargo build --locked --profile dist --features build-binary
make baseline-check
make test
make decoder-reference-check
make metric-reference-check
make benchmark-verify
cargo check --locked --no-default-features
cargo check --locked --no-default-features --features build-binary
cargo clippy --locked --all-features --all-targets
make native-build-check
```

Use `.work/tmp` for disposable images and `.work/wt` for worktrees. Keep tests away from the owner's image collection. `tests/baseline.rs` is the small end-to-end PNG and destination-safety baseline. The larger suites add independent decoder, color, metadata, filesystem and signal checks. Existing performance gates apply to measured claims, not to ordinary correctness checks. Remaining external proofs and retry commands are in [benchmark evidence](../BENCHMARKS.md#remaining-proofs).

The metric executable check needs JPEG XL 0.12.0 tools. Native libwebp and LittleCMS bindings and a separate-process system dav1d helper are development-only independent references. `make native-build-check` builds the release binary from a fresh target with every C/C++ compiler invocation logged and fails if any native source outside the vendored allowlist (libdeflate, libjxl, Highway, libaom, libavif, dav1d, libwebp and the local codec shims) is compiled; pkg-config and bindgen remain denied, CMake runs only inside the vendored libjpeg-turbo, libaom and libwebp build directories, NASM runs only through a logging wrapper whose assembled sources are checked against that allowlist, and libclang points to an absent path.

The [resolved normal/build inventory](../benchmarks/production-dependencies.json) excludes development edges and unions the three supported targets. Selected native code includes vendored libdeflate, jpegli, Highway, libaom, libavif, dav1d and libwebp assembly/SIMD, compiled statically. Actual macOS linkage contains only CoreFoundation, libc++, Objective-C, IOKit, iconv and libSystem. Static Linux ARM64 has no interpreter or dynamic section and passes an exact conversion/compare smoke test. The JPEG, PNG and AVIF suites pass on Linux x86-64 under emulation, and the static x86-64 release passes verify-release. Native x86-64 hardware timing remains unproven.
