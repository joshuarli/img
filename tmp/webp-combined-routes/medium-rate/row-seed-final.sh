set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-row-seed"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
export TMPDIR="$root/.work/tmp"
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=kache RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cd "$run/direct"
taskset -c 0-3 cargo build --offline --locked --profile dist
mkdir -p "$run/instructions-final"
out="$run/instructions-final"
report="$out/counts.tsv"
printf 'round\tmode\tinstructions\n' > "$report"
for round in 0 1 2 3 4 5; do
  if [ "$((round%2))" -eq 0 ]; then order="control wide"; else order="wide control"; fi
  for mode in $order; do
    seed="$mode"
    case "$mode" in
      control) seed=""; hop=8; stride=32; expected="$run/rate/control.webp" ;;
      wide) seed=extended; hop=16; stride=32; expected="$run/rate/$seed-$hop-$stride.webp" ;;
    esac
    artifact="$out/$mode.webp"
    stats="$out/$mode.perf"
    WEBP_TRIAL_ROW_SEED="$seed" WEBP_PHOTO_CHAIN_CAP="$hop" WEBP_TRIAL_FLAT_RUN_STRIDE="$stride" \
      taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" -- \
      "$run/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
    cmp "$artifact" "$expected"
    count=$(awk -F, '$3=="instructions:u" && $1 ~ /^[0-9]+$/ {print $1}' "$stats")
    test -n "$count"
    printf '%s\t%s\t%s\n' "$round" "$mode" "$count" >> "$report"
  done
done
cat "$report"
