set -eu
root=$1
base="$root/.work/tmp/webp-parity"
out="$base/compact-score-default"
export TMPDIR="$root/.work/tmp" CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache
export CARGO_TARGET_DIR="$base/chelsea-context-rate/product-target"
export HOST_CC=/usr/bin/clang HOST_CXX=/usr/bin/clang++ CC=/usr/bin/clang CXX=/usr/bin/clang++
export PATH="$root/.work/tmp/kitware-cmake/CMake.app/Contents/bin:$PATH" IMG_MEMORY_BUDGET=4294967296
for variant in control default; do
    cd "$root/.work/wt/webp-compact-score-$variant"
    cargo build --offline --locked --profile dist --features build-binary --bin img
    cp "$CARGO_TARGET_DIR/dist/img" "$out/$variant-img"
done
cargo test --offline --locked --profile dist --features build-binary --test score_planar
inputs="$base/compact-batch-reference/inputs"
for variant in control default; do
    mkdir -p "$out/$variant"
    "$out/$variant-img" optimize "$inputs/mm-logo-alpha-vp8l.webp" "$inputs/photo-01-vp8l.webp"         "$inputs/synthetic-04-vp8l.webp" --score 95 --effort fast --quiet --json -j 2 --out-dir "$out/$variant" >"$out/$variant.json"
    jaq -e '(.results | length) == 3 and (.failures | length) == 0 and all(.results[]; .score >= 95)' "$out/$variant.json" >/dev/null
done
for path in "$out/control/"*.webp; do
    cmp "$path" "$out/default/${path##*/}"
done
cat "$out/control.json" "$out/default.json" |
    jaq -es 'map(.results | map({input,score,outputBytes}) | sort_by(.input)) as $runs | $runs[0] == $runs[1]'
