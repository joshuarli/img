use archive
use elf_file
use release_assets
use release_lib

const BINARIES = [
  "img-aarch64-apple-darwin",
  "img-aarch64-unknown-linux-musl-static",
  "img-x86_64-unknown-linux-musl-static",
]

proc staged_release(ctx: TestContext, name: Str) -> Result[Path, Error] {
  let dist = test.temp_dir(ctx, name:)? / "dist"
  for binary in BINARIES {
    let directory = dist / binary.replace("-static", with: "")
    directory.mkdir(parents: true)?
    (directory / binary).write("binary fixture")?
  }
  let source = dist / "img-source"
  source.mkdir()?
  (source / "img-source.tar.xz").write("source fixture")?
  Ok(dist)
}

proc root() -> Result[Path, Error] {
  fs.cwd()?.resolve()
}

test archives_carry_the_notices_and_are_deterministic { |ctx|
  var runs: List[Map[Str]] = []
  for name in ["first", "second"] {
    let dist = staged_release(ctx, name)?
    release_lib.package(root()?, dist)?
    let packages = dist / "packages"
    release_assets.verify_sha256sums(packages)?
    var digests: Map[Str] = {}
    for child in fs.children(packages)?.collect() {
      digests = digests.set(child.name, hash.sha256(child.path.read_bytes()?).hex())
    }
    let expected = [f"{binary}.tar.xz" for binary in BINARIES] + ["img-source.tar.xz", "SHA256SUMS"]
    assert (digests.keys() |> sort |> collect()) == (expected |> sort |> collect())
    assert (packages / "img-source.tar.xz").read_text()? == "source fixture"
    runs += [digests]

    for binary in BINARIES {
      let entries = archive.list(packages / f"{binary}.tar.xz", .Tar, compression: .Xz)? |> collect()
      let files = [entry for entry in entries if entry.kind == .File]
      assert [entry.path.display() for entry in files] == (release_lib.NOTICES + [binary] |> sort |> collect())
      for entry in entries {
        assert entry.uid == 0 and entry.gid == 0 and entry.modified == 0, entry.path.display()
      }
      for entry in files {
        assert entry.mode == (if entry.path.display() == binary { 0o755 } else { 0o644 }), entry.path.display()
      }
    }
  }
  assert runs[0] == runs[1]
}

proc refusal(result: Result[Unit, Error]) -> Str {
  match result {
    Ok(_) => ""
    Err(failure) => failure.message
  }
}

test packaging_refuses_unexpected_artifacts { |ctx|
  let extra = staged_release(ctx, "extra-directory")?
  (extra / "img-extra").mkdir()?
  let outcome = refusal(release_lib.package(root()?, extra))
  assert outcome == "release must contain exactly the three binary artifacts and corresponding source", outcome

  let renamed = staged_release(ctx, "renamed")?
  let darwin = renamed / "img-aarch64-apple-darwin"
  (darwin / "img-aarch64-apple-darwin").rename(to: darwin / "other")?
  let misnamed = refusal(release_lib.package(root()?, renamed))
  assert misnamed == "unexpected artifact contents: img-aarch64-apple-darwin", misnamed

  let linked = staged_release(ctx, "linked")?
  let ordinary = linked / "img-x86_64-unknown-linux-musl/img-x86_64-unknown-linux-musl-static"
  let shared = linked.parent() / "shared-binary"
  ordinary.rename(to: shared)?
  ordinary.symlink(to: shared)?
  let symlinked = refusal(release_lib.package(root()?, linked))
  assert symlinked == "unexpected artifact contents: img-x86_64-unknown-linux-musl", symlinked

  let crowded = staged_release(ctx, "crowded")?
  (crowded / "img-source/extra").write("extra")?
  let surplus = refusal(release_lib.package(root()?, crowded))
  assert surplus == "unexpected artifact contents: img-source", surplus
  assert !(crowded / "packages").exists()?
}

test checksums_detect_a_tampered_package { |ctx|
  let dist = staged_release(ctx, "tampered")?
  release_lib.package(root()?, dist)?
  let packages = dist / "packages"
  (packages / "img-aarch64-apple-darwin.tar.xz").write("tampered")?
  let outcome = refusal(release_assets.verify_sha256sums(packages))
  assert "digest mismatch for img-aarch64-apple-darwin.tar.xz" in outcome, outcome
}

proc elf_image(machine: Int, interpreter: Bool) -> Result[Bytes, Error] {
  let segment_type = if interpreter { elf_file.PT_INTERP } else { elf_file.PT_LOAD }
  let name = bytes.concat([bytes.from_text("/lib/ld.so"), bytes.zero(1)?])
  Ok(bytes.concat([
    bytes.from_ints([127, 69, 76, 70, 2, 1, 1, 0])?, bytes.zero(8)?,
    bytes.pack_le(elf_file.ET_EXEC, 2)?, bytes.pack_le(machine, 2)?, bytes.pack_le(1, 4)?,
    bytes.pack_le(0, 8)?, bytes.pack_le(64, 8)?, bytes.pack_le(0, 8)?, bytes.pack_le(0, 4)?,
    bytes.pack_le(64, 2)?, bytes.pack_le(56, 2)?, bytes.pack_le(1, 2)?, bytes.zero(6)?,
    bytes.pack_le(segment_type, 4)?, bytes.pack_le(elf_file.PF_R, 4)?, bytes.pack_le(120, 8)?,
    bytes.pack_le(120, 8)?, bytes.pack_le(120, 8)?, bytes.pack_le(name.len(), 8)?, bytes.pack_le(name.len(), 8)?,
    bytes.pack_le(1, 8)?, name,
  ]))
}

test verification_refuses_wrong_or_dynamic_binaries { |ctx|
  let binary = test.temp_dir(ctx, name: "verify")? / "img"
  binary.write(elf_image(elf_file.EM_AARCH64, false)?)?
  let machine = refusal(release_lib.verify(root()?, binary, "x86_64-unknown-linux-musl"))
  assert machine == "expected a x86_64 binary, found aarch64", machine

  binary.write(elf_image(elf_file.EM_X86_64, true)?)?
  let dynamic = refusal(release_lib.verify(root()?, binary, "x86_64-unknown-linux-musl"))
  assert dynamic == "binary has a dynamic interpreter", dynamic

  let unknown = refusal(release_lib.verify(root()?, binary, "riscv64-unknown-linux-musl"))
  assert "target not supported" in unknown, unknown
}
