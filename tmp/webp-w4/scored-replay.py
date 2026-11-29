import json
import os
from pathlib import Path
import subprocess
import sys
import time

root, site, executable, references = (Path(value) for value in sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import OverlapWatch, sha256

fixtures = (
    ("corpus", "coffee.png"), ("corpus", "grass.png"), ("corpus", "large.png"),
    ("validation", "camera.png"), ("validation", "chelsea.png"),
    ("validation", "mm-logo-alpha.png"), ("validation", "photopea-ui.png"),
)
base = {**os.environ, "IMG_BENCH_BIN": os.environ["IMG_BENCH_BIN"],
        "IMG_BENCH_TOOLS": "img,cwebp", "IMG_BENCH_PEAK_CHILD_RSS": "1"}
accepted = []
for mode in ("single", "default"):
    for corpus, fixture in fixtures:
        name = f"w4-macos-{mode}-{Path(fixture).stem}"
        env = {**base, "IMG_BENCH_FIXTURES": fixture, "IMG_BENCH_OUTPUT_PREFIX": f"{name}-",
               "IMG_RESULTS_NAME": name + ".json"}
        if corpus == "validation":
            env["IMG_BENCH_CORPUS"] = "validation"
        else:
            env.pop("IMG_BENCH_CORPUS", None)
        if mode == "default":
            env["IMG_BENCH_DEFAULT_THREADS"] = "1"
        else:
            env.pop("IMG_BENCH_DEFAULT_THREADS", None)
        attempt = 0
        while True:
            attempt += 1
            print(f"{name}: attempt {attempt}", flush=True)
            with OverlapWatch() as watch:
                if watch.seen:
                    result = None
                else:
                    result = subprocess.run([executable, "run"], cwd=references, env=env,
                                            capture_output=True, text=True)
            if result is None or watch.seen:
                print(f"Build overlap: {watch.seen}", flush=True)
                time.sleep(20)
                continue
            if result.returncode == 0:
                break
            if "perf gate deferred" in result.stderr or "post-run perf gate failed" in result.stderr:
                print(result.stderr.strip(), flush=True)
                time.sleep(20)
                continue
            raise RuntimeError((name, result.stderr, result.stdout))
        report = site / "benchmarks/results" / env["IMG_RESULTS_NAME"]
        document = json.loads(report.read_text())
        records = document["records"]
        assert document["timingGate"] == "accepted" and len(records) == 30
        assert all(row["fixture"] == fixture and row["peakChildRssBytes"] > 0 for row in records)
        print(result.stdout.strip(), flush=True)
        accepted.append({"name": report.name, "sha256": sha256(report), "attempts": attempt})
        target = root / ".work/tmp/webp-w4/macos-scored-captures.json"
        pending = target.with_suffix(".tmp")
        pending.write_text(json.dumps(accepted, indent=2) + "\n")
        pending.replace(target)
