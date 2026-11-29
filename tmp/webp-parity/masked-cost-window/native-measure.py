import json
import os
from pathlib import Path
import subprocess
import time

import evidence

root = Path.home() / "repos/joshuarli/img"
work = root / ".work/tmp/webp-photopea-masked-window"
source = root / ".work/tmp/webp-sampled-family/rate/photopea-ui.source.pam"
lib = root / ".work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin"
direct = work / "target/dist/webp-pam-direct"
store = evidence.Store(work / "retained")
env = dict(os.environ, LC_ALL="C")
env.pop("RAYON_NUM_THREADS", None)

def sample(label, mode, index):
    output = work / f"measure-{mode}-{label}-{index}.webp"
    child_env = dict(env)
    if mode == "single":
        child_env["RAYON_NUM_THREADS"] = "1"
    if label != "cwebp":
        program = root / ".work/tmp/webp-photopea-compact-storage/target/dist/webp-pam-direct" if label == "control" else direct
        command = [program, source, "1", output]
        expected = work / f"{mode}.webp"
    else:
        threads = ["-mt"] if mode == "default" else []
        command = [lib / "cwebp", "-quiet", "-z", "9", "-exact", *threads, source, "-o", output]
        expected = work / f"ref-{mode}.webp"
    start = time.perf_counter()
    with subprocess.Popen(["taskset", "-c", "0-3", *command], env=child_env) as process:
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter() - start
        assert process.returncode == 0
    digest, retained = store.retain(output)
    assert digest == evidence.sha256(expected), (mode, label, digest)
    return dict(label=label, mode=mode, wall=elapsed, rss=usage.ru_maxrss * 1024,
                bytes=os.path.getsize(retained), digest=digest, retained=retained)

def measure(mode):
    def run_round(index):
        labels = ("control", "masked", "cwebp")
        start = index % len(labels)
        order = labels[start:] + labels[:start]
        return [sample(label, mode, index) for label in order]
    if evidence.host_busy():
        gated = False
        rounds = [run_round(index) for index in range(5)]
        dispositions = []
    else:
        gated = True
        rounds, dispositions = evidence.run_rounds(5, run_round)
    for output in {row["retained"] for pair in rounds for row in pair}:
        decoded = work / "verified.pam"
        subprocess.run([lib / "dwebp", output, "-quiet", "-pam", "-o", decoded], check=True)
        assert evidence.sha256(decoded) == evidence.sha256(source)
    report = dict(gated=gated, rounds=rounds, dispositions=dispositions)
    (work / f"{mode}-measure.json").write_text(json.dumps(report, indent=2) + "\n")
    return report

for mode in ("default", "single"):
    print(mode, flush=True)
    measure(mode)
