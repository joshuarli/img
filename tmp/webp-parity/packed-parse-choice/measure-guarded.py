import importlib.util
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
root = Path.cwd()
sys.path.insert(0, str(root / "benchmarks/codecs"))
import evidence

spec = importlib.util.spec_from_file_location("decode_harness", root / "benchmarks/codecs/webp-decode.py")
decode = importlib.util.module_from_spec(spec)
spec.loader.exec_module(decode)
base = root / ".work/tmp/webp-parity"
work = base / "packed-parse-choice"
fixtures = ("photopea-ui", "mm-logo-alpha")
labels = ("control", "packed")
source_dir = base / "l1-neighborhood-current/inputs"
env = {key: val for key, val in os.environ.items()
       if not key.startswith("WEBP_") and key != "RAYON_NUM_THREADS"}
env["LC_ALL"] = "C"
store = evidence.Store(work / "measured")

def run_round(index):
    results = []
    for fixture_index, fixture in enumerate(fixtures if index % 2 == 0 else fixtures[::-1]):
        for label in labels if (index + fixture_index) % 2 == 0 else labels[::-1]:
            output = work / f"measured-{fixture}-{label}.webp"
            program = work / ("control-bin" if label == "control" else "guarded-bin")
            source = source_dir / f"{fixture}.source.pam"
            result = decode.measure([program, source, "1", output], env)
            digest, retained = store.retain(output)
            expected = evidence.sha256(work / f"{fixture}-packed.webp")
            assert digest == expected
            results.append(dict(fixture=fixture, label=label, digest=digest, bytes=os.path.getsize(retained), **result))
    return results

if evidence.host_busy():
    gated = False
    rounds = [run_round(i) for i in range(5)]
    dispositions = []
else:
    gated = True
    rounds, dispositions = evidence.run_rounds(5, run_round)
(work / "measure-guarded.json").write_text(json.dumps(dict(gated=gated, rounds=rounds, dispositions=dispositions), indent=2) + "\n")
