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
for meta in (6,7,8,9):
  for cache in (0,4,6,8):
    label = f"grid{meta}-cache{cache}"
    target = out / f"logo-{label}.webp"
    cmd = [binary, source, "60", target, "best-rate"]
    env = dict(os.environ, WEBP_ALPHA_META_BITS=str(meta), WEBP_ALPHA_CACHE_BITS=str(cache),
               WEBP_LOSSY_UV_DC="-6", WEBP_LOSSY_UV_AC="-4")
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
    print(json.dumps(dict(candidate=label, bytes=len(data), score=json.loads(doc)["results"][0]["score"], meta=meta, cache=cache,
                          chunks=chunks, alpha_exact=True)), flush=True)
