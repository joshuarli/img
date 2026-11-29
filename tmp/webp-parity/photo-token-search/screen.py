from pathlib import Path
import os,subprocess,sys
root=Path(sys.argv[1]); p=root/".work/tmp/webp-parity"
out=p/"photo-token-search"; inputs=p/"l1-neighborhood-current/inputs"
dec=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
binary=out/"target/dist/webp-pam-direct"
def sample(path):
    hdr,pixels=path.read_bytes().split(b"ENDHDR\n",1)
    return tuple(line for line in hdr.splitlines() if line.startswith((b"WIDTH ",b"HEIGHT ",b"DEPTH ",b"MAXVAL "))),pixels
for name in ("photo-01","coffee","camera","texture-18"):
    src=inputs/f"{name}.source.pam"
    original=sample(src)
    for parser,bits,stride in (("literal",4,1),("literal",4,2),("literal",5,1),("literal",5,2),("rle",4,1),("rle",5,1)):
        env=dict(os.environ,WEBP_PHOTO_COMPOSITION=f"4-{bits}-sg-quick",
                 WEBP_PHOTO_SAMPLE=str(stride),WEBP_PHOTO_PARSE=parser)
        env.pop("WEBP_PHOTO_CACHE",None)
        dst=out/f"{name}-{parser}-b{bits}-s{stride}.webp"
        subprocess.run([binary,src,"1",dst],env=env,check=True)
        pam=out/"decoded.pam"
        subprocess.run([dec,dst,"-pam","-o",pam],check=True,capture_output=True)
        assert sample(pam)==original,(name,parser,bits,stride)
        print(name,parser,bits,stride,dst.stat().st_size,flush=True)
