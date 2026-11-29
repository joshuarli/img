from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "gradient-fixed-modes"
source = scratch / "l1-neighborhood-current/inputs/large.source.pam"
binary = out / "target/dist/webp-pam-direct"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original = source.read_bytes()
for grid, transform, mask, parser in product((4, 7), ("sg", "raw"), (2, 4, 6, 4096), ("rle", "greedy")):
    dst = out / f"g{grid}-{transform}-{mask}-{parser}.webp"
    options = dict(os.environ, WEBP_PHOTO_PREDICTOR_CONTEXT="0",
                   WEBP_PHOTO_CONTEXT_MODE_MASK=str(mask), WEBP_PHOTO_COMPOSITION=f"{grid}-0-{transform}",
                   WEBP_PHOTO_PARSE=parser, WEBP_PHOTO_CACHE="0", WEBP_PHOTO_META_BITS="0")
    subprocess.run([binary, source, "1", dst], env=options, check=True)
    decoded = subprocess.run([reference, dst, "-quiet", "-pam", "-o", "-"],
                             capture_output=True, check=True).stdout
    assert decoded == original, dst
    print(json.dumps(dict(grid=grid, transform=transform, modes=mask, parser=parser,
                          bytes=dst.stat().st_size, exact=True)), flush=True)
