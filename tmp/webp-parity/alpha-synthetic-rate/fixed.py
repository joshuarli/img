from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys

root=Path(sys.argv[1])
scratch=root/".work/tmp/webp-parity"
out=scratch/"alpha-synthetic-rate"
binary=scratch/"gradient-fixed-modes/target/dist/webp-pam-direct"
reference=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
for fixture in ("synthetic-04","synthetic-12"):
    source=scratch/f"l1-neighborhood-current/inputs/{fixture}.source.pam"
    original=source.read_bytes()
    for mode, initial, bits in product((2,5,6,7,12,13), ("raw","sg"), (5,6)):
        transform,parser,cache=f"7-0-{initial}","optimal",4
        label=f"{fixture}-{transform}-{parser}-g{bits}-mode{mode}"
        path=out/f"{label}.webp"
        opts=dict(os.environ, WEBP_PHOTO_COMPOSITION=transform, WEBP_PHOTO_PARSE=parser,
                  WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_META_BITS=str(bits),
                  WEBP_PHOTO_PREDICTOR_CONTEXT="0", WEBP_PHOTO_CONTEXT_MODE_MASK=str(1<<mode))
        subprocess.run([binary,source,"1",path],check=True,env=opts)
        decoded=subprocess.run([reference,path,"-quiet","-pam","-o","-"],check=True,capture_output=True).stdout
        assert decoded==original,label
        print(json.dumps(dict(fixture=fixture,transform=transform,parser=parser,bits=bits,cache=cache,mode=mode,
                              bytes=path.stat().st_size,exact=True)),flush=True)
