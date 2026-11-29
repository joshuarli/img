set -eu
root=$(pwd)
out="$root/.work/tmp/webp-parity/compact-batch-reference"
export IMG_MEMORY_BUDGET=4294967296
export WEBP_EXPERIMENTAL_PHOTO_ROUTE=1 WEBP_EXPERIMENTAL_CONTEXT_ROUTE=1 WEBP_EXPERIMENTAL_GRADIENT_ROUTE=1
export WEBP_EXPERIMENTAL_COMPACT_SCORE=1
for mode in fast compact; do
    dest="$out/$mode"
    mkdir -p "$dest"
    /usr/bin/time -l "$out/$mode-img" optimize "$out/inputs/"*.webp --out-dir "$dest" --score 95 --effort fast -j 2 --quiet --json >"$out/$mode.json" 2>"$out/$mode.rss"
    jaq -e '(.results|length)==26 and (.failures|length)==0 and all(.results[]; .score >= 95)' "$out/$mode.json" >/dev/null
    rg 'maximum resident set size' "$out/$mode.rss"
done

for path in "$out/fast/"*.webp; do
    cmp "$path" "$out/compact/${path##*/}"
done

cat "$out/fast.json" "$out/compact.json" |
    jaq -es 'map(.results|map({input,score})|sort_by(.input)) as $runs | $runs[0]==$runs[1]'
