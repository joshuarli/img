#!/usr/bin/env python3
"""Prepare pinned WebP optimize inputs from development or holdout originals."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def original(directory, name, manifest=None):
    if manifest is None:
        manifest = directory / "manifest.json"
    sources = json.loads(manifest.read_text())["sources"]
    return directory / name, next(entry for entry in sources if entry["file"] == name)


def holdout_originals(root, manifest):
    return [(root / ".work/qcorpus" / entry["file"], entry)
            for entry in json.loads(manifest.read_text())["sources"]
            if entry["split"] == "holdout"]


def development_originals(root, corpus, qualification):
    sources = [original(corpus, name) for name in ("coffee.png", "grass.png")]
    sources += [
        original(corpus / "validation", name)
        for name in ("camera.png", "chelsea.png", "mm-logo-alpha.png", "photopea-ui.png")
    ]
    sources.append((
        corpus / "generated/large.png",
        {
            "width": 2048, "height": 1024, "license": "CC0-1.0",
            "evidence": "benches/support/mod.rs generated fixture",
            "sha256": "fed143ca8f402a0225dba905ed4487c38055cc6cb1053e380b88b4663f355de4",
        },
    ))
    for name in ("photo-01.jpg", "texture-18.png", "ui-text-10.png", "ui-text-21.png",
                 "synthetic-04.png", "synthetic-12.png"):
        source, manifest = original(root / ".work/qcorpus", name, qualification)
        if manifest["split"] != "dev":
            sys.exit(f"{name} is outside the development split")
        sources.append((source, manifest))
    return sources


def main():
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--holdout"):
        sys.exit("usage: webp-optimize-inputs.py /path/to/cwebp-1.6.0 [--holdout]")
    holdout = len(sys.argv) == 3
    cwebp = Path(sys.argv[1]).resolve(strict=True)
    version = subprocess.check_output([cwebp, "-version"], text=True).splitlines()[0]
    if version != "1.6.0":
        sys.exit("expected cwebp 1.6.0")
    root = Path(__file__).resolve().parents[2]
    corpus = root / "benchmarks/corpus"
    qualification = corpus / "qualification/manifest.json"
    sources = (holdout_originals(root, qualification) if holdout
               else development_originals(root, corpus, qualification))
    for source, entry in sources:
        if digest(source) != entry["sha256"]:
            sys.exit(f"{source}: original SHA-256 differs")

    variants = [("vp8", ["-m", "4", "-q", "75", "-alpha_q", "100"])]
    if not holdout:
        variants.append(("vp8l", ["-z", "6"]))
    entries = []
    for source, original_entry in sources:
        for label, flags in variants:
            entries.append((source, {
                "file": f"{source.stem}-{label}.webp",
                "width": original_entry["width"],
                "height": original_entry["height"],
                "license": original_entry["license"],
                "evidence": original_entry["evidence"],
                "originalFile": str(source.relative_to(root)),
                "originalSha256": original_entry["sha256"],
                "encoderFlags": [*flags, "-exact", "-metadata", "all"],
            }))
    header = {"schemaVersion": 1, "cwebpSha256": digest(cwebp)}
    scratch = root / ".work/tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    destination = scratch / ("webp-optimize-holdout" if holdout else "webp-optimize-inputs")
    if destination.exists():
        manifest = json.loads((destination / "manifest.json").read_text())
        expected = [{**entry, "sha256": digest(destination / entry["file"])}
                    for _, entry in entries]
        if manifest != {**header, "sources": expected}:
            sys.exit(f"{destination}: the existing corpus differs from its pins")
        print(destination)
        return
    with tempfile.TemporaryDirectory(dir=scratch) as temp:
        prepared = Path(temp) / destination.name
        prepared.mkdir()
        for source, entry in entries:
            result = prepared / entry["file"]
            subprocess.run([cwebp, "-quiet", *entry["encoderFlags"], source, "-o", result],
                           check=True)
            entry["sha256"] = digest(result)
        manifest = {**header, "sources": [entry for _, entry in entries]}
        (prepared / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
        prepared.rename(destination)
    print(destination)


if __name__ == "__main__":
    main()
