# Vendored upstream sources

Production codec dependencies that are vendored live under `vendor/<crate>` and
are wired in through `[patch.crates-io]` in `Cargo.toml`, so the lockfile names
the exact snapshot. Every snapshot is an unmodified copy of a published crate
unless its entry lists local patches. `scripts/check-native-build` compiles the
release binary and fails if any native source outside an allowlisted snapshot
is compiled.

## libwebp 1.6.0

- Role: WebP encoding (`src/still/webp.rs` through `codecs/libwebp-sys`); decoding remains `image-webp`.
- Upstream: <https://github.com/webmproject/libwebp>, tag `v1.6.0`, tag object `b7e29b9d75bd31422b00c2a446d49d7af06c328d`, commit `4fa21912338357f89e4fd51cf2368325b59e9bd9`, tree `3a7830b9713d9187cf1211862d4571ff58b0d507`.
- License: BSD-3-Clause (`vendor/libwebp/COPYING`) with the upstream patent grant (`vendor/libwebp/PATENTS`).
- Local changes: none. The snapshot retains the library sources and build files needed for the static encoder, mux and SharpYUV libraries; tests, examples, image input helpers and command-line tools are omitted.
- Build: static `webp`, `webpmux` and `sharpyuv` libraries, upstream SIMD enabled, tools and extras disabled. The supported targets use `cc` and the reference-generated configurations recorded below. The narrow C shim owns `WebPPicture`, `WebPMemoryWriter` and `WebPMux` cleanup, imports tightly packed RGB/RGBA samples, forwards encoder progress as cooperative cancellation, and muxes ICC, EXIF and XMP chunks supplied by img.
- Regeneration: verify the `v1.6.0` tag and commit above in a fresh upstream clone, replace the retained files without local edits, then run the WebP tests and `make native-build-check`.

## libjpeg-turbo 3.2.1

- Role: JPEG sample decoding (`src/still/jpeg.rs` through
  `codecs/libjpeg-turbo-sys`); the published zune-jpeg 0.5.15 crate still
  parses headers and metadata. zune-jpeg was vendored with a refinement patch
  until libjpeg-turbo replaced it (history: `bdaab5c`).
- Upstream: <https://github.com/libjpeg-turbo/libjpeg-turbo>, release 3.2.1,
  tarball `libjpeg-turbo-3.2.1.tar.gz` (sha256
  `c27ad72a68da151177929aa969ae773a2da5ac2af9ce946079314fdac8cece7f`),
  extracted unmodified into `vendor/libjpeg-turbo`.
- License: IJG and BSD-3-Clause (`LICENSE.md`, `README.ijg`); this software is
  based in part on the work of the Independent JPEG Group.
- Build: static libjpeg API library only, SIMD required (NEON on ARM64,
  NASM on x86-64); TurboJPEG, tools, tests and arithmetic coding are off.
  The supported targets use `cc` and the reference-generated configurations recorded
  below; x86-64 also uses NASM. The
  shim decodes with the accurate integer IDCT and fancy upsampling, turns every
  libjpeg warning into an error and applies img's memory limit.
- Local patch, `src/jmemnobs.c`: `jpeg_get_large` and `jpeg_free_large` map
  objects of at least 1 MiB (whole-image progressive coefficient buffers)
  directly with `mmap`/`munmap`, so each candidate decode returns its pages
  instead of leaving them in the system allocator's large-block cache.
- Local patch, `src/jdphuff.c` (`decode_mcu_AC_refine`): each block's
  already-nonzero band coefficients become a 64-bit zigzag mask (NEON table
  lookup on ARM64, scalar loop elsewhere), and zero runs and correction bits
  are located with bit scans, reading correction bits up to 16 at a time,
  instead of testing every coefficient. Decoded samples and errors are
  identical to the unpatched release on 816 valid, truncated and bit-flipped
  inputs; only the byte count in corrupt-data warnings can differ, because
  the bit buffer refills at different points. It cuts jpegli progressive
  decode by about a quarter.
- Regeneration: download and verify the release tarball, replace the tree,
  reapply the patch (`git diff` of `vendor/libjpeg-turbo/src/jdphuff.c`
  against the tarball), then compare decoded samples with the unpatched
  release and rerun `make native-build-check` and the JPEG tests.

## oxipng 10.2.1

- Role: exact PNG optimization and encoding (`src/still/png.rs`).
- Upstream: <https://github.com/oxipng/oxipng>, commit
  `36f3ef8aac65ecf1761739ea2f2e530281f1312b` (crates.io `oxipng 10.2.1`,
  checksum `52a88e3e5c2ad82e691b219e2b45a90eb5a51d26a434c7e191563e957a48e07a`).
- License: MIT (`vendor/oxipng/LICENSE`).
- Features: `default-features = false`, `parallel`. The CLI (`binary`),
  `zopfli`, `sanity-checks`, `freestanding` and `system-libdeflate` are off.
- Local patch, `src/deflate/deflater.rs`: at libdeflate levels 5 and above,
  filtered image data of at least 2 MiB is compressed as 1 MiB chunks in
  parallel (rayon, serially without `parallel`), each primed with the
  preceding 32 KiB through `deflate_compress_chunk`, joined by sync flushes
  into one zlib stream with the whole-input Adler-32. A final remainder of at
  most `55 - 4 * level` bytes, which `deflate_compress_chunk` rejects, joins the
  preceding chunk. Output depends on the chunk size and input length, not on
  the thread count. On 98 development PNGs (gated, paired,
  3 rounds) total encode time falls to 0.65x (fast), 0.49x (balanced) and
  0.49x (best) of the single-stream encoder, with total bytes +0.007%, -0.010%
  and +0.014%; the largest group change is best photo +0.06% (filter
  selection on near-ties), the largest file +0.5%.
- Local patch, `src/evaluate.rs`: a filter set that contains MinSum skips the
  separate unfiltered (NONE) trial unless the candidate is indexed or below
  eight bits per sample, libpng's own exception. Preset 0 (img's fast and
  balanced) therefore compresses one trial instead of two for RGB and gray
  images; outputs were byte-identical on all 98 development PNGs.

## libdeflater 1.26.1 and libdeflate-sys 1.26.1

- Role: Rust bindings (libdeflater) and bundled C build (libdeflate-sys) for
  libdeflate, the DEFLATE compressor OxiPNG uses.
- Upstream: <https://github.com/libdeflater/libdeflater>, commit
  `260e1e9a333e32e769855c1ad1f203289e0a3c8d` (crates.io checksums
  `0cbb8285d2e2bd4b8d4155840ae81929354b4ba0d7b3c272c84761ffa2141e1f` and
  `d7870e5fbd2766179a937c725fb11f4ca0ef025d982beb61bd3ce755425bd19c`).
- Bundled C: libdeflate v1.26 from <https://github.com/ebiggers/libdeflate>.
  `vendor/libdeflate-sys/libdeflate/` is the v1.26 release tarball (sha256
  `bba03fffc5538576213675ce6968fcff6ce2e67d82e4d5febea2d05f9f13cf85`) plus
  the patch below.
- Licenses: libdeflater/libdeflate-sys Apache-2.0
  (`vendor/libdeflater/LICENSE`, `vendor/libdeflate-sys/LICENSE`);
  libdeflate MIT (`vendor/libdeflate-sys/libdeflate/COPYING`).
- Build: the crate's `build.rs` compiles the eleven libdeflate library
  sources statically with `cc`, including libdeflate's ARM and x86 runtime
  CPU-feature dispatch. The `dynamic` feature is off, so no system libdeflate
  is probed or linked.
- Supported targets: aarch64-apple-darwin, aarch64-unknown-linux-musl,
  x86_64-unknown-linux-musl (static).
- Local patches: `libdeflate_deflate_compress_chunk()` (`lib/deflate_compress.c`,
  `libdeflate.h`) compresses bytes that follow up to 32 KiB of history: the
  lazy and near-optimal compressors insert the history into their
  matchfinders without output, and non-final chunks end in an empty stored
  block instead of a final block. Levels below 5 return 0. libdeflater binds
  it as `Compressor::deflate_compress_chunk`, and libdeflate-sys's `build.rs`
  declares `rerun-if-changed` for the C tree so edits rebuild it.

## dav1d 1.5.4

- Role: AV1 plane decode for AVIF (`src/still/av1.rs`).
- Upstream: <https://code.videolan.org/videolan/dav1d>, tag 1.5.4, commit `191bdda98ec3c68137754dc97da1db34043d7cd4`.
- License: BSD-2-Clause (`vendor/dav1d/COPYING`).
- Local changes: none to upstream source; the upstream CI configuration is omitted. `codecs/dav1d-sys` supplies the cc build and a C shim using upstream headers. The ARM64 source list excludes `lf_mask.S`, which was introduced after 1.5.4.
- Build: 8- and 16-bit templates and ARM64 assembly enabled; `HAVE_ALIGNED_ALLOC=1` matches upstream Meson on this host. The shim requests one thread, one frame of delay, and film grain. The decoder retains the picture until color conversion is complete. Qualification and checkasm results are in [dav1d integration](codecs/dav1d-integration.md).

## fast-ssim2 0.9.1

- Role: SSIMULACRA2 scoring of encoded candidates (`src/perceptual.rs`).
- Upstream: <https://github.com/imazen/fast-ssim2>, crates.io
  `fast-ssim2 0.9.1`, checksum
  `e1f3216821c49c3988daa5f35451152559093e7b55c065ec3240ec60a11cc61b`
  (VCS commit `b02184f76193973ea28df8fb6a8584e821810d60`).
- License: BSD-2-Clause AND BSD-3-Clause AND MIT (`LICENSE`, `LICENSE.arm`,
  `LICENSE.libjxl`).
- Local patch, `src/pipeline/simd.rs` (recursive Gaussian): the horizontal
  pass copies each eight-row strip into a column-major scratch strip, runs the
  unchanged eight-lane IIR on contiguous vectors and copies the results back,
  instead of gathering eight strided rows per lane and scattering each output.
  The vertical pass keeps the previous two filter states in registers instead
  of a dynamically indexed four-entry ring and walks sixteen columns per call
  (eight-column blocks and the overlapped tail are unchanged). Per-lane
  arithmetic and operation order are unchanged, so blurs and scores are
  bit-identical to the published crate. Without `rayon`, the distorted side
  blurs and aggregates one channel at a time (channel sums are independent),
  holding three blur planes per scale instead of nine. The `rayon` path, unused
  by img, is unchanged and still compiles. Per-candidate scoring time fell to
  0.67–0.82× on Apple M1.
- Local patch, `src/precompute.rs`: `Ssimulacra2Reference::from_linear_planes`
  and `compare_linear_planes` take owned, opaque, linear BT.709 planes and pass
  them straight to the existing scale walk. The slice API copies interleaved
  input into planes and then clones them again; the planar entry points skip
  both copies and are bit-identical to the slice path on the same samples.
- Local patch, `src/pipeline/{simd,precompute}.rs`: without `rayon`, the
  distorted side computes each channel's three blurs row by row (horizontal
  rows in eight-row blocks kept only while the vertical recursion needs them,
  vertical recursion advanced one row at a time across all columns) and feeds
  each finished row to the SSIM and edge sums, instead of holding three blurred
  planes and a scratch plane. Every blurred value follows the same recursion
  and the sums accumulate in pixel order, so scores are bit-identical;
  `tests/score_planar.rs` checks this against the uncached
  `compute_ssimulacra2` for odd sizes, gray and alpha.
- Local patch, `src/pipeline/precompute.rs`: distorted-side streamed channels
  run independently on the shared rayon pool at one megapixel and above; each
  channel retains its original recursive blur and serial sum order. Smaller
  scales and single-thread pools use the serial path. At most three channels'
  row buffers coexist, independent of image height; no full blur planes are
  introduced. The same cancellation checks occur at scale boundaries.
- Local patch, `Ssimulacra2Reference::from_linear_planes_compact`: the
  reference keeps only each scale's XYB planes, and comparisons stream μ1 and
  σ1² beside the distorted blurs (five row streams per channel instead of
  three). Scores are bit-identical (same test, both modes); a scored 8 MP JPEG
  peaks at 41 instead of 73 B/px of footprint and takes about 15-20% longer.
- Regeneration: unpack the published crate, reapply the patch with
  `git diff` from the vendoring commit, and confirm bit-identical scores with
  `make metric-reference-check` and the score loop built by
  `benchmarks/codecs/loops-build.sh` (`IMG_BASE` at an unpatched checkout).

## Updating a snapshot

1. Bump the version in `Cargo.toml` and run `cargo update -p <crate>` with the
   patch entry temporarily removed, so Cargo records the new registry checksum.
2. Replace `vendor/<crate>` with the extracted crate
   (`~/.cargo/registry/src/*/<crate>-<version>`) and confirm with
   `diff -r` that it is byte-identical.
3. For libdeflate-sys, diff `libdeflate/` against the upstream release tarball
   and record its sha256.
4. Restore the patch entry, update this file, and rerun
   `make native-build-check`, the PNG codec tests and the PNG benchmark.

Binary distributions carry the license files listed above; see
`docs/PROVENANCE.md`.

## jpegli and Highway

jpegli is from libjxl v0.11.1, commit `794a5dcf0d54f9f0b20d288a12e87afb91d20dfc`, BSD-3-Clause with the upstream PATENTS file. Highway is commit `457c891775a7397bdb0376bb1031e6e027af1c48`, Apache-2.0. The libjpeg API headers are from libjxl's libjpeg-turbo submodule at `8ecba3647edb6dd940463fedf38ca33a8e2a73d1`, under the IJG license. This software is based in part on the work of the Independent JPEG Group.

The libjxl snapshot contains the files in `JPEGXL_INTERNAL_JPEGLI_SOURCES`, `lib/jxl/base/{bits,byte_order,common,compiler_specific,include_jpeglib,printf_macros,sanitizer_definitions,status}.h`, and the public `jxl/types.h`. It also contains the libjpeg API headers, their license texts, and libjxl's LICENSE, PATENTS, and AUTHORS. Highway contains the transitive headers needed by the library sources, including the architecture-specific `hwy/ops` headers, and `abort.cc`, `aligned_allocator.cc`, `nanobenchmark.cc`, `per_target.cc`, `print.cc`, `targets.cc`, and `timer.cc`. Tests, programs, and unrelated codecs are omitted.

To regenerate the current trimmed snapshot, check out libjxl at the pinned commit with its submodules. Set `jxl_checkout` to that checkout and copy the tracked file list:

```sh
git ls-files vendor/libjxl | while IFS= read -r path; do
    mkdir -p "$(dirname "$path")"
    cp "$jxl_checkout/${path#vendor/libjxl/}" "$path"
done
git ls-files vendor/highway | while IFS= read -r path; do
    mkdir -p "$(dirname "$path")"
    cp "$jxl_checkout/third_party/highway/${path#vendor/highway/}" "$path"
done
```

One local patch, in `lib/jpegli/quant.cc`: grayscale output uses the perceptual YCbCr luma table, non-linear distance scaling and luma zero-bias that jpegli applies to YCbCr, instead of the Annex K table with linear scaling. Upstream applies its tuned quantization only to YCbCr. At matched SSIMULACRA2 on the grayscale and text inputs this makes the smallest attainable output 3.0%, 2.2% and 1.8% smaller than Zen Best at scores 80, 90 and 95, against 9.5%, 9.2% and 2.1% larger before. `grayscale_uses_the_perceptual_luma_quantization_of_color_output` in `tests/jpeg_codec.rs` fails without it. Reapply it after regenerating: every `JCS_YCbCr` test in `SetQuantMatrices` table selection and in `InitQuantizer`'s zero-bias setup also accepts `JCS_GRAYSCALE`, and the third chroma table is assigned only for YCbCr.

A second local patch, in `lib/jpegli/entropy_coding.cc`, speeds the progressive AC tokenizers: each block's coded and nonzero coefficients are packed into 64-bit masks and only set bits are visited, instead of testing every coefficient of every scan. Output is byte-identical (322 encodes: all 23 qualification inputs at qualities 40–100, balanced and best). It cuts color balanced encode at quality 90 from 30.6 to 19.2 ms. Reapply it by replacing the per-coefficient loops in `TokenizeACProgressiveScan` and `TokenizeACRefinementScan` with the mask walk.

A third local patch, in `lib/jpegli/memory_manager.cc`, maps pool allocations of at least 1 MiB directly with `mmap` and unmaps them when the pool is freed, recording each block's size, instead of `malloc` or Highway's aligned allocator. Output is unchanged; freed coefficient and token buffers stop lingering in the system allocator's large-block cache between candidate encodes (see `src/allocator.rs`). Reapply it in `Alloc` and `FreePool`.

For an update, compare `JPEGXL_INTERNAL_JPEGLI_SOURCES` and the transitive include closure against the new upstream build. Add or remove files as needed, update the pins, and run `make native-build-check` and the JPEG tests.

The local trellis quantizer in `lib/jpegli/encode_streaming.cc` derives from MozJPEG v4.1.5 `jcdctmgr.c` and initializes its rate estimate from jpegli’s Huffman tables; these carry IJG and BSD-style licenses. Their copyright notices are retained in the source, and the IJG terms are in `third_party/libjpeg-turbo/README.ijg`. Reapply the encoder master flag, API setter, and coefficient quantization patch when updating jpegli. The shim enables it for Balanced and Best.

The local `jpegli-sys` build compiles the sources with `cc` in C++17 mode. It writes the libjpeg configuration header with the upstream values: ABI 62, 8-bit samples, and memory source and destination support. The build does not run CMake. The shim's `error_exit` throws a C++ exception that each exported shim function catches and turns into an error return, so jpegli destroys its stack objects and nothing unwinds into Rust. `HWY_DISABLED_TARGETS` limits Highway's compiled targets to NEON on ARM64 and SSE2, SSE4 and AVX2 on x86-64; SVE, AVX-512 and SSSE3 code is not built.

On Alpine, the release image uses `g++` and `linux-headers`: GCC supplies its C++ headers and Highway uses the ARM hardware-capability definitions. The musl release link uses the image's static `libstdc++.a` under the existing static-link policy; macOS uses the operating system's libc++.

## libavif and libaom

The AVIF encoder uses libavif v1.4.2, commit `bd32fb40a3b2028eb555b67f769c57a32ed8a1b4`, and libaom v3.13.1, commit `d772e334cc724105040382a977ebb10dfd393293`. Both are BSD-2-Clause; libaom also includes the AOM Patent License 1.0. Retained files are byte-identical to the upstream tarballs except one patch: `build/cmake/aom_optimization.cmake` also reads `nasm -h` and accepts `-Oflags`, because NASM 3 prints options only in `-h` and spells multipass optimization `-Oflags` and libaom's check otherwise rejects the Alpine release image's NASM 3.01. Drop the patch once upstream accepts NASM 3. A second libaom patch, in `aom_mem/aom_mem.c`, maps blocks of at least 1 MiB directly with `mmap` (the preceding page stores the tagged mapping address and length) and unmaps them in `aom_free`, so frame and analysis buffers freed between candidate encodes return their pages instead of staying in the system allocator's large-block cache; this cut scored AVIF peak footprint from 105 to 86 B/px at 3 MP with identical output. A third libaom patch adds the control `AV1E_SET_IMG_CQ_QINDEX` (`aom/aomcx.h`, `av1/av1_cx_iface.c`), which sets the constant-quality base qindex (1 to 255) directly instead of through the 0 to 63 `cq-level` scale; 0 keeps the upstream derivation. libavif carries two matching patches in `src/codec_aom.c`: the codec option `img-cq-qindex` calls that control after encoder initialization, and `aomQualityToQuantizer` is no longer `static`, so the shim can map integer qualities to the qindex values libavif itself would choose. libaom's bundled fastfeat, vector and x86inc licenses accompany release binaries.

To regenerate, verify and extract the tarballs pinned by `benchmarks/codecs/avif/build.sh` into `vendor/libaom` and `vendor/libavif` (strip each archive's top directory), then trim. From libaom, remove `apps/`, `doc/`, `examples/`, `tools/`, `third_party/googletest`, `third_party/highway`, `third_party/libwebm`, `third_party/libyuv`, and everything in `test/` except `test.cmake` and `test_data_util.cmake`, which the top-level CMakeLists includes unconditionally. From libavif, keep only `LICENSE`, `include/` and `src/`. The build sets `CONFIG_LIBYUV=0`, `CONFIG_WEBM_IO=0` and leaves `CONFIG_HIGHWAY` at its default of 0, so the removed trees are never referenced. The local `libavif-sys` crate builds libaom statically, with decoding and upstream tools disabled, and compiles libavif with only AOM encoding enabled. It does not discover system codec libraries. The supported targets use `cc` and the reference-generated configurations recorded below; x86-64 also uses NASM.

### x86-64 Linux musl configuration references

On Alpine x86-64, with GCC 15.2 and NASM 3.01, the following CMake Release
configurations produced the committed files under each sys crate's
`config` directories (identical files are shared in `common` or `arm64`). Run these from the repository
root with `TMPDIR=$PWD/.work/tmp` and empty output directories:

```sh
cmake -S vendor/libwebp -B "$TMPDIR/webp-ref" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DBUILD_SHARED_LIBS=OFF -DCMAKE_INSTALL_LIBDIR=lib -DWEBP_ENABLE_SIMD=ON \
  -DWEBP_BUILD_ANIM_UTILS=OFF -DWEBP_BUILD_CWEBP=OFF -DWEBP_BUILD_DWEBP=OFF \
  -DWEBP_BUILD_GIF2WEBP=OFF -DWEBP_BUILD_IMG2WEBP=OFF -DWEBP_BUILD_VWEBP=OFF \
  -DWEBP_BUILD_WEBPINFO=OFF -DWEBP_BUILD_WEBPMUX=OFF -DWEBP_BUILD_EXTRAS=OFF \
  -DWEBP_BUILD_LIBWEBPMUX=ON
cmake --build "$TMPDIR/webp-ref"
cmake -S vendor/libjpeg-turbo -B "$TMPDIR/jpeg-ref" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DENABLE_SHARED=OFF -DENABLE_STATIC=ON -DREQUIRE_SIMD=ON \
  -DWITH_TURBOJPEG=OFF -DWITH_TOOLS=OFF -DWITH_TESTS=OFF \
  -DWITH_ARITH_DEC=OFF -DWITH_ARITH_ENC=OFF \
  -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_INSTALL_LIBDIR=lib
cmake --build "$TMPDIR/jpeg-ref"
cmake -S vendor/libaom -B "$TMPDIR/aom-ref" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DBUILD_SHARED_LIBS=OFF -DCONFIG_AV1_ENCODER=1 -DCONFIG_AV1_DECODER=0 \
  -DENABLE_NASM=ON -DENABLE_TESTS=0 -DENABLE_EXAMPLES=0 -DENABLE_TOOLS=0 \
  -DENABLE_DOCS=0 -DCONFIG_LIBYUV=0 -DCONFIG_WEBM_IO=0
cmake --build "$TMPDIR/aom-ref"
```

Copy WebP's `src/webp/config.h`; JPEG's `jconfig.h`, `jconfigint.h`, and
`jversion.h`; and AOM's `config/{aom_config.h,aom_config.asm,aom_config.c,
aom_dsp_rtcd.h,aom_scale_rtcd.h,aom_version.h,av1_rtcd.h}` and
`gen_src/{aom_av1_no_op.c,aom_dsp_no_op.c}` from the respective build trees.
Remove trailing whitespace from the two generated no-op C files. The generated
JPEG build date, AOM copyright year and AOM build-configuration string depend
on the generation date and build directory. Compare generated
configuration, `compile_commands.json`, defined archive symbols and SIMD flags
when updating; run the codec tests on each supported target.

### ARM64 configuration references

Use empty output directories. Choose one platform setup below, then run the
three configuration commands that follow. CMake, Perl and Ninja are needed
for reference generation, not product builds. On an ARM64 Mac with Apple Clang:

```sh
set -- -DCMAKE_OSX_ARCHITECTURES=arm64
aom_cpu=
```

For Linux musl, set `llvm` to the `bin` directory of the owned clang that
builds the release. Another compiler can fail libaom's feature probes and
silently drop SIMD: `zig cc` rejects its `-march` flags, which leaves only
baseline NEON.

```sh
set -- -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR=aarch64 \
  -DCMAKE_C_COMPILER="$llvm/clang" -DCMAKE_CXX_COMPILER="$llvm/clang++" \
  -DCMAKE_C_COMPILER_TARGET=aarch64-linux-musl \
  -DCMAKE_CXX_COMPILER_TARGET=aarch64-linux-musl \
  -DCMAKE_ASM_COMPILER_TARGET=aarch64-linux-musl \
  -DCMAKE_AR="$llvm/llvm-ar" -DCMAKE_RANLIB="$llvm/llvm-ranlib" \
  -DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY
aom_cpu=-DAOM_TARGET_CPU=arm64
```

Then, in the same shell and from the repository root:

```sh
cmake -S vendor/libwebp -B "$TMPDIR/arm-webp-ref" -G Ninja "$@" \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DBUILD_SHARED_LIBS=OFF -DCMAKE_INSTALL_LIBDIR=lib -DWEBP_ENABLE_SIMD=ON \
  -DWEBP_BUILD_ANIM_UTILS=OFF -DWEBP_BUILD_CWEBP=OFF -DWEBP_BUILD_DWEBP=OFF \
  -DWEBP_BUILD_GIF2WEBP=OFF -DWEBP_BUILD_IMG2WEBP=OFF -DWEBP_BUILD_VWEBP=OFF \
  -DWEBP_BUILD_WEBPINFO=OFF -DWEBP_BUILD_WEBPMUX=OFF -DWEBP_BUILD_EXTRAS=OFF \
  -DWEBP_BUILD_LIBWEBPMUX=ON
cmake --build "$TMPDIR/arm-webp-ref"
cmake -S vendor/libjpeg-turbo -B "$TMPDIR/arm-jpeg-ref" -G Ninja "$@" \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DENABLE_SHARED=OFF -DENABLE_STATIC=ON -DREQUIRE_SIMD=ON \
  -DWITH_TURBOJPEG=OFF -DWITH_TOOLS=OFF -DWITH_TESTS=OFF \
  -DWITH_ARITH_DEC=OFF -DWITH_ARITH_ENC=OFF \
  -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_INSTALL_LIBDIR=lib
cmake --build "$TMPDIR/arm-jpeg-ref"
cmake -S vendor/libaom -B "$TMPDIR/arm-aom-ref" -G Ninja "$@" ${aom_cpu:+"$aom_cpu"} \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DBUILD_SHARED_LIBS=OFF -DCONFIG_AV1_ENCODER=1 -DCONFIG_AV1_DECODER=0 \
  -DENABLE_NASM=OFF -DENABLE_TESTS=0 -DENABLE_EXAMPLES=0 -DENABLE_TOOLS=0 \
  -DENABLE_DOCS=0 -DCONFIG_LIBYUV=0 -DCONFIG_WEBM_IO=0
cmake --build "$TMPDIR/arm-aom-ref"
```

Copy JPEG's `simd/arm/neon-compat.h` in addition to its listed headers.
The ARM references do not assemble JPEG `.S` files: the SIMD archive lists
16 C sources. Both ARM64 targets use one AOM configuration: CRC32,
dot-product, i8mm, SVE and SVE2 are on with per-file `-march` flags and
selected at run time. The two references differ only in `CONFIG_PIC`, which
affects x86 assembly alone. Compare `compile_commands.json`,
dispatch headers and archive symbols whenever regenerating, since compiler
feature probes can change these partitions. Product builds do not run CMake,
Ninja or Perl.
