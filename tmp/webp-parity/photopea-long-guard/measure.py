import json
import os
from pathlib import Path
import subprocess
import sys
import time

sys.dont_write_bytecode = True
import evidence

root, source, lib = map(Path, sys.argv[1:4])
direct = root / "target/dist/webp-pam-direct"
control = Path('/Users/josh/d/img/.work/tmp/webp-parity/photopea-full-prefix/target/dist/webp-pam-direct')
store = evidence.Store(root / "measured")
base_env = dict(os.environ, LC_ALL="C")
base_env.pop("RAYON_NUM_THREADS", None)
base_env.pop("WEBP_PHOTO_CHAIN_CAP", None)
base_env.pop("WEBP_MATCH_CHUNK_MULTIPLIER", None)
configurations = {"cap257": (257, 1), "split257": (257, 2), "fine257": (257, 4), "cap279": (279, 1)}
pin = ["taskset", "-c", "0-3"] if sys.platform == "linux" and os.getenv("PIN_NATIVE") else []
rss_scale = 1 if sys.platform == "darwin" else 1024

def sample(label, mode):
    output = root / f"measured-{mode}-{label}.webp"
    env = dict(base_env)
    if mode == "single":
        env["RAYON_NUM_THREADS"] = "1"
    if label == "cwebp":
        args = ["-mt"] if mode == "default" else []
        command = [lib / "cwebp", "-quiet", "-z", "9", "-exact", *args, source, "-o", output]
    else:
        cap, grain = configurations[label]
        env["WEBP_PHOTO_CHAIN_CAP"] = str(cap)
        env["WEBP_MATCH_CHUNK_MULTIPLIER"] = str(grain)
        command = [direct if label == "trial" else control, source, "1", output]
    start = time.perf_counter()
    with subprocess.Popen([*pin, *command], env=env) as process:
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter() - start
        assert process.returncode == 0
    digest, retained = store.retain(output)
    return dict(label=label, mode=mode, wall=elapsed, rss=usage.ru_maxrss * rss_scale,
                bytes=os.path.getsize(retained), digest=digest, retained=retained)

def measure(mode):
    labels = ("control", "trial", "cwebp")
    configurations.update(control=(257, 1), trial=(257, 1))
    expected = {}
    for label in labels:
        row = sample(label, mode)
        expected[label] = row["digest"]
        decoded = root / "measured.pam"
        subprocess.run([lib / "dwebp", row["retained"], "-quiet", "-pam", "-o", decoded], check=True)
        assert evidence.sha256(decoded) == evidence.sha256(source)
        print(mode, label, row["bytes"], flush=True)
    def run_round(index):
        offset = index % len(labels)
        order = labels[offset:] + labels[:offset]
        rows = [sample(label, mode) for label in order]
        assert all(row["digest"] == expected[row["label"]] for row in rows)
        return rows
    if evidence.host_busy():
        gated = False
        rounds = [run_round(index) for index in range(5)]
        dispositions = []
    else:
        gated = evidence.gated()
        rounds, dispositions = evidence.run_rounds(5, run_round)
    report = dict(gated=gated, rounds=rounds, dispositions=dispositions, verified=expected)
    (root / f"tune-{mode}.json").write_text(json.dumps(report, indent=2) + "\n")

for mode in (sys.argv[4:] or ("default", "single")):
    measure(mode)
