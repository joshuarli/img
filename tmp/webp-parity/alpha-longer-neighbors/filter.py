import json
import os
from pathlib import Path
import struct
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "alpha-longer-neighbors"
source = scratch / "l1-neighborhood-current/inputs/mm-logo-alpha.source.pam"
png = root / "benchmarks/corpus/validation/mm-logo-alpha.png"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
binary = out / "target/dist/webp-pam-direct"
cwebp = reference / "cwebp"
for filt in (65,80,90,100):
  for sharp in (0,1,2,3,5,7):
    quality,dc,ac=58,-6,-4
    meta,cache=6,0
    label = f"q{quality}-filter{filt}-sharp{sharp}"
    target = out / f"logo-{label}.webp"
    cmd = [binary, source, str(quality), target, "best-rate"]
    env = dict(os.environ, WEBP_ALPHA_META_BITS=str(meta), WEBP_ALPHA_CACHE_BITS=str(cache),
               WEBP_LOSSY_UV_DC=str(dc), WEBP_LOSSY_UV_AC=str(ac),
               WEBP_TRIAL_FILTER=str(filt),WEBP_TRIAL_SHARPNESS=str(sharp))
    subprocess.run(cmd, env=env, check=True)
    original = source.read_bytes().split(b"ENDHDR\n", 1)[1][3::4]
    decoded = subprocess.run([reference/"dwebp", target, "-quiet", "-pam", "-o", "-"],
                             check=True, capture_output=True).stdout.split(b"ENDHDR\n", 1)[1][3::4]
    assert original == decoded, label
    doc = subprocess.run([root/"target/dist/img", "compare", png, target, "--json"],
                         check=True, capture_output=True).stdout
    data = target.read_bytes()
    pos = 12
    chunks = {}
    while pos < len(data):
        kind, size = struct.unpack_from("<4sI", data, pos)
        chunks[kind.decode()] = size
        pos += 8 + size + (size & 1)
    print(json.dumps(dict(candidate=label, bytes=len(data), score=json.loads(doc)["results"][0]["score"], quality=quality, filter=filt, sharp=sharp,
                          chunks=chunks, alpha_exact=True)), flush=True)
