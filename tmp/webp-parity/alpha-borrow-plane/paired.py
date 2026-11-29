from pathlib import Path
import json, os, subprocess, sys, time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/alpha-borrow-plane"
src=root/".work/tmp/webp-parity/large-coverage-band/mm-logo-alpha-baseline.pam"
dwebp=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
capture={"cases":[]}
for filter_mode in ("best-none","best"):
    keys=("base","trial")
    paths={k:out/f"{filter_mode}-{k}.webp" for k in keys}
    def encode(key, timed):
        cmd=[out/key/"target/dist/webp-pam-direct",src,"55",paths[key],filter_mode]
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
    assert len(set(proof.values()))==1,(filter_mode,proof)
    decoded=subprocess.run([dwebp,paths["trial"],"-pam","-o","-"],capture_output=True,check=True).stdout
    assert decoded.split(b"ENDHDR\n",1)[1][3::4]==src.read_bytes().split(b"ENDHDR\n",1)[1][3::4]
    def pair(index):
        order=keys if index%2==0 else keys[::-1]
        samples=[dict(encode(key,True),round=index) for key in order]
        assert all(s["sha256"]==proof[s["tool"]] for s in samples)
        return samples
    kept,dispositions=run_rounds(5,pair,wait=10)
    capture["cases"].append({"filter":filter_mode,"samples":[x for rows in kept for x in rows],
                             "dispositions":dispositions})
    (out/"capture.json").write_text(json.dumps(capture,indent=2)+"\n")

