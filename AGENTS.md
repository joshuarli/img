# AGENTS.md

img is a Rust still-image CLI and library (JPEG, PNG, WebP, AVIF) that optimizes and converts images against a measured fidelity score. Input images are untrusted.

Check with `make lint test`; `make ci` runs the same checks on Linux musl. Build with `TMPDIR=$PWD/.work/tmp` and `CARGO_BUILD_JOBS=4`. `make clean` removes `./target` and refuses a file or symlink there. See [DEVELOPMENT.md](docs/DEVELOPMENT.md) for tools and [CODEC-BOUNDARY.md#development-checks](docs/CODEC-BOUNDARY.md#development-checks) for every check command.

Hard invariants:

- Read [CODEC-BOUNDARY.md](docs/CODEC-BOUNDARY.md) before changing a codec, a limit or the file-publication path.
- Read [CLI.md](docs/CLI.md) before changing a flag, exit code or JSON field.
- Do not run formatters or change the pinned toolchain (`rust-toolchain.toml`).
- Performance means lower wall time, higher successful batch throughput and smaller output at verified fidelity. Total CPU time is not a gate; memory limits and admission budgets are constraints, and timings record CPU architecture, thread counts and host load.

Open work: [roadmap.md](docs/roadmap.md) (Status is the resume point) and [TODO.md](TODO.md).

## Topic map

- Contracts: [CLI](docs/CLI.md), [codec boundary](docs/CODEC-BOUNDARY.md), [color](docs/COLOR.md), [AVIF](docs/AVIF.md), [scoring](docs/SCORING.md), [optimization](docs/OPTIMIZATION.md)
- Work and checks: [DEVELOPMENT](docs/DEVELOPMENT.md), [benchmarks](BENCHMARKS.md), [codec measurements](docs/CODECS.md), [behavior matrix](tests/parity.md)
- Sourcing and delivery: [vendored sources](docs/VENDOR.md), [license provenance](docs/PROVENANCE.md), [WebP import](docs/WEBP-IMPORT.md), [release](docs/RELEASE.md)
- Records: [webp measurements](docs/webp-measurements.md), [test measurements](docs/test-measurements.md), [AVIF candidates](docs/codecs/avif-candidates.md), [JPEG candidates](docs/codecs/jpeg-candidates.md), [PNG decode](docs/codecs/png-decode.md), [dav1d integration](docs/codecs/dav1d-integration.md), [buildlib adoption](docs/buildlib-adoption.md), [pure-Rust audit history](docs/PERMISSIVE-CODEC-AUDIT-HISTORY-2026-11-13.md)
