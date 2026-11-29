set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-shared-suffix-costs"
baseline="$root/.work/tmp/webp-flat-run-parse/direct/target/dist/webp-pam-direct"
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
