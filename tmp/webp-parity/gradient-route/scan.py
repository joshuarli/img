import json
import os
from pathlib import Path
import subprocess
import sys

root=Path(sys.argv[1])
scratch=root/".work/tmp/webp-parity"
out=scratch/"gradient-route"
source=scratch/"l1-neighborhood-current/inputs/large.source.pam"
bin=out/"target/dist/webp-pam-direct"
ref=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
original=source.read_bytes()
for cap in (4,8,16,32,64,128,256):
    webp=out/f"cap-{cap}.webp"
    env=dict(os.environ,WEBP_EXPERIMENTAL_GRADIENT_ROUTE="1",WEBP_GRADIENT_CHAIN_CAP=str(cap))
    subprocess.run([bin,source,"0",webp],env=env,check=True)
    decoded=subprocess.run([ref,webp,"-quiet","-pam","-o","-"],capture_output=True,check=True).stdout
    assert decoded==original, cap
    print(json.dumps(dict(cap=cap,bytes=webp.stat().st_size,exact=True)),flush=True)
