# Roadmap

## Status

Active 2026-11-29. The WebP campaign is reoriented around native CLI competitiveness. The earlier pure-Rust-first hillclimb order is superseded.

Master now encodes production WebP through vendored libwebp 1.6.0. Webpkit remains the pure-Rust browser and experimental lane; its archived branches and evidence remain available, but do not report their results as master results.

The first macOS ARM64 adoption oracle is byte-equivalence: for `tests/files/generated/rgb.png`, img matched cwebp 1.6.0 byte for byte at quality 75 method 4 and lossless level 6; for the photographic `benchmarks/corpus/coffee.png`, img matched cwebp byte for byte at quality 75 methods 4, 5 and 6. These runs used a release binary, RGB PNG input, libwebp alpha quality 100 and threaded encoding.

Complete CLI conversion timing is measured but not yet competitive. On macOS ARM64, five alternating rounds per side with `perf-gate-ready` passing before and after, process startup included, `img --jobs 1` plus libwebp threading against `cwebp -mt`, coffee quality 75 ran at median wall times of 40.3 versus 27.7 ms at method 4 (1.455×), 41.8 versus 30.2 ms at method 5 (1.383×), and 57.9 versus 48.6 ms at method 6 (1.190×). Every run exited successfully and outputs were byte-identical at each method. Because both sides use the same libwebp encoder configuration, the remaining gap is outside the encoder core; exact decomposition among input decode, preparation, publication and process startup is unresolved. Direct in-process encoder timing has now passed the adoption target on the coffee RGB workload. Nine alternating in-process encodes per process, repeated as five alternating process pairs on macOS ARM64 with `perf-gate-ready` passing before and after, produced median wall times of 16.544 ms for production `StillImage::encode`, 16.532 ms for the owned adapter and 16.557 ms for a direct C libwebp 1.6.0 reference. Production was 0.999× the upstream reference, inside 1.05×. Outputs remained the same 31,288 bytes. The remaining complete-CLI gap is therefore input decode, preparation, publication or startup overhead rather than encoder-core time; exact decomposition remains open.

The first post-adoption stretch target is met for scored WebP optimization of the 31,288-byte cwebp coffee input at SSIMULACRA2 floor 78. img reuses one decoded input and scored reference across candidates while the equally capable libwebp reference search prepares input planes per candidate. After direct-YUV input handling, five alternating whole-process rounds with the load gate passing before and after produced median wall of 309.7 ms for img versus 2,233.5 ms for the reference (0.139×, an 86.1% reduction). img produced 29,688 bytes at measured score 78.399; the reference produced 30,002 bytes at 78.842, so the faster output was also smaller and both sides exceeded the floor. Median peak RSS was 27.7 versus 83.4 MB. Threading used img `--jobs 1` with libwebp threading and reference `default` threading. This is a workflow/search win, not evidence of a better encoder core.

After replacing the direct-quality candidate pixel decode with container metadata validation, the coffee complete-CLI ratios improved to 1.228× at method 4 (34.6 versus 28.2 ms), 1.190× at method 5 (36.2 versus 30.4 ms) and 1.091× at method 6 (53.3 versus 48.9 ms), again over five alternating rounds with gates passing and byte-identical outputs. This removes redundant validation work without changing encoded bytes; the remaining gap is input preparation, publication and process overhead. A fresh isolated `scripts/check-native-build` proof passed after the change.

The initial complete-CLI photographic lossy scoreboard at quality 75 method 4, five alternating rounds per image with the load gate passing before and after, is: photo coffee 41.1 versus 28.6 ms (1.437×), score 69.165, 31,288 bytes; texture grass 51.6 versus 36.6 ms (1.412×), score 84.185, 82,802 bytes; UI/text Photopea 88.8 versus 73.6 ms (1.207×), score 79.374, 18,486 bytes; alpha logo 213.1 versus 181.2 ms (1.176×), score 88.897, 42,826 bytes; and 2,048×1,024 large 102.9 versus 84.0 ms (1.225×), score 77.859, 10,554 bytes. Every run succeeded, img and cwebp outputs were byte-identical per image, and both used encoder threading. Median peak RSS in MiB was 10.0/4.0, 11.6/5.1, 26.1/13.3, 215.7/141.9 and 26.7/12.7 respectively. These are complete CLI timings, not encoder-boundary failures.

Direct-YUV WebP input handling now removes the lossy YUV→RGB→YUV round trip. At quality 75 method 4, img matches cwebp byte for byte for the generated RGB fixture, an alpha fixture, an ICC fixture, lossless WebP input, coffee and grass. Direct-quality WebP conversion also bypasses the independent RGB decode when metadata is kept and no resize is requested. Five alternating complete-CLI rounds with the load gate passing before and after produced coffee medians of 32.3 versus 26.3 ms (1.227×) and grass medians of 45.0 versus 38.2 ms (1.178×), with byte-identical outputs of 30,002 and 81,926 bytes. Median peak RSS was 8.5 versus 3.6 MB for coffee and 10.0 versus 5.0 MB for grass. The remaining conversion gap is outside the encoder core; the exact split among input/container processing, publication and process overhead is unresolved.

The grass generalization blocker is resolved. At SSIMULACRA2 floor 86, five alternating whole-process rounds with the load gate passing before and after produced median wall of 449.3 ms for img versus 3,687.2 ms for the equally capable direct-YUV reference search (0.122×, an 87.8% reduction). Both produced the same 81,926-byte output at measured score 86.263, exceeding the floor. Median peak RSS was 32.7 versus 75.3 MB. The coffee and grass results satisfy the speed stretch target on a development input and a held-out photographic input, but they remain workflow/search wins rather than evidence of a better encoder core. Measure direct encode, complete CLI conversion and scored optimization separately.

Run builds from the repo root with the pinned Rust toolchain, kache, `perf-gate-ready`, cwebp and dwebp 1.6.0, and the repository-local TMPDIR. Put disposable files under `.work/tmp` and worktrees under `.work/wt`.

```sh
mkdir -p .work/tmp
export TMPDIR="$PWD/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache
```

## Performance policy — 2026-11-29

Optimize wall time and output bytes at independently verified fidelity. Successful batch throughput is the batch wall-time measure. Memory and admission budgets are constraints: measure peak RSS and report it against the operating budget, but do not require parity with reference RSS. Total CPU time is not an acceptance criterion. Record host architecture, available cores, thread settings and load gates.

## Campaign: native WebP competitiveness

Make the native CLI WebP encoder competitive with pinned libwebp 1.6.0, then improve the measured frontier where a change earns its complexity. Vendored libwebp is the native production baseline. Webpkit remains the pure-Rust browser codec and an experimental encoder lane. The 16,384-pixel edge outside libwebp's encoder limit is an open compatibility gap because the production decoder rejects it. A custom production route must show a repeatable held-out benefit and use a simple selection rule.

Native C/C++, narrow FFI, upstream SIMD and assembly are allowed. Copyleft production dependencies and Windows support remain out of scope. Preserve correctness, color, metadata, exact alpha, input and output limits, cancellation and publication behavior.

Report these workloads separately. A lossless-heavy optimize result is not evidence of photographic lossy parity.

| Scoreboard | Reference | Required report |
| --- | --- | --- |
| Direct lossy encode from identical prepared samples | libwebp or cwebp methods 4 and 6 at actual decoded SSIMULACRA2 floors | Verified bytes and achieved score, wall time at the stated boundary, success coverage, thread configuration and peak RSS. Report photos, textures, UI/text and alpha separately. Include images above 1 MP. |
| Complete CLI conversion | cwebp 1.6.0 | Whole-command wall time and output bytes, with encoder-boundary overhead identified separately. |
| Complete scored optimization | An equally capable cwebp candidate search | Every encode, decode, score and publication step. Compare winner bytes, wall time and successful coverage at the same floor. Label search-policy wins separately from direct-encoder wins. |
| Direct lossless encode | `cwebp -z1`, `-z6` and `-z9` with `-exact` | Pixel-exact RGBA including hidden RGB, bytes, wall time and peak RSS. |
| Still decode | `dwebp` 1.6.0 | Equivalent decoded samples and output boundary, wall time and peak RSS for VP8 and VP8L. |

The same numeric quality setting is not matched fidelity. Use interpolation only for diagnosis. Confirm acceptance with actual encoded outputs. Retain failures and unreachable targets.

### Acceptance targets

1. Adoption: at an equivalent in-process boundary, produce identical payloads when input samples and configuration are identical. Reach at most 1.05× upstream encoding wall time. Measure complete CLI overhead separately and explain any remaining gap.
2. Speed improvement: reach at most 0.80× reference wall time with no byte increase at verified fidelity on a named workload.
3. Compression improvement: reach at most 0.98× reference bytes with no wall-time increase at verified fidelity on a named workload.
4. Generalization: qualify promising changes on the reserved holdout and the supported native platforms. Publish per-image regressions and failures.

These are falsifiable targets for named workloads. Do not claim universal dominance across every image, method and platform without evidence.

### Execution order

1. Freeze and reproduce the failing comparison. The input and commands for the reported approximately 3× wall-time gap and 89 versus 87.7 score result are unavailable, so use the photographic development inputs, state that limitation and continue. For every retained comparison, record input and output hashes, bytes, dimensions, image class, exact metric, tool revisions, settings and threading.
2. Vendor pinned libwebp 1.6.0 with full notices, provenance and upstream SIMD configuration. Build it statically through the existing native-code conventions. Use a small ownership-safe adapter. Do not add a backend registry or configuration framework.
3. Cover the supported input formats and metadata paths. For WebP input, test direct YUV handling and measure any YUV→RGB→YUV round trip introduced by the current pipeline.
4. Prove output and configuration equivalence before comparing wall time. Then measure the photographic lossy scoreboard. Keep master, experimental-branch and unqualified claims separate.
5. Improve the baseline through bounded experiments. For workflow improvements, investigate preparation and scoring reuse, redundant conversions, candidate count and bounded parallel work. Compare against an equally capable reference search.
6. If the custom Rust VP8 lane continues, test isolated hypotheses: a method-4-like preset that retains prediction and entropy tools while reducing trellis work, provable early exits in mode and 4×4 searches, accurate neighboring contexts in rate estimates, no chroma trellis, and finalist-only luma trellis. Do not select the existing internal Fast tier as-is; it disables several useful coding tools together. Do not globally disable 4×4 prediction above 1 MP without evidence that doing so improves that image's frontier.
7. Apply SIMD to measured remaining hotspots. Optimizations intended to change only execution must preserve exact output.
8. Screen a hypothesis on the development set before expensive multiplatform qualification. Reuse the existing harnesses. Revert failed experiments and remove unused tuning switches.

The next handoff must state that the original complaint cannot be reproduced without its missing input and commands, show native adoption results against upstream and cwebp, and show one measured improvement or a clearly rejected hypothesis. Separate current production results, experimental results and unqualified claims. The deliverable is a faster or smaller verified output supported by a reproducible comparison.

## Reliability

- Add a bounded malformed-input fuzz harness at the public still-image decode and describe entry points. Seed it from existing fixtures and keep reproducible failures as regression cases. [RIMG-12](../TODO.md#rimg-12--p3--mutation-test-the-codec-decode-bodies-with-a-decode-fuzz-harness)
- Verify that the publication tests catch replacement of a path while the originally opened source retains its identity. The existing path-swap test renames the opened inode, which can change its recorded ctime. [RIMG-18](../TODO.md#rimg-18--p2--test-source-replacement-identity-after-path-substitution)
- Make the ICC profile test independent of the wall clock. Its two profile encodes can stamp different header seconds. [RIMG-11](../TODO.md#rimg-11--p3--make-applysrgbprofile-independent-of-the-icc-header-clock)
