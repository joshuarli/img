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
for parser,bits,cache,bins in [
    *(( "near",6,cache,0) for cache in (0,2,5,6,7,9,10,11)),
    *(( "near",5,cache,bins) for cache in (4,6,8) for bins in (6,8)),
    ("optimal",6,8,0),
]:
    palette=True
    dst=out/f"palette{palette}-{parser}-g{bits}-k{cache}-bins{bins}.webp"
    options=dict(os.environ, WEBP_PHOTO_COMPOSITION="0-0-raw", WEBP_PHOTO_PARSE=parser,
                 WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_META_BITS=str(bits), WEBP_PHOTO_GROUP_BINS=str(bins))
    if palette: options["WEBP_PHOTO_PALETTE"]="1"
    subprocess.run([binary,source,"1",dst],check=True,env=options)
    decoded=subprocess.run([reference,dst,"-quiet","-pam","-o","-"],check=True,capture_output=True).stdout
    assert decoded==original,dst
    print(json.dumps(dict(palette=palette,parser=parser,bits=bits,cache=cache,bins=bins,
                          bytes=dst.stat().st_size,exact=True)),flush=True)
