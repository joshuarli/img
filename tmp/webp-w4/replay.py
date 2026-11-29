import argparse
import itertools
import json
import os
from pathlib import Path
import platform
import random
import subprocess
import sys
import time

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("sweep", type=Path)
    parser.add_argument("work", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(args.root / "benchmarks/codecs"))
    from evidence import discarded, run_rounds, sha256

    sweep = json.loads(args.sweep.read_text())
    fixtures = sweep["fixtures"]
    for source, digest in fixtures.items():
        assert sha256(source) == digest, source
    env = os.environ.copy()
    if sweep["threads"] == "single":
        env["RAYON_NUM_THREADS"] = "1"
    else:
        env.pop("RAYON_NUM_THREADS", None)
    if env.get("BENCH_GATE") == "0":
        raise SystemExit("Direct WebP timing requires the host load gate")
    cases = []
    for index, cell in enumerate(sweep["cells"]):
        qualities = {label: set() for label in cell["points"]}
        for match in cell["matched"].values():
            if not match["img-direct"]:
                continue
            for label in ("cwebp-m4", "cwebp-m6"):
                if match[label]:
                    for competitor in ("img-direct", label):
                        qualities[competitor].update(match[competitor]["qualities"])
        for label, levels in qualities.items():
            points = {point["quality"]: point for point in cell["points"][label]}
            for quality in sorted(levels):
                point = points[quality]
                assert point["score"] is not None and point["exit"] == 0
                cases.append((index, label, point))
    if not cases:
        raise SystemExit("No pairs bracket an equivalent score")
    assert {label for _, label, _ in cases} >= {"img-direct"}
    for label, points in itertools.groupby(sorted(cases, key=lambda case: case[1]), key=lambda case: case[1]):
        paths = {point["command"][0] for _, _, point in points}
        assert len(paths) == 1 and sha256(next(iter(paths))) == sweep["tools"][label]
    args.work.mkdir(parents=True, exist_ok=False)

    def run_round(index, source):
        samples = []
        selected = [case for case in cases if case[0] == source]
        selected.sort(key=lambda case: (case[2]["quality"], case[1]))
        if index % 2:
            selected.reverse()
        for _, label, point in selected:
            destination = args.work / f"{source}-{label}-{point['quality']}.webp"
            destination.unlink(missing_ok=True)
            command = [str(destination) if item == point["output"] else item for item in point["command"]]
            assert command != point["command"]
            start = time.perf_counter()
            with subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, env=env) as process:
                error = process.stderr.read()
                _, status, resource = os.wait4(process.pid, 0)
                process.returncode = os.waitstatus_to_exitcode(status)
                wall = time.perf_counter() - start
                if process.returncode != 0:
                    raise RuntimeError((command, error.decode(errors="replace")))
            digest = sha256(destination)
            if digest != point["sha256"]:
                raise RuntimeError(f"Timed encode differs from scored output: {command!r}")
            rss = resource.ru_maxrss if sys.platform == "darwin" else 1024 * resource.ru_maxrss
            samples.append({"round": index, "source": sweep["cells"][source]["source"],
                            "tool": label, "quality": point["quality"], "score": point["score"],
                            "sha256": digest, "bytes": point["bytes"], "wall": wall,
                            "peak_rss_bytes": rss})
        return samples

    result = {"platform": platform.platform(), "sweep": sha256(args.sweep),
              "rounds": 5, "discarded_rounds": 0, "dispositions": [], "samples": []}
    by_source = sorted({source for source, _, _ in cases})
    random.Random(0).shuffle(by_source)
    for source in by_source:
        name = sweep["cells"][source]["source"]
        print(f"Paired direct lossy timing for {Path(name).name}", flush=True)
        kept, dispositions = run_rounds(5, lambda index: run_round(index, source))
        result["discarded_rounds"] += discarded(dispositions)
        result["dispositions"].extend({**entry, "source": name} for entry in dispositions)
        result["samples"].extend(sample for batch in kept for sample in batch)
        (args.work / "progress.json").write_text(json.dumps(result, indent=2) + "\n")
    (args.work / "progress.json").rename(args.work / "timed.json")


if __name__ == "__main__":
    main()
