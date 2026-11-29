from pathlib import Path
import os,subprocess,sys
root=Path(sys.argv[1])
p=root/".work/tmp/webp-parity"
out=p/"lossless-photo-composition"
src=p/"l1-neighborhood-current/inputs"
pin=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
candidate=out/"target/dist/webp-pam-direct"
def sample(path):
    hdr,body=path.read_bytes().split(b"ENDHDR\n",1)
    return tuple(line for line in hdr.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL "))),body
for name in ("photo-01","texture-18","coffee","camera"):
    raw=src/f"{name}.source.pam"
    exact=sample(raw)
    for settings in ("reference","4-4-sg-full","4-5-sg-full","3-4-sg-full","4-4-raw-full","4-4-sg-quick"):
        env=dict(os.environ,WEBP_PHOTO_COMPOSITION=settings)
        path=out/f"{name}-{settings}.webp"
        cmd=[pin/"cwebp","-quiet","-z","1","-mt","-exact",raw,"-o",path] if settings=="reference" else [candidate,raw,"1",path]
        subprocess.run(cmd,env=env,check=True)
        decoded=out/"decoded.pam"
        subprocess.run([pin/"dwebp",path,"-pam","-o",decoded],check=True,capture_output=True)
        assert sample(decoded)==exact,(name,settings)
        print(name,settings,path.stat().st_size,flush=True)
