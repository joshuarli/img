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
`rust-toolchain.toml` with `rust-src`. It then fetches the locked
crates. It installs no distribution compiler: clang, mold, cmake, git and the AVIF
test oracle's dav1d come from the owned releases pinned in
`.github/tools.lock.json`, installed through `bootstrap/buildlib-tasks`.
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
| `git`, `python3` (3.11+) | `git`, `python3` | `git`, `python3` | `tests/test_bench.py` |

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

`make test` runs the all-features suite, the release packaging tests in
`tests/release/` and `tests/test_bench.py`.

`tests/decode_fuzz.rs` fuzzes `StillImage::decode` and `still::describe` with
damaged versions of the fixtures. An ordinary run takes 10,000 cases per format
from a fixed seed. Any bytes must be refused or decode to the image that
`describe` reports, the same each time, without a panic, a crash, a case longer
than 20 seconds or more memory than 256 bytes per described pixel plus a fixed
margin (measured on Linux only). For a long run, or to replay a case that a run
reported:

```sh
IMG_FUZZ_SEED=7 IMG_FUZZ_CASES=1000000 cargo test --locked --all-features --test decode_fuzz
IMG_FUZZ_SEED=7 IMG_FUZZ_CASE=1234 cargo test --locked --all-features --test decode_fuzz png
```

A failing input is kept in `.work/fuzz/`. Reduce it, add it to the codec's own
suite as a regression, and fix the cause.

## Release packaging

`scripts/release.xsh package` checks the downloaded artifacts and builds the
published `.tar.xz` archives and `SHA256SUMS`. `scripts/release.xsh verify` checks a
built binary's linkage and a lossless conversion; `make release` runs it.

```sh
sh bootstrap/buildlib-tasks scripts/release.xsh package dist
sh bootstrap/xsht test
```

`bootstrap/buildlib-tasks` downloads the XSH runtime and the Buildlib modules that
`bootstrap/buildlib-tasks.lock` pins, verifies their SHA-256 digests, and caches them in
`${XDG_CACHE_HOME:-$HOME/.cache}/buildlib-xsh`. It needs `curl`, CA certificates and
`sha256sum`. `bootstrap/xsht` runs the matching checker and test runner.

To update the pin, copy `bootstrap/buildlib-tasks` from Buildlib verbatim, then replace the
rows in `bootstrap/buildlib-tasks.lock` and `bootstrap/xsht-runtime.lock` with those of
one release. Do not vendor or edit the modules.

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
