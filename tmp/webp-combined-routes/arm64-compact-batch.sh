set -eu
root="$PWD"
run="$root/.work/tmp/webp-combined-routes"
cache="$root/.work/tmp/webp-parity/arm64-photopea-workflow"
source="$root/.work/wt/webp-combined-compact"
inputs="$root/.work/tmp/webp-parity/arm64-alpha-batch/inputs"
harness="$root/benchmarks"
export PATH="$HOME/.local/bin:$PATH"
mkdir -p "$run/linux-arm64/compact"
if [ ! -x "$run/linux-arm64/compact/img" ]; then
docker run --rm --network none --cpuset-cpus=0-3 \
  -v "$HOME/.cargo/registry:/root/.cargo/registry" \
  -v "$cache:/probe" -v "$source:/probe/source:ro" -v "$run:/result" \
  -w /probe/source img-webp-parity:arm64-bench sh -eu -c '
    export TMPDIR=/probe/tmp CARGO_TARGET_DIR=/probe/target CARGO_BUILD_JOBS=4
    cargo build --offline --locked --profile dist --features build-binary --bin img
    cp /probe/target/dist/img /result/linux-arm64/compact/img
  ' > "$run/linux-arm64/compact/build.log" 2>&1
fi
pre=0
perf-gate-ready > "$run/linux-arm64/compact/pre.log" 2>&1 || pre=$?
result=0
docker run --rm --network none --cpuset-cpus=0-3 \
  -v "$cache:/probe:ro" -v "$run:/result" -v "$inputs:/inputs:ro" -v "$harness:/harness:ro" \
  -e WEBP_BATCH_THREADS="${WEBP_BATCH_THREADS:-default}" \
  -w /result img-webp-parity:arm64-bench sh -eu -c '
    export PATH="/probe/tools:$PATH" TMPDIR=/result BATCH_VERIFIER=/probe/tools/verify PYTHONDONTWRITEBYTECODE=1
    export IMG_MEMORY_BUDGET=4294967296
    export WEBP_EXPERIMENTAL_PHOTO_ROUTE=1 WEBP_EXPERIMENTAL_CONTEXT_ROUTE=1 WEBP_EXPERIMENTAL_GRADIENT_ROUTE=1
    export WEBP_EXPERIMENTAL_ALPHA_PALETTE_ROUTE=1 WEBP_EXPERIMENTAL_ALPHA_VERTICAL_ROUTE=1
    . /probe/trial-env.sh
    export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
    export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
    export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1 WEBP_PHOTO_CONTENT_GATE=1 IMG_TRIAL_OVERLAP_LOSSLESS=1
    python3 -u /harness/codecs/batch.py "/result/linux-arm64/compact/capture-$WEBP_BATCH_THREADS.json" 5 /inputs webp95 img=/result/linux-arm64/compact/img cwebp-search-optimize=/probe/tools/reference -- 2
  ' || result=$?
post=0
perf-gate-ready -1 > "$run/linux-arm64/compact/post.log" 2>&1 || post=$?
printf 'pre=%s post=%s benchmark=%s\n' "$pre" "$post" "$result"
exit "$result"
