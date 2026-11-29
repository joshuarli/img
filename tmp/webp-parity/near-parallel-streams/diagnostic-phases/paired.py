from pathlib import Path
import json, os, re, subprocess, sys, time

root, candidate, capture = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / "benchmarks/codecs"))
from evidence import gated, run_rounds, sha256

assert gated()
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/cwebp"
source = root / "benchmarks/corpus/validation/photopea-ui.png"
env = dict(os.environ, LC_ALL="C")
env.pop("RAYON_NUM_THREADS", None)
commands = {
    "candidate": [candidate, "convert", source, "--format", "webp", "--lossless",
                  "--effort", "fast", "--verbose", "--json", "-o", capture / "diagnostic-img.webp"],
    "reference": [reference, "-z", "1", "-exact", "-mt", "-v", source, "-o",
                  capture / "diagnostic-cwebp.webp"],
}
names = list(commands)
expected = capture.parent / "against-cwebp"

def pair(index):
    order = names if index % 2 == 0 else names[::-1]
    rows = []
    for name in order:
        args = commands[name]
        dest = args[-1]
        dest.unlink(missing_ok=True)
        start = time.perf_counter_ns()
        result = subprocess.run(args, env=env, capture_output=True, text=True, check=True)
        wall_ms = (time.perf_counter_ns() - start) * 1e-6
        assert sha256(dest) == sha256(expected / f"photopea-ui-{name}.webp")
        row = {"tool": name, "round": index, "wall_ms": wall_ms}
        if name == "candidate":
            report = json.loads(result.stdout)["results"][0]
            row["encode_ms"] = float(re.search(r"encodeMs=([0-9.]+)", result.stderr)[1])
            row["elapsed_ms"] = report["elapsedMs"]
            row["stages_ms"] = {key: float(value) for key, value in re.findall(r"stage\.([a-z_]+)=([0-9.]+)", result.stderr)}
            assert len(row["stages_ms"]) == 5, result.stderr
        else:
            row["verbose_lines"] = result.stderr.splitlines()
        rows.append(row)
    return rows

rounds, dispositions = run_rounds(5, pair)
result = {"fixture": "photopea-ui", "samples": [row for group in rounds for row in group],
          "dispositions": dispositions}
(capture / "stages.json").write_text(json.dumps(result, indent=2) + "\n")
