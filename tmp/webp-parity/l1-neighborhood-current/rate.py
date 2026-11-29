from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

root=Path(sys.argv[1])
out=root/".work/tmp/webp-parity/l1-neighborhood-current"
pin=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
cases=sorted((out/"inputs").glob("*.source.pam"))
assert len(cases)==13,len(cases)
def sample(path):
    header,body=path.read_bytes().split(b"ENDHDR\n",1)
    dims=tuple(line for line in header.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL ")))
    return dims,body
results={}
for source in cases:
    name=source.name.removesuffix(".source.pam")
    src=sample(source)
    values={}
    for key, level in (("base",1),("trial",0),("trial",1),("trial",2),("cwebp",1)):
        target=out/f"{name}-{key}-{level}.webp"
        cmd=([pin/"cwebp","-quiet","-z",str(level),"-exact","-mt",source,"-o",target]
             if key=="cwebp" else [out/key/"target/dist/webp-pam-direct",source,str(level),target])
        subprocess.run(cmd,env=env,check=True,capture_output=True)
        decoded=out/"decoded.pam"
        subprocess.run([pin/"dwebp",target,"-pam","-o",decoded],env=env,check=True,capture_output=True)
        actual=sample(decoded)
        assert actual==src,(name,key,level,actual[0],src[0])
        values[f"{key}{level}"]={"bytes":target.stat().st_size,"sha256":hashlib.sha256(target.read_bytes()).hexdigest()}
    results[name]=values
    print(name, {label:row["bytes"] for label,row in values.items()},flush=True)
    (out/"rate.json").write_text(json.dumps(results,indent=2)+"\n")
