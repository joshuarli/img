from pathlib import Path
import json, os, subprocess, sys, time
root=Path(sys.argv[1])
sys.path.insert(0,str(root/"benchmarks/codecs"))
from evidence import gated,run_rounds,sha256
assert gated()
out=root/".work/tmp/webp-parity/alpha-serial-arm64"
mode=sys.argv[2]
os.sched_setaffinity(0,{0} if mode=="one" else {0,1,2,3})
results=out/mode
results.mkdir(exist_ok=True)
proof={"best-55.webp":"168fc5c36e44e19c1a0277875190f113354584b7a5b5c361b1baa5da20efd700","best-60.webp":"efc5923a7d79a6005a23c73a605ba581b7e19eb9458a63c36b1766936d33f981","m4-50.webp":"c4f7de402e61194dda2ed2e801d7ef43f25d3c394e1be784f4f52d1ffdf107ba","m4-55.webp":"c977d4f555b1358d65c5a106fed442c206c7544ca007532d45f9f1de12cba0fe","m6-50.webp":"4d656bfb23df4f2d64a917aaf9d001317b8162e4a36f7e227f070376ec03aa26","m6-55.webp":"803d4450af9473a8e962a95c1e7471df70adc7dc3969b40b2bd49bcd24e35ff0"}
ref=root/".work/tmp/webp-parity/linux-arm64-reference/libwebp-1.6.0-linux-aarch64/bin"
src=root/".work/tmp/webp-parity/large-coverage-band/mm-logo-alpha-baseline.pam"
alpha=src.read_bytes().split(b"ENDHDR\n",1)[1][3::4]
env=dict(os.environ,LC_ALL="C")
env.pop("RAYON_NUM_THREADS",None)
mt=[]
if mode=="one":
    env["RAYON_NUM_THREADS"]="1"
else:
    mt=["-mt"]
variants=(("best",55),("m4",50),("m6",50),("best",60),("m4",55),("m6",55))
def encode(case,timed):
    mode,quality=case
    key=f"{mode}-{quality}.webp"
    dest=results/key
    argv=([out/"target/aarch64-unknown-linux-musl/dist/webp-pam-direct",src,str(quality),dest,"best-fast"]
          if mode=="best" else
          [ref/"cwebp","-quiet","-q",str(quality),"-m",mode[1:],"-exact","-alpha_q","100",*mt,src,"-o",dest])
    if timed:
        argv=["/usr/bin/time","-f","rss_kib=%M",*argv]
    start=time.perf_counter_ns()
    p=subprocess.run(argv,capture_output=True,env=env,check=True)
    wall=(time.perf_counter_ns()-start)*1e-9
    actual=sha256(dest)
    assert actual==proof[key],(key,actual,proof[key])
    if not timed:
        decoded=subprocess.run([ref/"dwebp",dest,"-pam","-o","-"],capture_output=True,check=True).stdout
        assert decoded.split(b"ENDHDR\n",1)[1][3::4]==alpha,key
    rss=next((int(line.split(b"=",1)[1])*1024 for line in p.stderr.splitlines()
              if line.startswith(b"rss_kib=")),None)
    assert not timed or rss is not None
    return {"mode":mode,"quality":quality,"sha256":actual,"wall":wall,"rss":rss,"bytes":dest.stat().st_size}
for case in variants:
    encode(case,False)
def one(index):
    shift=index%len(variants)
    return [dict(encode(case,True),round=index) for case in variants[shift:]+variants[:shift]]
samples,dispositions=run_rounds(6,one,wait=10)
(results/"matched.json").write_text(json.dumps({"samples":[s for rows in samples for s in rows],
                                            "dispositions":dispositions},indent=2)+"\n")
