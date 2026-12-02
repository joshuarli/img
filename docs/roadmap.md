# Roadmap

## Status

**WebP performance campaign paused.** See the [production scoreboard](webp-measurements.md#production-scoreboard). Vendored libwebp 1.6.0 is the native WebP encoder; Webpkit remains the browser and experimental lane and encodes lossless VP8L at the 16,384-pixel side limit. The stabilization pass is separate from [publishing the prerelease and verifying an installed artifact](RELEASE.md).

**Known limitations:** Alpha-heavy VP8L search is not represented in the VP8-only holdout; the development alpha logo is both slower and larger than the reference at the revised floors. Alpha VP8 still uses image-webp for ordinary decoding and remains slower than dwebp on the reported x86-64 fixtures. Whole-command file output includes atomic, durable publication that costs wall time; encoder parity does not remove it.

**Stretch goals, not release blockers:** Broader compression wins beyond the 2% threshold, uniform CLI and decode parity, and performance generalization across more inputs and native platforms are not required to ship this milestone.

Reopen for a real input or batch that is materially slower or larger than a well-configured reference, an upstream release with a worthwhile improvement, a profile pointing to a simple change with substantial expected payoff, or a correctness or compatibility defect.

The original input and commands for the reported approximately 3× wall-time gap and 89 versus 87.7 score result are unavailable. The campaign uses the photographic development and generalization inputs instead; do not block on reproducing that case.

### Current macOS ARM64 evidence

Adoption is proven at the encoder boundary. For RGB PNG input, img matches cwebp 1.6.0 byte for byte at quality 75 methods 4, 5 and 6 and at lossless level 6. Nine alternating in-process encodes per process, repeated as five alternating process pairs with `perf-gate-ready` passing before and after, produced median wall times of 16.544 ms for production `StillImage::encode` and 16.557 ms for a direct C libwebp reference on coffee. Production was 0.999× upstream, inside the 1.05× adoption limit, with the same 31,288-byte output.

Direct-YUV WebP input handling removes the lossy YUV→RGB→YUV round trip. At quality 75, img matches cwebp byte for byte for the generated RGB fixture, an alpha fixture, an ICC fixture, lossless WebP input, coffee and grass. Coffee matches at methods 4, 5 and 6. Eligible direct-quality conversions bypass the independent RGB decode when metadata is kept and no resize is requested. Malformed inputs fall back to the ordinary decoder so input errors keep input-error classification.

Complete WebP-input conversion is competitive before img's stronger publication boundary. Five alternating file-output rounds with gates passing produced coffee medians of 32.3 versus 26.3 ms and grass medians of 45.0 versus 38.2 ms, with byte-identical outputs. A seven-round decomposition of coffee conversion, also with gates passing, measured img file output at 33.9 ms, img stdout at 24.6 ms, cwebp file output at 25.6 ms and cwebp stdout at 25.1 ms. stdout output bytes were hash-verified. Thus img's processing boundary was 0.980× cwebp, while img's atomic durable file publication added 9.3 ms and cwebp's direct file write added 0.6 ms. Do not remove synchronization or atomic publication to close the file-output comparison. Publication now uses atomic exclusive rename where the filesystem supports it, removing the separate temporary-link cleanup without weakening no-clobber behavior. Fifteen alternating complete coffee conversion rounds with gates passing measured 38.6 ms before and 37.9 ms after this publication change, with byte-identical 30,002-byte output. The two required sync operations remain the dominant publication cost.

The speed stretch target is met and generalized. At SSIMULACRA2 floor 78 on the 31,288-byte cwebp coffee input, five alternating whole-process rounds with gates passing produced median wall of 309.7 ms for img versus 2,233.5 ms for the direct-YUV reference search (0.139×). img produced 29,688 bytes; the reference produced 30,002 bytes. Independent `ssimulacra2` scoring after `dwebp` decoding gave 78.394 and 78.843, both above the floor. At floor 86 on the 82,802-byte grass input, img ran in 449.3 ms versus 3,687.2 ms (0.122×), and both sides produced the same 81,926 bytes. Independent scores were both 86.278. Median peak RSS was 27.7 versus 83.4 MB on coffee and 32.7 versus 75.3 MB on grass.

The compression stretch target is also met and generalized. At floor 75 on coffee, img produced 28,590 bytes versus the reference's 30,002 bytes (0.953×, 4.71% fewer) in 311.9 ms versus 2,227.4 ms (0.140×). Independent scores were 75.665 and 78.843. At floor 80 on grass, img produced 72,822 bytes versus 81,926 bytes (0.889×, 11.11% fewer) in 445.8 ms versus 3,673.7 ms (0.121×). Independent scores were 81.001 and 86.278. Each median is five alternating whole-process runs per side with the load gate passing before and after. Median peak RSS was 27.9 versus 83.4 MB on coffee and 33.0 versus 75.4 MB on grass.

Linux ARM64 qualification reproduced the same outcomes in an OrbStack VM with eight visible CPUs. Each case used five alternating whole-process rounds per side. No run failed, output hashes were stable, and the load gate passed before and after.

- Coffee floor 75: 303.5 versus 2,195.4 ms (0.138×), with 28,590 versus 30,002 bytes.
- Grass floor 80: 432.4 versus 3,647.0 ms (0.119×), with 72,822 versus 81,926 bytes.
- Grass floor 86: 435.1 versus 3,631.3 ms (0.120×), with both sides at 81,926 bytes.

Independent `ssimulacra2` scores after `dwebp` decoding were 75.665 versus 78.843 on coffee. They were 81.001 versus 86.278 on grass floor 80 and 86.278 for both grass floor-86 outputs. Linux `ru_maxrss` medians, converted from KiB, were about 19.4 versus 59.2 MiB on coffee. Grass medians were about 21.4 versus 59.3 MiB. This is virtualized Linux ARM64 evidence, not bare-metal x86-64 timing.

These scored-workflow wins are search-policy wins, not evidence of a better encoder core. img uses the same libwebp encoder. The reference evaluates fixed lossy quality candidates plus lossless levels 1, 6 and 9; a diagnostic cwebp run on coffee took about 2.1 seconds for `-z9` versus about 26 ms for quality 75 method 4. img adapts lossy quality around the score floor and uses a cheaper lossless fallback policy while reusing one scoring reference.

The initial complete-CLI photographic lossy scoreboard at quality 75 method 4, five alternating file-output rounds per image with gates passing, remains: photo coffee 41.1 versus 28.6 ms (1.437×), score 69.165, 31,288 bytes; texture grass 51.6 versus 36.6 ms (1.412×), score 84.185, 82,802 bytes; UI/text Photopea 88.8 versus 73.6 ms (1.207×), score 79.374, 18,486 bytes; alpha logo 213.1 versus 181.2 ms (1.176×), score 88.897, 42,826 bytes; and 2,048×1,024 large 102.9 versus 84.0 ms (1.225×), score 77.859, 10,554 bytes. Every run succeeded, img and cwebp outputs were byte-identical per image, and both used encoder threading. These file-output ratios include img's publication cost.

Threading for scored optimization used img `--jobs 1` with libwebp threading and reference `default` threading. Direct conversion used img `--jobs 1` plus libwebp threading against `cwebp -mt`.

### Linux x86-64 evidence

The four-core KVM guest reproduced the named speed and compression wins with production libwebp 1.6.0 and default codec threading. All five alternating pairs per case passed both load gates. Independent decoded scores met the requested floors on both sides. Coffee floor 78 and grass floor 86 ran at 0.163× and 0.134× reference wall, respectively, with no byte increase. Coffee floor 75 and grass floor 80 used 0.953× and 0.889× reference bytes, respectively, with lower wall. These are search-policy results on named workloads, not bare-metal timing or a claim about the encoder core. See [Linux x86-64 measurements](webp-measurements.md#linux-x86-64-production-qualification).

[Encode instruction profiles and VP8 decode measurements](webp-measurements.md#linux-x86-64-encode-and-vp8-decode-profiles) qualify median adoption on coffee at methods 4, 5 and 6 with no encoder change. Vendored libwebp reduces VP8 decoder work and buffer-decode latency, with exact sample equivalence on the prepared development fixtures.

The [current-master development reruns](webp-measurements.md#current-master-development-reruns) reproduced all four named wins. The three alpha CLI conversions matched cwebp bytes with matching lossy settings; together with the ten earlier matches this covers all 13 originals. All 39 exact-lossless outputs matched cwebp and round-tripped exact RGBA, and all 26 packed-PAM decode outputs matched dwebp. Decode RSS remains unqualified.

The [direct lossy floor comparison](webp-measurements.md#development-direct-lossy-at-verified-floors) found byte-identical output in all 26 qualifying method/floor cells. The reference quality grid missed 52 cells. Grass method 6's initial wall miss did not reproduce. The UI text 21 gaps narrowed at the stdout boundary, consistent with img's durable file publication accounting for part of the difference; the remaining whole-command gap was not attributed to the encoder.

The [full development scored search](webp-measurements.md#development-full-scored-search) used master `a9a4bbd` and verified both outputs at all 78 floors. Img was no slower and no larger in 46 cells. [Candidate traces](webp-measurements.md#development-scored-search-regressions) explain the 30 size misses (29 exact level-9 wins for the reference and one lossy `-exact` threshold crossing) and the extra search work behind the five slower alpha-logo cells.

On the [50-original reserved x86-64 WebP holdout](webp-measurements.md#reserved-x86-64-webp-holdout), speed met the target on all 50 inputs at each of 78 and 86. Under the [tie-inclusive compression rule](webp-measurements.md#compression-qualification-at-floors-70-and-75), holdout passes rose from 32/50 to 40/50 at 70 and from 30/50 to 39/50 at 75. Development passes went from 16/26 to 16/26 at 70 and from 12/26 to 13/26 at 75. Both named compression workloads pass at both floors, but compression still does not qualify across the split: 21 holdout cells have evidence of a smaller verified output and do not meet the 2% reduction. The historical reduction-only counts at 75 and 80 remain 30/50 and 12/50.

The [opaque VP8 Fast midpoint trial](webp-measurements.md#opaque-vp8-fast-midpoint-trial) was not adopted. The opaque Photopea UI cell at floor 75 moved from 0.734× to 0.812× reference wall, crossing the 0.80× limit. The trial increased bytes in no cell and moved the frozen holdout compression counts from 30/50 to 31/50 at floor 75 and 12/50 to 14/50 at floor 80, but production retains the pre-change search.

Run builds from the repo root with the pinned Rust toolchain, kache, `perf-gate-ready`, cwebp and dwebp 1.6.0, and the repository-local TMPDIR. Put disposable files under `.work/tmp` and worktrees under `.work/wt`.

```sh
mkdir -p .work/tmp
export TMPDIR="$PWD/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache
```

## Performance policy — 2026-11-29

Optimize wall time and output bytes at independently verified fidelity. Successful batch throughput is the batch wall-time measure. Memory and admission budgets are constraints: measure peak RSS and report it against the operating budget, but do not require parity with reference RSS. Total CPU time is not an acceptance criterion. Record host architecture, available cores, thread settings and load gates.

## Campaign: native WebP competitiveness

This paused campaign made the native CLI WebP encoder competitive with pinned libwebp 1.6.0. The following protocol records how to qualify a future change if a reopening trigger is met. A custom production route must show a repeatable held-out benefit and use a simple selection rule.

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
3. Compression improvement: reach at most 0.98× reference bytes or tie, with no wall-time increase and with both outputs independently verified at SSIMULACRA2 floors 70 and 75. A tie requires img to be no larger than the reference and the retained evidence to show no candidate smaller than the reference that passes the independent floor. Identical encodes or retaining the input on both sides can qualify; equal bytes alone do not qualify if a smaller verified candidate exists. Floor 70 is the [published “high” quality anchor](https://github.com/libjxl/libjxl/blob/v0.12.0/tools/ssimulacra2_main.cc#L40-L66) (90 is visually lossless, 80 very high, and 50 medium); 75 is the stricter secondary cell between high and very high. These floors were fixed before measuring either split at the new settings. The score requested by the CLI and the speed floors of 78 and 86 are unchanged.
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
