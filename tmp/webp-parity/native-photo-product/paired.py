from pathlib import Path
import json, os, shutil, subprocess, sys, time

root,out=map(Path,sys.argv[1:])
sys.path.insert(0,str(root/'benchmarks/codecs'))
from evidence import gated,run_rounds,sha256
assert gated()
tool=out/'target/dist/img'
source=out/'inputs/photo-01-vp8l.webp'
expected={variant:sha256(Path(json.loads((out/f'{variant}.json').read_text())['results'][0]['output']))
          for variant in ('base','trial')}
environment=dict(os.environ,LC_ALL='C',IMG_MEMORY_BUDGET='4294967296')
for key in list(environment):
    if key.startswith('WEBP_PHOTO_') or key=='RAYON_NUM_THREADS':
        environment.pop(key)
settings={'base':environment,'trial':dict(environment,WEBP_PHOTO_COMPOSITION='4-5-sg-quick',
    WEBP_PHOTO_SAMPLE='1',WEBP_PHOTO_PARSE='literal',WEBP_PHOTO_CACHE_SAMPLE='8192',
    WEBP_PHOTO_PREDICTOR_MASK='6146',WEBP_PHOTO_MULTIPLIER_STEP='64')}
destination=out/'timed'
destination.mkdir(exist_ok=True)

def encode(variant,index):
    dest=destination/variant
    if dest.exists():
        shutil.rmtree(dest)
    cmd=['/usr/bin/time','-l',tool,'optimize',source,'--out-dir',dest,
         '--score','95','--effort','fast','-j','1','--quiet','--json']
    start=time.perf_counter_ns()
    process=subprocess.run(cmd,env=settings[variant],capture_output=True,check=True,timeout=240)
    wall=(time.perf_counter_ns()-start)*1e-9
    result=json.loads(process.stdout)['results'][0]
    digest=sha256(Path(result['output']))
    assert result['score']==100 and digest==expected[variant],result
    rss=next(int(line.split()[0]) for line in process.stderr.splitlines()
             if line.rstrip().endswith(b'maximum resident set size'))
    return dict(round=index,tool=variant,wall=wall,rss=rss,bytes=result['outputBytes'],hash=digest)

def pair(index):
    order=('base','trial') if index%2==0 else ('trial','base')
    return [encode(variant,index) for variant in order]

pairs,dispositions=run_rounds(5,pair,wait=10)
(out/'capture.json').write_text(json.dumps({'source':sha256(source),'expected':expected,
    'samples':[row for pair in pairs for row in pair],'dispositions':dispositions},indent=2)+'\n')
