set -eu
d="$1"
export PATH="$HOME/.local/bin:$PATH"
if ! perf-gate-ready >"$d/mac-default-pre.log" 2>&1; then
    printf '%s\n' '75 75' >"$d/default-retry-exit"
    exit 75
fi
set +e
docker run --rm --network none --cpuset-cpus=0-3 -v "$d:/probe" -w /probe -e BENCH_GATE=1 img-webp-parity:arm64-bench sh -eu -c '
export PATH="/probe/tools:$PATH" TMPDIR=/probe/tmp PYTHONDONTWRITEBYTECODE=1
. /probe/trial-env.sh
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
python3 /probe/measure-default.py' >"$d/default-retry.log" 2>&1
result_code=$?
perf-gate-ready -1 >"$d/mac-default-post.log" 2>&1
post_code=$?
printf '%s\n' "$result_code $post_code" >"$d/default-retry-exit"
tail -20 "$d/default-retry.log"
exit "$result_code"
