set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-flat-run-parse"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
dwebp="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin/dwebp"
export TMPDIR="$root/.work/tmp"
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
mkdir -p "$run/pair-chain"
printf 'hop\tstride\tbytes\n' > "$run/pair-chain/sizes.tsv"
for cap in 3 4 8 12 16 32 64; do
  export WEBP_PHOTO_CHAIN_CAP="$cap"
  for stride in 1 4 16 32; do
    artifact="$run/pair-chain/$cap-$stride.webp"
    WEBP_TRIAL_FLAT_RUN_STRIDE="$stride" taskset -c 0-3 "$run/direct/target/dist/webp-pam-direct" "$source" 1 "$artifact"
    "$dwebp" -quiet "$artifact" -pam -o "$run/pair-chain/decoded.pam"
    cmp "$source" "$run/pair-chain/decoded.pam"
    printf '%s\t%s\t%s\n' "$cap" "$stride" "$(wc -c < "$artifact" | tr -d ' ')" >> "$run/pair-chain/sizes.tsv"
  done
done
cat "$run/pair-chain/sizes.tsv"
