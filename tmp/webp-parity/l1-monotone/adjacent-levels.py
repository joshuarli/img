from pathlib import Path
import hashlib, json, os, subprocess, sys, time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/l1-monotone"
prior=root/".work/tmp/webp-parity/l1-neighborhood-current"
pin=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
trial=out/"trial/target/dist/webp-pam-direct"
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
auto=("large","mm-logo-alpha","photopea-ui")
old=json.loads((prior/"rate.json").read_text())
def sample(path):
    header,body=path.read_bytes().split(b"ENDHDR\n",1)
    dims=tuple(line for line in header.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL ")))
    return dims,body
def decode_same(dest,original):
    decoded=out/"decoded.pam"
    subprocess.run([pin/"dwebp",dest,"-pam","-o",decoded],check=True,capture_output=True)
    assert sample(decoded)==original,dest
capture={}
for name in auto:
    source=out/"inputs"/f"{name}.source.pam"
    original=sample(source)
    sizes={}
    for level in (0,1,2):
        dest=out/f"{name}-l{level}.webp"
        subprocess.run([trial,source,str(level),dest],env=env,check=True,capture_output=True)
        decode_same(dest,original)
        sizes[level]={"bytes":dest.stat().st_size,"sha256":sha256(dest)}
    assert sizes[2]["bytes"]<=sizes[1]["bytes"]<=sizes[0]["bytes"],(name,sizes)
    assert sizes[0]==old[name]["trial0"],name
    assert sizes[1]["bytes"]==min(old[name]["trial0"]["bytes"],old[name]["trial1"]["bytes"]),name
    print(name,sizes,flush=True)
    capture[name]={"sizes":sizes}
(out/"sizes.json").write_text(json.dumps(capture,indent=2)+"\n")
for name in auto:
    source=out/"inputs"/f"{name}.source.pam"
    original=sample(source)
    sizes=capture[name]["sizes"]
    capture[name]["modes"]={}
    paths={key:out/f"{name}-timed-{key}.webp" for key in ("trial","cwebp")}
    for mode in ("one","default"):
        if mode=="one":
            env["RAYON_NUM_THREADS"]="1"
        else:
            env.pop("RAYON_NUM_THREADS",None)
        def one(key,timed):
            dest=paths[key]
            mt=["-mt"] if mode=="default" else []
            argv=[trial,source,"1",dest] if key=="trial" else [pin/"cwebp","-quiet","-z","1","-exact",*mt,source,"-o",dest]
            if timed:
                argv=["/usr/bin/time","-l",*argv]
            start=time.perf_counter_ns()
            result=subprocess.run(argv,env=env,capture_output=True,check=True)
            wall=(time.perf_counter_ns()-start)*1e-9
            rss=next((int(line.split()[0]) for line in result.stderr.splitlines()
                      if line.rstrip().endswith(b"maximum resident set size")),None)
            assert not timed or rss is not None
            return {"tool":key,"wall":wall,"rss":rss,"sha256":sha256(dest),"bytes":dest.stat().st_size}
        keys=("trial","cwebp")
        proof={key:one(key,False) for key in keys}
        for dest in paths.values():
            decode_same(dest,original)
        assert proof["trial"]["sha256"]==sizes[1]["sha256"],name
        def pair(index):
            order=keys if index%2==0 else keys[::-1]
            rows=[dict(one(key,True),round=index) for key in order]
            assert all(row["sha256"]==proof[row["tool"]]["sha256"] for row in rows)
            return rows
        samples,dispositions=run_rounds(5,pair,wait=10)
        capture[name]["modes"][mode]={"samples":[row for group in samples for row in group],
                                      "dispositions":dispositions}
        (out/"capture.json").write_text(json.dumps(capture,indent=2)+"\n")
