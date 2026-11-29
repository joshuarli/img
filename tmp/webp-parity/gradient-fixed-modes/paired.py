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
out=scratch/"gradient-fixed-modes"
reference=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
source=scratch/"l1-neighborhood-current/inputs/large.source.pam"
binary=out/"target/dist/webp-pam-direct"
expected=sha256(out/"g7-raw-4096-optimal.webp")
rows=[]
for mode in ("one","default"):
    dest=dict(trial=out/f"timed-{mode}-trial.webp", reference=out/f"timed-{mode}-reference.webp")
    env=dict(os.environ)
    env.pop("RAYON_NUM_THREADS",None)
    if mode=="one":
        env["RAYON_NUM_THREADS"]="1"
    trial=dict(env,WEBP_PHOTO_PREDICTOR_CONTEXT="0", WEBP_PHOTO_CONTEXT_MODE_MASK="4096",
               WEBP_PHOTO_COMPOSITION="7-0-raw",WEBP_PHOTO_PARSE="optimal", WEBP_PHOTO_CACHE="0",
               WEBP_PHOTO_META_BITS="0")
    commands={"trial": (trial,[binary,source,"1",dest["trial"]]),
              "reference": (env,[reference/"cwebp","-quiet","-z","9","-exact",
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
    preflight={key:encode(key,False)["sha256"] for key in commands}
    assert preflight["trial"]==expected
    original=source.read_bytes()
    for path in dest.values():
        decoded=subprocess.run([reference/"dwebp",path,"-quiet","-pam","-o","-"],capture_output=True,check=True).stdout
        assert decoded==original,path
    def pair(index):
        order=("trial","reference") if index%2==0 else ("reference","trial")
        result=[dict(encode(key,True),round=index) for key in order]
        assert all(row["rss"] is not None and row["sha256"]==preflight[row["tool"]] for row in result)
        return result
    kept, dispositions=run_rounds(5,pair,wait=10)
    rows.append(dict(mode=mode,fixture="large",samples=[x for group in kept for x in group],
                     dispositions=dispositions))
    (out/"timing.json").write_text(json.dumps(rows,indent=2)+"\n")
