from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "photopea-binned-rate"
source = scratch / "l1-neighborhood-current/inputs/photopea-ui.source.pam"
binary = scratch / "gradient-fixed-modes/target/dist/webp-pam-direct"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original = source.read_bytes()
for parser, cache, penalty in product(("greedy","optimal"), (6,8), (0,128,512,2048)):
    dst = out / f"sg-{parser}-k{cache}-p{penalty}.webp"
    options = dict(os.environ, WEBP_PHOTO_COMPOSITION="0-0-sg", WEBP_PHOTO_PARSE=parser,
                   WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_META_BITS="5",
                   WEBP_PHOTO_GROUP_BINS="8", WEBP_PHOTO_GROUP_PENALTY=str(penalty))
    subprocess.run([binary, source, "1", dst], env=options, check=True)
    decoded = subprocess.run([reference, dst, "-quiet", "-pam", "-o", "-"],
                             capture_output=True, check=True).stdout
    assert decoded == original, dst
    print(json.dumps(dict(cache=cache, parser=parser, penalty=penalty,
                          bytes=dst.stat().st_size, exact=True)), flush=True)
