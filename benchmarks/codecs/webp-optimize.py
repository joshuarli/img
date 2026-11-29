#!/usr/bin/env python3
"""Measure whole-process scored optimize against an equivalent libwebp search."""

import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import evidence


def paired_capture(img, reference, destination, thread_mode, expected_path):
    img = img.resolve(strict=True)
    reference = reference.resolve(strict=True)
    expected = json.loads(expected_path.read_text())
    benchmark = expected_path.parent.parent
    repeat = 5
    if not evidence.gated():
        raise ValueError("whole-process optimize timing requires the load gate")
    if expected["binarySha256"] != evidence.sha256(img) or expected["threadMode"] != thread_mode:
        raise ValueError("the expected capture must use this img binary and thread mode")

    tools = {"img-optimize": img, "cwebp-search-optimize": reference}
    environment = {**os.environ, "LC_ALL": "C"}
    if thread_mode == "single":
        environment["RAYON_NUM_THREADS"] = "1"
    else:
        environment.pop("RAYON_NUM_THREADS", None)
    document = {
        "platform": platform.platform(),
        "architecture": platform.machine(),
        "available_cores": getattr(os, "process_cpu_count", os.cpu_count)(),
        "threadMode": thread_mode,
        "tools": {tool: evidence.sha256(binary) for tool, binary in tools.items()},
        "expectedCaptureSha256": evidence.sha256(expected_path),
        "cases": [],
    }
    cases = {}
    for record in expected["records"]:
        tool = record["tool"]
        if tool not in tools:
            continue
        if not record["completed"]:
            raise ValueError(f'{record["fixture"]} {record["target"]} {tool} did not complete the preflight')
        key = (record["sourcePath"], record["target"])
        case = cases.setdefault(key, (record["sourceSha256"], {}))
        if case[0] != record["sourceSha256"] or tool in case[1]:
            raise ValueError(f"inconsistent preflight case {key}")
        case[1][tool] = evidence.sha256(benchmark / record["outputPath"])
    if not cases or any(set(checked) != set(tools) for _, checked in cases.values()):
        raise ValueError("the expected capture must cover both optimize tools")

    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as directory:
        output = Path(directory) / "optimized.webp"
        for (source_path, score), (input_hash, checked) in cases.items():
            source = benchmark / source_path
            if evidence.sha256(source) != input_hash:
                raise ValueError(f"{source}: source hash differs from preflight")
            print(f"{source.name} at {score:g}", flush=True)

            def run_pair(round_number):
                order = list(tools) if round_number % 2 == 0 else list(reversed(tools))
                samples = []
                for tool in order:
                    output.unlink(missing_ok=True)
                    if tool == "img-optimize":
                        args = ["optimize", source, "--score", str(score), "--effort", "fast",
                                "--quiet", "-o", output]
                    else:
                        args = [source, str(score), thread_mode, output]
                    start = time.perf_counter_ns()
                    with subprocess.Popen([tools[tool], *args], env=environment,
                                          stdout=subprocess.DEVNULL, stderr=subprocess.PIPE) as process:
                        assert process.stderr is not None
                        stderr = process.stderr.read()
                        _, status, usage = os.wait4(process.pid, 0)
                        process.returncode = os.waitstatus_to_exitcode(status)
                    wall = (time.perf_counter_ns() - start) / 1e9
                    if process.returncode != 0:
                        raise RuntimeError(f"{tool} failed: {stderr.decode(errors='replace')}")
                    digest = evidence.sha256(output)
                    if digest != checked[tool]:
                        raise ValueError(f"{source.name} at {score:g}: {tool} differs from preflight")
                    samples.append({
                        "tool": tool,
                        "round": round_number,
                        "wall_s": wall,
                        "bytes": output.stat().st_size,
                        "sha256": digest,
                        "peakRssBytes": usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
                    })
                return samples

            kept, dispositions = evidence.run_rounds(repeat, run_pair)
            document["cases"].append({
                "source": str(source),
                "sourceSha256": input_hash,
                "score": score,
                "dispositions": dispositions,
                "samples": [sample for pair in kept for sample in pair],
            })
            record_path = Path(directory) / "result.json"
            record_path.write_text(json.dumps(document, indent=2) + "\n")
            record_path.replace(destination)


if __name__ == "__main__":
    if len(sys.argv) != 6 or sys.argv[4] not in ("single", "default"):
        sys.exit("usage: webp-optimize.py IMG IN_PROCESS_REFERENCE OUT.json single|default EXPECTED.json")
    paired_capture(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]),
                   sys.argv[4], Path(sys.argv[5]))
