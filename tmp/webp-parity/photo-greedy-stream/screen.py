from pathlib import Path
import os,subprocess,sys
root=Path(sys.argv[1]); p=root/".work/tmp/webp-parity"
out=p/"photo-greedy-stream"; inputs=p/"l1-neighborhood-current/inputs"
dec=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
binary=out/"target/dist/webp-pam-direct"
def sample(path):
    hdr,pixels=path.read_bytes().split(b"ENDHDR\n",1)
    return tuple(line for line in hdr.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL "))),pixels
for name in ("photo-01","coffee","camera","texture-18"):
    src=inputs/f"{name}.source.pam"
    original=sample(src)
    for stride,cache in (("1",None),("2",None),("4",None),("2","7"),("2","9")):
        env=dict(os.environ,WEBP_PHOTO_COMPOSITION="4-4-sg-quick",WEBP_PHOTO_SAMPLE=stride)
        env.pop("WEBP_PHOTO_CACHE",None)
        if cache is not None:
            env["WEBP_PHOTO_CACHE"]=cache
        dst=out/f"{name}-s{stride}-c{cache}.webp"
        subprocess.run([binary,src,"1",dst],env=env,check=True)
        pam=out/"decoded.pam"
        subprocess.run([dec,dst,"-pam","-o",pam],check=True,capture_output=True)
        assert sample(pam)==original,(name,stride,cache)
        print(name,stride,cache,dst.stat().st_size,flush=True)
