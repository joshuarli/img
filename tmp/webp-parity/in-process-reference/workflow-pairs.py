import json
import os
from pathlib import Path
import subprocess
import sys
import time

repo, out, harness, img = map(Path, sys.argv[1:])
sys.path.insert(0, str(repo / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
tools = {"img": img, "reference": out / "workflow-bin"}
assert sha256(img) == "e05f5f340cc9a8c9884ff3578bc9fee9f0d2173a65850568c2230f688fea3537"
environment = {**os.environ, "RAYON_NUM_THREADS": "1", "LC_ALL": "C"}
data = {"tools": {label: sha256(path) for label, path in tools.items()},
        "threads": 1, "cpus": sorted(os.sched_getaffinity(0)), "cases": []}
for name in ("ui-text-21-vp8", "coffee-vp8l"):
    source = harness / f".work/tmp/webp-optimize-inputs/{name}.webp"
    expected_capture = json.loads((harness / f"benchmarks/results/prepared-{name}.json").read_text())
    for score in ("80", "90", "95"):
        print(name, score, flush=True)
        expected = {
            label: sha256(harness / "benchmarks" / next(
                record["outputPath"] for record in expected_capture["records"]
                if record["target"] == float(score) and record["tool"] == public_label))
            for label, public_label in (("img", "img-optimize"), ("reference", "cwebp-search-optimize"))
        }
        dest = out / "paired-output.webp"
        rss_file = out / "current.rss"

        def run_pair(index):
            order = list(tools) if index % 2 == 0 else list(reversed(tools))
            samples = []
            for tool in order:
                dest.unlink(missing_ok=True)
                if tool == "img":
                    args = ["optimize", source, "--score", score, "--effort", "fast", "--quiet", "-o", dest]
                else:
                    args = ["optimize", source, score, "single", dest]
                start = time.perf_counter_ns()
                subprocess.run(["/usr/bin/time", "-f", "%M", "-o", rss_file, tools[tool], *args],
                               check=True, env=environment, capture_output=True)
                wall = (time.perf_counter_ns() - start) / 1e9
                assert sha256(dest) == expected[tool], (tool, name, score)
                samples.append({"tool": tool, "round": index, "wall": wall,
                                "bytes": dest.stat().st_size,
                                "peak_rss_bytes": int(rss_file.read_text()) * 1024})
            return samples

        kept, dispositions = run_rounds(5, run_pair)
        data["cases"].append({"fixture": name, "score": int(score), "input_sha256": sha256(source),
                              "output_sha256": expected, "dispositions": dispositions,
                              "samples": [sample for pair in kept for sample in pair]})
        tmp = out / "paired.tmp"
        tmp.write_text(json.dumps(data, indent=2) + "\n")
        tmp.replace(out / "workflow-pairs.json")
