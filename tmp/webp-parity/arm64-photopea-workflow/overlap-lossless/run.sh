set -eu
probe="$1"
report="$2"
export PATH="$HOME/.local/bin:$PATH"
mkdir -p "$probe/$report"
gate=1
perf-gate-ready >"$probe/$report/mac-pre.log" 2>&1 || gate=0
code=0
docker run --rm --network none --cpuset-cpus=0-3 -v "$probe:/probe" -w /probe/source -e BENCH_GATE="$gate" img-webp-parity:arm64-bench sh -eu -c '
  export PATH="/probe/tools:$PATH" TMPDIR=/probe/tmp BATCH_VERIFIER=/probe/tools/verify PYTHONDONTWRITEBYTECODE=1
  . /probe/trial-env.sh
  export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
  export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
  export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1 IMG_MEMORY_BUDGET=4294967296
  report="/probe/$1"
  python3 /probe/overlap-lossless/batch.py "$report/capture.json" 6 /probe/inputs webp95 img-fast=/probe/tools/img-overlap img-overlap=/probe/tools/img-overlap cwebp-search-optimize=/probe/tools/reference -- 1
  for artifact in "$report"/batch-out/retained/*.webp; do
    dwebp "$artifact" -quiet -pam -o "$report/decoded.pam"
    cmp /probe/source.pam "$report/decoded.pam"
    sha256sum "$artifact"
  done
' sh "$report" >"$probe/$report/batch.log" 2>&1 || code=$?
post=0
perf-gate-ready -1 >"$probe/$report/mac-post.log" 2>&1 || post=$?
printf '%s %s %s\n' "$gate" "$post" "$code" >"$probe/$report/exit"
cat "$probe/$report/batch.log"
