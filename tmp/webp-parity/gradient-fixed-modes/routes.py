import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
scratch = root / ".work/tmp/webp-parity"
out = scratch / "gradient-fixed-modes"
binary = out / "target/dist/webp-pam-direct"
reference = root / ".work/tmp/c7-webp-reference/libwebp-1.6.0-mac-arm64/bin/dwebp"
options = dict(os.environ, WEBP_EXPERIMENTAL_PHOTO_ROUTE="1", WEBP_EXPERIMENTAL_CONTEXT_ROUTE="1")
for fixture in ("camera", "coffee", "texture-18", "chelsea", "photo-01"):
    source = scratch / f"l1-neighborhood-current/inputs/{fixture}.source.pam"
    if not source.is_file():
        source = scratch / f"native-photo-modes/inputs/{fixture}.source.pam"
    if not source.is_file():
        assert fixture == "photo-01"
        continue
    original = source.read_bytes()
    sizes = []
    for level in (0, 1, 2):
        dst = out / f"{fixture}-L{level}.webp"
        subprocess.run([binary, source, str(level), dst], env=options, check=True)
        decoded = subprocess.run([reference, dst, "-quiet", "-pam", "-o", "-"],
                                 capture_output=True, check=True).stdout
        assert decoded == original, dst
        sizes.append(dst.stat().st_size)
    print(fixture, sizes, "exact RGBA", flush=True)
    assert sizes[0] >= sizes[1] >= sizes[2], (fixture, sizes)
