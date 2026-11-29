set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-uniform-quad-hash"
control="$root/.work/tmp/webp-shared-suffix-costs"
expected="$root/.work/tmp/webp-flat-run-parse"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
dwebp="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin/dwebp"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
export RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=4 RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cd "$run/direct"
taskset -c 0-3 cargo build --offline --locked --profile dist
cd "$run/codecs/webpkit"
export CARGO_TARGET_DIR="$root/.work/tmp/webp-suffix-offsets/test-target"
taskset -c 0-3 cargo test --offline --locked --release --features rayon --lib lossless::vp8l::backref::tests
taskset -c 0-3 cargo check --offline --locked --no-default-features --features alloc
unset CARGO_TARGET_DIR
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
export WEBP_TRIAL_FLAT_RUN_STRIDE=32 WEBP_PHOTO_CHAIN_CAP=8
mkdir -p "$run/instructions"
report="$run/instructions/counts.tsv"
printf 'round\tmode\tinstructions\n' > "$report"
for round in 0 1 2 3 4 5; do
  if [ "$((round%2))" -eq 0 ]; then order="control uniform"; else order="uniform control"; fi
  for mode in $order; do
    artifact="$run/instructions/$mode.webp"
    statfile="$run/instructions/$mode.perf"
    if [ "$mode" = uniform ]; then bin="$run"; else bin="$control"; fi
    taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$statfile" -- \
      "$bin/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
    cmp "$artifact" "$expected/rate/8-32.webp"
    count=$(awk -F, '$3=="instructions:u" && $1 ~ /^[0-9]+$/ {print $1}' "$statfile")
    test -n "$count"
    printf '%s\t%s\t%s\n' "$round" "$mode" "$count" >> "$report"
  done
done
"$dwebp" -quiet "$run/instructions/uniform.webp" -pam -o "$run/instructions/decoded.pam"
cmp "$source" "$run/instructions/decoded.pam"
cat "$report"
