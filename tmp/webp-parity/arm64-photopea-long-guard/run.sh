set -eu
probe="$1"
control="$2"
export PATH="$HOME/.local/bin:$PATH"
for mode in default single; do
  gate=1
  perf-gate-ready >"$probe/mac-$mode-pre.log" 2>&1 || gate=0
  result=0
  docker run --rm --network none --cpuset-cpus=0-3 -v "$probe:/probe" -v "$control:/control:ro" -w /probe -e BENCH_GATE="$gate" img-webp-parity:arm64-bench sh -eu -c '
    export PATH="/probe/tools:$PATH" TMPDIR=/probe/tmp PYTHONDONTWRITEBYTECODE=1
    . /probe/trial-env.sh
    export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
    export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
    python3 /probe/measure.py /probe /probe/photopea-ui.source.pam /probe/tools "$1"
  ' sh "$mode" >"$probe/$mode.log" 2>&1 || result=$?
  post=0
  perf-gate-ready -1 >"$probe/mac-$mode-post.log" 2>&1 || post=$?
  printf '%s %s %s\n' "$gate" "$post" "$result" >"$probe/$mode-exit"
  tail -12 "$probe/$mode.log"
done
