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
for bonus, cache, bins in product((8,9,10,11,12), (3,4,5), (6,8)):
    pred,cross,meta,step=3,4,3,1
    name=f"b{bonus}-k{cache}-bins{bins}"
    webp=out/f"{name}.webp"
    env=dict(os.environ,WEBP_PHOTO_COMPOSITION=f"{pred}-{cross}-sg-context",
             WEBP_PHOTO_PREDICTOR_CONTEXT=str(bonus),WEBP_PHOTO_CONTEXT_STEP=str(step),WEBP_PHOTO_PARSE="literal",
             WEBP_PHOTO_PRICE_ONLY="1",WEBP_PHOTO_CACHE=str(cache),WEBP_PHOTO_META_BITS=str(meta),
             WEBP_PHOTO_GROUP_BINS=str(bins))
    subprocess.run([bin,source,"1",webp],env=env,check=True)
    decoded=subprocess.run([ref,webp,"-quiet","-pam","-o","-"],capture_output=True,check=True).stdout
    assert decoded==original,name
    print(json.dumps(dict(pred=pred,cross=cross,meta=meta,cache=cache,bins=bins,bonus=bonus,step=step,
                          bytes=webp.stat().st_size,exact=True)),flush=True)
