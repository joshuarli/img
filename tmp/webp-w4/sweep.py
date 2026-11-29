import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("img", type=Path)
    parser.add_argument("cwebp", type=Path)
    parser.add_argument("verify", type=Path)
    parser.add_argument("sources", nargs="+", type=Path)
    parser.add_argument("--threads", choices=("single", "default"), default="single")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    sys.path.insert(0, str(args.root / "benchmarks/codecs"))
    from evidence import sha256, verify
    sys.path.insert(0, str(args.root / "benchmarks/codecs/jpeg"))
    from matching import bracket, interpolate

    programs = {"img-direct": args.img, "cwebp-m4": args.cwebp, "cwebp-m6": args.cwebp}
    for program in [*programs.values(), args.verify]:
        assert program.is_absolute() and os.access(program, os.X_OK), program
    version = subprocess.check_output([args.cwebp, "-version"], text=True).splitlines()[0]
    if version != "1.6.0":
        raise SystemExit(f"Expected cwebp 1.6.0, got {version}")
    env = os.environ.copy()
    if args.threads == "single":
        env["RAYON_NUM_THREADS"] = "1"
    else:
        env.pop("RAYON_NUM_THREADS", None)
    document = {
        "threads": args.threads,
        "tools": {label: sha256(path) for label, path in programs.items()},
        "verifier": sha256(args.verify),
        "fixtures": {str(path): sha256(path) for path in args.sources},
        "cells": [],
    }
    if args.check:
        print(f"Verified executables and {len(document['fixtures'])} input digests")
        return
    args.work.mkdir(parents=True, exist_ok=False)
    for index, source in enumerate(args.sources):
        points_by_tool = {}
        for label, executable in programs.items():
            points = []
            for quality in range(0, 101, 5):
                destination = args.work / f"{index}-{label}-{quality}.webp"
                if label == "img-direct":
                    command = [str(executable), "convert", str(source), "-o", str(destination),
                               "--format", "webp", "--quality", str(quality),
                               "--effort", "balanced", "--quiet"]
                else:
                    command = [str(executable), "-quiet", "-m", label[-1], "-q", str(quality),
                               "-exact", "-alpha_q", "100", "-metadata", "all"]
                    if args.threads == "default":
                        command.append("-mt")
                    command.extend([str(source), "-o", str(destination)])
                done = subprocess.run(command, capture_output=True, text=True, env=env)
                point = {"quality": quality, "command": command, "output": str(destination), "exit": done.returncode}
                if done.returncode == 0:
                    point.update(bytes=destination.stat().st_size, sha256=sha256(destination))
                else:
                    point["error"] = done.stderr.strip()
                points.append(point)

            claims = [(str(source), point["output"], "0")
                      for point in points if point["exit"] == 0]
            verdicts = verify(str(args.verify), claims)
            checked = iter(verdicts[claim] for claim in claims)
            for point in points:
                if point["exit"] == 0:
                    result = next(checked)
                    point["score"] = result["score"]
                    if result["error"] is not None:
                        point["error"] = result["error"]
            points_by_tool[label] = points
        matched = {}
        for target in (80, 90, 95):
            matched[target] = {}
            for label, points in points_by_tool.items():
                valid = [point for point in points if point.get("score") is not None]
                pair = bracket(valid, target)
                matched[target][label] = None if pair is None else {
                    "qualities": [point["quality"] for point in pair],
                    "estimated_bytes": interpolate(valid, target),
                }
        document["cells"].append({"source": str(source), "points": points_by_tool, "matched": matched})
        print(f"{source.name}: {sum(len(points) for points in points_by_tool.values())} samples", flush=True)
    (args.work / "sweep.json").write_text(json.dumps(document, indent=2) + "\n")

if __name__ == "__main__":
    main()
