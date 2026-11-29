# Roadmap

## Status

WebP parity is the active performance campaign. With compact
scoring and the three alpha routes enabled, both Linux runs verify
all 26 score-95 optimize inputs at 4 GiB. Native x86-64 completes
0.710 images/s versus cwebp's 0.496 and peaks at 644 MiB versus
1,237 MiB. Linux ARM64 completes 0.555 images/s versus 0.334 and
peaks at 703 MiB versus 1,189 MiB. Photopea was the sole larger
winner in those batch captures.
[Native batch measurements](webp-measurements.md#run-the-alpha-batch-on-native-x86-64) [ARM64 batch measurements](webp-measurements.md#run-the-alpha-batch-on-linux-arm64)

The combined content-selected trial matches or improves
every winner size in the 26-input Fast optimize batch.
On macOS ARM64 it also meets the wall, successful throughput
and peak RSS targets with default codec threads. Restoring
production compact scoring on the trial branch preserved
all winner bytes and brought the Linux ARM64 diagnostic
peak down to 640 MiB. Paired qualification of the revised
configuration remains open.
[Combined trial](webp-measurements.md#combine-the-content-selected-routes)

The long guard trial matches cwebp's 28,792-byte file size
at exact RGBA and beats its wall time and peak RSS in all
six host and thread combinations for Photopea at the
`-z9 -exact` operating point by paired medians. The native
default-thread confirmation is 0.988× wall, with individual
pairs above and below 1.00. The Huffman-price follow-up
reaches 0.935× wall in that native direct comparison.
The opt-in overlap and compact scoring trial meets the
Photopea Fast optimize targets on all three hosts.
It preserves all ten evaluations and writes 28,792 bytes
at score 100. With the serial fallback, it takes 0.610×,
0.791× and 0.731× reference wall time on macOS ARM64,
Linux ARM64 and native x86-64. The fallback preserves
that winner at 800 MiB. Both modes produced identical
files on all 26 development inputs with ordinary codec
settings. Default activation still needs full multi-image
qualification against the reference.
The alloc-only follow-up compiles and reproduces exact streams.
[Direct measurements](webp-measurements.md#skip-longer-runs-of-failed-match-guards) [Workflow measurements](webp-measurements.md#overlap-the-deferred-exact-encode) [Huffman price measurements](webp-measurements.md#reuse-the-selected-huffman-price) [Alloc-only checks](webp-measurements.md#restore-alloc-only-compilation)

Ordinary lossless level 1 matches the native default-thread
targets on Photopea. Its single-thread wall median remains
above cwebp. The native level 6 baseline trails on bytes,
wall and peak RSS in both thread modes. A short exact
parse meets the size and peak RSS targets for Photopea
on native x86-64, with wall time still near 4× cwebp.
[Low-effort measurements](webp-measurements.md#refresh-the-native-low-effort-photopea-baseline) [Medium-effort measurements](webp-measurements.md#establish-the-native-medium-effort-photopea-gap)

Large Fast scored WebP-to-WebP optimizations now use compact
scoring. The macOS check reduced peak RSS with identical scores
and files. [Compact scoring check](webp-measurements.md#enable-compact-scoring-on-the-fast-cli-path)

The fixed-top alpha port on `campaign/webp-vertical-alpha-production`
reproduces the smaller streams. Revisit it when the encoder can
avoid the added full parse. [Alpha route measurements](webp-measurements.md#port-the-vertical-route-to-the-current-encoder)

Direct trials meet some lossless effort targets for the large photo,
camera, texture and gradient. The fine-grid lossy logo trial beats
the near-matched method 6 file on bytes, wall time and peak RSS on
macOS. Its fixed score-80 size projection still trails by 20 bytes.
Decode still has per-fixture
wall and RSS gaps. [Lossless measurements](webp-measurements.md#direct-lossless-against-cwebp) [Lossy measurements](webp-measurements.md#reallocate-the-logos-chroma-quantization) [Decode measurements](webp-measurements.md#native-libwebp-decoder-trial)

## Performance policy — 2026-11-28

Optimize wall time, successful batch throughput and encoded bytes at independently verified fidelity. Preserve admission budgets and measure peak RSS. Record host architecture, available cores, thread settings and load gates. Total CPU time and historical CPU targets stay outside acceptance.

## Campaign: WebP hillclimb

Match or beat the pinned libwebp tools across supported still-image workloads. WebP stays experimental until every row qualifies on macOS ARM64, Linux ARM64 and Linux x86-64.

| Workload | Reference | Parity requirement |
| --- | --- | --- |
| Direct lossy encode | `cwebp -m4` and `-m6` quality sweeps | Match or improve output bytes, wall time and peak RSS at matched decoded SSIMULACRA2, with exact alpha. |
| Direct lossless encode | `cwebp -z1`, `-z6` and `-z9` with `-exact` | Match or improve bytes, wall time and peak RSS at each operating point, with pixel-exact RGBA including hidden RGB. |
| Scored `convert`, `optimize` and batch | A frozen cwebp search over both lossy and lossless settings | Complete every supported case the reference completes under the same score floor and publication rules. Match or improve winner bytes, workflow wall and peak RSS. Match or exceed successful batch throughput at the same memory budget. |
| Still decode | `dwebp` | Match or improve wall time and peak RSS for VP8 and VP8L with equivalent decoded samples and the same output and I/O boundary. |

Use the same img configuration for all gates at a given operating point. Require img-to-reference ratios at or below 1.00 for bytes, wall and peak RSS and at or above 1.00 for successful throughput. Report each workload stratum and fixture. A gate stays open while an individual regression or measurement uncertainty remains unresolved. Preserve color, metadata, precision, input limits and effort monotonicity. Use the existing pure-Rust encoder boundary and the independent decoder checks. [Codec contracts](CODEC-BOUNDARY.md)

1. Finish the development baselines against pinned libwebp 1.6.0. Record five admitted pairs for encode and workflow timing and nine for decode, per fixture and thread mode. Use the same CPU affinity and I/O boundary for both tools. Run `perf-gate-ready` before and after each measurement and discard build overlaps. Record whole-process peak RSS and equivalent successful work for fixed-budget batches. [Benchmark commands](../BENCHMARKS.md#running-benchmarks)
2. Close the lossless and scored-workflow gaps first. Measure matching, transforms and allocation costs. Compare complete search winners at the same score floor, including the lossless candidates and identity fallback in optimize. [Lossless and scored evidence](webp-measurements.md#direct-lossless-against-cwebp)
3. Close the lossy rate-distortion and decode gaps. Compare all matched-score operating points for methods 4 and 6. Compare VP8 and VP8L decodes with byte-identical packed RGBA at the same output boundary. [Lossy and decoder evidence](webp-measurements.md#matched-direct-lossy-timing-on-linux)
4. Qualify the candidate on the separate 50-image holdout. Run release and Rayon/oracle Webpkit tests, the alloc-only check, and img's `webp_codec`, `codec_boundary` and `optimizer` suites. Check encoded output with dwebp and publish the matrix with `make benchmark-verify`. [Verification commands](https://github.com/joshuarli/img/blob/2318e74/docs/roadmap.md#acceptance)

## Reliability

- Add a bounded malformed-input fuzz harness at the public still-image decode and describe entry points. Seed it from existing fixtures and keep reproducible failures as regression cases. [RIMG-12](../TODO.md#rimg-12--p3--mutation-test-the-codec-decode-bodies-with-a-decode-fuzz-harness)
- Verify that the publication tests catch replacement of a path while the originally opened source retains its identity. The existing path-swap test renames the opened inode, which can change its recorded ctime. [RIMG-18](../TODO.md#rimg-18--p2--test-source-replacement-identity-after-path-substitution)
- Make the ICC profile test independent of the wall clock. Its two profile encodes can stamp different header seconds. [RIMG-11](../TODO.md#rimg-11--p3--make-apply_srgb_profile-independent-of-the-icc-header-clock)
