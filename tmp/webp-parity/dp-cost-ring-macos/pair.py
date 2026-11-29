import json
import os
from pathlib import Path
import subprocess
import sys
import time

root, out, refs, dwebp = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
tools = {label: out / label / "bin" for label in ("baseline", "candidate")}
environment = {**os.environ, "LC_ALL": "C"}
environment.pop("RAYON_NUM_THREADS", None)
capture = {"tools": {tool: sha256(path) for tool, path in tools.items()},
           "dwebp": sha256(dwebp), "threads": "default", "cases": []}
cases = [
    ("coffee", 6, refs / "linux-arm64-reference/coffee-linux.pam"),
    ("large", 1, refs / "chain-count/large-baseline.pam"),
    ("photopea-ui", 1, refs / "chain-count/photopea-ui-baseline.pam"),
    ("mm-logo-alpha", 1, refs / "chain-count/mm-logo-alpha-baseline.pam"),
]
for name, level, source in cases:
    print(name, level, flush=True)
    encoded = out / f"{name}-current.webp"
    for path in tools.values():
        subprocess.run([path, source, str(level), encoded], env=environment, check=True)
        proof = out / f"{name}-{path.parent.name}.webp"
        encoded.rename(proof)
    originals = [out / f"{name}-{tool}.webp" for tool in tools]
    expected = sha256(originals[0])
    assert sha256(originals[1]) == expected
    independent = out / f"{name}-checked.pam"
    subprocess.run([dwebp, originals[1], "-pam", "-o", independent], capture_output=True, check=True)
    assert sha256(independent) == sha256(source)

    def pair(index):
        order = list(tools) if index % 2 == 0 else list(reversed(tools))
        samples = []
        for label in order:
            start = time.perf_counter_ns()
            result = subprocess.run(["/usr/bin/time", "-l", tools[label], source, str(level), encoded],
                                    capture_output=True, text=True, check=True, env=environment)
            wall = (time.perf_counter_ns() - start) / 1e9
            assert sha256(encoded) == expected
            rss = next(int(line.split()[0]) for line in result.stderr.splitlines()
                       if line.rstrip().endswith("maximum resident set size"))
            samples.append({"round": index, "tool": label, "wall": wall, "rss": rss})
        return samples

    kept, dispositions = run_rounds(5, pair)
    capture["cases"].append({"source": name, "level": level, "hash": expected,
                             "dispositions": dispositions,
                             "samples": [item for pair in kept for item in pair]})
    tmp = out / "capture.tmp"
    tmp.write_text(json.dumps(capture, indent=2) + "\n")
    tmp.replace(out / "timed.json")
