from pathlib import Path
import json
import os
import subprocess
import sys
import time

root, candidate, out = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
base = root / ".work/tmp/webp-selected/img"
assert sha256(base) == "f7f9e6c7a91639666e43f99045975b77d0eb61757b899d2f2a203d5ae8fcbdc8"
fixtures = (
    root / "benchmarks/corpus/coffee.png",
    root / "benchmarks/corpus/validation/photopea-ui.png",
    root / "benchmarks/corpus/validation/mm-logo-alpha.png",
)
settings = (("q75", ("--quality", "75")), ("lossless", ("--lossless",)))
tools = {"baseline": base, "candidate": candidate}
env = {**os.environ, "LC_ALL": "C"}
env.pop("RAYON_NUM_THREADS", None)
capture = {"platform":"macOS ARM64", "threads":"default", "tools": {
    name: sha256(exe) for name, exe in tools.items()
}, "cases":[]}
destination = out / "candidate-output.webp"

for setting, options in settings:
    for fixture in fixtures:
        expected = None
        print(f"{fixture.name}: {setting}", flush=True)

        def paired(index):
            global expected
            samples = []
            order = list(tools) if index % 2 == 0 else list(reversed(tools))
            for name in order:
                destination.unlink(missing_ok=True)
                start = time.perf_counter_ns()
                result = subprocess.run(
                    ["/usr/bin/time", "-l", tools[name], "convert", fixture, "--format", "webp",
                     "--effort", "fast", "--quiet", *options, "-o", destination],
                    env=env, check=True, capture_output=True, text=True,
                )
                wall = (time.perf_counter_ns() - start) / 1e9
                rss = next(
                    int(line.split()[0]) for line in result.stderr.splitlines()
                    if line.rstrip().endswith("maximum resident set size")
                )
                digest = sha256(destination)
                if expected is None:
                    expected = digest
                if expected != digest:
                    raise RuntimeError(f"{fixture.name} {setting} output differs for {name}")
                samples.append(dict(round=index, tool=name, elapsed_s=wall, peak_rss_bytes=rss, sha256=digest))
            return samples

        kept, dispositions = run_rounds(5, paired)
        capture["cases"].append(dict(
            fixture=fixture.name, input_sha256=sha256(fixture), setting=setting,
            samples=[sample for pair in kept for sample in pair], dispositions=dispositions,
        ))
        temporary = out / "timed.tmp"
        temporary.write_text(json.dumps(capture, indent=2) + "\n")
        temporary.replace(out / "macos-timing.json")
