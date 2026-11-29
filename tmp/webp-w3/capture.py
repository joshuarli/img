import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import os
import subprocess
import sys


def rgba_digest(program, png):
    samples = subprocess.check_output([program, png])
    return hashlib.sha256(samples).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("raw_png", type=Path)
    parser.add_argument("cwebp", type=Path)
    parser.add_argument("dwebp", type=Path)
    parser.add_argument("variants", nargs="+")
    parser.add_argument("--threads", choices=("single", "default"), default="single")
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--jobs", type=int, choices=(1, 2, 3, 4), default=1)
    args = parser.parse_args()
    sys.path.insert(0, str(args.root / "benchmarks/codecs"))
    from evidence import sha256

    sources = {}
    for row in args.fixtures.read_text().splitlines():
        digest, path = row.split(maxsplit=1)
        source = args.root / path
        assert sha256(source) == digest
        sources[source] = digest
    executables = dict((label, Path(path)) for label, path in
                       (item.split("=", 1) for item in args.variants))
    assert "current" in executables and "cwebp" not in executables
    assert len(executables) == len(args.variants)
    tools = {**executables, "cwebp": args.cwebp}
    for program in [*tools.values(), args.raw_png, args.dwebp]:
        assert program.is_absolute() and os.access(program, os.X_OK), program
    for program in (args.cwebp, args.dwebp):
        assert subprocess.check_output([program, "-version"], text=True).splitlines()[0] == "1.6.0"
    env = os.environ.copy()
    if args.threads == "single":
        env["RAYON_NUM_THREADS"] = "1"
    else:
        env.pop("RAYON_NUM_THREADS", None)
    document = {"fixtures": {str(path): digest for path, digest in sources.items()},
                "tools": {label: sha256(path) for label, path in tools.items()},
                "dwebp": sha256(args.dwebp), "raw_png": sha256(args.raw_png),
                "threads": args.threads, "cells": []}
    capture = args.output / "capture.json"
    args.output.mkdir(parents=True, exist_ok=args.resume)
    old_cells = {}
    if args.resume:
        old = json.loads(capture.read_text())
        assert all(document[key] == old[key] for key in ("fixtures", "tools", "dwebp"))
        assert old.get("threads", "single") == args.threads
        old_cells = {(Path(cell["source"]), cell["level"]): cell for cell in old["cells"]}
        capture.rename(args.output / f"capture-before-resume-{os.getpid()}.json")

    for source in sources:
        original_samples = rgba_digest(args.raw_png, source)
        for level in (1, 6, 9):
            previous = old_cells.get((source, level))

            def capture_tool(item):
                label, binary = item
                image = args.output / f"{source.stem}-l{level}-{label}.webp"
                decoded = image.with_suffix(".png")
                if label == "cwebp":
                    command = [binary, "-quiet", "-z", str(level), "-exact", source, "-o", image]
                    if args.threads == "default":
                        command.insert(1, "-mt")
                else:
                    command = [binary, f"l{level}", source, "0", image]
                command = list(map(str, command))
                if previous is None:
                    subprocess.run(command, env=env, check=True, stdout=subprocess.DEVNULL)
                else:
                    expected = next(item for item in previous["outputs"] if item["tool"] == label)
                    assert expected["command"] == command and expected["sha256"] == sha256(image)
                subprocess.run([args.dwebp, image, "-quiet", "-o", decoded], check=True)
                decoded_samples = rgba_digest(args.raw_png, decoded)
                return {"tool": label, "bytes": image.stat().st_size,
                        "sha256": sha256(image), "decoded": str(decoded), "command": command,
                        "rgba_sha256": decoded_samples, "exact": decoded_samples == original_samples}

            with ThreadPoolExecutor(max_workers=args.jobs) as pool:
                outputs = list(pool.map(capture_tool, tools.items()))
            document["cells"].append({"source": str(source), "level": level,
                                      "source_rgba_sha256": original_samples, "outputs": outputs})
            temporary = capture.with_suffix(".tmp")
            temporary.write_text(json.dumps(document, indent=2) + "\n")
            temporary.rename(capture)
            if any(not row["exact"] for row in outputs):
                raise RuntimeError(f"Independent decoded RGBA mismatch: {source} L{level}")
            print(f"{source.name} L{level}: " + " ".join(f"{row['tool']}={row['bytes']}" for row in outputs), flush=True)


if __name__ == "__main__":
    main()
