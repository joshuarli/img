set -eu
root=${1:?}
lane="$root/.work/wt/${2:?}"
out="$root/.work/tmp/webp-parity/${3:?}"
mkdir -p "$out"
export TMPDIR="$root/.work/tmp" CARGO_BUILD_JOBS=4 HOST_CC=/usr/bin/clang HOST_CXX=/usr/bin/clang++ CC=/usr/bin/clang CXX=/usr/bin/clang++
export PATH="$root/.work/tmp/kitware-cmake/CMake.app/Contents/bin:$PATH"
cd "$lane"
cargo build --offline --locked --features build-binary --profile dist --bin img --target-dir "$out/cli-target" --message-format=json > "$out/cli-artifacts.jsonl" 2> "$out/cli-build.log"
artifact=$(jaq -r 'select(.reason=="compiler-artifact" and .target.name=="img" and .executable!=null) | .executable' "$out/cli-artifacts.jsonl")
test -f "$artifact"
cp "$artifact" "$out/img-trial"
shasum -a 256 "$out/img-trial"
