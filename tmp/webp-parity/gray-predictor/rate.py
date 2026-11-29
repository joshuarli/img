from pathlib import Path
from itertools import product
import os, subprocess, sys

root,out=map(Path,sys.argv[1:])
bench=root/'.work/tmp/webp-parity/l1-neighborhood-current'
decoder=root/'.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
binary=out/'target/dist/webp-pam-direct'
settings=dict(os.environ,WEBP_PHOTO_SAMPLE='1',WEBP_PHOTO_PARSE='literal',WEBP_PHOTO_CACHE='0',WEBP_PHOTO_CONTEXT_STEP='2')

with (out/'mac-rate.log').open('w') as log:
    for fixture in ('camera','coffee'):
        for p,g,k in product((4,5,6),(5,6),(2,3,5,14)):
            c=0 if fixture=='camera' else 4
            env=dict(settings, WEBP_PHOTO_COMPOSITION=f'{p}-{c}-sg-context', WEBP_PHOTO_META_BITS=str(g),
                     WEBP_PHOTO_PREDICTOR_FINALISTS=str(k))
            src=bench/'inputs'/f'{fixture}.source.pam'
            dst=out/f'{fixture}-{p}-{g}-{k}-full.webp'
            subprocess.run([binary,src,'1',dst],env=env,check=True)
            pam=out/'decoded.pam'
            subprocess.run([decoder,dst,'-quiet','-pam','-o',pam],check=True)
            assert pam.read_bytes()==src.read_bytes(),(fixture,p,g,k)
            if fixture=='camera':
                env['WEBP_PHOTO_GREEN_ONLY']=str(k)
                alt=out/f'{fixture}-{p}-{g}-{k}-green.webp'
                subprocess.run([binary,src,'1',alt],env=env,check=True)
                assert alt.read_bytes()==dst.read_bytes(),(fixture,p,g,k)
            print(fixture,p,g,k,dst.stat().st_size,file=log,flush=True)
