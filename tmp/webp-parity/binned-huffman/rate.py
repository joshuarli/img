from itertools import product
from pathlib import Path
import os, subprocess, sys

root, out = map(Path, sys.argv[1:])
binary = out / 'target/dist/webp-pam-direct'
decoder = root / '.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
inputs = root / '.work/tmp/webp-parity/l1-neighborhood-current/inputs'
common = dict(os.environ, RAYON_NUM_THREADS='1', WEBP_PHOTO_PARSE='literal',
              WEBP_PHOTO_PRICE_ONLY='1', WEBP_PHOTO_CONTEXT_STEP='1',
              WEBP_PHOTO_PREDICTOR_CONTEXT='0')
cases = [('texture-18',3,4,3,2),('texture-18',3,3,3,2),('coffee',3,4,4,0)]
for f,p,c,grid,cache in cases:
    src=inputs/f'{f}.source.pam'
    for mask, bins, penalty in product((16383,16382), (0,3,4,6,8), (0,96)):
        env=dict(common, WEBP_PHOTO_COMPOSITION=f'{p}-{c}-sg-context', WEBP_PHOTO_META_BITS=str(grid),
                 WEBP_PHOTO_CACHE=str(cache), WEBP_PHOTO_CONTEXT_MODE_MASK=str(mask),
                 WEBP_PHOTO_GROUP_BINS=str(bins), WEBP_PHOTO_GROUP_PENALTY=str(penalty))
        dst=out/f'{f}-{p}-{c}-{grid}-{mask}-{bins}-{penalty}.webp'
        subprocess.run([binary,src,'1',dst],env=env,check=True,timeout=150)
        pam=out/'decoded.pam'
        subprocess.run([decoder,dst,'-quiet','-pam','-o',pam],check=True)
        assert pam.read_bytes()==src.read_bytes(),(f,p,c,grid,mask,bins,penalty)
        print(f,p,c,grid,mask,bins,penalty,dst.stat().st_size,flush=True)
