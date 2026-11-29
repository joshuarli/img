set -eu
probe="$1"
docker run --rm --network none --cpuset-cpus=0-3 -v "$probe:/probe" -w /probe/source img-webp-parity:arm64-bench sh -eu -c '
  export IMG_MEMORY_BUDGET=4294967296 TMPDIR=/probe/tmp
  . /probe/trial-env.sh
  export WEBP_REUSE_MATCHES=1 WEBP_REUSE_SEED_MATCHES=1 WEBP_REUSE_EXACT_GROUP_COSTS=1 WEBP_PARALLEL_MATCH_LISTS=1 WEBP_GROUPED_REPARSE=1 WEBP_GROUP_NEIGHBOR=6
  export WEBP_HEADER_EXTRA_SEED=1 WEBP_HUFFMAN_REVERSE_TIES_EMIT=1 WEBP_HEADER_EXTRA_PRICE=5 WEBP_FINAL_HEADERS_ONLY=1 WEBP_GROUP_EMISSION_BOUND=1
  export WEBP_PHOTO_CHAIN_CAP=257 WEBP_MATCH_CHUNK_MULTIPLIER=1
  for tool in img-fast img-overlap-lossless; do
    if test "$tool" = img-overlap-lossless; then export IMG_TRIAL_OVERLAP_LOSSLESS=1; else unset IMG_TRIAL_OVERLAP_LOSSLESS; fi
    /probe/tools/img-overlap optimize /probe/inputs/photopea-ui-vp8l.webp --score 95 --effort fast -j 1 --out-dir "/probe/overlap-reserved-compact/check-$tool" --verbose --json >"/probe/overlap-reserved-compact/$tool.json" 2>"/probe/overlap-reserved-compact/$tool.log"
  done
'
python3 - "$probe/overlap-reserved-compact" <<'PY'
from pathlib import Path
import re
import sys
root = Path(sys.argv[1])
def evaluations(tag):
    rows = [line for line in (root / f"{tag}.log").read_text().splitlines() if "encodeMs=" in line]
    return [re.sub(r"encodeMs=\S+", "", row) for row in rows]
fast = evaluations("img-fast")
parallel = evaluations("img-overlap-lossless")
assert len(fast) == 10, len(fast)
if parallel != fast:
    import difflib
    print("\n".join(difflib.unified_diff(fast, parallel)))
    sys.exit(1)
print(f"Identical scores, sizes, settings and verdicts for {len(fast)} evaluations")
PY
cmp "$probe"/overlap-reserved-compact/check-img-fast/*.webp "$probe"/overlap-reserved-compact/check-img-overlap-lossless/*.webp
