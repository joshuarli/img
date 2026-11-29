import json
import os
from pathlib import Path
import subprocess
import sys
import time

root=Path(sys.argv[1])
sys.path.insert(0, str(root/"benchmarks/codecs"))
from evidence import run_rounds, sha256
scratch=root/".work/tmp/webp-parity"
out=scratch/"alpha-longer-neighbors"
reference=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
source=scratch/"l1-neighborhood-current/inputs/mm-logo-alpha.source.pam"
png=root/"benchmarks/corpus/validation/mm-logo-alpha.png"
binary=out/"target/dist/webp-pam-direct"
observed=[]
rss_only = "--rss-only" in sys.argv
output = out / ("memory.json" if rss_only else "timing.json")
for mode in ("one","default"):
    dest=dict(trial=out/f"timed-{mode}-trial.webp", reference=out/f"timed-{mode}-reference.webp")
    env=dict(os.environ)
    env.pop("RAYON_NUM_THREADS",None)
    if mode=="one":
        env["RAYON_NUM_THREADS"]="1"
    trial=dict(env,WEBP_ALPHA_META_BITS="6", WEBP_ALPHA_CACHE_BITS="0",
               WEBP_LOSSY_UV_DC="-7", WEBP_LOSSY_UV_AC="-4")
    commands={"trial": (trial,[binary,source,"60",dest["trial"],"best-rate"]),
              "reference": (env,[reference/"cwebp","-quiet","-m","6","-q","54","-exact",
                                 *(("-mt",) if mode=="default" else ()),source,"-o",dest["reference"]])}
    def encode(key, timed):
        env, cmd=commands[key]
        start=time.perf_counter_ns()
        proc=subprocess.run((["/usr/bin/time","-l"] if timed else [])+cmd,env=env,
                            capture_output=True,check=True,timeout=120)
        return {"tool":key,"wall":(time.perf_counter_ns()-start)*1e-9,
                "rss":next((int(line.split()[0]) for line in proc.stderr.splitlines()
                           if b"maximum resident set size" in line),None),
                "bytes":dest[key].stat().st_size,"sha256":sha256(dest[key])}
    preflight={key:encode(key,False) for key in commands}
    original=source.read_bytes().split(b"ENDHDR\n",1)[1][3::4]
    for key,path in dest.items():
        decoded=subprocess.run([reference/"dwebp",path,"-quiet","-pam","-o","-"],capture_output=True,check=True).stdout
        assert decoded.split(b"ENDHDR\n",1)[1][3::4]==original,path
        score=subprocess.run([root/"target/dist/img","compare",png,path,"--json"],capture_output=True,check=True).stdout
        preflight[key]["score"]=json.loads(score)["results"][0]["score"]
    assert [preflight[key]["bytes"] for key in ("trial","reference")]==[61006,61054],preflight
    def pair(index):
        order=("trial","reference") if index%2==0 else ("reference","trial")
        result=[dict(encode(key,True),round=index) for key in order]
        assert all(row["rss"] is not None and row["sha256"]==preflight[row["tool"]]["sha256"] for row in result)
        return result
    if rss_only:
        kept = [pair(i) for i in range(5)]
        dispositions = [{"disposition": "peak RSS only"}] * len(kept)
        for row in (sample for group in kept for sample in group):
            del row["wall"]
    else:
        kept, dispositions=run_rounds(5,pair,wait=10)
    observed.append(dict(mode=mode,fixture="logo",samples=[x for group in kept for x in group],
                         preflight=preflight,dispositions=dispositions))
    output.write_text(json.dumps(observed,indent=2)+"\n")
