import json
import os
from pathlib import Path
import subprocess
import sys
import time

repo, out = map(Path, sys.argv[1:])
sys.path.insert(0, str(repo / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
tools = {tool: out / "macos" / tool for tool in ("baseline", "candidate")}
environment = {**os.environ, "LC_ALL": "C"}
environment.pop("RAYON_NUM_THREADS", None)
data = {"threads": "default", "tools": {name: sha256(path) for name, path in tools.items()}, "cases": []}

for label in ("photopea-ui-vp8l", "mm-logo-alpha-vp8l"):
    source = out.parent / f"score-reference/inputs/{label}.webp"
    dest = out / "macos" / "winner.webp"
    print(label, flush=True)
    expected = None

    def pair(index):
        global expected
        order = list(tools) if index % 2 == 0 else list(reversed(tools))
        samples = []
        for tool in order:
            dest.unlink(missing_ok=True)
            start = time.perf_counter_ns()
            result = subprocess.run(["/usr/bin/time", "-l", tools[tool], "optimize", source,
                                     "--score", "95", "--effort", "fast", "--quiet", "-o", dest],
                                    check=True, capture_output=True, text=True, env=environment)
            wall = (time.perf_counter_ns() - start) / 1e9
            digest = sha256(dest)
            if expected is None:
                expected = digest
            assert digest == expected, (tool, label)
            rss = next(int(line.split()[0]) for line in result.stderr.splitlines()
                       if line.rstrip().endswith("maximum resident set size"))
            samples.append({"tool": tool, "round": index, "wall": wall,
                            "peakRssBytes": rss, "sha256": digest})
        return samples

    kept, dispositions = run_rounds(5, pair)
    data["cases"].append({"fixture": label, "sourceSha256": sha256(source), "score": 95,
                          "dispositions": dispositions,
                          "samples": [sample for pair in kept for sample in pair]})
    temporary = out / "macos" / "capture.tmp"
    temporary.write_text(json.dumps(data, indent=2) + "\n")
    temporary.replace(out / "macos" / "paired.json")
