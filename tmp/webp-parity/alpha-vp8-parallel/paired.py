from pathlib import Path
import json, os, subprocess, sys, time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/alpha-vp8-parallel"
inputs=root/".work/tmp/webp-parity/large-coverage-band"
cwebp=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/cwebp"
dwebp=cwebp.with_name("dwebp")
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
src=inputs/"mm-logo-alpha-baseline.pam"
tools={"base":out/"webp-alpha-reuse-summary/target/dist/webp-pam-direct",
       "trial":out/"webp-alpha-vp8-parallel/target/dist/webp-pam-direct",
       "m4":cwebp}
keys=tuple(tools)
paths={key:out/f"mac-{key}.webp" for key in keys}
def encode(key,timed):
    cmd=([tools[key],"-quiet","-q","55","-m","4","-exact","-alpha_q","100","-mt",src,"-o",paths[key]]
         if key=="m4" else [tools[key],src,"55",paths[key],"best-fast"])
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
assert proof["base"]==proof["trial"],proof
alpha=src.read_bytes().split(b"ENDHDR\n",1)[1][3::4]
for key,path in paths.items():
    decoded=subprocess.run([dwebp,path,"-pam","-o","-"],capture_output=True,check=True).stdout
    assert decoded.split(b"ENDHDR\n",1)[1][3::4]==alpha,key
def pair(index):
    shift=index%len(keys)
    order=keys[shift:]+keys[:shift]
    rows=[dict(encode(key,True),round=index) for key in order]
    assert all(row["sha256"]==proof[row["tool"]] for row in rows)
    return rows
samples,dispositions=run_rounds(6,pair,wait=10)
(out/"capture.json").write_text(json.dumps({"samples":[row for rows in samples for row in rows],
                                         "dispositions":dispositions},indent=2)+"\n")
