# Setting up a development host

This guide prepares a fresh Linux machine to build img and run its checks.
macOS needs the same tools through Homebrew.

## Required: build and test

On Debian, Ubuntu or Alpine:

```sh
git clone git@github.com:joshuarli/img && cd img
./scripts/setup-dev
. .work/musl/env
make lint test
```

`scripts/setup-dev` installs the distribution packages, the fleet's owned
musl clang, mold, cmake and git, rustup with a musl host
(`<arch>-unknown-linux-musl`), and the pinned nightly from
`rust-toolchain.toml` with `rust-src` and `clippy`. It then fetches the locked
crates. It installs no distribution compiler: clang, mold, cmake, git and the AVIF
test oracle's dav1d come from the owned releases pinned in
`.github/tools.lock.json`, installed through `bootstrap/buildlib-run`.
`.work/musl/env` puts the toolchain on `PATH` and sets the build environment
the `Dockerfile` uses (`CC=clang`, mold, `-C target-feature=-crt-static`).
Source it in every new shell, and run the script again whenever the pinned
toolchain or tools change.

| Need | Debian/Ubuntu | Alpine | Used by |
| --- | --- | --- | --- |
| C and C++ compilers, linker | owned clang and mold | owned clang and mold | jpegli, libjpeg-turbo, libaom, libavif, dav1d, libwebp, libdeflate |
| musl headers and loader | `musl`, `linux-libc-dev`, headers from the musl release the owned LLVM bundles | `musl-dev`, `linux-headers` | the owned clang and the musl Rust host |
| `libgcc_s.so.1` for the musl Rust host | built from the owned LLVM's libunwind | `libgcc` | rustc, proc macros, build scripts |
| `cmake` | owned cmake | owned cmake | libjpeg-turbo, libaom, libwebp |
| `make` | `make` | `make` | the codec builds and `setup-dev` |
| `nasm` | `nasm` | `nasm` | x86-64 assembly in dav1d, libaom, libjpeg-turbo |
| `perl` | `perl` | `perl` | libaom's build |
| `pkg-config`, reference dav1d | `pkg-config`, owned `ffmpeg-play-sdk` | `pkgconf`, `dav1d-dev` | the native AVIF reference helper in `tests/avif_codec.rs` |
| `ps`, `pgrep` | `procps` | BusyBox | `tests/test_bench.py`, `scripts/bench` |
| `git`, `python3` (3.11+), GNU `tar` | `git`, `python3` | `git`, `python3`, `tar` | `tests/test_bench.py`, `tests/test_package_release.py` |

All production codecs are vendored and compiled from source. The reference
dav1d serves only as a test oracle. Debian's `libdav1d-dev` is a glibc build,
so on Debian and Ubuntu the oracle links the static, upstream-Meson dav1d from
the owned `ffmpeg-play-sdk`, and `PKG_CONFIG_LIBDIR` points only there.

The owned clang targets musl only. On Debian and Ubuntu, `setup-dev` gives it
a sysroot under `.work/musl/sysroot` holding the headers of the musl release
the owned LLVM bundles (Debian's `musl-dev` depends on gcc) and Debian's kernel
headers, and `cc`, `c++`, `clang` and `clang++` wrappers in `.work/musl/bin` that pass
it. The musl Rust host loads `libgcc_s.so.1`, which Debian ships only for
glibc, so the script links one from the owned LLVM's `libunwind.a` and
installs it in `/usr/lib/<arch>-linux-musl`, which only the musl loader
searches.

On a 4-core host the first `make test` builds everything from cold, which
takes about 40 minutes. `CARGO_BUILD_JOBS=4` bounds memory. `make test` sets
`TMPDIR=.work/tmp`; `.work/` is disposable scratch.

## Contract tests

- CLI flags, exit codes (0, 2, 3, 4, 5), JSON schema 1, streams, traversal and collisions: `tests/cli.rs`, `tests/baseline.rs`, `src/exit.rs`, `tests/deadlock.rs`, `tests/signals.rs`, `tests/timestamps.rs`.
- Format and input limits: `tests/jpeg_codec.rs`, `tests/png_codec.rs`, `tests/webp_codec.rs`, `tests/avif_codec.rs`, `tests/codec_boundary.rs`, `tests/color_fidelity.rs`.
- Library API (`still`, `optimizer`, `publication`, `limits`, `error`, retained `operations`): `tests/optimizer.rs`, `tests/perceptual_score.rs`, unit tests in `src/`. The binary, tests, examples and benches are the only in-repo callers.

`make test` runs the all-features suite, the GNU-tar package test and
`tests/test_bench.py`. The package test needs GNU tar: Linux CI hosts and
`release.yml` run it, while macOS and the Alpine image skip it. There is no
corrupt-input fuzz harness.

## Release packaging

`scripts/package-release.py` builds the published `.tar.xz` archives and
`SHA256SUMS`. It requires the `laputa-buildlib` wheel that `bootstrap/python.lock`
pins and refuses any other version. If `buildlib` is not importable, the script
re-executes itself once through the vendored `bootstrap/buildlib-run`. The
bootstrap fetches the pinned wheel and CPython by SHA-256 and runs the script on
that interpreter, so a bare `python3` is enough:

```sh
TMPDIR=.work/tmp python3 scripts/package-release.py dist
BUILDLIB_CACHE=.work/tmp/buildlib-cache sh bootstrap/buildlib-run -- \
  -m unittest tests.test_package_release
```

The bootstrap needs `curl`, CA certificates, `tar`, `xz` and `sha256sum` or
`shasum`. Linux hosts also need musl 1.2.5 or newer (Debian 13, Ubuntu 26.04+
or Alpine) at `/lib/ld-musl-<arch>.so.1`, because the pinned CPython is a
musl build. Apple Silicon needs macOS 27 or newer. Packaging still constructs the archives with GNU `tar`: recorded
archive bytes must not change, so buildlib supplies the `SHA256SUMS` writer and
the supported-target set only. See [buildlib adoption](buildlib-adoption.md)
for the pins, the archive difference and the proof.

## Optional tools

- **kache**: a compiler cache. `make` uses it as `RUSTC_WRAPPER` when it is
  on `PATH` and builds without it otherwise. Release binaries:
  github.com/joshuarli/kache (the `Dockerfile` pins Linux checksums). The Linux
  jobs restore and save its store between runs, keyed by `Cargo.lock` and
  `rust-toolchain.toml`; they mount it at `$KACHE_CACHE_DIR` and keep the
  daemon's runtime directory in the workspace scratch.
- **CI shape**: `docker build -t img-ci . && docker run --rm -v "$PWD":/img img-ci make ci`
  runs the Linux musl CI checks. Mounting a store directory at `/kache` with
  `-e KACHE_CACHE_DIR=/kache` reuses compiled entries from an earlier run.
- **Benchmarks** (`scripts/bench`, [BENCHMARKS.md](../BENCHMARKS.md)):
  - `perf-gate-ready` on `PATH` (from the owner's dotfiles) gates every timed round.
  - The qualification corpus is materialized with
    `python3 -I scripts/qualification-corpus .work/qcorpus`, or point
    `BENCH_CORPUS` elsewhere. It downloads the originals and checks each SHA-256.
  - `jaq` is needed by a few older `scripts/benchmark-*` helpers.
  - Competitor builds are listed in [benchmarks/competitors.json](../benchmarks/competitors.json).
- **Metric reference check** (`make metric-reference-check`): JPEG XL 0.12.0's
  `ssimulacra2`, through `scripts/metric-oracle` or `SSIMULACRA2_REFERENCE`.

Performance has been measured only on macOS ARM64. Treat the first Linux
timings as a new platform lane, recorded separately ([CODECS.md](CODECS.md)).
