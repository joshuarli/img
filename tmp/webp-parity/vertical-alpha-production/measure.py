import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
root = Path.cwd()
sys.path.insert(0, str(root / "benchmarks/codecs"))
import evidence

spec = importlib.util.spec_from_file_location("decode_harness", root / "benchmarks/codecs/webp-decode.py")
decode = importlib.util.module_from_spec(spec)
spec.loader.exec_module(decode)
work = root / ".work/tmp/webp-parity"
out = work / "vertical-alpha-production"
inputs = work / "l1-neighborhood-current/inputs"
lib = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
store = evidence.Store(out / "measured")
fixtures = ("synthetic-04", "synthetic-12")
labels = ("baseline", "candidate", "cwebp")
env = dict(os.environ, LC_ALL="C")
env.pop("RAYON_NUM_THREADS", None)
assert subprocess.check_output([lib / "cwebp", "-version"], text=True).splitlines()[0] == "1.6.0"

def run_round(index):
    rows = []
    fixture_order = fixtures if index % 2 == 0 else fixtures[::-1]
    for fixture_index, name in enumerate(fixture_order):
        source = inputs / f"{name}.source.pam"
        rotation = (index + fixture_index) % len(labels)
        for label in labels[rotation:] + labels[:rotation]:
            output = out / f"{name}-{label}.webp"
            if label == "cwebp":
                command = [lib / "cwebp", "-quiet", "-z", "1", "-exact", "-mt", source, "-o", output]
            else:
                command = [out / f"{label}-direct", source, "1", output]
            result = decode.measure(command, env)
            digest, retained = store.retain(output)
            if label == "candidate":
                assert digest == evidence.sha256(out / f"{name}-1.webp"), result
            rows.append(dict(input=name, label=label, sha256=digest, retained=retained,
                             bytes=os.path.getsize(retained), **result))
    return rows

if evidence.host_busy():
    gated = False
    rounds = [run_round(index) for index in range(5)]
    dispositions = []
else:
    gated = True
    rounds, dispositions = evidence.run_rounds(5, run_round)
for source, path in {(r["input"], r["retained"]) for group in rounds for r in group}:
    decoded = out / "measured.pam"
    subprocess.run([lib / "dwebp", path, "-quiet", "-pam", "-o", decoded], check=True)
    assert evidence.sha256(decoded) == evidence.sha256(inputs / f"{source}.source.pam"), path
(out / "measure.json").write_text(json.dumps(dict(gated=gated, rounds=rounds, dispositions=dispositions), indent=2) + "\n")
