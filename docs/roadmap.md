# Roadmap

This is the single plan for this repository: all current and future work, and the handoff for resuming it. Campaigns are sections below, and their items interleave in **Sequence**. "Resume the roadmap" means continue from **Status**.

## Performance policy — 2026-11-28

Optimize wall time (including successful batch throughput) and encoded output size at independently verified fidelity. Total CPU time is not an objective, reported performance metric or acceptance gate; parallel work may use more CPU to finish sooner. Preserve memory limits and admission budgets, and record peak RSS as a resource constraint. Keep architecture, core/thread settings, load gates and profiling evidence for reproducibility. Historical captures retain their original fields; old CPU targets and verdicts no longer steer this plan.

## Status

- C7 resumed on macOS ARM64. The local dist build of B `ca30d34` matches the archived SHA-256 `b0a0487876ac2e75b5d77f88b6dd47ca283b44249e12ff752cbbeb17c7a8c223`. Rebuilt current img and the shared verifier, checked all 150 corpus hashes, and passed the 22 benchmark harness tests with Python 3.15. Use Python 3.10 or later on `PATH` for the benchmark scripts.
- The untimed 27-input keep-format batch at score 90, balanced, `-j 4` and `IMG_MEMORY_BUDGET=2660000000` independently verified all 27 current outputs and all 23 outputs that B produced. B rejected `photo-04.jpg`, `photo-10.jpg`, `ui-text-original-02.jpg` and `ui-text-original-05.jpg` because the color transform exceeded the SDR sRGB gamut. Keep the full set for coverage. For paired timing, copy the other 23 files from `.work/sets/mix` into `.work/sets/mix-common` and use the current `verify` binary for both sides.
- C7 mixed-batch evidence is qualified on this Mac. On the 23 shared inputs, five paired rounds at the same 2.66 GB admission budget verified all 460 outputs. Two attempts overlapped builds and were discarded. At `-j 4`, median successful throughput was 2.75 img/s [2.67, 2.76] versus B's 0.67 img/s [0.66, 0.67]. Peak RSS was 1,538 versus 3,930 MiB, and the total output was 9,778,750 versus 9,850,184 bytes. The whole-build comparison leaves attribution open. The scenario preflight passes with 136 JPEG fixtures. Run the remaining scenario workloads before choosing the next optimization target.
- The [full-platform check at `0e58318`](https://github.com/joshuarli/img/actions/runs/46177054139) passed on macOS ARM64 and Linux musl on ARM64 and x86-64. WebP's last recorded codec-specific qualification at `1057014` passed 923 library tests, 373 lossless tests at 4096 cases, musl checks and independent pixel-exact decoding.
- Native Linux x86-64 rebuilt B and current img, verified all 150 qualification inputs, and reproduced the Mac's 27/27 current and 23/27 baseline coverage. The [native mixed batch](CODECS.md#c7-native-linux-mixed-batch) verified all 460 timed outputs. At four jobs it delivered 2.01 img/s against B's 0.60, with peak RSS of 1,451 versus 3,160 MiB. Use the Mac-generated `texture-27.avif` in the frozen shared set because regeneration produced different bytes on Linux. Native JPEG decode retained nine rounds per class on 136 fixtures, with wall gains on most classes and a 1.073× ratio on balanced img output.
- The [C7 macOS scenario](CODECS.md#c7-macos-scenario-and-avif-profile) passed PNG encode, exact scoring, both workflows, the exact PNG batch and JPEG decode. The JPEG batch found three asymmetric coverage cases. All 348 outputs verified in the paired repeat on the 29 common inputs. Current's passing JPEG on `synthetic-19.png` exceeded the source by 123 bytes, so `optimize` refused it. The slowest passing scored case is AVIF, with the leading profile frames in libaom transform-block quantization.
- The [AVIF final-pass trellis experiment](CODECS.md#avif-final-pass-trellis-experiment) improved scored wall on five macOS development inputs. Its holdout byte ratio failed to qualify against the 1.002× budget, with two synthetic outputs growing by more than 4%. Keep the current trellis settings.
- W1 is complete. The [current encoder profiles](webp-measurements.md#current-encoder-profiles) locate the main L1 cost in candidate matching and cross-color scoring and the q90 cost in the trellis. W2 rejected the [cross-color residual change](webp-measurements.md#cross-color-residual-experiment) after five paired rounds. W3 adopted [literal-only sub-images](webp-measurements.md#literal-only-sub-images-meet-the-removal-gates) after the paired timing, size and correctness gates.
- Rebuild before the first gate, in order:
  1. `mkdir -p .work/tmp && TMPDIR=$PWD/.work/tmp CARGO_BUILD_JOBS=4 scripts/bench build --base ca30d34` — builds `target/dist/img`, `.work/wt/bench-base-ca30d348ca53` and `.work/bench/bin/img-ca30d348ca53adc4c539352e5398cac60b3a3331`.
  2. `python3 -I scripts/qualification-corpus .work/qcorpus` — needs network access to the manifest's source URLs.
  3. `python3 -I benchmarks/codecs/batch-sets.py .work/qcorpus target/dist/img .work/sets > .work/sets.sha`, then rebuild `.work/sets/mix3` with the loop in `origin/archive/img-scratch:tmp/qualify.sh`.
  4. `IMG_BASE=$PWD/.work/wt/bench-base-ca30d348ca53 LOOPS_SCRATCH=$PWD/.work/bench/loops TMPDIR=$PWD/.work/tmp sh benchmarks/codecs/loops-build.sh`. Prepare scenario JPEG inputs with `benchmarks/codecs/decode-prepare jpeg .work/bench/decode --corpus .work/qcorpus --img target/dist/img --base-checkout .work/wt/bench-base-ca30d348ca53`.
  5. Reference and variant binaries: `archive/img-scratch:tmp/refbuilds.sh` and `tmp/variants.sh` from pins `5424df8`, `35d45c8`, `ad674d8`; `img-avifprobe` from the committed `benchmarks/results/codecs/avif/search-probe-2026-11-22.patch`. `img-sysalloc` had no committed source change and is gone; redo that A/B only by reintroducing the change.
  6. First gate: `perf-gate-ready` before and after any timing, then `scripts/bench run --tier scenario --base ca30d34` as in `benchmarks/results/checkpoints/2026-11-20/README.md`.
- Recoverable: none; every deleted path is rebuildable from the pins and recipes above. Scratch recipes and q1-q6 run records are on the pushed orphan `archive/img-scratch`; no credentials were stored there.
- Parked `experiment/webp-match-chunks`: unfinished and predates the NEON match kernel; retry only if profiling still identifies match comparison as a wall-time hotspot. Parked `perf/dav1d-decode` is superseded by the production dav1d integration: separate-process qualification resolved the earlier symbol collision and matched all 31 fixtures; use [the integrated recipe](codecs/dav1d-integration.md). Remote-only experiment branches hold no local work.
- Archived progress: candidate `35d45c8` already measured combined compact/scoring throughput at 1.96–2.01× a variant with neither change, and completed an allocator A/B; [the measurements](CODECS.md#archived-integration-checkpoint--2026-11-22) record their scope and replay limits.
- C7 and the selected AVIF bottleneck trial are complete. The codec stretch targets remain in their campaign section. W4's direct lossy and exact lossless comparisons are complete in both thread modes. Finish the scored workflow comparison, then publish and verify W5. [WebP measurements](webp-measurements.md)

## Sequence

| ID | Campaign and slice | Owned files | Prerequisites | Acceptance command |
| --- | --- | --- | --- | --- |
| C7 | Codecs: extend the archived checkpoint to current code and equivalent-work mixed/alpha batches | `src/`, `benchmarks/` | Existing q1/q3/q5 evidence; immutable builds, fixed cores and `IMG_MEMORY_BUDGET` | `make bench TIER=scenario`; gated native-platform measurements where available |
| W1 | WebP: profile mm-logo-alpha L1 and coffee q90 | `codecs/webpkit/`, `benchmarks/` | Symbolized dist build and sampling profiler | `perf-gate-ready` before and after measurement |
| W2 | WebP: one bounded throughput experiment, at most one profile-justified follow-up | `codecs/webpkit/` | W1 | WebP checks below and gated interleaved measurements |
| W3 | WebP: paired evaluation of sub-image LZ77, sub-image optimal parsing and cluster reassignment | `codecs/webpkit/` | W2 or no plausible target | WebP checks below and gated interleaved measurements |
| W4 | WebP: compare direct lossy, direct lossless and scored workflow against cwebp | `benchmarks/`, `examples/`, `BENCHMARKS.md` | W3; direct-codec harness | `perf-gate-ready` before and after measurement |
| W5 | WebP: publish tables, tradeoffs and remaining gaps | `BENCHMARKS.md`, `README.md` | W4 | `make benchmark-verify` |
| C1 | Codecs: profile PNG encode wall time and test one size-preserving improvement | `vendor/libdeflater/`, `vendor/oxipng/`, `benchmarks/` | C7 identifies PNG on the workflow critical path | `scripts/bench run --only workflow-scored --base ca30d34` |
| C2 | Codecs: investigate bounded column stripes for streamed scoring | `vendor/fast-ssim2/`, `benchmarks/` | C7 identifies scorer wall time; preserve summation order and mixed-batch throughput | `cargo test --locked --all-features --test score_planar` |
| C3 | Codecs: profile JPEG AC refinement or investigate equal-size scan scripts | `vendor/libjpeg-turbo/`, `benchmarks/` | Large progressive fixtures | `make decoder-reference-check` |
| C4 | Codecs: measure size-gated libdeflate PNG decoding | `src/still/`, `benchmarks/` | Large single-IDAT fixtures | `make decoder-reference-check` |
| C5 | Codecs: profile AVIF conversion and identity-check a dav1d refresh separately | `src/still/`, `codecs/`, `benchmarks/` | Large 4:4:4 fixtures | `make decoder-reference-check` |
| C6 | Codecs: measure the preserved AVIF probe only if its size benefit warrants another experiment | `src/optimizer.rs`, `benchmarks/` | Diagnosis completed in `1eb4597`; use fresh qualification inputs after tuning | `scripts/bench run --only workflow-scored --base ca30d34` |

## Campaign: WebP hillclimb

### Goal and state

Close the wall-time and output-size gaps with cwebp within the existing memory constraints, publish measured tradeoffs and close. Overall parity is not a precondition for closing. The backend remains experimental. Profile mm-logo-alpha codec L1 lossless and coffee q90 direct lossy, optionally coffee min-80 workflow. Record self-time shares; operation counts alone do not choose a target. Inspect generated code before proposing unsafe code.

### Decisions

Freeze candidate families, finer grids, iterative cost models and pruning thresholds. Preserve effort monotonicity, pure-Rust runtime, zenwebp only as a separately compiled oracle, exact hidden RGB, score thresholds, lazy-L6 selection, Fast's ten candidate slots and L6 bands. Report codec Fast separately from product Fast. Keep `deny(unsafe_code)` with local exemptions and scalar `no_std + alloc`; `target-cpu=native` is limited to the aarch64-apple-darwin host build.

Throughput changes must be byte-identical, except removal of a weak search addition may grow any named output at its level by at most 0.25%. After removal, cwebp `-z9` gaps must remain within camera 1.0%, coffee 1.5% and mm-logo-alpha 5.0%.

### Baseline

Recorded, not a fresh paired run: lossless L9 camera 124,614 bytes versus cwebp 123,720; coffee 340,156 versus 336,030; L1 mm-logo-alpha 24,720 versus 23,696. Direct lossy is approximately 1.3–1.7× cwebp `-m6` at equal numeric quality, not matched fidelity. The newest shared scored-workflow capture is 3.4–3.8× cwebp and predates later codec changes; cross-session drift prevents comparing later img-only captures. Peak memory versus cwebp is unmeasured. See [WebP measurements](webp-measurements.md) and [BENCHMARKS](../BENCHMARKS.md).

### Acceptance

Every throughput change needs byte-identical corpus and proptest output, an improvement beyond spread in interleaved gated runs, no median runtime regression over 5% on another stratum and no peak RSS regression over 10%. An unsafe or SIMD kernel must be private behind a safe interface, retain a scalar fallback and reference, pass differential tests including ties and arithmetic edges, and improve an affected real workflow by at least 10% or direct encoding by at least 20%.

```sh
cargo test --manifest-path codecs/webpkit/Cargo.toml --locked --release --lib
cargo test --manifest-path codecs/webpkit/Cargo.toml --locked --features rayon,oracle --lib
cargo check --manifest-path codecs/webpkit/Cargo.toml --locked --no-default-features --features alloc
cargo test --locked --all-features --test webp_codec --test codec_boundary --test optimizer
```

Compare coffee, grass, camera, photopea-ui, mm-logo-alpha, `generated/large.png` and chelsea. For direct lossy compare matched SSIMULACRA2 across quality sweeps against cwebp `-m4` and `-m6`; for lossless compare L1, L6 and L9 with cwebp `-z` levels; for scored workflows use `examples/benchmark.rs`. Record bytes, achieved fidelity, median wall and peak RSS, distinguishing single and default threads.

### Needs environment

Use Instruments Time Profiler or samply with a symbolized dist build; native Linux timing remains unmeasured. Run timing only on a host admitted by `perf-gate-ready` before and after each measurement.

### Execution boundary and non-goals

The unsafe/SIMD grant covers the `parse_optimal` DP inner loop, hash-chain match walk and lossy trellis quantization, not decode kernels. Do not expand the search design. The grant does not require rewriting all three kernels.

### Reference

[WebP import](WEBP-IMPORT.md), [WebP measurements](webp-measurements.md), [benchmark results](../benchmarks/results/).

## Campaign: JPEG, PNG and AVIF codecs

### Goal and state

Build a permissively licensed stack with reproducibly lower encode/decode and workflow wall time, higher successful batch throughput, and smaller output against capable competitors. Fidelity, metadata, color, precision, exact alpha, memory limits and publication are constraints. Adoption may ship while stretch goals remain open.

### Decisions

B is img `ca30d34`; historical Zen is `5424df8`, a benchmark-only AGPL reference. Pin competitors and options in [competitors.json](../benchmarks/competitors.json). Adoption targets about 1.05× the same upstream path; stretch usually targets 0.80× the strongest qualifying reference. Do not repeat failed experiments without new evidence.

### Baseline

The 2026-11-20 five-round checkpoint qualified scored workflow on development and holdout: wall 0.495× and 0.482× B. Holdout bytes 1.002× [0.997, 1.008] were inconclusive; AVIF was 1.012× and synthetic-17 was 10.6% larger. PNG wall-time/size stretch, JPEG and PNG decode stretch, AVIF decode stretch, scored AVIF bytes and equal-memory batch throughput remain open. The AVIF probe diagnosis is complete (`1eb4597`): one probe restores the outlier's 45,680 bytes but changes just one of 156 jointly completed dev/fresh cases by about −0.2%; it remains unadopted and has no measured wall-time result. The former PNG CPU deficit is retired under the current policy. [Codec measurements](CODECS.md) records the selected implementations, full scoreboard and methods.

### Acceptance

Preserve correctness and compare wall time and output size per case against the strongest qualifying reference using interleaved gated measurements under stated core and memory budgets. Increased total CPU use does not reject a wall-time or size win. Use at least five rounds for workflows and nine for decoders. Verify the relevant codec and boundary tests, and `make benchmark-verify` for recorded results.

### Needs environment

Qualification uses the 150-image [corpus](../benchmarks/corpus/qualification/README.md), with development and holdout kept separate. Native Linux ARM64 and x86-64 performance remains unmeasured. Timing requires a host admitted before and after by `perf-gate-ready`.

### Execution boundary and non-goals

No copyleft enters production. WebP is a separate campaign. Do not trade away fidelity or boundary behavior for measured speed.

### Reference

[Codec measurements](CODECS.md), [codec boundary](CODEC-BOUNDARY.md), [vendor pins](VENDOR.md), [checkpoint evidence](../benchmarks/results/checkpoints/2026-11-20/README.md).

## Later

- RIMG-11: make the ICC profile test independent of the header clock; see [TODO](../TODO.md).
- RIMG-12: add a decode fuzz harness and mutation-test codec bodies; see [TODO](../TODO.md).
- Unticketed: AVIF alpha, grayscale, 10/12-bit, grids, animation, HDR and optional 4:2:0; JPEG XYB; SVT-AV1 presets beyond 4 and 8.
- Unticketed: resolve the retained public limits and error API, unused scratch examples and optional Webpkit oracle dependency with their consumers.
