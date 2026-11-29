#!/usr/bin/env python3
"""Compare production WebP decode and dwebp writing the same packed PAM."""

import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

from evidence import gated, run_rounds, sha256


def still_codec(source: Path) -> str:
    with source.open("rb") as encoded:
        header = encoded.read(12)
        if header[:4] == b"RIFF" and header[8:] == b"WEBP":
            while len(chunk := encoded.read(8)) == 8:
                name, length = chunk[:4], int.from_bytes(chunk[4:], "little")
                if name in (b"VP8 ", b"VP8L"):
                    return name.decode("ascii").rstrip()
                if name == b"ANIM":
                    break
                encoded.seek(length + length % 2, os.SEEK_CUR)
    raise ValueError(f"{source} has no still VP8 or VP8L chunk")


def pam_samples(file: Path) -> tuple[tuple[int, int], bytes]:
    header, sep, samples = file.read_bytes().partition(b"ENDHDR\n")
    fields = header.splitlines()
    if (
        not sep or len(fields) != 6 or fields[0] != b"P7" or
        not fields[1].startswith(b"WIDTH ") or not fields[2].startswith(b"HEIGHT ") or
        fields[3:] != [b"DEPTH 4", b"MAXVAL 255", b"TUPLTYPE RGB_ALPHA"]
    ):
        raise ValueError(f"{file} is not an RGBA8 PAM")
    width = int(fields[1][6:])
    height = int(fields[2][7:])
    if width <= 0 or height <= 0 or len(samples) != width * height * 4:
        raise ValueError(f"{file} has a wrong sample count")
    return (width, height), samples


def compare_outputs(first: Path, second: Path):
    dims, img = pam_samples(first)
    reference_dims, reference = pam_samples(second)
    if dims != reference_dims:
        raise ValueError(f"decoded dimensions differ: {dims} versus {reference_dims}")
    if img == reference:
        return dict(dimensions=dims, equivalent_output=True, max_sample_delta=0, exact_alpha=True)
    delta = max(abs(left - right) for left, right in zip(img, reference, strict=True))
    return dict(
        dimensions=dims, equivalent_output=False, max_sample_delta=delta,
        exact_alpha=img[3::4] == reference[3::4],
    )


def measure(command: list[str | Path], env: dict[str, str]) -> dict[str, float | int]:
    report = ["-l"] if sys.platform == "darwin" else ["-f", "%M", "--"]
    start = time.perf_counter_ns()
    result = subprocess.run(
        ["/usr/bin/time", *report, *command], env=env, text=True,
        capture_output=True, check=True,
    )
    elapsed = (time.perf_counter_ns() - start) / 1_000_000
    if sys.platform == "darwin":
        rss = next(
            int(line.split()[0]) for line in result.stderr.splitlines()
            if line.rstrip().endswith("maximum resident set size")
        )
    else:
        rss = int(result.stderr.splitlines()[-1]) * 1024
    return dict(elapsed_ms=elapsed, peak_rss_bytes=rss)


def qualify(img: Path, reference: Path, threads: str, output: Path, sources: list[Path]) -> None:
    version = subprocess.check_output([reference, "-version"], text=True, timeout=10).splitlines()
    if not version or version[0] != "1.6.0":
        raise ValueError("expected pinned dwebp 1.6.0")
    env = dict(os.environ, LC_ALL="C")
    if threads == "single":
        env["RAYON_NUM_THREADS"] = "1"
    else:
        env.pop("RAYON_NUM_THREADS", None)
    names = ("img", "dwebp")
    with tempfile.TemporaryDirectory(prefix="webp-decode-", dir=output.parent) as work:
        work = Path(work)
        paths = {name: work / f"{name}.pam" for name in names}
        samples, fixtures, dispositions = [], [], []
        for source in sources:
            codec = still_codec(source)
            commands: dict[str, list[str | Path]] = {
                "img": [img, source, paths["img"]],
                "dwebp": [reference, "-quiet", "-pam", source, "-o", paths["dwebp"]],
            }
            if threads == "default":
                commands["dwebp"].insert(1, "-mt")
            for name in names:
                subprocess.run(commands[name], env=env, check=True, timeout=60)
            comparison = compare_outputs(*paths.values())
            expected = {name: sha256(file) for name, file in paths.items()}
            identity = dict(codec=codec, source=str(source), sha256=sha256(source))
            fixtures.append(dict(**identity, **comparison, outputs=expected))

            def paired(index: int):
                rows = []
                for name in names if index % 2 == 0 else reversed(names):
                    paths[name].unlink()
                    measurement = measure(commands[name], env)
                    if sha256(paths[name]) != expected[name]:
                        raise RuntimeError(f"{source}: {name} timed output differs from preflight")
                    rows.append(dict(**identity, decoder=name, round=index, **measurement))
                return rows

            print(f"{codec} {source.name}: equivalent output {comparison['equivalent_output']}", flush=True)
            kept, attempts = run_rounds(9, paired)
            samples.extend(row for pair in kept for row in pair)
            dispositions.extend(dict(**identity, **attempt) for attempt in attempts)
        data = dict(
            architecture=platform.machine(), system=platform.system(), threads=threads,
            host_logical_cores=os.cpu_count(),
            decoders={name: sha256(executable) for name, executable in zip(names, (img, reference), strict=True)},
            fixtures=fixtures, samples=samples, dispositions=dispositions,
        )
        document = work / "result.json"
        document.write_text(json.dumps(data, indent=2) + "\n")
        document.replace(output)


def main(arguments: list[str]) -> None:
    if len(arguments) < 5 or arguments[2] not in ("single", "default"):
        raise SystemExit("usage: webp-decode.py IMG_DECODER DWEBP single|default OUTPUT.json INPUT.webp [INPUT.webp ...]")
    img, reference, threads, output, *inputs = arguments
    if not gated():
        raise SystemExit("this decode comparison requires perf-gate-ready")
    decoder = Path(img).resolve(strict=True)
    dwebp = Path(reference).resolve(strict=True)
    destination = Path(output).resolve()
    sources = [Path(source).resolve(strict=True) for source in inputs]
    if destination in (decoder, dwebp, *sources):
        raise SystemExit("results path overlaps a decoder or input")
    qualify(decoder, dwebp, threads, destination, sources)


if __name__ == "__main__":
    main(sys.argv[1:])
