from pathlib import Path
import json
import os
import subprocess
import sys
import time

root, candidate, out = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/cwebp"
assert gated()
tools = {"reference": reference, "candidate": candidate}
rle = root / ".work/tmp/webp-parity/single-rle-only/target/dist/webp-pam-direct"
dwebp = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
input_dir = root / ".work/tmp/webp-parity/large-coverage-band"
modes = {"large": "3", "mm-logo-alpha": "0", "photopea-ui": "2"}
fixtures = [input_dir / f"{name}-baseline.pam" for name in modes]
environment = {**os.environ, "LC_ALL": "C"}
environment.pop("RAYON_NUM_THREADS", None)
capture = {
    "platform": "macOS ARM64", "threads": "default", "dwebp": sha256(dwebp),
    "rle_sha256": sha256(rle), "tools": {label: sha256(executable) for label, executable in tools.items()}, "cases": [],
}
for source in fixtures:
    print(source.name, flush=True)
    output = {tool: out / f"{source.stem}-{tool}.webp" for tool in tools}

    def run(tool, timed):
        dest = output[tool]
        dest.unlink(missing_ok=True)
        if tool == "reference":
            argv = [tools[tool], "-quiet", "-z", "1", "-exact", "-mt", source, "-o", dest]
        else:
            name = source.stem.removesuffix("-baseline")
            argv = [rle if name == "mm-logo-alpha" else tools[tool], source, modes[name], dest]
        start = time.perf_counter_ns()
        if timed:
            argv = ["/usr/bin/time", "-l", *argv]
        result = subprocess.run(argv, env=environment, text=True, capture_output=True, check=True)
        wall = (time.perf_counter_ns() - start) / 1e9
        rss = next((int(line.split()[0]) for line in result.stderr.splitlines()
                    if line.rstrip().endswith("maximum resident set size")), None)
        return {"tool": tool, "wall": wall, "rss": rss, "bytes": dest.stat().st_size,
                "sha256": sha256(dest)}

    proof, rgba_paths = {}, {}
    for tool in tools:
        proof[tool] = run(tool, False)["sha256"]
        decoded = output[tool].with_suffix(".pam")
        subprocess.run([dwebp, output[tool], "-pam", "-o", decoded], capture_output=True, check=True)
        rgba_paths[tool] = sha256(decoded)
    assert set(rgba_paths.values()) == {sha256(source)}, (source, rgba_paths)

    def round_pair(index):
        order = list(tools) if index % 2 == 0 else list(reversed(tools))
        pair = [run(tool, True) for tool in order]
        for sample in pair:
            assert sample["rss"] is not None
            assert sample["sha256"] == proof[sample["tool"]], (source, sample)
            sample["round"] = index
        return pair

    kept, dispositions = run_rounds(5, round_pair)
    capture["cases"].append({
        "source": str(source.relative_to(root)), "source_sha256": sha256(source),
        "rgba_sha256": rgba_paths["reference"], "samples": [x for pair in kept for x in pair],
        "dispositions": dispositions,
    })
    tmp = out / "capture.tmp"
    tmp.write_text(json.dumps(capture, indent=2) + "\n")
    tmp.replace(out / "macos-timing.json")
