import json
import os
from pathlib import Path
import subprocess
import sys
import time

sys.dont_write_bytecode = True
import evidence

output_dir, source, direct, reference = map(Path, sys.argv[1:5])
store = evidence.Store(output_dir / "paired")
labels = ("cap8-initial", "cap4-revised", "cwebp")
base = {key: value for key, value in os.environ.items() if not key.startswith("WEBP_")}
base.pop("RAYON_NUM_THREADS", None)
base["LC_ALL"] = "C"
route = dict(
    WEBP_PHOTO_COMPOSITION="0-0-sg", WEBP_PHOTO_PARSE="optimal-quad",
    WEBP_PHOTO_META_BITS="5", WEBP_PHOTO_CACHE="7", WEBP_ENTROPY_MAP_LABELS="reverse",
    WEBP_REPRICE_HEADERS="1", WEBP_PARSE_ENTROPY_MAP="1",
)
refine = dict(
    WEBP_GROUPED_REPARSE="1", WEBP_GROUP_NEIGHBOR="6", WEBP_REUSE_MATCHES="1",
    WEBP_REUSE_SEED_MATCHES="1", WEBP_COPY_INTERVALS="both", WEBP_OPTIONAL_CACHE_SYMBOL="1",
    WEBP_GROUPED_PREFIX_PRICE="1", WEBP_GROUPED_LITERAL_WEIGHT="74",
)
original_hash = evidence.sha256(source)
verified = set()

def sample(label, thread_mode):
    output = output_dir / (label + ".webp")
    env = dict(base)
    if label == "cwebp":
        threads = ["-mt"] if thread_mode == "default" else []
        command = [reference / "cwebp", "-quiet", "-z", "6", "-exact", *threads, source, "-o", output]
    else:
        env.update(route)
        if thread_mode == "single":
            env["RAYON_NUM_THREADS"] = "1"
        if label == "cap4-revised":
            env.update(refine, WEBP_PHOTO_CHAIN_CAP="4")
        else:
            env["WEBP_PHOTO_CHAIN_CAP"] = "8"
        command = [direct, source, "1", output]
    start = time.perf_counter()
    with subprocess.Popen(command, env=env) as process:
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter() - start
        if process.returncode != 0:
            raise subprocess.CalledProcessError(process.returncode, command)
    digest, retained = store.retain(output)
    return dict(label=label, wall=elapsed, rss=usage.ru_maxrss * 1024,
                bytes=os.path.getsize(retained), digest=digest, retained=retained)

def check(row):
    if row["digest"] not in verified:
        decoded = output_dir / "checked.pam"
        subprocess.run([reference / "dwebp", "-quiet", row["retained"], "-pam", "-o", decoded], check=True)
        assert evidence.sha256(decoded) == original_hash
        verified.add(row["digest"])

for mode in ("default", "single"):
    expected = {}
    for label in labels:
        row = sample(label, mode)
        check(row)
        expected[label] = row["digest"]
        print(mode, label, row["bytes"], flush=True)

    def run_round(index):
        offset = index % len(labels)
        order = labels[offset:] + labels[:offset]
        rows = [sample(label, mode) for label in order]
        assert all(row["digest"] == expected[row["label"]] for row in rows)
        return rows

    rounds, dispositions = evidence.run_rounds(6, run_round)
    report = dict(mode=mode, rounds=rounds, dispositions=dispositions, verified=expected)
    (output_dir / f"paired-{mode}.json").write_text(json.dumps(report, indent=2) + "\n")
