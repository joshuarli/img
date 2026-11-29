set -eu
. "$PWD/.work/tmp/webp-combined-routes/env.sh"
project="$PWD"
export BATCH_VERIFIER="$project/.work/bench/loops/target-img/release/verify"
export WEBP_BATCH_THREADS=single
report="$run/macos-compact"
mkdir -p "$report/single"
if [ ! -x "$report/img" ]; then
  (
    export PATH="$project/.work/tmp/kitware-cmake/CMake.app/Contents/bin:$HOME/.local/bin:$PATH"
    export CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache
    export CARGO_TARGET_DIR="$project/.work/tmp/webp-parity/photopea-overlap-workflow/target"
    export CC=/usr/bin/clang HOST_CC=/usr/bin/clang CXX=/usr/bin/clang++ HOST_CXX=/usr/bin/clang++
    cd "$project/.work/wt/webp-combined-compact"
    cargo build --offline --locked --profile dist --features build-binary --bin img
    cp "$CARGO_TARGET_DIR/dist/img" "$report/img"
  ) > "$report/build.log" 2>&1
fi
export PATH="$HOME/.local/bin:$PATH"
pre=0
perf-gate-ready > "$report/single/pre.log" 2>&1 || pre=$?
result=0
python3 -u benchmarks/codecs/batch.py "$report/single/capture.json" 5 "$inputs" webp95 \
  "img=$report/img" "cwebp-search-optimize=$parity/batch-reference-macos/reference" -- 2 || result=$?
post=0
perf-gate-ready -1 > "$report/single/post.log" 2>&1 || post=$?
printf 'pre=%s post=%s benchmark=%s\n' "$pre" "$post" "$result"
exit "$result"
