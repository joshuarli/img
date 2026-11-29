# Roadmap

## Status

Paused 2026-11-29 for vacation. Local `.work/` was deleted on 2026-11-29 after publishing the scratch archives. Say “resume the roadmap” to restart WebP qualification.

The compact candidate at `c344c5e` passed the Linux ARM64 default-thread Fast optimize batch. Finish macOS ARM64 and Linux x86-64 in both thread modes and Linux ARM64 in single-thread mode. Then continue the scored workflow, direct encode, decode and holdout gates below. The parked row-seed trial at `8958413` still needs admitted timing and final narrow tests. [Compact batch evidence](webp-measurements.md#combine-the-content-selected-routes)

Run from the repo root on each benchmark host. Use the pinned Rust toolchain, kache, `perf-gate-ready`, cwebp and dwebp 1.6.0, and CMake 4.2.0 on macOS. Put the reference tools on PATH before preparing inputs. Use the same CPU affinity for both tools on Linux and run physical-host preflight and postflight for guest captures.

```sh
git fetch origin
exclude=$(git rev-parse --git-path info/exclude)
rg -qxF '/.work/' "$exclude" || printf '%s\n' '/.work/' >> "$exclude"
mkdir -p .work/tmp .work/wt
export TMPDIR="$PWD/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache
git worktree add --detach .work/wt/webp-resume c344c5e
python3 -I scripts/qualification-corpus .work/qcorpus
export IMG_BENCH_CWEBP_BIN="$(command -v cwebp)"
webp_inputs=$(python3 -I benchmarks/codecs/webp-optimize-inputs.py "$IMG_BENCH_CWEBP_BIN")
cargo build --locked --profile dist --features build-binary --bin img \
  --manifest-path .work/wt/webp-resume/Cargo.toml --target-dir "$PWD/.work/tmp/webp-candidate"
cargo build --locked --profile dist --manifest-path benchmarks/codecs/cwebp-reference/Cargo.toml \
  --target-dir "$PWD/.work/tmp/cwebp-reference"
LOOPS_SCRATCH="$PWD/.work/bench/loops" sh benchmarks/codecs/loops-build.sh
git archive origin/archive/webp-scratch tmp/webp-combined-routes/env.sh \
  tmp/webp-parity/arm64-photopea-workflow/trial-env.sh | tar -x -C .work
. .work/tmp/webp-combined-routes/env.sh
```

Reestablish reference winner identity against the external cwebp search using the [benchmark commands](../BENCHMARKS.md#running-benchmarks). Then run the paired batch. Set `WEBP_BATCH_THREADS=default` for the other mode and use CPUs 0–3 on the Linux qualification hosts.

```sh
export WEBP_BATCH_THREADS=single
export BATCH_VERIFIER="$PWD/.work/bench/loops/target-img/release/verify"
mkdir -p ".work/tmp/webp-batch/$WEBP_BATCH_THREADS"
perf-gate-ready
python3 -I benchmarks/codecs/batch.py ".work/tmp/webp-batch/$WEBP_BATCH_THREADS/capture.json" 5 \
  "$webp_inputs" webp95 img="$PWD/.work/tmp/webp-candidate/dist/img" \
  cwebp-search-optimize="$PWD/.work/tmp/cwebp-reference/dist/webp-in-process-reference" -- 2
perf-gate-ready -1
```

The rebuild recipes were recorded during winddown and await the next run. The linked checkout index is `git show origin/archive/webp-lanes:lanes.tsv`. Restore a listed snapshot with `git worktree add --detach .work/wt/restored-webp SNAPSHOT`. Restore individual recipes with `git archive origin/archive/webp-scratch PATH | tar -x -C .work`. For historical duplicate files, use the blob IDs in `git show origin/archive/webp-scratch:inventory.tsv` and `git cat-file blob OID`. Prior qualification records remain on `origin/archive/img-scratch`.

For older mixed-format sets, run `python3 -I benchmarks/codecs/batch-sets.py .work/qcorpus .work/tmp/webp-candidate/dist/img .work/sets > .work/sets.sha`. The WebP scratch archive has the additional subset memberships and checksum files under `sets/` and `bench/sets/`. For JPEG decode fixtures, run `benchmarks/codecs/decode-prepare jpeg .work/bench/decode/jpeg .work/qcorpus`. Pre-rewrite history is backed up outside this checkout at `~/Backups/git-history-trim/img-20261128.pVJg2S`. Use its `REPORT.md` and bundles for historical rollback.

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
