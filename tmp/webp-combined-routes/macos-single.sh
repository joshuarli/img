set -eu
. "$PWD/.work/tmp/webp-combined-routes/env.sh"
export BATCH_VERIFIER="$PWD/.work/bench/loops/target-img/release/verify"
export PATH="$HOME/.local/bin:$PATH" WEBP_BATCH_THREADS=single
report="$run/macos-single"
mkdir -p "$report"
pre=0
perf-gate-ready > "$report/pre.log" 2>&1 || pre=$?
result=0
python3 -u benchmarks/codecs/batch.py "$report/capture.json" 5 "$inputs" webp95 \
  "img=$run/img" "cwebp-search-optimize=$parity/batch-reference-macos/reference" -- 2 || result=$?
post=0
perf-gate-ready -1 > "$report/post.log" 2>&1 || post=$?
printf 'pre=%s post=%s benchmark=%s\n' "$pre" "$post" "$result"
exit "$result"
