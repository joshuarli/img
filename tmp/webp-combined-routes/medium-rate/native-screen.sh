set -eu
root="$HOME/repos/joshuarli/img/.work/tmp"
legacy="$root/webp-photopea-long-guard/ordinary-z6"
stage="$root/webp-combined-routes/medium-rate"
direct="$legacy/target/dist/webp-pam-direct"
pam="$legacy/measured.pam"
dwebp="$root/webp-reference/libwebp-1.6.0-linux-x86-64/bin/dwebp"
reference="$legacy/measured/6b52b04477d7d6d79be4161a0948b7a70da655f6df8db0bf2e4b90c516bee318.webp"
test -s "$reference"
mkdir -p "$stage"
max=$(wc -c < "$reference")
export TMPDIR="$root"
printf 'parser\tgrid\tcache\tbins\tmerge\tbytes\texact\n'
for parser in greedy rle; do
  for row in "5 8 4 0" "5 8 4 1024" "5 8 4 2048" "5 8 4 4096" "5 7 4 2048" "5 5 4 2048" "6 8 4 2048" "5 8 2 2048" "5 8 8 2048"; do
    read -r bits cache bins merge <<EOF
$row
EOF
    out="$stage/$parser-$bits-$cache-$bins-$merge.webp"
    env RAYON_NUM_THREADS=1 WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE="$parser" \
        WEBP_PHOTO_META_BITS="$bits" WEBP_PHOTO_CACHE="$cache" WEBP_PHOTO_GROUP_BINS="$bins" \
        WEBP_PHOTO_GROUP_PENALTY="$merge" WEBP_ENTROPY_MAP_LABELS=reverse \
        WEBP_REPRICE_HEADERS=1 WEBP_PARSE_ENTROPY_MAP=1 \
        "$direct" "$pam" 1 "$out"
    bytes=$(wc -c < "$out" | tr -d ' ')
    "$dwebp" -quiet "$out" -pam -o "$stage/decoded.pam"
    cmp "$pam" "$stage/decoded.pam"
    printf '%s\t%s\t%s\t%s\t%s\t%s\tyes\n' "$parser" "$bits" "$cache" "$bins" "$merge" "$bytes"
  done
done
for hop in 4 8 16 32; do
  for refinement in initial revised; do
    if [ "$refinement" = revised ]; then
      export WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
      export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_COPY_INTERVALS=both
      export WEBP_OPTIONAL_CACHE_SYMBOL=1 WEBP_GROUPED_PREFIX_PRICE=1 WEBP_GROUPED_LITERAL_WEIGHT=74
    else
      unset WEBP_GROUPED_REPARSE
    fi
    out="$stage/quad-$hop-$refinement.webp"
    env RAYON_NUM_THREADS=1 WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad \
        WEBP_PHOTO_CHAIN_CAP="$hop" WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7 \
        WEBP_ENTROPY_MAP_LABELS=reverse WEBP_REPRICE_HEADERS=1 WEBP_PARSE_ENTROPY_MAP=1 \
        "$direct" "$pam" 1 "$out"
    bytes=$(wc -c < "$out" | tr -d ' ')
    "$dwebp" -quiet "$out" -pam -o "$stage/decoded.pam"
    cmp "$pam" "$stage/decoded.pam"
    printf 'quad-%s-%s\t5\t7\t0\t0\t%s\tyes\n' "$hop" "$refinement" "$bytes"
  done
done
printf 'Reference %s bytes\n' "$max" >&2
