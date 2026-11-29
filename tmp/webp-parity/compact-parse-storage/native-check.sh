set -eu
root="$HOME/repos/joshuarli/img"
work="$root/.work/tmp/webp-photopea-compact-storage"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache CARGO_TARGET_DIR="$work/target"
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cd "$work"
cargo build --offline --locked --profile dist --manifest-path direct/Cargo.toml
. "$work/trial-env.sh"
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1
source="$root/.work/tmp/webp-sampled-family/rate/photopea-ui.source.pam"
lib="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin"
test "$($lib/cwebp -version | head -n 1)" = 1.6.0
for mode in default single; do
  (
    if test "$mode" = single; then export RAYON_NUM_THREADS=1; else unset RAYON_NUM_THREADS; fi
    taskset -c 0-3 "$CARGO_TARGET_DIR/dist/webp-pam-direct" "$source" 1 "$work/$mode.webp"
    if test "$mode" = default; then set -- -mt; else set --; fi
    taskset -c 0-3 "$lib/cwebp" -quiet -z 9 -exact "$@" "$source" -o "$work/ref-$mode.webp"
    for artifact in "$work/$mode.webp" "$work/ref-$mode.webp"; do
       "$lib/dwebp" "$artifact" -quiet -pam -o "$work/decoded.pam"
       cmp "$source" "$work/decoded.pam"
       sha256sum "$artifact"
       wc -c "$artifact"
    done
  )
done
