from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys

root=Path(sys.argv[1])
scratch=root/".work/tmp/webp-parity"
out=scratch/"lossless-logo-rate"
source=scratch/"l1-neighborhood-current/inputs/mm-logo-alpha.source.pam"
binary=out/"target/dist/webp-pam-direct"
reference=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original=source.read_bytes()
for palette, parser, bits, cache in product(
    (False,True), ("near","near-extended"), (6,7,8), (4,8)
):
    dst=out/f"palette{palette}-{parser}-g{bits}-k{cache}.webp"
    options=dict(os.environ, WEBP_PHOTO_COMPOSITION="0-0-raw", WEBP_PHOTO_PARSE=parser,
                 WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_META_BITS=str(bits))
    if palette: options["WEBP_PHOTO_PALETTE"]="1"
    subprocess.run([binary,source,"1",dst],check=True,env=options)
    decoded=subprocess.run([reference,dst,"-quiet","-pam","-o","-"],check=True,capture_output=True).stdout
    assert decoded==original,dst
    print(json.dumps(dict(palette=palette,parser=parser,bits=bits,cache=cache,
                          bytes=dst.stat().st_size,exact=True)),flush=True)
