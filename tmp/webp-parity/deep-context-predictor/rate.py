from itertools import product
from pathlib import Path
import os, subprocess, sys

root, out = map(Path, sys.argv[1:])
binary = out / 'target/dist/webp-pam-direct'
ref = root / '.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
inputs = root / '.work/tmp/webp-parity/l1-neighborhood-current/inputs'
common = dict(os.environ, RAYON_NUM_THREADS='1', WEBP_PHOTO_PARSE='literal',
              WEBP_PHOTO_PRICE_ONLY='1', WEBP_PHOTO_CONTEXT_STEP='1')
fixtures = {
    'texture-18': [(3, 3, 3, 2), (3, 3, 4, 2), (3, 4, 3, 2),
                   (3, 4, 4, 2), (4, 4, 4, 2), (4, 5, 4, 0)],
    'coffee': [(3, 4, 4, 0), (4, 4, 4, 0), (4, 4, 5, 0), (5, 4, 5, 0)],
    'camera': [(3, 0, 4, 0), (4, 0, 4, 0), (5, 0, 5, 0)],
}
for fixture, cases in fixtures.items():
    src = inputs / f'{fixture}.source.pam'
    for (p,c,grid,cache), context in product(cases, ('local','15','0')):
        env = dict(common,WEBP_PHOTO_COMPOSITION=f'{p}-{c}-sg-context',
                   WEBP_PHOTO_META_BITS=str(grid),WEBP_PHOTO_CACHE=str(cache))
        if context=='local':
            env.pop('WEBP_PHOTO_PREDICTOR_CONTEXT',None)
        else:
            env['WEBP_PHOTO_PREDICTOR_CONTEXT'] = context
        dst = out / f'{fixture}-{p}-{c}-{grid}-{cache}-{context}.webp'
        subprocess.run([binary,src,'1',dst],env=env,check=True,timeout=120)
        decoded = out / 'decoded.pam'
        subprocess.run([ref,dst,'-quiet','-pam','-o',decoded],check=True)
        assert src.read_bytes()==decoded.read_bytes(),(fixture,p,c,grid,cache,context)
        print(fixture,p,c,grid,cache,context,dst.stat().st_size,flush=True)
