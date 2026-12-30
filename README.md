# Optimize and convert still images

img optimizes JPEG, PNG, WebP and AVIF with verified decoded fidelity.

The `display` Cargo feature exposes a bounded, orientation-correct RGBA
decoder for GUI clients. See [Display decoding](docs/DISPLAY.md).
New outputs use atomic publication and refuse existing destinations.
This branch contains an operation-first CLI with breaking changes from 0.14.0.

In `~/usr`, run `sh sync tools img` with `gh` authenticated for this private
repository. Prereleases provide checksummed macOS ARM64 and static Linux
ARM64/x86-64 binaries. See [installation and release verification](docs/RELEASE.md).

Optimize a file at the default minimum SSIMULACRA2 score of 95:

```sh
img optimize photo.jpg
```

The output is `photo.optimized.jpg`. If no strictly smaller qualifying candidate
exists, img copies compliant source bytes and reports `unchanged`.
To authorize replacement of the source, add `--in-place`. Keep external editors
and other writers away from that file until img finishes.

Choose among compatible formats at a requested score:

```sh
img optimize photo.jpg --format auto --score 90 --effort balanced
```

Convert to an inferred destination format:

```sh
img convert photo.png -o photo.webp
img convert photo.jpg --max-dimension 2048 -o resized.webp
img convert diagram.png --lossless -o diagram.webp
```

Inspect headers or compare actual encoded representations:

```sh
img inspect photo.jpg --json
img compare photo.png photo.webp --json
```

Process a directory with bounded image workers:

```sh
img optimize ./images --recursive --out-dir ./out --jobs 8
```

Write optimized JPEGs beside their sources in place, skipping outputs that
already exist:

```sh
img optimize ./images --recursive --alongside --format jpg
```

Stream one image through a concrete format:

```sh
cat input.png | img convert - --format webp --lossless -o - > output.webp
```

Run `img --help` for the complete command reference and examples. See [CLI contracts and JSON](docs/CLI.md),
[optimization](docs/OPTIMIZATION.md), [color and metadata](docs/COLOR.md),
[AVIF limitations](docs/AVIF.md), and [independent scoring](docs/SCORING.md).
[Benchmark evidence](BENCHMARKS.md) distinguishes measured results from deferred gates.

Supported hosts are macOS ARM64 and Linux ARM64/x86-64. For source builds and
checks, see [DEVELOPMENT.md](docs/DEVELOPMENT.md). Open defects are in [work/tickets](work/tickets).

img's source is Apache-2.0 with the upstream MIT notice preserved. Every
production dependency is permissively licensed, so binary distributions carry
no copyleft obligations. See [license provenance](docs/PROVENANCE.md) and the
license files.

The WebP backend is experimental; its measured results are in
[BENCHMARKS.md#webp-campaign-results](BENCHMARKS.md#webp-campaign-results).
The JPEG, PNG and AVIF campaign results are in [CODECS.md](docs/CODECS.md), and
vendored sources are in [VENDOR.md](docs/VENDOR.md).
