Prefix: RIMG
Next: 31

Priorities are assumed from impact and likelihood.

### RIMG-26 · P2 · Confirm benchmark overlap-test stability on Alpine and macOS

- **Area:** Tests
- **Where:** tests/test_bench.py:307; .github/workflows/ci.yml
- **Problem:** The overlap test used to keep a contaminated round in the Alpine image. Commit `72e9b93` replaced the renamed BusyBox applet with a portable fake build process and switched to a portable process query. The repaired test passed 20/20 on the local Linux host, and CI run [49016086989](https://github.com/joshuarli/img/actions/runs/49016086989) passed the full suite on macOS ARM64 and both Linux musl architectures. Equivalent repeated-run evidence on Alpine and macOS is still missing.
- **Recommendation:** Run `python3 -m unittest -q tests.test_bench.Evidence.test_a_round_overlapping_a_build_is_discarded_with_its_disposition` 20 times in the Linux CI image and on macOS. Retain the assertion that the overlapping round is discarded.
- **Fix with:** none
- **Effort:** S

### RIMG-12 · P3 · Mutation-test the codec decode bodies with a decode fuzz harness

- **Area:** Tests
- **Where:** src/still.rs; src/still/ codec modules; tests/crafted_input.rs; tests/jpeg_codec.rs
- **Problem:** The bounded mutation trials left codec decode bodies unqualified, including the remaining JPEG marker-walker mutants. Crafted regressions cover PNG, WebP, AVIF and JPEG error paths. The bounded public-entry fuzz harness tracked in the roadmap is still missing.
- **Recommendation:** Add a bounded fuzz harness for `StillImage::decode` and `img::still::describe`, seeded from tests/fixtures. Run sharded cargo-mutants trials over the codec decode bodies and record the disposition of survivors.
- **Fix with:** test-audit
- **Effort:** L

### RIMG-19 · P3 · Mutation-test webpkit bitstream writers

- **Area:** webpkit tests
- **Where:** codecs/webpkit/src/container; codecs/webpkit/src/lossy; codecs/webpkit/src/lossless
- **Problem:** The webpkit review did not run mutation testing of the bitstream writers, leaving mutation survivors undiscovered.
- **Recommendation:** Run a bounded writer mutation trial and investigate surviving behavior changes.
- **Fix with:** test-audit
- **Effort:** L

### RIMG-16 · P4 · Measure branch coverage of critical contracts

- **Area:** test tooling
- **Where:** src/still.rs; src/publication.rs; src/runtime.rs; src/exit.rs
- **Problem:** The LLVM coverage audit in PR #14 reported line and region coverage. The critical-contract branches still lack a recorded coverage result.
- **Recommendation:** Check whether the pinned toolchain can produce branch coverage and use compatible tooling to report it for the critical contracts. Keep the result informational.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-20 · P4 · Decide where to run the independent WebP oracle

- **Area:** webpkit tests
- **Where:** codecs/webpkit/Cargo.toml:23; codecs/webpkit/tests/conformance.rs; codecs/webpkit/src/lossy.rs:339; tests/webp_codec.rs
- **Problem:** Webpkit's conformance test checks frozen `dwebp` pixel outputs, and img has live libwebp checks. Webpkit's optional `oracle` feature enables test hooks and the `libwebp-sys` dependency. The imported crate has no live differential test that calls that dependency.
- **Recommendation:** Decide whether to add live differential tests within the existing unsafe-code boundary or retire the unused dependency and any hooks with no remaining consumers. Preserve the frozen conformance checks.
- **Fix with:** test-audit
- **Effort:** M

### RIMG-21 · P4 · Decide whether to retire unused img API and scratch examples

- **Area:** library api
- **Where:** src/limits.rs; src/error.rs; examples/scratch-*.rs
- **Problem:** Some exported limits and error helpers have only test callers, including `LimitSet::suggested_side` and `input_config_error`. There are 15 tracked `scratch-*.rs` examples. Their reproduction value and the library API's external consumers have yet to be established.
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

### RIMG-30 · P4 · Offer lossless JPEG entropy optimization that preserves auxiliary images

- **Area:** optimize · JPEG
- **Where:** src/optimizer.rs:333 and :366; docs/OPTIMIZATION.md:22
- **Problem:** Same-format lossless JPEG optimization copies the original bytes, including MPF auxiliary images and HDR gain maps since `c41ba35`. In the archive trials, the default score-95 search returned every file unchanged (260/260 and 70/70 in separate samples). A 290-file `jpegtran -copy all -optimize -progressive` trial saved 3.48% (60.4 MB to 58.3 MB) with identical coefficients. That command drops trailing MPF gain-map images.
- **Recommendation:** Add a coefficient-preserving JPEG path (Huffman table optimization and progressive rescan) for --lossless that keeps metadata and MPF auxiliary images byte-identical, verified by decoded-sample equality and by comparing the auxiliary payloads before and after.
- **Fix with:** none
- **Effort:** M

