import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

sys.dont_write_bytecode = True
root = Path.cwd()
sys.path.insert(0, str(root / "benchmarks/codecs"))
import evidence

work = root / ".work/tmp/webp-parity"
directory = work / "compact-score-default"
source_dir = work / "compact-batch-reference/inputs"
names = ("mm-logo-alpha-vp8l.webp", "photo-01-vp8l.webp", "synthetic-04-vp8l.webp")
tools = ("control", "default")
env = dict(os.environ, IMG_MEMORY_BUDGET="4294967296")
outputs = evidence.Store(directory / "measured")

def run_round(index):
    samples = []
    for label in tools if index % 2 == 0 else tools[::-1]:
        dest = directory / "measured" / label
        dest.mkdir(exist_ok=True)
        start = time.perf_counter()
        with subprocess.Popen(
            [directory / f"{label}-img", "optimize", *(source_dir / n for n in names),
             "--score", "95", "--effort", "fast", "--quiet", "--json", "-j", "2",
             "--out-dir", dest], env=env, stdout=subprocess.PIPE,
        ) as process:
            assert process.stdout is not None
            output = process.stdout.read()
            _, status, usage = os.wait4(process.pid, 0)
            process.returncode = os.waitstatus_to_exitcode(status)
            elapsed = time.perf_counter() - start
            assert process.returncode == 0, output
        report = json.loads(output)
        assert not report["failures"] and len(report["results"]) == len(names), report
        assert all(result["score"] >= 95 for result in report["results"]), report
        hashes = sorted((artifact.name, outputs.retain(artifact)[0]) for artifact in dest.glob("*.webp"))
        assert len(hashes) == len(names), hashes
        expected = sorted((artifact.name, evidence.sha256(artifact)) for artifact in (directory / "control").glob("*.webp"))
        assert hashes == expected, hashes
        samples.append({"label": label, "rss": usage.ru_maxrss, "wall": elapsed, "hashes": hashes})
    return samples

if evidence.host_busy():
    gated = False
    rounds = [run_round(index) for index in range(5)]
    dispositions = []
else:
    gated = True
    rounds, dispositions = evidence.run_rounds(5, run_round)

summary = {
    label: {
        "max_rss_mib": max(s["rss"] for pair in rounds for s in pair if s["label"] == label) / 2**20,
        "median_wall_seconds": statistics.median(s["wall"] for pair in rounds for s in pair if s["label"] == label) if gated else None,
    } for label in tools
}
report = dict(gated=gated, rounds=rounds, dispositions=dispositions, summary=summary)
(directory / "measure.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(summary))
