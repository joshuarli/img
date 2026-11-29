from itertools import product
from pathlib import Path
import os, subprocess, sys

root,out=map(Path,sys.argv[1:])
binary=out/'compact-target/dist/webp-pam-direct'
decoder=root/'.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
inputs=root/'.work/tmp/webp-parity/l1-neighborhood-current/inputs'
base=dict(os.environ,RAYON_NUM_THREADS='1',WEBP_PHOTO_PARSE='literal',WEBP_PHOTO_PRICE_ONLY='1',
          WEBP_PHOTO_CONTEXT_STEP='1',WEBP_PHOTO_GROUP_PENALTY='0')
variants={
    'camera': [(p,0,grid,cache,bins,bonus) for p,grid,cache,bins,bonus in
                product((3,4,5),(4,5),(0,2),(4,6,8),(0,15))],
    'coffee': [(3,4,4,cache,bins,bonus) for cache,bins,bonus in
                product((0,1,2,3,4),(5,7,8),(0,4))],
}
for fixture,cases in variants.items():
    src=inputs/f'{fixture}.source.pam'
    original=src.read_bytes()
    for p,c,group,cache,bins,bonus in cases:
        env=dict(base,WEBP_PHOTO_COMPOSITION=f'{p}-{c}-sg-context',WEBP_PHOTO_META_BITS=str(group),
            WEBP_PHOTO_CACHE=str(cache),WEBP_PHOTO_PREDICTOR_CONTEXT=str(bonus),WEBP_PHOTO_GROUP_BINS=str(bins))
        dst=out/f'compact-{fixture}-{p}-{c}-{group}-{cache}-{bins}-{bonus}.webp'
        subprocess.run([binary,src,'1',dst],env=env,check=True,timeout=60)
        decoded=out/'compact-decoded.pam'
        subprocess.run([decoder,dst,'-quiet','-pam','-o',decoded],check=True)
        assert original==decoded.read_bytes()
        print(fixture,p,c,group,cache,bins,bonus,dst.stat().st_size,flush=True)
