##! Release packaging and binary verification.

use elf_file
use macho_file
use release_assets
use targets

## A release artifact or binary that must not ship.
export error ReleaseError = Rejected

const SOURCE_ARCHIVE = "img-source.tar.xz"

## The license and provenance files every binary archive carries.
export const NOTICES = [
  "LICENSE-MIT", "LICENSE-APACHE", "docs/PROVENANCE.md",
  "vendor/oxipng/LICENSE", "vendor/libdeflater/LICENSE", "vendor/libdeflate-sys/LICENSE",
  "vendor/libdeflate-sys/libdeflate/COPYING",
  "vendor/libaom/LICENSE", "vendor/libaom/PATENTS", "vendor/libavif/LICENSE",
  "vendor/dav1d/COPYING", "vendor/dav1d/doc/PATENTS",
  "vendor/libaom/third_party/fastfeat/LICENSE",
  "vendor/libaom/third_party/vector/LICENSE", "vendor/libaom/third_party/x86inc/LICENSE",
  "vendor/libjxl/LICENSE", "vendor/libjxl/PATENTS", "vendor/highway/LICENSE",
  "vendor/libjxl/third_party/libjpeg-turbo/LICENSE.md", "vendor/libjxl/third_party/libjpeg-turbo/README.ijg",
  "vendor/libjpeg-turbo/LICENSE.md", "vendor/libjpeg-turbo/README.ijg",
  "vendor/libwebp/COPYING", "vendor/libwebp/PATENTS",
  "vendor/fast-ssim2/LICENSE", "vendor/fast-ssim2/LICENSE.arm", "vendor/fast-ssim2/LICENSE.libjxl",
]

type Artifact = {directory: Str, filename: Str}

proc rejected(message: Str) -> Error {
  ReleaseError.Rejected(message)
}

proc binaries() -> List[Artifact] {
  [
    Artifact(
      directory: f"img-{target.triple}",
      filename: if target.os == "linux" { f"img-{target.triple}-static" } else { f"img-{target.triple}" },
    ) for target in targets.all()
  ]
}

proc child_names(directory: Path) -> Result[List[Str], Error] {
  Ok([child.name for child in fs.children(directory)?.collect()] |> sort |> collect())
}

## Package the downloaded release artifacts in `dist` into `dist/packages`.
export proc package(root: Path, dist: Path) -> Result[Unit, Error] {
  let source = Artifact(directory: "img-source", filename: SOURCE_ARCHIVE)
  let artifacts = binaries() + [source]
  let expected = [artifact.directory for artifact in artifacts] |> sort |> collect()
  if child_names(dist)? != expected {
    return Err(rejected("release must contain exactly the three binary artifacts and corresponding source"))
  }
  for artifact in artifacts {
    let directory = dist / artifact.directory
    if child_names(directory)? != [artifact.filename] or !(directory / artifact.filename).is_file()? {
      return Err(rejected(f"unexpected artifact contents: {artifact.directory}"))
    }
  }

  let packages = dist / "packages"
  packages.mkdir()?
  let _ = fs.copy_file(dist / source.directory / source.filename, packages / source.filename)?
  for artifact in binaries() {
    let staged = fs.tempdir()?
    defer staged.close()
    let stage = staged.host_path()?
    for notice in NOTICES {
      let destination = stage / notice
      destination.parent().mkdir(parents: true)?
      let _ = fs.copy_file(root / notice, destination)?
    }
    let binary = stage / artifact.filename
    let _ = fs.copy_file(dist / artifact.directory / artifact.filename, binary)?
    binary.chmod(0o755)?
    let _ = release_assets.create_archive(stage, packages / f"{artifact.filename}.tar.xz", mtime: 0)?
  }
  let _ = release_assets.write_sha256sums(packages)?
  Ok()
}

proc verify_linkage(binary: Path, triple: Str) -> Result[Unit, Error] {
  let target = targets.target_for_triple(triple)?
  if target.os == "linux" {
    let report = elf_file.inspect(binary)?
    if report.arch != target.machine {
      return Err(rejected(f"expected a {target.machine} binary, found {report.arch}"))
    }
    if report.interpreter != null {
      return Err(rejected("binary has a dynamic interpreter"))
    }
    if report.dependencies.len() > 0 {
      return Err(rejected(f"binary needs shared libraries: {report.dependencies.join(", ")}"))
    }
  } else {
    let report = macho_file.inspect(binary)?
    if report.arch != target.machine {
      return Err(rejected(f"expected a {target.machine} binary, found {report.arch}"))
    }
    for library in report.dependencies {
      if !library.starts_with("/usr/lib/") and !library.starts_with("/System/Library/") {
        return Err(rejected(f"binary needs a library outside the system: {library}"))
      }
    }
  }
  Ok()
}

type Comparison = {score: Float}
type CompareReport = {failures: List[Any], results: List[Comparison]}

## Check a release binary's linkage, then convert an image losslessly and compare the bytes it wrote.
export proc verify(root: Path, executable: Path, triple: Str) -> Result[Unit, Error] {
  let binary = match executable.resolve() {
    Ok(found) => found
    Err(failure) => { return Err(rejected(f"cannot open {executable}: {failure.message}")) }
  }
  verify_linkage(binary, triple)?
  let version = run.text $binary --version
  if !version.starts_with("img ") {
    return Err(rejected(f"unexpected version output: {version}"))
  }
  let scratch = fs.tempdir()?
  defer scratch.close()
  let image = root / "benchmarks/resource-rgb.png"
  let converted = scratch.host_path()? / "exact.webp"
  run $binary convert $image --lossless -o $converted --quiet
  let output = run.text $binary compare $image $converted --json
  let report: CompareReport = json.decode(output)?.require(CompareReport)?
  if report.failures.len() > 0 or report.results.len() != 1 or report.results[0].score != 100.0 {
    return Err(rejected(f"lossless conversion is not identical: {output}"))
  }
  Ok()
}
