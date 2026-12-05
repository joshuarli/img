Prefix: RIMG
Next: 31

Priorities are assumed from impact and likelihood. Evidence was reproduced against `ba5f682175a746e80f351a6908b555fa7d0ce09c`; CI failures are outside this review.

### RIMG-13 · P2 · Confirm the benchmark evidence-test repairs on supported hosts

- **Area:** tests · bench
- **Where:** tests/test_bench.py (Evidence); BENCH_DISPOSITIONS
- **Problem:** CI run 46123620618 at `7fc9d30` reproduced both causes: artifact-verification tests judged real fake-program wall-time noise against performance budgets, and Alpine could neither dispatch the renamed BusyBox `sleep` applet nor run the BSD `ps -axo` process query. The Nov 28 metric-policy patch isolates resource values in the test subprocesses, compiles a portable fake build process, and uses checked `ps -e -o` output. All 22 harness tests pass on the local Linux host; supported-host CI confirmation remains. The printed `UNDISPOSED bytes bad` is the intentional negative case in `Budgets.test_cases_over_the_limit_need_a_disposition`, not an undisposed production result.
- **Recommendation:** Confirm the repaired suite on macOS and both Linux CI hosts; retain the real wall/size gates and overlap rejection. RIMG-26 tracks repeated Alpine/macOS coverage.
- **Fix with:** none
- **Effort:** M

### RIMG-18 · P2 · Test source replacement identity after path substitution

- **Area:** publication tests
- **Where:** src/publication.rs Source::verify; tests/codec_boundary.rs
- **Problem:** A mutation replacing either identity mismatch with a requirement that both mismatch survived. A path can be replaced while the originally opened descriptor still identifies the original file, so the earlier equivalence rationale is unproven.
- **Recommendation:** Add an isolated replacement test that changes the named file while preserving the opened file and asserts rejection.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-26 · P2 · test_bench overlap test fails in the Linux CI image

- **Area:** Tests
- **Where:** tests/test_bench.py:219
- **Problem:** In the img-builder image built from the repository Dockerfile (docker build . then docker run --init -v $PWD:$PWD -w $PWD img-builder sh -c 'git config --global --add safe.directory "*" && python3 -m unittest -q tests.test_bench.Evidence.test_a_round_overlapping_a_build_is_discarded_with_its_disposition'), the test fails 3 of 3 runs on origin/master 137ad9e with: Regex didn't match: '^discarded: overlapped fakebuild \(pid \d+\)$' not found in 'kept'. make ci fails on it the same way, so Linux CI cannot pass. Observed 2026-11-25 on an x86_64 Linux host.
- **Recommendation:** The Nov 28 patch fixes the BusyBox applet-name and unsupported `ps -x` causes described in RIMG-13; the repaired overlap and two resource-sensitive artifact tests each pass 20/20 repetitions on the local Linux host. Confirm the overlap test passes 20 of 20 runs in the Linux CI image and on macOS; do not disable overlap detection to pass the test.
- **Fix with:** none
- **Effort:** S

### RIMG-11 · P3 · Make apply_srgb_profile independent of the ICC header clock

- **Area:** icc tests
- **Where:** src/operations/icc/tests.rs apply_srgb_profile
- **Problem:** The test compares the profile ApplySRGB writes with a second ColorProfile::new_srgb().encode() call. Each encode stamps the current time into the ICC header date-time field (bytes 24..36), so the two differ when the calls straddle a second boundary. Release run 43640729720 failed this way on x86_64-unknown-linux-musl (byte 35: 50 vs 51).
- **Recommendation:** Compare the profiles with the header date-time bytes masked, or encode with a fixed timestamp if the encoder allows it.
- **Fix with:** cargo test --locked --all-features --lib operations::icc::tests::apply_srgb_profile passes with the encoder clock forced across a second boundary.
- **Effort:** S

### RIMG-12 · P3 · Mutation-test the codec decode bodies with a decode fuzz harness

- **Area:** Tests
- **Where:** src/still/ codec modules (png, jpeg, avif, av1, avif_container); tests/crafted_input.rs
- **Problem:** The bounded mutation trials did not cover all codec decode bodies, including the remaining JPEG marker-walker mutants, and corrupt-input coverage stops at the crafted cases in tests/crafted_input.rs.
- **Recommendation:** Add a decode fuzz harness at StillImage::decode/describe with a corpus seeded from tests/fixtures, then run sharded cargo mutants over the codec bodies and disposition survivors.
- **Fix with:** test-audit
- **Effort:** L

### RIMG-17 · P3 · Test directory stream descriptor cleanup

- **Area:** publication tests
- **Where:** src/publication.rs read_directory Entries::drop; tests/codec_boundary.rs
- **Problem:** A mutation removing directory stream cleanup survived because concurrent tests prevent reliable process-wide descriptor counting; the leak is untested.
- **Recommendation:** Exercise directory reads in an isolated process and assert descriptors are released.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-19 · P3 · Mutation-test webpkit bitstream writers

- **Area:** webpkit tests
- **Where:** codecs/webpkit/src/container; codecs/webpkit/src/lossy; codecs/webpkit/src/lossless
- **Problem:** The webpkit review did not run mutation testing of the bitstream writers, leaving mutation survivors undiscovered.
- **Recommendation:** Run a bounded writer mutation trial and investigate surviving behavior changes.
- **Fix with:** test-audit
- **Effort:** L

### RIMG-24 · P3 · Resolve surviving publication mutations

- **Area:** publication tests
- **Where:** src/publication.rs create_parent, read_directory, publish_cancellable; tests/codec_boundary.rs; tests/cli.rs
- **Problem:** The mutation review left surviving create_parent errno and read_directory bound comparisons, and a publish_cancellable syscall-result mutation was accepted without a direct fault test. Their equivalence or coverage needs a reproducible disposition.
- **Recommendation:** Reproduce each survivor, prove equivalence where applicable, and add behavioral tests for any meaningful change.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-25 · P3 · Cover oversized AVIF headers before decode allocation

- **Area:** avif tests
- **Where:** tests/crafted_input.rs; src/still/avif.rs; src/still/avif_container.rs
- **Problem:** No crafted oversized AVIF header test establishes that dimension limits reject input before plane allocation. The parser ignores ispe and takes frame dimensions from the AV1 sequence header, so an ispe-only fixture cannot prove the intended boundary.
- **Recommendation:** Craft an oversized AV1 sequence header in an AVIF fixture and assert the public limit error before plane allocation; assess ispe mismatch behavior separately.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-27 · P3 · Terminal version output omits the owned maintainer footer

- **Area:** Owned-tool CLI
- **Where:** `src/cli/mod.rs`; `tests/cli.rs`; `88687e3bbc51`; https://github.com/joshuarli/usr/blob/d90ae42ca55055ff4a665b861168ac77ee87feb9/dotfiles/base/.agents/standards/design-cli.md#owned-tools
- **Problem:** The provenance-verified macOS installation returned success for `img --version` with stdout on a pseudoterminal. Its version response lacked the exact owned maintainer line. The redirected response also had no footer. Terminal version output is a support discovery path.
- **Recommendation:** Implement both `--version` and the `version` subcommand. Show the same maintainer footer once in both terminal responses. Preserve the existing redirected and structured version formats. Keep `-v` as an alias only where it already means version, and preserve verbose or other meanings elsewhere. Test both required forms on a PTY and under capture.
- **Fix with:** none
- **Effort:** S

### RIMG-28 · P3 · Report the batch input-count bound in --help and as a --json failure

- **Area:** CLI
- **Where:** src/runtime.rs:38,51; img help; docs/CLI.md
- **Problem:** img 0.14.0 (release c4c89a4) rejects a --file-list of 344398 paths with plain-text "input file count exceeds 100000" on stderr and exit 2; with --json stdout is empty, so a batch driver gets no JSON error object to parse. The bound is in docs/CLI.md but not in img help or optimize/inspect --help. The two checks also disagree: runtime.rs:38 uses jobs.len()>=MAX_FILES while :51 uses jobs.len()>MAX_FILES. Found while inspecting 344k archived Instagram JPEGs; the consumer had to split the list into 50k chunks.
- **Recommendation:** State the 100000-file bound in the help for every batch command, emit a schemaVersion:1 JSON failure object under --json for this usage error, and make both checks enforce the same boundary with a test at exactly 100000 and 100001 inputs.
- **Fix with:** none
- **Effort:** S

### RIMG-29 · P3 · Pass gain-map JPEGs through lossless optimize unchanged instead of failing

- **Area:** optimize
- **Where:** src/still.rs:250; docs/CODEC-BOUNDARY.md (same-format lossless JPEG byte copy)
- **Problem:** Same-format lossless JPEG optimize is documented as a byte copy, yet img optimize --lossless still fails JPEGs with MPF auxiliary images or HDR gain maps (input.unsupported, exit 3). In a random 300-file sample of Instagram JPEGs (2025–2026 uploads), 40 (13%) were refused this way, so a whole-archive --lossless run exits 3 even though every refused file would have been copied unchanged. img inspect reads the same files fine.
- **Recommendation:** When the selected path is the lossless same-format byte copy, report such inputs as status unchanged (with a warning naming the auxiliary image or gain map) rather than input.unsupported; keep refusing them for every re-encoding path. Add a fixture test with an MPF gain-map JPEG under --lossless.
- **Fix with:** none
- **Effort:** S

### RIMG-15 · P4 · Resolve AVIF sniffing of short ftyp boxes

- **Area:** format detection
- **Where:** src/still.rs Format::sniff
- **Problem:** A 24-byte AVIF ftyp box alone is classified unsupported because sniffing requires bytes 8 through 31.
- **Recommendation:** Document the minimum sniff length or recognize brands within the declared box size, with a boundary test.
- **Fix with:** none
- **Effort:** S

### RIMG-16 · P4 · Measure branch coverage of critical contracts

- **Area:** test tooling
- **Where:** src/still.rs; src/publication.rs; src/runtime.rs; src/exit.rs
- **Problem:** The existing LLVM coverage instrumentation reports line and region coverage but no branch coverage, leaving branch coverage unmeasured.
- **Recommendation:** Find a compatible branch coverage tool and report critical-contract branches without treating the figure as a gate.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-20 · P4 · Decide where to run the independent WebP oracle

- **Area:** webpkit tests
- **Where:** codecs/webpkit/Cargo.toml oracle; tests/webp_codec.rs
- **Problem:** Independent libwebp checks live in img rather than webpkit; the optional oracle feature and libwebp-sys dependency have no imported oracle implementation, and in-crate FFI would require an unsafe-code decision.
- **Recommendation:** Decide whether an independent test can run without expanding the unsafe grant; retain a working oracle or remove the unused feature and dependency with owner approval.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-21 · P4 · Decide whether to retire unused img API and scratch examples

- **Area:** library api
- **Where:** src/limits.rs; src/error.rs; examples/scratch-*.rs
- **Problem:** Several exported limits and error helpers have no repository consumer, and seven scratch examples have no references; external consumers and reproduction needs were not settled.
- **Recommendation:** Assess consumers and reproduction needs before deciding whether to remove the unused surface and examples.
- **Fix with:** dead-code-archaeology
- **Effort:** M

### RIMG-22 · P4 · Decide whether to reduce webpkit internal API

- **Area:** webpkit api
- **Where:** codecs/webpkit/src/lib.rs __internals; codecs/webpkit/src/lossless; codecs/webpkit/src/lossy
- **Problem:** Unused-per-build decoder, animation, metadata, mux and configuration APIs remain exposed under __internals; removing them changes the imported upstream module surface.
- **Recommendation:** Assess consumers and decide with the owner whether to retain or remove the unused internal API.
- **Fix with:** dead-code-archaeology
- **Effort:** M

### RIMG-23 · P4 · Exercise codec encode error paths

- **Area:** codec tests
- **Where:** src/still/png.rs; src/still/avif.rs
- **Problem:** The coverage review left codec failure arms in the PNG and AVIF encode paths unexercised by its selected fixtures.
- **Recommendation:** Identify reachable encoder failure cases and test their observable errors with appropriate controlled inputs.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-30 · P4 · Offer lossless JPEG entropy optimization that preserves auxiliary images

- **Area:** optimize · JPEG
- **Where:** src/still.rs JPEG lossless path; docs/OPTIMIZATION.md
- **Problem:** img optimize on already-compressed Instagram JPEGs saves 0%: --lossless is a byte copy and the default score-95 search returns every file unchanged (260/260 and 70/70 in samples). jpegtran -copy all -optimize -progressive on the same 290-file sample saved 3.48% (60.4 MB to 58.3 MB) with identical coefficients, about 2.6 GB on a 75 GB archive. jpegtran drops trailing MPF gain-map images, so it is not a safe substitute for HDR JPEGs.
- **Recommendation:** Add a coefficient-preserving JPEG path (Huffman table optimization and progressive rescan) for --lossless that keeps metadata and MPF auxiliary images byte-identical, verified by decoded-sample equality and by comparing the auxiliary payloads before and after.
- **Fix with:** none
- **Effort:** M

