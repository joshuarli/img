set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-flat-run-parse"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
reference="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
export RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=4 RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cd "$run/codecs/webpkit"
CARGO_TARGET_DIR="$root/.work/tmp/webp-suffix-offsets/test-target" taskset -c 0-3 cargo check --offline --locked --no-default-features --features alloc
mkdir -p "$run/instructions"
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
report="$run/instructions/counts.tsv"
printf 'round\tmode\tinstructions\n' > "$report"
for round in 0 1 2 3 4 5; do
  if [ "$((round%2))" -eq 0 ]; then order="control flat cwebp"; else order="cwebp flat control"; fi
  for mode in $order; do
    artifact="$run/instructions/$mode.webp"
    stats="$run/instructions/$mode.perf"
    case "$mode" in
      control) WEBP_PHOTO_CHAIN_CAP=8 WEBP_TRIAL_FLAT_RUN_STRIDE=1 taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" -- "$run/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
        cmp "$artifact" "$run/rate/8-1.webp" ;;
      flat) WEBP_PHOTO_CHAIN_CAP=8 WEBP_TRIAL_FLAT_RUN_STRIDE=32 taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" -- "$run/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
        cmp "$artifact" "$run/rate/8-32.webp" ;;
      cwebp) taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" -- "$reference/cwebp" -quiet -z 6 -exact "$source" -o "$artifact" ;;
    esac
    count=$(awk -F, '$3=="instructions:u" && $1 ~ /^[0-9]+$/ {print $1}' "$stats")
    test -n "$count"
    printf '%s\t%s\t%s\n' "$round" "$mode" "$count" >> "$report"
  done
done
"$reference/dwebp" -quiet "$run/instructions/cwebp.webp" -pam -o "$run/instructions/ref-decoded.pam"
cmp "$source" "$run/instructions/ref-decoded.pam"
cat "$report"
