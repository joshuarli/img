from itertools import product
from pathlib import Path
import os
import subprocess
import sys

out = Path(sys.argv[1])
inputs = Path(sys.argv[2])
binary = out / "target/dist/webp-pam-direct"
base = dict(os.environ, WEBP_PHOTO_SAMPLE="1", WEBP_PHOTO_PARSE="literal")
for fixture in ("texture-18", "coffee", "camera"):
    candidates = product((0, 4, 5, 6, 7), (0, 4, 5, 6, 7), (0, 5, 6, 7), ("quick", "full")) if fixture == "texture-18" else product((4, 5, 6), (4, 5, 6), (0, 5, 6), ("quick",))
    for p, c, m, cost in candidates:
        if c == 0 and cost == "full":
            continue
        stem = f"{fixture}-{p}-{c}-{m}-{cost}"
        dest = out / (stem + ".webp")
        env = dict(base, WEBP_PHOTO_COMPOSITION=f"{p}-{c}-sg-{cost}",
                   WEBP_PHOTO_META_BITS=str(m), WEBP_PHOTO_CACHE="0")
        subprocess.run([binary, inputs / (fixture + ".source.pam"), "1", dest], env=env, check=True)
        print(fixture, dest.stat().st_size, p, c, m, cost, str(dest), flush=True)
