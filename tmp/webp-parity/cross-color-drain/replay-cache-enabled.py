import argparse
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
    parser.add_argument("capture", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("tools", nargs="+")
    parser.add_argument("--level", type=int, choices=(1, 6, 9))
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--threads", choices=("single", "default"), default="single")
    args = parser.parse_args()
    sys.path.insert(0, str(args.root / "benchmarks/codecs"))
    from evidence import discarded, run_rounds, sha256

    pending = (
        (".work/tmp/webp-w4/sweep-prep.log", "sweep-prep-finished"),
        (".work/tmp/webp-w4/workflow-preflight.log", "workflow-preflight-finished"),
        (".work/tmp/c7-avif-final-trellis/preflight.log", "preflight-finished"),
        (".work/tmp/c7-avif-final-trellis/timing.log", "timing-finished"),
    )
    for log, marker in pending:
        started = args.root / log
        finished = started.with_name(marker)
        while started.exists() and not finished.exists():
            time.sleep(15)

    capture = json.loads(args.capture.read_text())
    assert "current" in args.tools
    assert len(args.tools) == len(set(args.tools)) >= 2
    assert len(capture["cells"]) == 21
    if args.level is not None:
        capture["cells"] = [cell for cell in capture["cells"] if cell["level"] == args.level]
    for source, digest in capture["fixtures"].items():
        assert sha256(source) == digest, source
    executables = {}
    for cell in capture["cells"]:
        selected = [item for item in cell["outputs"] if item["tool"] in args.tools]
        assert {item["tool"] for item in selected} == set(args.tools)
        for item in selected:
            assert item["exact"]
            executable = item["command"][0]
            assert executables.setdefault(item["tool"], executable) == executable
    for tool, executable in executables.items():
        assert sha256(executable) == capture["tools"][tool]

    if os.environ.get("BENCH_GATE") == "0":
        raise SystemExit("Direct lossless timing requires host-load checks")
    env = os.environ.copy()
    if args.threads == "single":
        env["RAYON_NUM_THREADS"] = "1"
    else:
        env.pop("RAYON_NUM_THREADS", None)
    args.work.mkdir(parents=True, exist_ok=args.resume)
    progress = args.work / "progress.json"
    prior_progress = json.loads(progress.read_text()) if args.resume else None
    if prior_progress:
        assert prior_progress["capture"] == sha256(args.capture)
        assert prior_progress["threads"] == args.threads
        assert set(args.tools) <= set(prior_progress["tools"])
    active = list(args.tools)
    ruled_out = {}
    candidates = set(args.tools) - {"current", "cwebp"}
    if candidates and args.level is not None:
        for prior_level in (level for level in (1, 6, 9) if level < args.level):
            prior_result = args.work.parent / f"single-l{prior_level}" / "timed.json"
            prior = json.loads(prior_result.read_text())
            ruled_out.update(prior["ruled_out"])
    if prior_progress:
        ruled_out.update(prior_progress["ruled_out"])
    active = [tool for tool in active if tool not in ruled_out]

    def run_round(index, cell):
        samples = []
        for tool in (active if index % 2 == 0 else active[::-1]):
            item = next(item for item in cell["outputs"] if item["tool"] == tool)
            stem = Path(cell["source"]).stem
            output = args.work / f"{stem}-l{cell['level']}-{tool}.webp"
            output.unlink(missing_ok=True)
            command = [*item["command"][:-1], str(output)]
            if tool == "cwebp" and args.threads == "default" and capture["threads"] == "single":
                command.insert(1, "-mt")
            start = time.perf_counter()
            with subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, env=env) as process:
                error = process.stderr.read()
                _, status, resource = os.wait4(process.pid, 0)
                process.returncode = os.waitstatus_to_exitcode(status)
                wall = time.perf_counter() - start
                if process.returncode != 0:
                    raise RuntimeError((command, error.decode(errors="replace")))
            digest = sha256(output)
            if digest != item["sha256"]:
                raise RuntimeError(f"Timed encode differs from the exact-decode proof: {command!r}")
            rss = resource.ru_maxrss if sys.platform == "darwin" else 1024 * resource.ru_maxrss
            samples.append({"round": index, "source": cell["source"], "level": cell["level"],
                            "tool": tool, "sha256": digest, "bytes": item["bytes"],
                            "wall": wall, "peak_rss_bytes": rss})
        return samples

    result = {"platform": platform.platform(), "threads": args.threads,
              "capture": sha256(args.capture), "tools": args.tools, "rounds": 5,
              "discarded_rounds": 0, "dispositions": [], "samples": [], "ruled_out": ruled_out}
    complete = set()
    if prior_progress:
        result = prior_progress
        result["ruled_out"] = ruled_out
        for sample in result["samples"]:
            complete.add((sample["source"], sample["level"]))
    cache_disabled = {"large.png", "mm-logo-alpha.png"}
    cells = [
        cell for cell in capture["cells"]
        if cell["level"] == 1 or Path(cell["source"]).name not in cache_disabled
    ]
    random.Random(0).shuffle(cells)
    cells.sort(key=lambda cell: cell["level"] == 9 and Path(cell["source"]).name == "photopea-ui.png")
    for cell in cells:
        if (cell["source"], cell["level"]) in complete:
            continue
        print(f"Paired timing for {Path(cell['source']).name} L{cell['level']}", flush=True)
        kept, dispositions = run_rounds(5, lambda index: run_round(index, cell))
        result["discarded_rounds"] += discarded(dispositions)
        result["dispositions"].extend(
            {**entry, "source": cell["source"], "level": cell["level"]} for entry in dispositions
        )
        result["samples"].extend(sample for batch in kept for sample in batch)
        paired = [{sample["tool"]: sample for sample in batch} for batch in kept]
        for tool in sorted(candidates.intersection(active)):
            wall = [batch[tool]["wall"] / batch["current"]["wall"] for batch in paired]
            rss = [batch[tool]["peak_rss_bytes"] / batch["current"]["peak_rss_bytes"] for batch in paired]
            if min(wall) > 1.05 or min(rss) > 1.10:
                ruled_out[tool] = {"source": cell["source"], "level": cell["level"],
                                  "wall_ratios": wall, "rss_ratios": rss}
                active.remove(tool)
                print(f"Removing {tool} after five paired budget failures", flush=True)
        staged = progress.with_suffix(".tmp")
        staged.write_text(json.dumps(result, indent=2) + "\n")
        staged.rename(progress)
    progress.rename(args.work / "timed.json")


if __name__ == "__main__":
    main()
