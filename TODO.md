Prefix: RIMG
Next: 39

Priorities are assumed from impact and likelihood.

### RIMG-26 · P2 · Confirm benchmark overlap-test stability on Alpine and macOS

- **Area:** Tests
- **Where:** tests/test_bench.py:307; .github/workflows/ci.yml
- **Problem:** The overlap test used to keep a contaminated round in the Alpine image. Commit `72e9b93` replaced the renamed BusyBox applet with a portable fake build process and switched to a portable process query. The repaired test passed 20/20 on the local Linux host, and CI run [49016086989](https://github.com/joshuarli/img/actions/runs/49016086989) passed the full suite on macOS ARM64 and both Linux musl architectures. Equivalent repeated-run evidence on Alpine and macOS is still missing.
- **Recommendation:** Run `python3 -m unittest -q tests.test_bench.Evidence.test_a_round_overlapping_a_build_is_discarded_with_its_disposition` 20 times in the Linux CI image and on macOS. Retain the assertion that the overlapping round is discarded.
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
- **Problem:** XMP over 64 KB is split into a main packet and extension segments. Decoding keeps only the main packet, so a re-encoded JPEG, or a conversion, loses the extension with only a warning, although metadata is kept by default. The check after encoding compares against the decoded packet and cannot see the loss. A file that holds only extension segments is described as having XMP, and its decoded image has none.
- **Recommendation:** Open product choice for the owner: join the extension and write it back, refuse to re-encode such a file while metadata is kept, or accept the loss and document it.
- **Acceptance:** The choice is made, and a test pins it for a JPEG with an extension segment.
- **Fix with:** none
- **Effort:** M

### RIMG-34 · P3 · Keep a photo's access control list when it is replaced in place on macOS

- **Area:** publication
- **Where:** src/publication.rs, `copy_access_list`
- **Problem:** On Linux an in-place replacement copies the source's list, or removes the one the folder gave the new file. On macOS neither happens: rules that kept someone out are lost, and inherited ones are added. Mode bits, owner and group are kept. Found by reading; not run on macOS.
- **Recommendation:** Copy the list with fcopyfile or the acl functions, clear an inherited one if the source has none, and test both on a Mac.
- **Acceptance:** The Linux test of the list has a macOS counterpart.
- **Fix with:** none
- **Effort:** S

### RIMG-35 · P4 · Decide what else a photo keeps when it is replaced in place

- **Area:** publication; JPEG metadata
- **Where:** src/publication.rs; src/still/jpeg.rs
- **Problem:** Extended attributes such as desktop tags and comments, the creation time, and other hard links to the file are lost without a word. A JPEG's comments, IPTC captions and vendor segments are lost with a warning, and its JFIF resolution without one. The modification time is new unless `--preserve-timestamps` is given, and a read-only file is replaced like any other.
- **Recommendation:** Open product choices for the owner. Copying comments and the IPTC segment as they are, and user attributes on both systems, would keep what people typed in themselves.
- **Fix with:** none
- **Effort:** M

### RIMG-36 · P3 · Read AVIF pictures the way their container turns them

- **Area:** AVIF decoding; orientation
- **Where:** src/still/avif.rs, `decode`; src/still.rs, `describe`
- **Problem:** An AVIF that its container rotates or mirrors is refused. Common encoders write every portrait photo that way, so such files can be inspected but not converted. The reverse is also open: when only EXIF states an orientation, img applies it, while browsers and libavif ignore it. A file whose samples were turned already and that kept the old tag is then turned twice in other formats. AVIF files that img itself wrote before it stored them upright are the opposite case: there the tag is right, and only img shows them upright.
- **Recommendation:** Turn the samples by `irot` and `imir` when decoding, as the format defines, and set the EXIF tag to one. Then choose for files with nothing but the tag: ignore it, as other readers do, or keep applying it for the sake of img's earlier output.
- **Acceptance:** Files in all eight orientations decode to the picture that libavif shows, and a test pins the choice for a tag without a container transform.
- **Fix with:** none
- **Effort:** M

### RIMG-37 · P4 · Bound lossless WebP encoding at a side of 16,384 pixels

- **Area:** WebP encoding
- **Where:** src/still/webp.rs, `encode_lossless_edge`
- **Problem:** libwebp stops at 16,383 pixels, so an image that is exactly 16,384 wide or high is encoded by webpkit. That took 19 s for a 16,384x256 gradient at fast effort and more than 85 s at balanced, where libwebp needs 1.8 s and 3.6 s for four times the pixels. The encoder does not look at the cancellation flag, so an interrupt waits for it.
- **Recommendation:** Refuse that side for WebP, or lower the effort there and pass a cancellation check into webpkit.
- **Acceptance:** An interrupt ends a 16,384x1024 encode within a second, and the time per pixel is within ten times that of 16,383.
- **Fix with:** none
- **Effort:** S

### RIMG-38 · P4 · Decide on valid or tolerated files that are still refused

- **Area:** decoding; cross-format conversion
- **Where:** src/still/avif_container.rs, `parse_top_level_box`; src/still/webp.rs; src/optimizer.rs, `required_png_color`
- **Problem:** Each of these is refused on purpose, and other readers show it: an AVIF with a box that img does not know next to `meta`, such as the `uuid` box of content credentials, which the format tells readers to skip; a WebP whose header flags a chunk that is not there; a PNG with gAMA 1/2.2 and no sRGB chunk, on its way to another format; a gray image with a gray ICC profile, on its way to WebP.
- **Recommendation:** Open product choices for the owner. Skipping unknown AVIF boxes with a warning, and converting gray profiles to sRGB for lossy WebP, would help most.
- **Acceptance:** Each case is read or stays refused by choice, with a test.
- **Fix with:** none
- **Effort:** M
