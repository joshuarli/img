#!/bin/sh
set -eu
root="$PWD"
w3="$root/.work/tmp/webp-w3"
w4="$root/.work/tmp/webp-w4"
ref="$root/.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
export TMPDIR="$root/.work/tmp" CARGO_BUILD_JOBS=4
export CC=/usr/bin/clang CXX=/usr/bin/clang++ HOST_CC=/usr/bin/clang HOST_CXX=/usr/bin/clang++
export PATH="$root/.work/tmp/kitware-cmake/CMake.app/Contents/bin:$ref:$HOME/.local/bin:$PATH"
export IMG_BENCH_BIN="$root/target/dist/img" IMG_BENCH_TOOLS=img,cwebp
export IMG_BENCH_PEAK_CHILD_RSS=1
verify="$root/.work/bench/loops/target-img/release/verify"
set --
while read -r digest image; do set -- "$@" "$root/$image"; done < "$w3/fixtures.sha"
until [ -f "$w3/single-l9/timed.json" ]; do
  if rg -q '^error:|^Traceback \(' "$w3/build-and-capture.log"; then exit 1; fi
  sleep 20
done
while [ ! -s "$w4/selection" ]; do sleep 10; done
{
  IFS= read -r cli_bin
  IFS= read -r codec_bin
  IFS= read -r selected_label
} < "$w4/selection"
test -x "$cli_bin"
test -x "$codec_bin"
export IMG_BENCH_BIN="$cli_bin"
jaq --arg selected "$selected_label" '
  .tools={current:.tools[$selected],cwebp:.tools.cwebp} |
  .cells |= map(.outputs |= map(select(.tool==$selected or .tool=="cwebp") |
    if .tool==$selected then .tool="current" else . end))
' "$w3/size-matrix/capture.json" > "$w4/lossless-single-proof.json"
for level in 1 6 9; do
  timings="$w4/lossless-default-l$level"
  if ! python3 -u "$w3/replay.py" "$root" "$w4/lossless-single-proof.json" "$timings" \
    current cwebp --level "$level" --threads default; then
    if [ ! -s "$w4/lossless-default/capture.json" ]; then
      python3 -u "$w3/capture.py" "$root" "$w3/fixtures.sha" "$w4/lossless-default" \
        "$w3/raw-png/target/release/raw-png" "$ref/cwebp" "$ref/dwebp" \
        "current=$codec_bin" --threads default --jobs 2
    fi
    mv "$timings" "$timings-rejected"
    python3 -u "$w3/replay.py" "$root" "$w4/lossless-default/capture.json" "$timings" \
      current cwebp --level "$level" --threads default
  fi
done
site="$root/.work/wt/webp-w4-workflow"
workflow_target="$root/.work/tmp/webp-w1/target"
if [ ! -s "$w4/native-scored-qualified" ] || [ "$(cat "$w4/native-scored-qualified")" != "$selected_label" ]; then
  cp "$root/examples/benchmark.rs" "$site/examples/benchmark.rs"
  cargo build --offline --locked --profile dist --all-features --manifest-path "$site/Cargo.toml" \
    --example benchmark --target-dir "$workflow_target"
  exe="$workflow_target/dist/examples/benchmark"
  python3 -u "$w4/scored-replay.py" "$root" "$site" "$exe" "$ref"
fi
if [ ! -s "$w4/native-lossy-qualified" ]; then
for threads in single default; do
  sweep="$w4/lossy-preflight-$threads/sweep.json"
  if [ ! -s "$sweep" ]; then
    python3 -u "$w4/sweep.py" "$root" "$w4/lossy-$threads" "$IMG_BENCH_BIN" "$ref/cwebp" "$verify" "$@" --threads "$threads"
    sweep="$w4/lossy-$threads/sweep.json"
  fi
  python3 -u "$w4/replay.py" "$root" "$sweep" "$w4/lossy-$threads-timed"
done
fi
if [ -s "$w4/macos-scored-captures.json" ]; then
  jaq -e 'length == 14' "$w4/macos-scored-captures.json" >/dev/null
  (cd "$site" && CARGO_TARGET_DIR="$root/target" make benchmark-verify) > "$w4/benchmark-verify.log" 2>&1
  touch "$w4/benchmark-verification-passed"
fi
