from pathlib import Path
import json, os, subprocess, sys, time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/vp8-flat-stock"
inputs=root/".work/tmp/webp-parity/large-coverage-band"
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
sources={name:inputs/f"{name}-baseline.pam" for name in ("large","mm-logo-alpha","photopea-ui")}
sources["coffee"]=root/".work/tmp/webp-parity/dp-cost-ring-macos/coffee-checked.pam"
capture={"cases":[]}
for name,src in sources.items():
    print(name,flush=True)
    keys=("base","trial")
    paths={k:out/f"{name}-{k}.vp8" for k in keys}
    def encode(key,timed):
        cmd=[out/key/"target/dist/webp-pam-direct",src,"55",paths[key],"vp8-only"]
        if timed:
            cmd=["/usr/bin/time","-l",*cmd]
        start=time.perf_counter_ns()
        p=subprocess.run(cmd,env=env,capture_output=True,check=True)
        wall=(time.perf_counter_ns()-start)*1e-9
        rss=next((int(line.split()[0]) for line in p.stderr.splitlines()
                  if line.rstrip().endswith(b"maximum resident set size")),None)
        assert not timed or rss is not None
        return {"tool":key,"sha256":sha256(paths[key]),"wall":wall,"rss":rss}
    proof={key:encode(key,False)["sha256"] for key in keys}
    assert len(set(proof.values()))==1,(name,proof)
    def pair(index):
        order=keys if index%2==0 else keys[::-1]
        samples=[dict(encode(key,True),round=index) for key in order]
        assert all(s["sha256"]==proof[s["tool"]] for s in samples)
        return samples
    kept,dispositions=run_rounds(5,pair,wait=10)
    capture["cases"].append({"fixture":name,"source":sha256(src),"samples":[x for rows in kept for x in rows],
                             "dispositions":dispositions})
    (out/"capture.json").write_text(json.dumps(capture,indent=2)+"\n")

