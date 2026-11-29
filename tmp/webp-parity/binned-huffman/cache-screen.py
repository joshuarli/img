from itertools import product
from pathlib import Path
import os, subprocess, sys

root,out=map(Path,sys.argv[1:])
binary=out/'target/dist/webp-pam-direct'
decoder=root/'.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
src=root/'.work/tmp/webp-parity/l1-neighborhood-current/inputs/texture-18.source.pam'
original=src.read_bytes()
base=dict(os.environ,RAYON_NUM_THREADS='1',WEBP_PHOTO_PARSE='literal',
    WEBP_PHOTO_PRICE_ONLY='1',WEBP_PHOTO_CONTEXT_MODE_MASK='16382',WEBP_PHOTO_META_BITS='3',
    WEBP_PHOTO_COMPOSITION='3-4-sg-context',WEBP_PHOTO_GROUP_PENALTY='0')
for cache,bins,sample,bonus in product((0,1,2,3,4,5), (5,7,8), (1,2), (0,4)):
    env=dict(base, WEBP_PHOTO_CACHE=str(cache),WEBP_PHOTO_GROUP_BINS=str(bins),
        WEBP_PHOTO_CONTEXT_STEP=str(sample),WEBP_PHOTO_PREDICTOR_CONTEXT=str(bonus))
    dst=out/f'cache-{cache}-bins-{bins}-sample-{sample}-bonus-{bonus}.webp'
    subprocess.run([binary,src,'1',dst],env=env,check=True,timeout=60)
    pam=out/'decoded-cache.pam'
    subprocess.run([decoder,dst,'-quiet','-pam','-o',pam],check=True)
    assert pam.read_bytes()==original
    print(cache,bins,sample,bonus,dst.stat().st_size,flush=True)
