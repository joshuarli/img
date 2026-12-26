# Test measurements

Run a focused Rust test target for an edit. `make test` runs the all-features suite and benchmark harness tests; reference checks are opt-in.

The JPEG marker walker searches for the next `0xFF` after a stuffed zero or restart marker. Leaving that non-`0xFF` marker byte unskipped reaches the same next marker.

WebP output has an independent libwebp decode check in `tests/webp_codec.rs`. The webpkit conformance test compares decoded RGBA bytes against the recorded libwebp reference.

## Decoder mutation trials, December 2026

A script changed one expression at a time in the decode bodies of `src/still/` and ran the codec's test file, `tests/crafted_input.rs` and 10,000 fuzz cases for the format. It flips comparisons, booleans and arithmetic, forces conditions, drops match arms and, in the JPEG marker walker, shifts constants. Of 1,150 changes 88 did not compile, 784 were noticed, three of them as a hang, and 278 were not. The tests added since notice 186 of those. The other 92 stay for these reasons:

- **The same check comes twice.** A later or earlier one refuses the same file: the decoder's own report of depth, size, stillness and color after the container has been checked, the second reading of a PNG text chunk, cancellation before a decoder that polls for it, and most AVIF boxes that end early.
- **Nothing reads the value.** Examples are the depth flags in av1C when the stream states its own, a skipped timing field, and the output color of the JPEG header parser, whose pixels come from another decoder.
- **No input differs.** Examples are a loop bound that the next line repeats, an exclusive or that builds a number from separate bits, and code for another architecture.
- **One more or less at a limit on box and item counts.** The limits themselves are tested.
- **Order that no writer uses.** Reserved JPEG markers after a scan, and WebP alpha that comes after the pixels without being declared, are not told apart from what stands beside them.
