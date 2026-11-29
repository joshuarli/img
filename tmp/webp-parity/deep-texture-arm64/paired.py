from pathlib import Path
import json, os, subprocess, sys, time

root, out = map(Path, sys.argv[1:3])
sys.path.insert(0,str(root/'benchmarks/codecs'))
from evidence import gated,run_rounds,sha256
assert gated()
binary=out/'target/dist/webp-pam-direct'
inputs=root/'.work/tmp/webp-parity/l1-neighborhood-current/inputs'
reference=root/'.work/tmp/webp-parity/linux-arm64-reference/libwebp-1.6.0-linux-aarch64/bin'
configs={
    'texture-18':('3-4-sg-context','3','4','0','16382','8'),
    'camera':('4-0-sg-context','4','0','15','16383','0'),
    'coffee':('3-4-sg-context','4','0','0','16383','0'),
}
capture=[]
for mode in ('one','default'):
    base={k:v for k,v in os.environ.items() if not k.startswith('WEBP_PHOTO_') and k!='RAYON_NUM_THREADS'}
    base['LC_ALL']='C'
    os.sched_setaffinity(0, {0} if mode=='one' else {0,1,2,3})
    if mode=='one': base['RAYON_NUM_THREADS']='1'
    for fixture, (transform,group,cache,bonus,mask,bins) in configs.items():
        if fixture!='texture-18': continue
        src=inputs/f'{fixture}.source.pam'
        original=src.read_bytes()
        keys=('trial','cwebp6','cwebp9')
        targets={key:out/f'{fixture}-{mode}-{key}.webp' for key in keys}

        def encode(key,timed):
            dst=targets[key]
            env=dict(base)
            if key.startswith('cwebp'):
                cmd=[reference/'cwebp','-quiet','-z',key[-1],'-exact']
                if mode=='default': cmd.append('-mt')
                cmd.extend([src,'-o',dst])
            else:
                cmd=[binary,src,'1',dst]
                env.update(WEBP_PHOTO_PARSE='literal',WEBP_PHOTO_PRICE_ONLY='1',
                           WEBP_PHOTO_PREDICTOR_CONTEXT=bonus,WEBP_PHOTO_CONTEXT_MODE_MASK=mask,
                           WEBP_PHOTO_COMPOSITION=transform,WEBP_PHOTO_META_BITS=group,
                           WEBP_PHOTO_CACHE=cache,WEBP_PHOTO_CONTEXT_STEP='1',
                           WEBP_PHOTO_GROUP_BINS=bins)
                if key=='unbinned':
                    env.update(WEBP_PHOTO_GROUP_BINS='0',WEBP_PHOTO_CACHE='2')
            if timed: cmd=['/usr/bin/time','-f','rss_kib=%M',*cmd]
            started=time.perf_counter_ns()
            proc=subprocess.run(cmd,env=env,capture_output=True,check=True,timeout=180)
            wall=(time.perf_counter_ns()-started)*1e-9
            rss=next((int(line.split(b'=',1)[1])*1024 for line in proc.stderr.splitlines()
                      if line.startswith(b'rss_kib=')),None)
            assert not timed or rss is not None
            return {'tool':key,'wall':wall,'rss':rss,'bytes':dst.stat().st_size,'hash':sha256(dst)}

        expected={key:encode(key,False)['hash'] for key in keys}
        for dst in targets.values():
            decoded=out/'paired-decoded.pam'
            subprocess.run([reference/'dwebp',dst,'-quiet','-pam','-o',decoded],check=True)
            assert original==decoded.read_bytes(),dst
        print(mode,fixture,flush=True)
        if "--proof-only" in sys.argv:
            for key,path in targets.items():
                print(key,path.stat().st_size,expected[key],flush=True)
            continue

        def pair(index):
            shift=index%len(keys)
            rows=[dict(encode(key,True),round=index) for key in keys[shift:]+keys[:shift]]
            assert all(r['hash']==expected[r['tool']] for r in rows)
            return rows

        pairs,dispositions=run_rounds(5,pair,wait=10)
        capture.append(dict(mode=mode,fixture=fixture,
             samples=[row for group in pairs for row in group],dispositions=dispositions))
        (out/'capture.json').write_text(json.dumps(capture,indent=2)+'\n')
