from pathlib import Path
import json,os,subprocess,sys,time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/photo-predictor-arm64"
baseline=root/".work/tmp/webp-parity/photo-sampled-cache"
inputs=root/".work/tmp/webp-parity/l1-neighborhood-current/inputs"
pin=root/".work/tmp/webp-parity/linux-arm64-reference/libwebp-1.6.0-linux-aarch64/bin"
def samples(p):
    head,pixels=p.read_bytes().split(b"ENDHDR\n",1)
    fields=tuple(line for line in head.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL ")))
    return fields,pixels
capture=[]
for mode in ("one","default"):
    env=dict(os.environ,LC_ALL="C")
    env.pop("RAYON_NUM_THREADS",None)
    env.update(WEBP_PHOTO_COMPOSITION="4-5-sg-quick",WEBP_PHOTO_SAMPLE="1",WEBP_PHOTO_PARSE="literal")
    env.pop("WEBP_PHOTO_CACHE",None)
    os.sched_setaffinity(0, {0} if mode=="one" else {0, 1, 2, 3})
    if mode=="one":
        env["RAYON_NUM_THREADS"]="1"
    for fixture in ("photo-01","coffee","camera","texture-18") if mode=="one" else ("photo-01",):
        src=inputs/f"{fixture}.source.pam"
        original=samples(src)
        keys=("trial","cwebp")
        targets={k:out/f"{fixture}-{k}.webp" for k in keys}
        def encode(key,timed):
            dst=targets[key]
            mt=["-mt"] if mode=="default" else []
            cmd=[pin/"cwebp","-quiet","-z","1","-exact",*mt,src,"-o",dst] if key=="cwebp" else [(baseline if key=="exhaustive" else out)/"target/dist/webp-pam-direct",src,"1",dst]
            if timed:
                cmd=["/usr/bin/time","-f","rss_kib=%M",*cmd]
            start=time.perf_counter_ns()
            settings=dict(env)
            settings["WEBP_PHOTO_CACHE_SAMPLE"]="8192"
            settings.pop("WEBP_PHOTO_PREDICTOR_FINALISTS",None)
            if key=="trial":
                settings["WEBP_PHOTO_PREDICTOR_FINALISTS"]="5"
            p=subprocess.run(cmd,env=settings,capture_output=True,check=True)
            wall=(time.perf_counter_ns()-start)*1e-9
            rss=next((int(line.split(b"=",1)[1])*1024 for line in p.stderr.splitlines() if line.startswith(b"rss_kib=")),None)
            assert not timed or rss is not None
            return {"tool":key,"wall":wall,"rss":rss,"bytes":dst.stat().st_size,"hash":sha256(dst)}
        proof={key:encode(key,False)["hash"] for key in keys}
        for dst in targets.values():
            pam=out/"decoded.pam"
            subprocess.run([pin/"dwebp",dst,"-pam","-o",pam],check=True,capture_output=True)
            assert original==samples(pam),fixture
        print(mode,fixture,flush=True)
        if "--proof-only" in sys.argv:
            for key, path in targets.items():
                print(key,path.stat().st_size,proof[key],flush=True)
            continue
        def pair(index):
            shift=index%len(keys)
            rows=[dict(encode(key,True),round=index) for key in keys[shift:]+keys[:shift]]
            assert all(row["hash"]==proof[row["tool"]] for row in rows)
            return rows
        samples_kept,dispositions=run_rounds(5,pair,wait=10)
        capture.append({"fixture":fixture,"mode":mode,"samples":[row for group in samples_kept for row in group],"dispositions":dispositions})
        (out/"capture.json").write_text(json.dumps(capture,indent=2)+"\n")
