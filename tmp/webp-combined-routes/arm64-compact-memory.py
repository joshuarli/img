import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, "/harness/codecs")
import evidence

root = Path("/result/linux-arm64/compact/memory")
root.mkdir(exist_ok=True)
source = sorted(Path("/inputs").glob("*.webp"))
binary = "/result/linux-arm64/compact/img"
verifier = "/probe/tools/verify"
rows = []

for mode in ("overlap",):
    output = root / mode
    output.mkdir()
    process_env = dict(os.environ)
    process_env.pop("IMG_TRIAL_OVERLAP_LOSSLESS", None)
    if mode == "overlap":
        process_env["IMG_TRIAL_OVERLAP_LOSSLESS"] = "1"
    with (root / (mode + ".json")).open("w") as log:
        cmd = [binary, "optimize", *source, "--out-dir", output,
               "--score", "95", "--effort", "fast", "-j", "2", "--quiet", "--json"]
        with subprocess.Popen(cmd, stdout=log, env=process_env) as process:
            _, status, usage = os.wait4(process.pid, 0)
            process.returncode = os.waitstatus_to_exitcode(status)
            if process.returncode != 0:
                raise subprocess.CalledProcessError(process.returncode, cmd)
    result = json.loads((root / (mode + ".json")).read_text())
    assert not result["failures"] and len(result["results"]) == len(source) == 26
    images = {r["input"]: r["output"] or r["input"] for r in result["results"]}
    checked = evidence.verify(verifier, [(i, o, "95") for i, o in images.items()])
    assert len(checked) == 26 and all(row["accepted"] for row in checked.values())
    output_hashes = {i: evidence.sha256(o) for i, o in images.items()}
    rows.append(dict(mode=mode, rss_bytes=usage.ru_maxrss * 1024,
                     bytes=sum(r["outputBytes"] for r in result["results"]),
                     hashes=output_hashes))
    print(mode, rows[-1]["rss_bytes"], rows[-1]["bytes"], flush=True)

(root / "rss.json").write_text(json.dumps(rows, indent=2) + "\n")
previous = json.loads(Path("/result/linux-arm64/memory/rss.json").read_text())
assert rows[0]["hashes"] == previous[0]["hashes"] == previous[1]["hashes"]
