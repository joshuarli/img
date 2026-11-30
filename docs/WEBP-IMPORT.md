# WebP source import and license boundary

## Snapshot

- Origin: https://github.com/P4suta/webpkit
- Pinned upstream commit: `cc1311ebf5a7b287b22f8ae2efb22aae90da49ef` (2026-11-08).
- Original path: `crates/webpkit/`.
- Import path: `codecs/webpkit/`.
- Original license: **MIT OR Apache-2.0**, with complete original texts retained in `codecs/webpkit/LICENSE-MIT` and `codecs/webpkit/LICENSE-APACHE`.
- Source tree: the original `src/` files, `README.md`, `CHANGELOG.md`, and `examples/roundtrip.rs` are imported without changes. The local `Cargo.toml` is a **new, simplified standalone manifest** replacing the upstream workspace-inherited manifest so the codec can be isolated from `img`'s production dependency graph.
- The upstream remains the author of the imported source; modifications here must retain copyright/license notices and be attributed. A source import is **not** a GitHub network fork and does not retain Git ancestry. Do not claim it does.
- The initial import excluded upstream binary fixtures and tooling crates. Stage 0.2 restored exactly these, dev-only, SHA-matched to the pinned commit: `codecs/webpkit/tests/fixtures/` (8 blobs), the runtime-enumerated lossless decode corpus at `codecs/webpkit-lossless-conformance/fixtures/decode/` (54 blobs), and the dependency-free `webpkit-samples` crate at `codecs/webpkit-samples/` (1 blob plus a locally reconstructed standalone manifest). `cargo test` in `codecs/webpkit` passes (923 lib tests; doctests pass). Upstream release automation, CI and tooling crates were not imported; the product codec remains self-contained with zero runtime dependencies.

## Permissive boundary and oracles

The native CLI WebP encoder baseline is being established as vendored libwebp, built statically from pinned upstream source with its BSD-style `COPYING` notice and separate `PATENTS` grant retained. This direction supersedes the earlier pure-Rust production-encoder requirement. Webpkit remains the pure-Rust browser codec, the compatibility path for dimensions outside libwebp's encoder limit, and an experimental encoder lane. A custom production route must earn its place through repeatable held-out measurements and a simple selection rule. See [roadmap.md#campaign-native-webp-competitiveness](roadmap.md#campaign-native-webp-competitiveness).

Use cwebp/dwebp and libwebp releases as behavioral and measurement references at the pinned version. The current zenwebp release has AGPL/commercial terms: do not copy, adapt, translate or paraphrase its AGPL source, tables, tests or private implementation into this permissive codec. Run its published binaries/API only in a separate disposable oracle harness where legal, with version and license recorded. Test inputs/outputs and observable behavior can be compared; keep the record of implementation provenance independent of the AGPL source.

A C-to-Rust translation of libwebp would be a derivative port, not a clean-room rewrite. Port specific verified permissive routines only where evidence justifies them, with upstream notices and patent terms retained.

This import **did not replace** `zenwebp` in `img` when it landed; the subsequent permissive-codec branch wired the snapshot in as a path dependency of the production WebP encoder, and that branch is what master currently carries until the libwebp baseline lands. Do not claim encoder parity from lossless-heavy scored optimize wins. Consult [roadmap.md#campaign-native-webp-competitiveness](roadmap.md#campaign-native-webp-competitiveness) for adoption and improvement gates.
