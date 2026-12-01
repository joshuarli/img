#!/usr/bin/env python3
"""Independently score WebP using dwebp samples and the original ICC profiles."""

from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import zlib


def webp_icc(path):
    with path.open("rb") as file:
        header = file.read(12)
        if len(header) != 12 or header[:4] != b"RIFF" or header[8:] != b"WEBP":
            raise ValueError(f"{path}: not a RIFF WebP")
        end = 8 + struct.unpack_from("<I", header, 4)[0]
        if not 12 <= end <= path.stat().st_size:
            raise ValueError(f"{path}: invalid RIFF size")
        while file.tell() < end:
            header = file.read(8)
            if len(header) != 8:
                raise ValueError(f"{path}: truncated chunk header")
            size = struct.unpack_from("<I", header, 4)[0]
            padded = size + (size & 1)
            if file.tell() + padded > end:
                raise ValueError(f"{path}: chunk extends beyond RIFF")
            if header[:4] == b"ICCP":
                return file.read(size)
            file.seek(padded, 1)
    return None


def decode_for_score(dwebp, source, decoded):
    profile = webp_icc(source)
    subprocess.run([dwebp, "-quiet", source, "-o", decoded], check=True)
    if profile is None:
        return
    png = decoded.read_bytes()
    if not png.startswith(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR") or len(png) < 33:
        raise ValueError(f"{decoded}: expected a PNG with IHDR")
    at = 33
    while at + 12 <= len(png):
        size, tag = struct.unpack_from(">I4s", png, at)
        if at + 12 + size > len(png):
            raise ValueError(f"{decoded}: truncated PNG chunk")
        if tag == b"iCCP" or tag == b"sRGB":
            raise ValueError(f"{decoded}: unexpected color tag {tag!r} from dwebp")
        at += 12 + size
    payload = b"WebP ICC\0\0" + zlib.compress(profile)
    data = b"iCCP" + payload
    chunk = struct.pack(">I", len(payload)) + data + struct.pack(">I", zlib.crc32(data))
    decoded.write_bytes(png[:33] + chunk + png[33:])


def score(dwebp, ssimulacra2, reference, candidate, work):
    a, b = (work / name for name in ("reference.png", "candidate.png"))
    decode_for_score(dwebp, reference, a)
    decode_for_score(dwebp, candidate, b)
    return float(subprocess.check_output([ssimulacra2, a, b], text=True))


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit("usage: webp-fidelity.py DWEBP SSIMULACRA2 REFERENCE.webp CANDIDATE.webp")
    with tempfile.TemporaryDirectory(prefix="webp-fidelity-") as directory:
        dwebp, ssimulacra2, reference, candidate = sys.argv[1:]
        print(f"{score(dwebp, ssimulacra2, Path(reference), Path(candidate), Path(directory)):.8f}")
