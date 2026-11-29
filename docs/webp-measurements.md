# WebP measurements

The current campaign baseline and measurement protocol are in the [roadmap](roadmap.md#campaign-webp-hillclimb). Detailed matched-score captures and reproduction context are in [BENCHMARKS](../BENCHMARKS.md). Measurements below describe the configurations tested, not a claim of current parity.

The 2026-11-15 matched-score capture deepened the optimal-parse chain walk to 256 and reduced large.png lossless output from 12,682 to 4,846 bytes. Its wall rose from 8,640 to 40,385 ms. The captured destination gate remained unmet.

The 2026-11-18 lossless comparison recorded camera L9 at 124,614 bytes versus cwebp -z9 at 123,720, coffee L9 at 340,156 versus 336,030, and mm-logo-alpha L1 at 24,720 versus 23,696. These cases do not bound the corpus.

In the newest capture containing both tools, five-run serial workflow medians were coffee minimum 80: 1.040 s versus 0.309 s, grass minimum 95: 1.430 s versus 0.393 s, and gravel minimum 90: 1.382 s versus 0.364 s. Achieved scores were respectively 80.42 versus 85.82, 95.22 versus 95.73, and 90.10 versus 94.19. See [timed capture](../benchmarks/results/timed-fast-defer.json). Later img-only runs cannot be compared because host drift was measured.

Several searches were rejected on the measured configurations: a trellis inner-loop micro-hoist was slower in all five paired rounds; an all-literal meta-Huffman shot saved 38 bytes on coins L6 while costing 5–11% wall on other inputs; transform-spec hashing found 20 distinct pixel streams among 20 mm-logo-alpha specs. These results do not rule out other changes.

At revision `ddb143b`, 373 lossless library tests passed with 4096 proptest cases, and independent dwebp decoding of L6 chelsea, text and coins matched source RGBA pixels. Native Linux timing was not measured.

## Current encoder profiles

Instruments Time Profiler sampled the symbolized dist encoder on an Apple M1 Max with one Rayon thread. Both profiles passed the host load gate before and after capture. The harness decoded the PNG once, packed RGBA8 samples, encoded once to save the output, then repeated the same encode for at least eight seconds. To reproduce, keep dist optimization and disable stripping, enable line-table debug info, and record the process with the Time Profiler template. For L1 use `Encoder::lossless().effort(Effort::level(1))`. For q90 use `Encoder::lossy().effort(Effort::AUTO).quality(90)`. Both use empty metadata.

| Input and mode | Target-process samples | Leading self-time shares |
| --- | ---: | --- |
| mm-logo-alpha, codec L1 | 54,823 | `find_candidates` 42.2%, cross-color transform leaf frames 17.4% |
| coffee, direct lossy q90 | 8,129 | `trellis_quantize_block` 19.9%, `block_token_cost` 10.4%, `bit_cost` 6.7% |

Independent dwebp decoding of the 24,720-byte L1 output reproduced the source samples, including hidden RGB. Coffee produced 59,772 bytes at SSIMULACRA2 81.94. The shares use sample weights for the leaf frame of the target process. The profile covers the first encode and one repeat for L1, and the first encode and 98 repeats for q90.

## Cross-color residual experiment

On an Apple M1 Max, five admitted paired rounds of the Fast lossless WebP workflow produced 35 byte-identical pairs. All 70 outputs passed independent fidelity checks. One attempt was discarded for an overlapping Cargo build. The candidate-to-baseline ratios were 1.058 [1.045, 1.072] for wall time, 0.998 [0.994, 1.001] for peak RSS and 1.000 for output bytes. On mm-logo-alpha, the candidate was at least 6.3% slower in each paired round. The baseline implementation remains in use.

To reproduce, build the dist binaries from `48dc91f` and from that revision with `residual_magnitude` in `codecs/webpkit/src/lossless/transform/cross_color.rs` evaluating `u32::from(i8::from_ne_bytes([byte]).unsigned_abs())` for its input byte. Run `benchmarks/codecs/workflow.py` in Fast lossless WebP mode on `coffee.png`, `large.png`, `grass.png`, `camera.png`, `chelsea.png`, `mm-logo-alpha.png` and `photopea-ui.png` under `benchmarks/corpus` with both binaries, five kept rounds and one Rayon thread.

## Current direct lossy size sweep

On the seven campaign inputs, img Balanced and cwebp 1.6.0 at methods 4 and 6 each produced a verified score at every quality from 0 through 100 in steps of five. All 441 outputs were byte-identical between the single-thread and default-thread configurations. Eleven of 21 input and target-score pairs had adjacent qualities that bracketed the score in all three tools. Across those pairs, the interpolated img byte ratios ranged from 0.962× to 1.295× against method 4 and from 0.993× to 1.295× against method 6. On `large.png` at score 80, the interpolated estimates were 21,068 bytes for img and 16,274 for both methods. This sweep established size and score. Wall and RSS require the paired replay of the bracketing encodes.

Use `img convert --format webp --quality Q --effort balanced` and `cwebp -q Q -m M -exact -alpha_q 100 -metadata all`. Set `RAYON_NUM_THREADS=1` for the single-thread configuration. For the default configuration, unset it and pass `-mt` to cwebp. Score every result through `benchmarks/codecs/verify.rs`. Use the adjacent bracket and linear byte interpolation in `benchmarks/codecs/jpeg/matching.py` at scores 80, 90 and 95.

### Matched direct lossy timing on Linux

On native Linux musl x86-64 (Ryzen 9 9950X, CPU affinity to four physical cores), 11 of 21 input and target pairs bracketed the target in all three tools. Those brackets retained five interleaved rounds per fixture in both thread configurations. All timed files matched the hashes of the scored sweep files. There were 141 rejected or deferred single-thread attempts and two default-thread attempts.

| Threads | cwebp method | img / cwebp wall | img / cwebp peak RSS | img / cwebp bytes |
| --- | ---: | ---: | ---: | ---: |
| One | 4 | 5.762× | 2.913× | 1.063× |
| One | 6 | 2.323× | 2.960× | 1.087× |
| Default | 4 | 3.019× | 2.915× | 1.063× |
| Default | 6 | 1.180× | 2.935× | 1.087× |

The table gives geometric means over matched input and score pairs. Wall uses the median of five linearly interpolated bracket measurements. Peak RSS uses the greater of the two bracket medians from three fresh encoder launches under `/usr/bin/time -f %M`. The latter avoids charging the benchmark runner's inherited RSS to short-lived encoders. Under default threading at score 80, img was 0.793× method 6 wall on photopea-ui and 6.954× on mm-logo-alpha.

## Lossless search removals

The single-thread direct size matrix covered seven inputs at L1, L6 and L9. Current Webpkit, three removal variants, and cwebp 1.6.0 produced 105 outputs. Independent dwebp decoding reproduced the source dimensions and RGBA8 samples for every output, including RGB under zero alpha. These direct encodes use empty metadata. Pixel verification compares expanded PNG samples, while the product workflow uses the original file and verifies color and fidelity.

| Change | Largest growth against current |
| --- | ---: |
| Remove sub-image optimal parsing, retaining greedy and literal alternatives | 0.026% on photopea-ui L9 |
| Emit only sub-image literals | 0.212% on mm-logo-alpha L9 |
| Retain merged histogram membership, omitting cross-entropy reassignment | 0.048% on camera L9 |

Each variant met the 0.25% case cap and the named L9 cwebp gaps. To reproduce, start from `d5670fd`. For the first two variants, change sub-image serialization in `codecs/webpkit/src/lossless/vp8l/encode.rs` while preserving the main image parse. For the third, track each original block's merge representative in both builders in `codecs/webpkit/src/lossless/vp8l/meta.rs` and use the surviving histograms directly. Encode RGBA8 through Webpkit with the explicit lossless effort level and empty metadata, and use `cwebp -z N -exact` at the same level.

Single-thread L1 timing kept five paired rounds per fixture on the M1 Max. Every timed output matched its independently decoded size-matrix output byte for byte. There were two build overlaps, one post-run load rejection and one load deferral. The wall ratios below use the geometric mean of per-fixture medians of paired ratios, with 95% bootstrap intervals over the seven fixtures.

| Comparison | Wall ratio | Peak RSS ratio |
| --- | ---: | ---: |
| Greedy sub-image and literals / current | 0.992 [0.987, 0.996] | 1.004 [0.993, 1.017] |
| Sub-image literals only / current | 0.988 [0.983, 0.994] | 0.987 [0.975, 0.997] |
| Merged histogram membership / current | 0.992 [0.985, 0.999] | 0.964 [0.937, 0.988] |
| Current / cwebp `-z1` | 110.85 [65.56, 200.98] | 5.17 [4.72, 5.74] |

The direct L1 current-to-cwebp byte ratio was 0.824× [0.600, 0.985]. The direct wall interval includes process startup, PNG input preparation and writing the WebP output.

The same seven-fixture protocol at L6 retained all five rounds per fixture and discarded three attempts that overlapped Cargo builds.

| Comparison | Wall ratio | Peak RSS ratio |
| --- | ---: | ---: |
| Greedy sub-image and literals / current | 0.984 [0.976, 0.992] | 1.000 [0.992, 1.009] |
| Sub-image literals only / current | 0.978 [0.969, 0.987] | 0.998 [0.990, 1.007] |
| Merged histogram membership / current | 0.993 [0.988, 0.999] | 0.975 [0.964, 0.988] |
| Current / cwebp `-z6` | 138.04 [58.41, 340.76] | 4.65 [3.64, 5.77] |

The direct L6 current-to-cwebp byte ratio was 0.956× [0.861, 1.019].

### Literal-only sub-images meet the removal gates

L9 retained five paired rounds per fixture with no load or build discards. All three variants ran on chelsea, grass and large. Literal-only, the fastest at L1 and L6, ran on all seven. At L9, literal-only wall was 0.989× [0.983, 0.993] and peak RSS was 0.994× [0.988, 0.999] against the prior encoder. Across all 21 fixture-level pairs, the largest increases were 0.14% wall, 1.69% peak RSS and 0.212% bytes. Every fixture retained nonincreasing output bytes from L1 to L6 to L9.

The adopted encoder writes literal tokens for sub-images. The main-image parse and cross-entropy cluster reassignment stay in use. Native Linux passed 925 release library tests, 374 lossless tests with 4,096 property cases, 932 Rayon and oracle tests, the alloc-only check, and 37 codec, boundary and optimizer tests. Independent dwebp decoding verified exact RGBA8 for every named lossless output.
