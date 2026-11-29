set -eu
root=$1
base="$root/.work/tmp/webp-parity"
out="$base/reused-lossless-matches"
export TMPDIR="$root/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache CARGO_TARGET_DIR="$out/target"
cd "$root"
cargo build --offline --locked --profile dist --manifest-path "$out/direct/Cargo.toml"
source="$base/l1-neighborhood-current/inputs/photopea-ui.source.pam"
dwebp="$root/.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_OPTIONAL_CACHE_SYMBOL=1 WEBP_GROUPED_PREFIX_PRICE=1 WEBP_GROUPED_LITERAL_WEIGHT=74
export WEBP_PARSE_ENTROPY_MAP=1 WEBP_REPRICE_HEADERS=1 WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7 WEBP_EXACT_GROUP_REMAP=1 WEBP_EXACT_GROUP_MERGE=256 WEBP_GROUPED_REPARSE=3 WEBP_COPY_INTERVALS=both WEBP_GROUP_NEIGHBOR=8
for mode in original cached; do
    (
        if test "$mode" = cached; then export WEBP_REUSE_MATCHES=1 WEBP_MATCH_CACHE_TRACE=1; fi
        "$out/target/dist/webp-pam-direct" "$source" 1 "$out/$mode.webp"
    )
    "$dwebp" "$out/$mode.webp" -quiet -pam -o "$out/$mode.pam"
    cmp "$source" "$out/$mode.pam"
    wc -c "$out/$mode.webp"
done
cmp "$out/original.webp" "$out/cached.webp"
cmp "$base/entropy-map-labels/reverse.webp" "$out/cached.webp"
