from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "photopea-exact-group"
source = scratch / "l1-neighborhood-current/inputs/photopea-ui.source.pam"
binary = out / "target/dist/webp-pam-direct"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original = source.read_bytes()
for grid, cache in product((4,5,6), (0,1,2,3)):
    parser="optimal-quad"
    bins,allowance=("8" if grid==4 else "0"),"256"
    dst=out/f"g{grid}-k{cache}-{parser}-bins{bins}-remap.webp"
    options = dict(os.environ, WEBP_PHOTO_COMPOSITION="0-0-sg", WEBP_PHOTO_PARSE=parser,
                   WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_META_BITS=str(grid),
                   WEBP_PHOTO_GROUP_BINS=bins, WEBP_PHOTO_GROUP_PENALTY="0",
                   WEBP_EXACT_GROUP_REMAP="1")
    if allowance is not None:
        options["WEBP_EXACT_GROUP_MERGE"] = allowance
    subprocess.run([binary, source, "1", dst], env=options, check=True)
    decoded = subprocess.run([reference, dst, "-quiet", "-pam", "-o", "-"],
                             capture_output=True, check=True).stdout
    assert decoded == original, dst
    print(json.dumps(dict(parser=parser, bins=bins, allowance=allowance,grid=grid,cache=cache,
                          bytes=dst.stat().st_size, exact=True)), flush=True)
