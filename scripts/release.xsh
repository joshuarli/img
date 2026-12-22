use release_lib

const USAGE = "usage: release.xsh package DIST | verify BINARY TARGET"

proc finish(result: Result[Unit, Error]) {
  if let Err(failure) = result {
    eprint f"release: {failure.message}"
    exit 1
  }
}

let root = fs.cwd()?.resolve()?
match args {
  ["package", dist] => finish(release_lib.package(root, Path(dist)))
  ["verify", binary, target] => {
    finish(release_lib.verify(root, Path(binary), target))
    print f"verified {target}: linkage and actual-byte identity 100"
  }
  else => {
    eprint $USAGE
    exit 2
  }
}
