import json
import os
from pathlib import Path
import subprocess
import sys

root, sweep_path, timing_path, out = (Path(value) for value in sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import sha256

sweep = json.loads(sweep_path.read_text())
timing = json.loads(timing_path.read_text())
assert timing["sweep"] == sha256(sweep_path)
env = dict(os.environ)
if sweep["threads"] == "single":
    env["RAYON_NUM_THREADS"] = "1"
else:
    env.pop("RAYON_NUM_THREADS", None)
cases = {(row["source"], row["tool"], row["quality"]) for row in timing["samples"]}
out.mkdir(parents=True, exist_ok=False)
result = []
for cell in sweep["cells"]:
    source = cell["source"]
    assert sha256(source) == sweep["fixtures"][source]
    for label, points in cell["points"].items():
        for point in points:
            key = (source, label, point["quality"])
            if key not in cases:
                continue
            assert sha256(point["command"][0]) == sweep["tools"][label]
            samples = []
            output = out / "sample.webp"
            command = [str(output) if word == point["output"] else word for word in point["command"]]
            for _ in range(3):
                output.unlink(missing_ok=True)
                measured = subprocess.run(["/usr/bin/time", "-f", "%M", "--", *command],
                                          env=env, check=True, text=True, capture_output=True)
                samples.append(int(measured.stderr.strip().splitlines()[-1]) * 1024)
                assert sha256(output) == point["sha256"]
            result.append({"source": source, "tool": label, "quality": point["quality"],
                           "bytes": samples})
    print(f"Measured peak RSS on {Path(source).name}", flush=True)
assert len(result) == len(cases)
(out / "rss.json").write_text(json.dumps(result, indent=2) + "\n")
