set -eu
root="$PWD/.work/tmp"
legacy="$root/webp-parity/photopea-long-guard"
stage="$root/webp-combined-routes/medium-rate"
direct="$legacy/target/dist/webp-pam-direct"
pam="$legacy/measured.pam"
dwebp="$root/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
reference="$stage/6b52b04477d7d6d79be4161a0948b7a70da655f6df8db0bf2e4b90c516bee318.webp"
test -s "$reference"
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
printf 'Reference %s bytes\n' "$max" >&2
