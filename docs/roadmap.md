# Roadmap

## Status

paused 2026-11-29. WebP parity stopped during qualification of the compact Fast optimize batch. Say “resume the roadmap” to continue.

First run `git worktree add --detach .work/wt/webp-resume campaign/webp-combined-compact` from the integration checkout.

The integration baseline is `master` at `ff277c3`. Winddown added documentation only and did not rerun its test suite.
The last qualifying batch row used `c344c5e` on `campaign/webp-combined-compact`. Linux ARM64 default threading passed five admitted pairs at score 95 and 4 GiB, and all 260 outputs verified.

Regenerate the pinned corpus and cwebp baselines on each host. Run the compact candidate in both modes on macOS ARM64 and Linux x86-64, and in single-thread mode on Linux ARM64. The macOS single-thread and native x86-64 default captures were interrupted. [Reproduction and results](webp-measurements.md#combine-the-content-selected-routes)

Parked workflow trials `campaign/webp-combined-routes` and `campaign/webp-photopea-overlap` lack full qualification. Use the compact candidate first. Revisit the overlap fallback if budget or winner identity regresses.
Parked medium-effort trial `campaign/webp-row-seed` (`8958413`, local) needs admitted wall measurements and final narrow tests. Compare against `campaign/webp-shared-suffix-costs`. Keep `campaign/webp-flat-run-parse`, `campaign/webp-suffix-offsets` and `campaign/webp-interval-prefixes` as exact-output controls. [Parse measurements](webp-measurements.md#establish-the-native-medium-effort-photopea-gap)
Parked `campaign/webp-vertical-alpha-production` reproduces smaller streams. Revisit it when the encoder can avoid the extra full parse. [Alpha measurements](webp-measurements.md#port-the-vertical-route-to-the-current-encoder)

After the remaining batch rows, continue with the scored workflow, direct encode, decode and holdout gates below. Older trial branches and checkouts remain pending ownership review.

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
