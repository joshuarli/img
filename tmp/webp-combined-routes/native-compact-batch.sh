set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-combined-routes"
inputs="$root/.work/wt/webp-optimize-reference/.work/tmp/webp-optimize-inputs"
frozen="$root/.work/tmp/webp-batch-reference/development-untimed/reference"
checksums="$root/.work/tmp/webp-mixed-lossless-batch/qualified/batch-mixed-95.json"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp" IMG_MEMORY_BUDGET=4294967296
export WEBP_EXPERIMENTAL_PHOTO_ROUTE=1 WEBP_EXPERIMENTAL_CONTEXT_ROUTE=1 WEBP_EXPERIMENTAL_GRADIENT_ROUTE=1
export WEBP_EXPERIMENTAL_ALPHA_PALETTE_ROUTE=1 WEBP_EXPERIMENTAL_ALPHA_VERTICAL_ROUTE=1
. "$root/.work/tmp/webp-photopea-hop-screen/trial-env.sh"
export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1 WEBP_PHOTO_CONTENT_GATE=1 IMG_TRIAL_OVERLAP_LOSSLESS=1
export WEBP_BATCH_THREADS="${WEBP_BATCH_THREADS:-default}"
export BATCH_VERIFIER="$root/.work/bench/loops/target-img/release/verify"
jaq -r '.files[] | [.sha256,.path] | join("  ")' "$checksums" | sha256sum -cs
dest="$run/native-compact/$WEBP_BATCH_THREADS"
mkdir -p "$dest"
pre=0
perf-gate-ready > "$dest/pre.log" || pre=$?
result=0
taskset -c 0-3 python3 -u "$run/harness/benchmarks/codecs/batch.py" "$dest/capture.json" 5 "$inputs" webp95 "img=$run/native-compact/img" "cwebp-search-optimize=$frozen" -- 2 || result=$?
post=0
perf-gate-ready -1 > "$dest/post.log" || post=$?
printf 'pre=%s post=%s benchmark=%s\n' "$pre" "$post" "$result"
exit "$result"
