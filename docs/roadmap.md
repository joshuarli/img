# Roadmap

## Status

WebP parity is the active performance campaign. The development inputs and combined cwebp search policy are frozen. The scored optimize harness covers shrinking and retaining a compressed source. Extend that check to the development set and measure whole-workflow memory and equal-budget batch throughput. Continue the lossless search and decoder memory trials against the platform gates below. [Current evidence](webp-measurements.md#reopened-qualification-set) [C7 archive](CODECS.md#c7-macos-scenario-and-avif-profile) [Prior roadmap](https://github.com/joshuarli/img/blob/2318e74/docs/roadmap.md)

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

1. **Freeze the reference and matrix.** Start from libwebp 1.6.0 and the seven campaign fixtures. Add representative photo, UI, alpha and large-image strata from the qualification corpus, and freeze a separate holdout. Pin executable hashes, codec flags, score brackets and the cwebp search policy before tuning. Record winner sizes and the wall and memory cost of the complete search. Compare one-thread and default-thread runs under the same CPU affinity, and give both tools the same I/O boundary. Retain five admitted pairs for encode and workflow timing and nine for decode. Run `perf-gate-ready` before and after each measurement and discard build overlaps. [Existing measurements and reproduction](webp-measurements.md)
2. **Attack lossless and scored search first.** At default threads on the M1 Max, direct lossless at L1 takes 22.32× cwebp wall and 12.48× peak RSS. Profile matching, transforms and allocations again, then count duplicated lossless work across the Fast ladder. Run the workflow comparison with both search spaces before treating the earlier lossy-grid coverage gap as a gain. Measure workflow peak RSS as well as child RSS. [Lossless and scored evidence](../BENCHMARKS.md#webp-campaign-results)
3. **Close the lossy and decode gaps.** At matched fidelity on native Linux, default-thread Balanced used 1.18× method 6 wall, 2.94× peak RSS and 1.09× bytes. Reprofile after the lossless work and compare complete rate-distortion operating points. Establish an equivalent-output VP8 and VP8L decode baseline before ranking decoder work. [Direct lossy results](webp-measurements.md#matched-direct-lossy-timing-on-linux)
4. **Qualify the final candidate.** Run release and Rayon/oracle Webpkit tests, the alloc-only check and img's `webp_codec`, `codec_boundary` and `optimizer` integration suites. Run independent `dwebp` checks for encoded output, rerun the parity matrix on the frozen holdout, and publish the results with `make benchmark-verify`. [Existing verification commands](https://github.com/joshuarli/img/blob/2318e74/docs/roadmap.md#acceptance)

## Reliability

- Add a bounded malformed-input fuzz harness at the public still-image decode and describe entry points. Seed it from existing fixtures and keep reproducible failures as regression cases. [RIMG-12](../TODO.md#rimg-12--p3--mutation-test-the-codec-decode-bodies-with-a-decode-fuzz-harness)
- Verify that the publication tests catch replacement of a path while the originally opened source retains its identity. The existing path-swap test renames the opened inode, which can change its recorded ctime. [RIMG-18](../TODO.md#rimg-18--p2--test-source-replacement-identity-after-path-substitution)
- Make the ICC profile test independent of the wall clock. Its two profile encodes can stamp different header seconds. [RIMG-11](../TODO.md#rimg-11--p3--make-apply_srgb_profile-independent-of-the-icc-header-clock)
