set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-uniform-quad-hash"
baseline="$root/.work/tmp/webp-shared-suffix-costs/direct/target/dist/webp-pam-direct"
trial="$run/direct/target/dist/webp-pam-direct"
pam="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
dwebp="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin/dwebp"
export PATH="$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
. "$root/.work/tmp/webp-photopea-hop-screen/trial-env.sh"
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1
for mode in default single; do
  if [ "$mode" = single ]; then export RAYON_NUM_THREADS=1; else unset RAYON_NUM_THREADS; fi
  taskset -c 0-3 "$baseline" "$pam" 1 "$run/grouped-$mode-base.webp"
  taskset -c 0-3 "$trial" "$pam" 1 "$run/grouped-$mode-shared.webp"
  cmp "$run/grouped-$mode-base.webp" "$run/grouped-$mode-shared.webp"
  "$dwebp" -quiet "$run/grouped-$mode-shared.webp" -pam -o "$run/grouped-decoded.pam"
  cmp "$pam" "$run/grouped-decoded.pam"
  wc -c "$run/grouped-$mode-shared.webp"
done
unset WEBP_COPY_INTERVALS WEBP_GROUPED_REPARSE WEBP_PHOTO_COMPOSITION
taskset -c 0-3 "$baseline" "$pam" 1 "$run/ordinary-base.webp"
taskset -c 0-3 "$trial" "$pam" 1 "$run/ordinary-shared.webp"
cmp "$run/ordinary-base.webp" "$run/ordinary-shared.webp"
"$dwebp" -quiet "$run/ordinary-shared.webp" -pam -o "$run/ordinary-decoded.pam"
cmp "$pam" "$run/ordinary-decoded.pam"
wc -c "$run/ordinary-shared.webp"
source="$root/.work/wt/webp-optimize-reference/.work/tmp/webp-optimize-inputs/photo-01-vp8l.webp"
"$dwebp" -quiet "$source" -pam -o "$run/photo.pam"
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=0
export WEBP_PHOTO_CACHE=7 WEBP_PHOTO_CHAIN_CAP=8 WEBP_COPY_INTERVALS=both WEBP_TRIAL_FLAT_RUN_STRIDE=32
printf 'round\tmode\tinstructions\n' > "$run/photo-instructions.tsv"
for round in 0 1 2 3 4 5; do
  if [ "$((round%2))" -eq 0 ]; then order="control trial"; else order="trial control"; fi
  for mode in $order; do
    if [ "$mode" = control ]; then bin="$baseline"; else bin="$trial"; fi
    stats="$run/$mode-photo.perf"
    taskset -c 0-3 perf stat --no-big-num -x, -e instructions:u -o "$stats" --       "$bin" "$run/photo.pam" 1 "$run/$mode-photo.webp"
    count=$(awk -F, '$3=="instructions:u" && $1 ~ /^[0-9]+$/ {print $1}' "$stats")
    test -n "$count"
    printf '%s\t%s\t%s\n' "$round" "$mode" "$count" >> "$run/photo-instructions.tsv"
  done
  cmp "$run/control-photo.webp" "$run/trial-photo.webp"
done
"$dwebp" -quiet "$run/trial-photo.webp" -pam -o "$run/photo-decoded.pam"
cmp "$run/photo.pam" "$run/photo-decoded.pam"
cat "$run/photo-instructions.tsv"
