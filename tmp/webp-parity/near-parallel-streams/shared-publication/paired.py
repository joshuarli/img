from pathlib import Path
import hashlib, json, os, subprocess, sys, tempfile, time

root, trial, out = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
source = root / "benchmarks/corpus/validation/photopea-ui.png"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/cwebp"
expected = out.parent / "against-cwebp"
proof = {name: sha256(expected / f"photopea-ui-{name}.webp") for name in ("candidate", "reference")}
capture = {"fixture": "photopea-ui", "source_sha256": sha256(source), "outputs": proof, "cases": []}

def publish(data, destination):
    with tempfile.NamedTemporaryFile(dir=out, prefix="staged-", delete=False) as file:
        pending = Path(file.name)
        file.write(data)
        file.flush()
        os.fsync(file.fileno())
    try:
        os.link(pending, destination)
    finally:
        pending.unlink()
    fd = os.open(out, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)

for threads in ("default", "1"):
    print(threads, flush=True)
    env = dict(os.environ, LC_ALL="C")
    env.pop("RAYON_NUM_THREADS", None)
    if threads == "1":
        env["RAYON_NUM_THREADS"] = "1"
    tools = {
        "candidate": [trial, "convert", source, "--format", "webp", "--lossless",
                      "--effort", "fast", "--quiet", "-o", "-"],
        "reference": [reference, "-quiet", "-z", "1", "-exact",
                      *([] if threads=="1" else ["-mt"]), source, "-o", "-"],
    }

    def run(key):
        destination = out / f"{key}.webp"
        destination.unlink(missing_ok=True)
        start = time.perf_counter_ns()
        result = subprocess.run(["/usr/bin/time", "-l", *tools[key]], env=env,
                                capture_output=True, check=True)
        publish(result.stdout, destination)
        wall = (time.perf_counter_ns() - start) * 1e-9
        digest = hashlib.sha256(result.stdout).hexdigest()
        assert digest == proof[key] == sha256(destination), (key, digest, result.stderr)
        rss = next(int(line.split()[0]) for line in result.stderr.splitlines()
                   if line.rstrip().endswith(b"maximum resident set size"))
        return {"tool": key, "wall": wall, "rss": rss, "sha256": digest,
                "bytes": len(result.stdout)}

    def pair(index):
        order = list(tools) if index % 2 == 0 else list(reversed(tools))
        return [dict(run(key), round=index) for key in order]

    kept, dispositions = run_rounds(5, pair, wait=10)
    capture["cases"].append({"threads": threads, "samples": [x for group in kept for x in group],
                             "dispositions": dispositions})
    (out / "capture.json").write_text(json.dumps(capture, indent=2) + "\n")
