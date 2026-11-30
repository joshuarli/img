# JPEG, PNG and AVIF codec measurements

## Context

**Goal:** a permissively licensed JPEG/PNG/AVIF stack with reproducible
leadership in encode/decode and complete CLI wall time, successful batch
throughput, and output size against current, competently configured competitors.
Fidelity, metadata/color, precision, exact alpha, memory limits and publication
behavior remain constraints. No copyleft
enters production; WebP is a separate campaign ([roadmap.md#campaign-native-webp-competitiveness](roadmap.md#campaign-native-webp-competitiveness)).

**Metric policy (2026-11-28).** Total CPU time is removed from current reports,
targets and acceptance gates. Parallel work may use more CPU to finish sooner.
Peak RSS remains a resource constraint; architecture, thread/core settings, load
gates and profiling remain relevant to reproducibility. Historical raw captures
are unchanged, and their CPU fields and CPU-only rejections do not steer new work.

**Baselines.** B is img at `f0ceea6` (frozen starting point). Historical Zen is
rimage `5424df8` (zenjpeg 0.8.4, zenpng 0.1.4, zenavif 0.1.6; AGPL, benchmark
only; sha256 `38a2d911…a9be`). Current competitor pins, build options and
toolchains: [benchmarks/competitors.json](../benchmarks/competitors.json). The
latest Zen releases equal the historical pins except zenavif's unpublished
v0.1.7 tag.

**Corpora.** Rapid diagnosis: `benchmarks/corpus/` (small) and the JPEG decode
fixtures below. Qualification: [benchmarks/corpus/qualification](../benchmarks/corpus/qualification/README.md),
150 independent originals (100 development, 50 held out) across photo,
grayscale, texture, UI/text and synthetic, materialized by
`python3 -I scripts/qualification-corpus DEST`. `scripts/bench run --split holdout`
selects the held-out half explicitly; the first held-out run qualified the
2026-11-20 checkpoint ([bundle](../benchmarks/results/checkpoints/2026-11-20/README.md)).

**Milestones.** Each row has two milestones. *Adoption*: integrate the strongest
available implementation with low overhead (within about 5% of the same upstream
path, comparable memory, identical required work). *Stretch*: beat the strongest
qualifying reference R, usually by 0.80×, through measured local work. An adoption
win ships even while its stretch target is open.

**Evidence levels** used below: *implemented*; *directional* (ungated, one round, or
few cases); *qualified on dev* (gated, repeated paired rounds on development data:
at least 5 for workflows, 9 for decoders); *qualified on holdout*; *qualified per
native platform*. Results use macOS ARM64 unless a platform is specified.

## Scoreboard

R is the strongest current qualifying reference for the row and B is `f0ceea6`.
The scoreboard uses gated macOS ARM64 measurements. The C7 checkpoint below
adds gated native Linux x86-64 mixed-batch measurements.

| Objective | Measured target | Result |
| --- | --- | --- |
| Direct JPEG encode | ≤ 0.80× R wall within the memory budget | **Measured** (CLI `convert --quality 90`, 23 prepared inputs, 3 gated rounds, `c5de9b1`, 2026-11-20). vs MozJPEG 4.1.5 `cjpeg -quality 90`: fast 0.36× wall; balanced 0.42× wall — wall met, RSS 2.3× (small inputs, where img's fixed footprint dominates). vs cjpegli (libjxl v0.11.1, the same encoder library img vendors): 1.5–1.7× wall on these 0.2–1 MP inputs, equal wall (0.27 s) on a 7.4 MP photo; its q90 scores 82.6 against img's 84.5, so byte gaps are setting differences. Peak footprint on the 7.4 MP photo is 111 MiB against cjpegli's 99 MiB, down from 602 MiB before direct quality stopped scoring and 160 MiB before opacity checks stopped expanding the image. The remainder is the 13 MB input buffer the caller owns. Adoption met (img wraps the same encoder library). Standalone google/jpegli `c7d342c` (current main, no release tag), 12 dev inputs, 3 gated rounds, matched-score interpolation on the 3–6 inputs where every tool brackets the score (directional): img balanced 0.97–1.01× its bytes at 1.10–1.42× wall; img fast 1.04–1.08× bytes ([run](../benchmarks/results/codecs/jpeg/standalone-jpegli-c7d342c-2026-11-20.json)). Stretch open; no tuning experiment against it has been run |
| Direct AVIF encode | ≤ 0.80× R wall | Historical only: speed 8 0.09×, speed 6 0.26× Zen Best, single-threaded. Images of 512×512 and up now encode with four libaom row threads (0.49× wall at matched score), and direct quality reaches all 256 qindex values |
| Exact PNG encode | ≥ 20% less wall than R at the frozen size envelope | **Measured** (CLI, 5 rounds). Large images (2–7 MP): wall 0.94/0.44/0.33× Zen at fast/balanced/best with 0.95–0.97× its bytes. Small images 0.84–1.01× Zen wall. The wall target remains open for Fast and small images; increased total CPU use is not a deficit under the current policy. Fixed 2026-11-20: filtered data a few bytes past a 1 MiB chunk boundary (e.g. RGB8 2144×326) failed to encode at every effort |
| JPEG decode | ≤ 0.80× R, RSS ≤ R | **Measured.** vs Zen 0.31–0.88× by class; vs R (stock libjpeg-turbo 3.2.1 or patched zune) 0.90× on jpegli progressive, 0.95× on other progressive, 1.00× on baseline — adoption met, stretch open |
| PNG decode | ≤ 0.80× R | **Measured** ([png-decode.md](codecs/png-decode.md), 137 exact fixtures, 9 gated rounds). png 0.18.1 is the fastest exact permissive decoder, so it is R: libpng 1.6.59 1.41×, libspng 0.7.4 2.04×, zune-png disqualified (16-bit tRNS alpha). img's decoder vs Zen 0.56× time [0.52, 0.59], worst file 0.94×, at 0.83× RSS. Adoption met; stretch needs decoder work beyond png itself |
| AVIF decode | Adoption: ≤ 1.05× upstream dav1d; stretch ≤ 0.80× | **Adoption qualified on dev** (31 fixtures, 9 gated rounds, 0 discarded, 2026-11-20, [report](../benchmarks/results/codecs/avif/decode-report-2026-11-20-dav1d.txt)). img now decodes with vendored dav1d 1.5.4 ([integration](codecs/dav1d-integration.md)); RGB is byte-identical to the former rav1d path and raw planes to upstream meson dav1d on 31/31. AVIF→RGB img / (libavif + dav1d + yuv) 0.992–0.995× time; RSS 1.09–1.10× on large images, 1.24–1.29× on small ones (img's larger binary). img vs its own rav1d build (`e7f01ac`): 0.904–0.907× time, 0.96× RSS. img/Zen 0.14–0.19×. Stretch open |
| Scored workflow | ≤ 0.75× B, ≤ 0.80× R | **B milestone met on the change tier** (`scripts/bench run --only workflow-scored --base f0ceea6`, 1 gated round, 5 dev files, score 90, balanced, `cb8be1a`): wall 0.57× [0.43, 0.73], peak RSS 0.76×, bytes 0.999×; by format AVIF 0.48×, PNG 0.48×, JPEG 0.83× wall. Full-resolution AVIF against `01c2300`: 7.4 MP at score 90 in 17.3 s instead of 97.9 s with 8% fewer bytes ([AVIF.md](AVIF.md)). ICC-tagged JPEG scoring is 2.5–3.9× faster after converting straight to linear sRGB. R (Zen, rebuilt `5424df8`, 1 gated round, 7 inputs × JPEG/PNG/AVIF × 80/90/95, balanced, 2026-11-20): **met** on the 21 cases Zen completes — wall 0.13× [0.07, 0.23], peak RSS 0.71×, bytes 0.77×; Zen fails every AVIF case and 12 JPEG cases. **B milestone qualified on dev and holdout** (checkpoint `0e4d339`, scenario tier, 5 gated rounds, [bundle](../benchmarks/results/checkpoints/2026-11-20/README.md)): dev 16 shared cases wall 0.495× [0.376, 0.636], RSS 0.62×, bytes 0.987×; holdout 55 shared cases wall 0.482× [0.419, 0.554], RSS 0.60×, bytes 1.002× [0.997, 1.008] (inconclusive against the 1.002 byte budget; AVIF 1.012×, worst `synthetic-17.png` +10.6%, open). The candidate completes 68/150 holdout cases against B's 55 and fails none that B completes |
| Large-image auxiliary memory | Resource constraint: respect the working-memory budget | **Historical reduction: scored JPEG, PNG and AVIF** (directional, single runs). Peak footprint at score 90 (macOS `time -l`), B → now: JPEG 8 MP 201 → 73 B/px (0.36×), PNG 8 MP 199 → 77 (0.39×), AVIF 3 MP 197 → 86 (0.44×) with identical bytes. Levers: planar owned SSIMULACRA2 input, row-streamed distorted blurs, and returning freed large blocks to the OS (`src/allocator.rs`, jpegli, libjpeg-turbo and libaom patches; libmalloc's large-block cache held 29 B/px). Admission reservations by layout are under [Batch admission](#batch-admission-2026-11-20). Lossless PNG 36–71 B/px; WebP and auto unchanged (500–720 B/px, WebP lane) |
| Batch throughput | ≥ 1.5× R and 2× Zen at equal cores and memory | **Measured** (48 dev PNGs, gated, 3 rounds). Lossless best: 19.6 img/s at `-j 4` vs B 6.1 and Zen 5.7 (3.2×/3.4×) at 1.04×/1.14× their peak RSS; at `-j 2` 15.5 img/s within B's RSS. JPEG score 90: 5.5 img/s vs B 3.3 (1.67×) at 1.10× RSS; Zen completes 14/48 at 0.9 img/s. Against rebuilt Zen (lossless best, 55 dev images, 1 gated round, 2026-11-20): Zen does not scale with `-j` (30.2–30.8 img/s, 22 MiB, 49/55 completed at every job count) while img reaches 37.1/67.7/102.7/129.6 img/s at `-j 1/2/4/8` with 24/31/42/59 MiB. At equal memory (img `-j 1`, 24 vs 22 MiB) img is 1.20× Zen; 2× needs `-j 2` at 1.4× its RSS — open: per-worker memory (about 7–11 MiB per extra worker). Memory-bound scored work: the Nov 20 capture suggests 1.50–1.51× successful throughput; the clean Nov 22 archive below measures the combined compact/scoring change at 1.96–2.01× a variant with neither change |

## C7 macOS scenario and AVIF profile

The scenario run on an Apple M1 Max used current img and baseline `ca30d34`. PNG encode, the score-exact check, and both workflows passed. The scored workflow kept five rounds after discarding one that overlapped a Cargo build. On 16 jointly verified cases, current-to-baseline wall was 0.449× [0.345, 0.572], peak RSS was 0.583× [0.493, 0.685], and bytes were 0.987× [0.965, 1.000]. Current passed 18 of the 36 cases and the baseline passed 16. The baseline's `photo-00.jpg` JPEG independently scored 89.9178 against the target of 90.

The exact PNG batch passed with three retained rounds. The JPEG score-90 batch did not establish comparable throughput across all 55 attempted inputs. The current search returned `input.score` on `synthetic-19.png`, which the baseline verified at 90.0538. Conversely, the current outputs on `grayscale-22.png` and `texture-16.png` verified while the baseline outputs scored 89.9930 and 89.9299.

On the frozen `synthetic-19.png`, current `convert --format jpeg --score 90 --effort balanced` produced 114,571 bytes at an independently verified score of 90.0519. That is 123 bytes larger than the source, so the same search under `optimize`, which requires a smaller output, exited 3 without publishing a file. The baseline's passing output was 114,014 bytes.

The repeat on the 29 inputs that verified in every full-set sample retained three paired rounds. Two rounds overlapped builds and seven attempts were deferred at the load gate. All 348 outputs verified. At `-j 1`, current and baseline delivered 16.17 and 13.25 img/s. At `-j 4`, they delivered 52.07 and 43.04 img/s with peak RSS of 64 and 120 MiB. Output totals were 2,719,463 and 2,753,274 bytes. Reproduce the input set by intersecting the `succeeded` lists from every sample of the scenario's `batch/jpeg90.json`, then rerun `benchmarks/codecs/batch.py` in `jpeg90` mode on that frozen set at both job counts.

JPEG decode completed nine single-threaded rounds on 136 fixtures with no discards. The current-to-baseline wall ratio by class ranged from 0.715× for baseline 4:2:0 to 0.938× for Turbo progressive 4:2:0. The largest per-file peak RSS ratio was 1.280× on a balanced img fixture. This scenario has no decoder budget.

The slowest passing current scored case was `texture-original-00.jpg` to AVIF, balanced, score 90, at a median 20.07 s. The admitted Time Profiler trace of that command captured 58,447 target-process samples. The leading leaf frames were `av1_optimize_txb` (17.9%) and `av1_quantize_fp_facade` (11.0%). The profiled output matched the 2,142,416-byte timed output byte for byte and independently scored 90.0645. This points to libaom transform-block quantization as the next AVIF encode target.

Reproduce coverage with `scripts/bench run --tier scenario --base ca30d34`. For the profile, build img at the same dist optimization with stripping disabled and line-table debug info. Run `img optimize texture-original-00.jpg -o out.avif --format avif --score 90 --effort balanced --quiet` under the Instruments Time Profiler template, with host gates before and after. Export the `time-profile` table and group the target process's leaf frames by sample weight.

### AVIF final-pass trellis experiment

Set libaom's `disable-trellis-quant` option to `2` for nonzero qindex at native speed 6. It retains final-pass trellis optimization while omitting it from the rate-distortion search. In five admitted macOS rounds at score 90 and Balanced, all 50 outputs verified. The candidate-to-current ratios were 0.910× [0.867, 0.947] for wall, 0.981× [0.924, 1.024] for peak RSS and 1.001× [1.000, 1.003] for bytes. The byte interval crossed the 1.002× budget. `photo-00.jpg` grew by 0.53%.

The untimed macOS holdout preview yielded four passing pairs. Both executables refused the other four inputs. Candidate sizes changed by +4.17% on `synthetic-05.png` and +4.95% on `synthetic-17.png`. Across passing pairs, the byte ratio was 1.018× [0.992, 1.046]. The trial did not qualify against the byte budget, so the current trellis settings stay in use.

Use `benchmarks/codecs/workflow.py` with `WORKFLOW_FORMATS=avif`, `WORKFLOW_SCORES=90` and the current verifier. The development inputs were `texture-original-00.jpg`, `photo-00.jpg`, `ui-text-original-01.jpg`, `texture-15.png` and `ui-text-07.png`. The frozen holdout was `photo-11.jpg`, `photo-26.jpg`, `texture-original-11.jpg`, `texture-original-18.png`, `ui-text-original-08.jpg`, `ui-text-23.png`, `synthetic-05.png` and `synthetic-17.png`.

## C7 native Linux mixed batch

On Linux musl x86-64 (Ryzen 9 9950X), current img and `ca30d34` used the same 23 input hashes, a 2.66 GB image admission budget, four Rayon threads and CPU affinity to physical cores 0–3. Five paired rounds verified all 460 timed outputs. The load gate rejected 26 starts. Fifteen rounds failed the post-run load check and seven overlapped builds.

| Jobs | Current img/s | Baseline img/s | Current peak RSS | Baseline peak RSS |
| --- | ---: | ---: | ---: | ---: |
| 1 | 1.03 | 0.27 | 693 MiB | 1,436 MiB |
| 4 | 2.01 | 0.60 | 1,451 MiB | 3,160 MiB |

Current produced 9,703,993 bytes per batch and the baseline produced 9,831,486. Across the two job counts, the current-to-baseline ratios were 0.281× [0.264, 0.298] for wall time per image and 0.470× [0.459, 0.482] for peak RSS. The wider 27-input coverage run verified all 27 current outputs and all 23 that the baseline produced.

Use the frozen Mac shared input hashes, including the Mac-generated `texture-27.avif`. Set `BATCH_VERIFIER` to the current shared verifier and run `benchmarks/codecs/batch.py` in `keep90` mode for five paired rounds at jobs 1 and 4. Pin four physical CPUs with `taskset` and set `IMG_MEMORY_BUDGET=2660000000` and `RAYON_NUM_THREADS=4`.

Native JPEG decode retained nine single-threaded rounds per class on 136 fixtures. After a host reboot interrupted the first run, each fixture class ran under the same load gate and retained its own capture. The final run had 99 load deferrals or discards. Current-to-baseline wall ranged from 0.731× [0.718, 0.744] for baseline 4:2:0 to 1.073× [1.033, 1.118] for balanced img output. The largest class RSS ratio was 2.109× for grayscale. Decode timing has no scenario budget. Reproduce with `benchmarks/codecs/decode-prepare jpeg`, then pass each class manifest to `benchmarks/codecs/jpeg/decode-qualify.py` with both img harnesses and nine rounds.

## Archived integration checkpoint — 2026-11-22

The pushed scratch archive contains follow-up measurements of frozen candidate
`b89205c`, not current master. They are ARM64 macOS results. The raw JSON retains
binary hashes, sample hashes and verification verdicts, but `.work` output files
were deleted on Nov 27; these records are not fully replayable artifact bundles.
Archive revision: `11f23db5052cb85a42c0b56aa6c094af451f3ea1`.

- **Scored workflow:** five rounds, 16 shared successful cases, 0.445× wall and
  0.987× bytes against B. The separate Zen comparison has three rounds and 11
  shared successes at 0.193× wall and 0.710× bytes; it is narrower evidence than
  the five-round workflow qualification standard.
  [B capture](https://github.com/joshuarli/img/blob/11f23db5052cb85a42c0b56aa6c094af451f3ea1/qual/q1-workflow-base/run.json),
  [Zen capture](https://github.com/joshuarli/img/blob/11f23db5052cb85a42c0b56aa6c094af451f3ea1/qual/q2-workflow-zen/run.json).
- **Combined compact admission and parallel scoring:** three clean rounds, 16
  large JPEG inputs at each job count, all 576 timed outputs hash-identified and
  verifier-accepted. At `-j 2`/`-j 4`, compact admission adds 1.53×/1.57× throughput
  to the parallel-scoring build; channel parallelism adds 1.33×/1.30× to compact
  admission. Together they deliver 1.96×/2.01× the throughput of the variant with
  neither change, with identical output hashes.
  [Scheduler capture](https://github.com/joshuarli/img/blob/11f23db5052cb85a42c0b56aa6c094af451f3ea1/qual/q3-scheduler/run.json).
- **Allocator A/B:** three retained rounds after 434 rejected or not-started attempts, same
  output bytes. The page-returning allocator measured 1.045× wall and 0.573× peak
  RSS geometrically across `-j 1`/`-j 4`. The system-allocator variant's source
  patch was not retained, so this is provisional evidence with a reproduction
  gap. Its memory benefit must be judged against admission needs and wall time.
  [Allocator capture](https://github.com/joshuarli/img/blob/11f23db5052cb85a42c0b56aa6c094af451f3ea1/qual/q5-allocator/run.json).
- **Remaining:** the mixed comparison completed 27 inputs for the candidate and
  23 for B, so it did not establish equivalent-work throughput. The mixed Zen
  capture failed to parse output. Current-master, representative mixed/alpha and
  native Linux qualification remain open. Extend these measurements rather than
  restarting the already-completed compact/scoring diagnosis.

## Selected implementations

| Role | Selection | State |
| --- | --- | --- |
| JPEG encode | jpegli (libjxl v0.11.1 + Highway, vendored, two patches) | Shipping |
| JPEG decode | libjpeg-turbo 3.2.1 (vendored, refinement patch); zune-jpeg 0.5.15 parses headers and metadata | Shipping since `7b2ba88` |
| PNG encode/optimize | OxiPNG 10.2.1 + libdeflate 1.26 (vendored, chunked-deflate patch) | Shipping |
| PNG decode | png 0.18.1 | Shipping; qualified against libpng, libspng, zune-png and Zen |
| Palette quantization | quantizr 1.4.3 (RGBA), quantette 0.6.0 (RGB) | Unchanged |
| AVIF encode | libavif 1.4.2 + libaom 3.13.1, 8-bit 4:4:4 | Shipping |
| AVIF decode | dav1d 1.5.4 with assembly (vendored, `cc` build, C shim); planes borrowed through RGB conversion | Shipping since `e73123c`; rav1d retired |

Mappings: PNG fast → OxiPNG preset 0, balanced → preset 0 with libdeflate 8,
best → preset 2. JPEG fast → sequential trials and a final progressive level 2
repack that reuses the sequential score after an identical-sample check,
balanced/best → progressive level 2. AVIF fast → libaom speed 8, balanced/best → speed 6. Vendor pins and
patches: [VENDOR.md](VENDOR.md).

## JPEG decode (measured 2026-11-19)

[decode-qualify-2026-11-19.json](../benchmarks/results/codecs/jpeg/decode-qualify-2026-11-19.json):
136 fixtures in 9 classes (`benchmarks/codecs/jpeg/decode-fixtures.py` from the
23 JPEG candidate inputs plus the 11 validation camera originals), 9 paired
rounds in shuffled decoder order, ≥ 150 ms of in-process repetitions per
sample, 5 rounds discarded by the load gate. Every decoder returns packed
RGB8/Gray8 from encoded bytes, including allocation. Peak RSS comes from separate single-decode
runs. Build and run: `benchmarks/codecs/jpeg/decode-build.sh`,
`decode-qualify.py`, `decode-report.py`.

| Class (n) | img / B | img / Zen | patched turbo / stock turbo |
| --- | --- | --- | --- |
| img fast, sequential (23) | 0.76 | 0.52 | 1.00 |
| img balanced, jpegli progressive (23) | 0.90 | 0.88 [0.73, 1.03] | 0.86 |
| libjpeg-turbo 4:4:4 / 4:2:0 baseline (14 each) | 0.74 / 0.71 | 0.67 / 0.40 | 1.00 |
| libjpeg-turbo progressive 4:2:0 (14) | 0.90 | 0.76 | 0.94 |
| restart markers (14) | 0.75 | 0.46 | 1.00 |
| MozJPEG progressive (14) | 0.88 | 0.67 | 0.95 |
| grayscale (9) | 0.73 | 0.31 | 1.00 |
| camera originals (11) | 0.76 | 0.67 | 1.00 |

Geometric means of per-file paired-median ratios; brackets are 95% bootstrap
intervals over files. No class or file is slower than B (worst file 0.98×).
Against Zen the worst files are large jpegli progressive images (p95 1.23×,
worst 1.33× on a 9 MP photo) — the remaining named deficit. Peak RSS of the
direct libjpeg-turbo decode is 0.72–1.00× Zen's by class (worst file 1.01×); the integrated `img` rows
read 1.0–1.5× because the harness copies decoded samples once more through
the public `samples()` accessor. The integrated path adds about 5% over the
bare decoder (marker walk, zune header parse, that copy).

Output: identical to `djpeg` (libjpeg-turbo) on the checked files; differs from
zune-jpeg by at most 9 levels (mean under 0.14), mostly from 4:2:0 upsampling. Errors: all 816
valid, truncated (50%, 90%) and bit-flipped variants decode or fail
identically to unpatched libjpeg-turbo.

Rejected: jpegli progressive level 1 output decodes faster but is 1.6% larger
(up to 5%), outside the frozen size envelope.

## PNG encode (measured 2026-11-19)

Large inputs now compress as 1 MiB deflate chunks in parallel, each primed
with the preceding 32 KiB, joined by sync flushes (local libdeflate and
OxiPNG patches, [VENDOR.md](VENDOR.md)); output is independent of the
thread count. In process, gated, paired, 3 rounds on 98 development PNGs
([encode-chunked-2026-11-19.json](../benchmarks/results/codecs/png/encode-chunked-2026-11-19.json),
`benchmarks/codecs/png/encode-paired.py`, `encode-report.py`): total encode
time 0.64× (fast), 0.48× (balanced), 0.48× (best) of B; total bytes
+0.007%, −0.010%, +0.015%; largest group change best photo +0.06%, largest
file +0.5% (mm-logo-alpha, best) — a named size-for-speed tradeoff.
CLI workflow ([cli-chunked-2026-11-19.json](../benchmarks/results/codecs/png/cli-chunked-2026-11-19.json),
`run.py` then `report.py`): peak RSS is within 1.11× of B (the adapter now hands one sample copy to OxiPNG instead of two).
Images above about 8 MP are refused on this 8 GB host by the CLI's 256
bytes-per-pixel admission reservation, as they are by Zen; measured peaks
are about 45 bytes per pixel.

## Batch admission (2026-11-20)

All images share one working-memory budget (probed, or lowered with
`IMG_MEMORY_BUDGET`). A job reserves its compressed input before reading it and
grows that reservation to its working set under one admission lock, so waiting
jobs never hold uncounted memory. Lossless reserves 48 B/pixel plus 24 B per
decoded sample byte; scored and quality work reserve by layout; all add three
times the input and 64 MiB. WebP and auto keep the original formula, which is below
their actual peak (open, WebP lane).

Scored reservations come from measured peak footprints (macOS `time -l`, score 90,
balanced, [data](../benchmarks/results/batch/scored-footprint-2026-11-20.json)):

| Layout (measured) | Fast reference: peak → reserved | Compact reference: peak → reserved |
| --- | --- | --- |
| Opaque RGB, gray and ICC-tagged JPEG, PNG and AVIF work, 1.2–16 MP | 67–93 → 112 B/px | 26–60 → 72 B/px |
| Declared alpha (nonopaque PNG, two metric references), 16 MP | 124 → 160 B/px | 60 → 80 B/px |

Images under about 1 MP exceed these per-pixel figures (up to 225 B/px at 0.1 MP)
but stay inside the 64 MiB headroom. Sixteen-bit inputs refuse scoring, so no scored
reservation applies. The fast reference is taken only when its reservation fits in the
memory free at admission; otherwise the bit-identical compact reference starts the
job immediately. On 16 large dev JPEGs (3–16 MP) at score 90, balanced, default
budget (2.66 GB), 3 gated rounds ([data](../benchmarks/results/batch/jpeg90-large-compact-2026-11-20.json)):

| `-j` | Successful img/s before → after | Peak RSS MiB |
| --- | --- | --- |
| 1 | 0.16 → 0.18 (rounds 2–3 equal; round 1 overlapped a build) | 1302 → 1295 |
| 2 | 0.19 → 0.29 (1.51×) | 1779 → 1778 |
| 4 | 0.20 → 0.30 (1.50×) | 1795 → 1608 |

The retained outputs verify (16/16 at every job count). Before, memory admitted
one large job at a time, so `-j 2` and `-j 4` used one core. The archived Nov 22
checkpoint above has clean rounds and per-output hashes for the combined change,
plus an allocator A/B. Equivalent-work mixed/alpha qualification remains open. Native musl behavior needs native Linux hardware:
`docker run --platform linux/arm64` on this host is a VM, not native.

## Fast operating point (2026-11-20)

Best keeps its regression envelope. Fast may trade size for speed within an explicit
policy: at most 3% larger by content-group geometric mean, no file more than 10%
larger, unchanged achieved fidelity and semantics, in exchange for at least 20% lower
encode, decode or workflow wall time within the memory constraints. Adaptive trials
count against the workflow. A CPU reduction alone does not qualify a size tradeoff,
and a CPU increase does not disqualify a latency win.

- **JPEG final repack at progressive level 1** instead of 2 (12 dev inputs × scores
  80/90/95, 5 gated rounds, [workflow](../benchmarks/results/codecs/jpeg/fast-repack-level1-2026-11-20.json),
  9-round [decode](../benchmarks/results/codecs/jpeg/fast-repack-level1-decode-2026-11-20.json)):
  bytes +1.4% [0.8, 2.0], worst +4.7% (inside the size limits); output decode 0.86×
  geomean, best 0.36×, 10 of 24 outputs unchanged; workflow 0.99× wall. **Misses the
  20% requirement**; not adopted.
- **PNG Fast** (55 dev PNGs plus 7 large, in-process, 3 gated rounds,
  [data](../benchmarks/results/codecs/png/fast-variants-2026-11-20.json)), against preset 0 at libdeflate 5:
  MinSum-only filter: bytes +3.1% on dev, worst +37% — fails the size policy.
  libdeflate 4: bytes +1.3%, worst +5.5%, but unchunked, so 4-thread wall on large
  images is 1.68× — fails on wall time. libdeflate 3: bytes +3.6%, worst +8% —
  fails on size and wall. MinSum at level 4: bytes +5.5%, worst +43% — fails on
  size. No measured candidate qualifies. The former CPU-only reason to skip
  chunked level 4 is retired; it may be tested if profiling supports a wall-time
  gain within the size envelope. No such wall-time result has been measured.
- **Adopted (not a tradeoff):** Fast scored JPEG reuses the sequential score for its
  progressive repack, which keeps the quantized coefficients (12 dev inputs ×
  80/90/95, 5 gated rounds, [data](../benchmarks/results/codecs/jpeg/fast-repack-reuse-2026-11-20.json)):
  wall 0.928× [0.901, 0.956], outputs byte-identical.

## Historical results (pre-2026-11-19, against historical Zen)

- **JPEG scored workflow** (`benchmarks/results/codecs/jpeg/scored.json`, 23
  images): img/Zen bytes 0.60–0.97× at 0.07–0.53× wall per group and effort,
  except text best/80 at 1.005×; img reaches score 95 on 5/14 photos, Zen on
  none. Matched-score bytes vs Zen Best: color −12.7/−4.8% (80/90), grayscale
  −2.8/−5.1/−2.3% (80/90/95). Trellis (MozJPEG port, branch `feat/jpeg-trellis`)
  saved under 1% and is parked.
- **PNG** ([2026-11-18-lossless.json](../benchmarks/results/codecs/png/2026-11-18-lossless.json),
  24 images): img/Zen bytes 0.42–0.995× by group and effort; best wall up to
  2.04× (horse), 1.70× (large), 1.72× (astronaut); fast CPU 1.8–1.9×.
- **AVIF** ([avif-candidates.md](codecs/avif-candidates.md)): libaom 4:4:4 speed 6
  9.7% smaller than Zen Best at score 90 in 0.26× the time; rav1d-asm decode
  34.6 ms vs Zen 108.8 ms. The dav1d comparison timed output-file writing that
  the Rust timing excluded, so dav1d vs rav1d is unresolved.

## Experiment results

PNG Best's profile identified libdeflate level-11 near-optimal parsing; its measured wall time and smaller output remain the relevant outcomes. The old CPU-efficiency target is retired. Existing lower-level/single-filter results still fail on bytes or wall time as detailed above; a new experiment must measure those objectives, rather than treating operation counts as elapsed time.

The fast-ssim2 rayon feature reduced per-score time to 0.84× but increased workflow RSS to 1.27×. Channel parallelism instead retained the summation order: on 18 development cases, five gated rounds gave 0.910× wall [0.857, 0.965] and 1.001× RSS, with identical outputs. The vertical IIR blur rules out row bands with halos. [Results](../benchmarks/results/codecs/score/parallel-channels-workflow-2026-11-20.json).

JPEG decoder dispatch, zero-correction skipping and scalar narrow-band masks together achieved 0.974× master on 52 progressive fixtures in five gated rounds and were dropped as too small. The profile attributed 39% to AC refinement, 11% to AC first and 9% to DC first. For PNG decode, the profile attributed 71% to fdeflate inflate and 12% to Paeth. The tested libdeflate decompressor ran 0.82–0.95× on large IDAT and 1.2–1.4× on small input, giving up streaming.

The AVIF confirming-probe diagnosis is complete (`1eb4597`). Score is nonmonotonic:
`synthetic-17` has an isolated failing dip at q90 while q88–89.5 pass. One probe
recovers B's 45,680-byte output, but across 91 development and 65 fresh jointly
completed cases it changes only one output (about −0.2%). The rule was not adopted;
its runner, patch and [untimed capture](../benchmarks/results/codecs/avif/search-probe-2026-11-22.json)
are retained. Encode counts diagnose search behavior but do not establish wall
cost. Any new decision needs measured wall time and fresh qualification after tuning.

## Verification lanes

`cargo test --all-features --test benchmark_verify` passes again by replaying
saved records in explicit lanes ([registry](../benchmarks/results/historical.json)):
9,460 records replay exactly under the current decoder and scorer. 113 JPEG-source
records captured before `7b2ba88` changed JPEG decoding are historical and
unreplayed (their replay path is recorded, not yet exercised). 156 records have no
replayable artifact: three WebP-lane captures (`668bb86`) never committed their 81
outputs, and `timed-post-skip.json` shares output paths that `timed.json` later
overwrote. Tolerances are unchanged and no record was rewritten. Current claims
come from current runners, whose outputs are verified per case by
`benchmarks/codecs/verify.rs`. The earlier direct-encode comparison against
MozJPEG and libjxl cjpegli (`f8c155d`) has no retained artifact; treat it as
directional.

## Archive

- [Permissive pure-Rust codec audit, 2026-11-13](PERMISSIVE-CODEC-AUDIT-HISTORY-2026-11-13.md).
