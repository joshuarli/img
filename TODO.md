Prefix: RIMG
Next: 34

Priorities are assumed from impact and likelihood.

### RIMG-26 · P2 · Confirm benchmark overlap-test stability on Alpine and macOS

- **Area:** Tests
- **Where:** tests/test_bench.py:307; .github/workflows/ci.yml
- **Problem:** The overlap test used to keep a contaminated round in the Alpine image. Commit `72e9b93` replaced the renamed BusyBox applet with a portable fake build process and switched to a portable process query. The repaired test passed 20/20 on the local Linux host, and CI run [49016086989](https://github.com/joshuarli/img/actions/runs/49016086989) passed the full suite on macOS ARM64 and both Linux musl architectures. Equivalent repeated-run evidence on Alpine and macOS is still missing.
- **Recommendation:** Run `python3 -m unittest -q tests.test_bench.Evidence.test_a_round_overlapping_a_build_is_discarded_with_its_disposition` 20 times in the Linux CI image and on macOS. Retain the assertion that the overlapping round is discarded.
- **Fix with:** none
- **Effort:** S

### RIMG-33 · P3 · Two ownership tests fail now and then on a busy machine

- **Area:** Tests
- **Where:** tests/cli.rs, `in_place_conflicts_with_an_existing_directory_writer` and `replacement_owner_keeps_the_lock_across_commit_until_drop`
- **Problem:** Both drop their lock and expect the next command to succeed. A child that another test starts at that moment holds a copy of the descriptor until it runs its program, and with it the lock, so the command reports a conflict. With four copies of the test binary at 16 threads each, 9 failures came in 70 runs. With an explicit unlock before the drop the first test did not fail in 80 runs, and the second, unchanged, failed 3 times. img itself starts no programs.
- **Recommendation:** Unlock explicitly in the first test. In the second, or in `ReplacementSource` when it is dropped, do the same.
- **Acceptance:** Neither fails in 100 runs under that load.
- **Fix with:** none
- **Effort:** S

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
- **Problem:** Webpkit's conformance test checks frozen `dwebp` pixel outputs, and img uses webpkit's decoder as the reference for its own WebP output. Webpkit's optional `oracle` feature enables test hooks and the `libwebp-sys` dependency. The imported crate has no live differential test that calls that dependency.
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

### RIMG-32 · P4 · Decide what happens to extended XMP when a JPEG is re-encoded

- **Area:** JPEG metadata
- **Where:** src/still/jpeg.rs structure() and decode(); docs/OPTIMIZATION.md:25
- **Problem:** XMP over 64 KB is split into a main packet and extension segments. Decoding keeps only the main packet, so a re-encoded JPEG, or a conversion, loses the extension without a word, although metadata is kept by default. The check after encoding compares against the decoded packet and cannot see the loss. A file that holds only extension segments is described as having XMP, and its decoded image has none.
- **Recommendation:** Open product choice for the owner: join the extension and write it back, refuse to re-encode such a file while metadata is kept, or accept the loss and document it.
- **Acceptance:** The choice is made, and a test pins it for a JPEG with an extension segment.
- **Fix with:** none
- **Effort:** M

