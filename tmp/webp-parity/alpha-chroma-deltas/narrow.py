import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "alpha-chroma-deltas"
source = scratch / "l1-neighborhood-current/inputs/mm-logo-alpha.source.pam"
png = root / "benchmarks/corpus/validation/mm-logo-alpha.png"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
binary = out / "target/dist/webp-pam-direct"
metric = root / "target/dist/img"
source_alpha = source.read_bytes().split(b"ENDHDR\n", 1)[1][3::4]

for quality, dc, ac in [(q, d, a) for q in (56, 58, 60, 61) for d, a in ((0, -4), (-6, -4), (6, -4), (-6, -2), (-6, -6))]:
    result = out / f"logo-q{quality}-dc{dc}-ac{ac}.webp"
    env = dict(os.environ, WEBP_LOSSY_UV_DC=str(dc), WEBP_LOSSY_UV_AC=str(ac))
    subprocess.run([binary, source, str(quality), result, "best-rate"], env=env, check=True)
    decoded = subprocess.run([reference, result, "-quiet", "-pam", "-o", "-"],
                             check=True, capture_output=True).stdout
    assert source_alpha == decoded.split(b"ENDHDR\n", 1)[1][3::4], result
    measured = subprocess.run([metric, "compare", png, result, "--json"],
                              check=True, capture_output=True).stdout
    score = json.loads(measured)["results"][0]["score"]
    print(json.dumps(dict(quality=quality, dc=dc, ac=ac, bytes=result.stat().st_size, score=score, alpha_exact=True)), flush=True)
