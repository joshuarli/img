from pathlib import Path
import json, os, subprocess, sys, time

root,out=map(Path,sys.argv[1:3])
sys.path.insert(0,str(root/'benchmarks/codecs'))
from evidence import gated, run_rounds, sha256
assert gated()
fixtures=root/'.work/tmp/webp-parity/l1-neighborhood-current/inputs'
decoder=root/'.work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp'
env=dict(os.environ,LC_ALL='C')
env.pop('RAYON_NUM_THREADS',None)
capture=[]
for fixture,level in [('camera',6),('coffee',6),('texture-18',9)]:
    source=fixtures/f'{fixture}.source.pam'
    paths={v:out/f'{fixture}-l{level}-{v}.webp' for v in ('base','trial')}

    def encode(variant,timed):
        cmd=[out/variant/'target/dist/webp-pam-direct',source,str(level),paths[variant]]
        if timed:
            cmd=['/usr/bin/time','-l',*cmd]
        started=time.perf_counter_ns()
        proc=subprocess.run(cmd,env=env,capture_output=True,check=True,timeout=240)
        wall=(time.perf_counter_ns()-started)*1e-9
        rss=next((int(l.split()[0]) for l in proc.stderr.splitlines()
                  if l.rstrip().endswith(b'maximum resident set size')),None)
        assert not timed or rss is not None
        return dict(tool=variant,wall=wall,rss=rss,bytes=paths[variant].stat().st_size,hash=sha256(paths[variant]))

    hashes={v:encode(v,False)['hash'] for v in paths}
    assert hashes['base']==hashes['trial'],(fixture,level,hashes)
    decoded=out/'decoded.pam'
    subprocess.run([decoder,paths['trial'],'-quiet','-pam','-o',decoded],check=True)
    assert decoded.read_bytes()==source.read_bytes(),(fixture,level)
    print(fixture,level,flush=True)
    if '--proof-only' in sys.argv:
        print(hashes['trial'],paths['trial'].stat().st_size,flush=True)
        continue

    def pair(index):
        order=('base','trial') if index%2==0 else ('trial','base')
        rows=[dict(encode(v,True),round=index) for v in order]
        assert all(row['hash']==hashes[row['tool']] for row in rows)
        return rows

    rounds,dispositions=run_rounds(5,pair,wait=10)
    capture.append(dict(fixture=fixture,level=level,samples=[row for group in rounds for row in group],dispositions=dispositions))
    (out/'capture.json').write_text(json.dumps(capture,indent=2)+'\n')
