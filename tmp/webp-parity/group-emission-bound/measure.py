import importlib.util
import json
import os
from pathlib import Path
import statistics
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
out = work / "group-emission-bound"
source = work / "l1-neighborhood-current/inputs/photopea-ui.source.pam"
direct = out / "target/dist/webp-pam-direct"
libwebp = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin"
store = evidence.Store(out / "measured")
env = dict(os.environ, LC_ALL="C")
for name in ("RAYON_NUM_THREADS", "WEBP_REUSE_MATCHES", "WEBP_MATCH_CACHE_TRACE", "WEBP_REUSE_SEED_MATCHES"):
    env.pop(name, None)
assert subprocess.check_output([libwebp / "cwebp", "-version"], text=True).splitlines()[0] == "1.6.0"
expected = {
    "control": evidence.sha256(out / "projection-active.webp"),
    "parallel": evidence.sha256(out / "projection-active.webp"),
}
commands = dict(control=[direct, source, "1"], parallel=[direct, source, "1"],
                cwebp=[libwebp / "cwebp", "-quiet", "-z", "9", "-exact", "-mt", source, "-o"])
labels = list(commands)

def run_round(index):
    rows = []
    for label in labels[index % 3:] + labels[:index % 3]:
        output = out / f"measured-{label}.webp"
        trial_env = dict(env)
        if label != "cwebp":
            trial_env["WEBP_REUSE_MATCHES"] = "1"
        if label != "cwebp":
            trial_env["WEBP_PARALLEL_MATCH_LISTS"] = "1"
        if label != "cwebp":
            trial_env["WEBP_HEADER_EXTRA_SEED"] = "1"
            trial_env["WEBP_HEADER_EXTRA_PRICE"] = "5"
            trial_env["WEBP_HUFFMAN_REVERSE_TIES_EMIT"] = "1"
        if label != "cwebp":
            trial_env["WEBP_REUSE_SEED_MATCHES"] = "1"
        if label == "parallel":
            trial_env["WEBP_GROUP_EMISSION_BOUND"] = "1"
        result = decode.measure([*commands[label], output], trial_env)
        digest, retained = store.retain(output)
        if label != "cwebp":
            assert digest == expected[label], (label, digest)
        rows.append(dict(label=label, hash=digest, retained=retained,
                         bytes=os.path.getsize(retained), **result))
    return rows

if evidence.host_busy():
    gated = False
    rounds = [run_round(index) for index in range(5)]
    dispositions = []
else:
    gated = True
    rounds, dispositions = evidence.run_rounds(5, run_round)

for path in {row["retained"] for group in rounds for row in group}:
    decoded = out / "measured.pam"
    subprocess.run([libwebp / "dwebp", path, "-quiet", "-pam", "-o", decoded], check=True)
    assert evidence.sha256(decoded) == evidence.sha256(source), path
by_label = {label: [next(row for row in pair if row["label"] == label) for pair in rounds] for label in labels}
assert {row["bytes"] for row in by_label["cwebp"]} == {28_792}
relative = {}
for label in ("parallel", "cwebp"):
    relative[label] = {}
    for metric in ("elapsed_ms", "peak_rss_bytes"):
        if gated or metric != "elapsed_ms":
            ratios = [trial[metric] / original[metric] for trial, original in zip(by_label[label], by_label["control"], strict=True)]
            relative[label][metric] = [statistics.median(ratios), min(ratios), max(ratios)]
report = dict(gated=gated, rounds=rounds, dispositions=dispositions, ratios_to_control=relative)
(out / "projection-measure.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(relative))
