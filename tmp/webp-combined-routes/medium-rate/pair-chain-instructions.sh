set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-flat-run-parse"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
export TMPDIR="$root/.work/tmp"
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
mkdir -p "$run/pair-chain/instructions"
dest="$run/pair-chain/instructions"
report="$dest/counts.tsv"
printf 'round\tmode\tinstructions\n' > "$report"
for round in 0 1 2 3 4 5; do
  if [ "$((round%2))" -eq 0 ]; then order="quad pair12 pair32 pair64"; else order="pair64 pair32 pair12 quad"; fi
  for mode in $order; do
    case "$mode" in
      quad) parser=optimal-quad; hop=8; stride=32; baseline="$run/rate/8-32.webp" ;;
      pair12) parser=optimal; hop=12; stride=4; baseline="$run/pair-chain/12-4.webp" ;;
      pair32) parser=optimal; hop=32; stride=16; baseline="$run/pair-chain/32-16.webp" ;;
      pair64) parser=optimal; hop=64; stride=32; baseline="$run/pair-chain/64-32.webp" ;;
    esac
    artifact="$dest/$mode.webp"
    stats="$dest/$mode.perf"
    WEBP_PHOTO_PARSE="$parser" WEBP_PHOTO_CHAIN_CAP="$hop" WEBP_TRIAL_FLAT_RUN_STRIDE="$stride" \
      taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" -- \
      "$run/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
    cmp "$artifact" "$baseline"
    count=$(awk -F, '$3=="instructions:u" && $1 ~ /^[0-9]+$/ {print $1}' "$stats")
    test -n "$count"
    printf '%s\t%s\t%s\n' "$round" "$mode" "$count" >> "$report"
  done
done
cat "$report"
