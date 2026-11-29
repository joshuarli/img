import json
import os
from itertools import product
from pathlib import Path
import subprocess
import sys
root=Path(sys.argv[1])
scratch=root/".work/tmp/webp-parity"
out=scratch/"chelsea-context-rate"
source=scratch/"l1-neighborhood-current/inputs/chelsea.source.pam"
bin=scratch/"gradient-fixed-modes/target/dist/webp-pam-direct"
ref=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original=source.read_bytes()
for (pred,cross), bins, cache, mask in product(((2,4),(3,4)), (6,7,8), (4,), (16383,16382)):
    meta=3
    name=f"p{pred}-c{cross}-g{meta}-k{cache}-b{bins}-m{mask}"
    webp=out/f"{name}.webp"
    env=dict(os.environ,WEBP_PHOTO_COMPOSITION=f"{pred}-{cross}-sg-context",
             WEBP_PHOTO_PREDICTOR_CONTEXT="0",WEBP_PHOTO_PARSE="literal",
             WEBP_PHOTO_PRICE_ONLY="1",WEBP_PHOTO_CACHE=str(cache),WEBP_PHOTO_META_BITS=str(meta),
             WEBP_PHOTO_GROUP_BINS=str(bins), WEBP_PHOTO_CONTEXT_MODE_MASK=str(mask))
    subprocess.run([bin,source,"1",webp],env=env,check=True)
    decoded=subprocess.run([ref,webp,"-quiet","-pam","-o","-"],capture_output=True,check=True).stdout
    assert decoded==original,name
    print(json.dumps(dict(pred=pred,cross=cross,meta=meta,cache=cache,bins=bins,mask=mask,
                          bytes=webp.stat().st_size,exact=True)),flush=True)
