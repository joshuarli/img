from pathlib import Path
import json, struct, subprocess, sys
root=Path(sys.argv[1])
scratch=root/".work/tmp/webp-parity"
out=scratch/"alpha-frequency-palette"
dev=scratch/"l1-neighborhood-current/inputs"
trial=out/"target/dist/webp-pam-direct"
base=scratch/"alpha-serial-macos/target/dist/webp-pam-direct"
pin=root/".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
sources=[dev/f"{name}.source.pam" for name in ("mm-logo-alpha","synthetic-04","synthetic-12")]+sorted((out/"inputs").glob("*.pam"))
assert len(sources)==8
def chunks(path):
    data=path.read_bytes()
    pos=12
    values={}
    while pos+8<len(data):
        kind,size=struct.unpack_from("<4sI",data,pos)
        values[kind]=size
        pos+=8+size+(size&1)
    return values
def verify(src,dst):
    original=src.read_bytes().split(b"ENDHDR\n",1)[1][3::4]
    actual=subprocess.run([pin/"dwebp",dst,"-pam","-o","-"],check=True,capture_output=True).stdout.split(b"ENDHDR\n",1)[1][3::4]
    assert original==actual,(src,dst)
for src in sources:
    row=[]
    for key,binary in (("base",base),("trial",trial)):
        dst=out/f"{src.stem}-{key}.webp"
        subprocess.run([binary,src,"55",dst,"best-fast"],check=True)
        verify(src,dst)
        row.append((key,dst.stat().st_size,chunks(dst)[b"ALPH"]))
    print(src.stem,row,flush=True)
src=sources[0]
for quality in ("62","63","64","65","68"):
    dest=out/f"logo-rate-{quality}.webp"
    subprocess.run([trial,src,quality,dest,"best-rate"],check=True)
    verify(src,dest)
    doc=subprocess.run([root/"target/dist/img","compare",root/"benchmarks/corpus/validation/mm-logo-alpha.png",dest,"--json"],check=True,capture_output=True).stdout
    result=json.loads(doc)["results"][0]
    print(quality,result["score"],dest.stat().st_size,chunks(dest)[b"ALPH"],flush=True)
