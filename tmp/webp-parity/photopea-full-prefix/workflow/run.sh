set -eu
root="$1"
base="$root/.work/tmp/webp-parity"
probe="$base/photopea-full-prefix/workflow"
reference_tools="$root/.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
img="$base/photopea-full-prefix/product-target/dist/img"
export PATH="$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
. "$base/arm64-hop-screen/trial-env.sh"
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1
export BATCH_DWEBP="$reference_tools/dwebp" BATCH_VERIFIER="$base/parallel-header-trial/cli-batch/verify-exact" IMG_MEMORY_BUDGET=4294967296
unset RAYON_NUM_THREADS
source="$probe/inputs/photopea-ui-vp8l.webp"
"$img" optimize "$source" --score 95 --effort fast --quiet --json -j 1 --out-dir "$probe/preflight" >"$probe/preflight.json"
"$BATCH_DWEBP" "$source" -quiet -pam -o "$probe/source-rgba.pam"
output="$(jaq -r '.results[0].output' "$probe/preflight.json")"
"$BATCH_DWEBP" "$output" -quiet -pam -o "$probe/output-rgba.pam"
cmp "$probe/source-rgba.pam" "$probe/output-rgba.pam"
shasum -a 256 "$output"
jaq -c '.results[0]' "$probe/preflight.json"
gate=1
perf-gate-ready >"$probe/mac-pre.log" 2>&1 || gate=0
printf '%s\n' "$gate" >"$probe/gate"
result=0
BENCH_GATE="$gate" python3 "$root/benchmarks/codecs/batch.py" "$probe/capture.json" 5 "$probe/inputs" webp95 "img=$img" "cwebp-search-optimize=$base/batch-reference-macos/reference" -- 1 >"$probe/batch.log" 2>&1 || result=$?
printf '%s\n' "$result" >"$probe/exit"
cat "$probe/batch.log"
