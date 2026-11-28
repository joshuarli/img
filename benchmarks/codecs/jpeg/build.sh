#!/bin/sh
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)
scratch=${JPEG_SCRATCH:-$repo/.work/tmp/jpeg-candidates}
mkdir -p "$scratch"
[ -d "$scratch/libjpeg-turbo/.git" ] || git clone --depth 1 --branch 3.1.1 https://github.com/libjpeg-turbo/libjpeg-turbo.git "$scratch/libjpeg-turbo"
[ -d "$scratch/mozjpeg/.git" ] || git clone --depth 1 --branch v4.1.5 https://github.com/mozilla/mozjpeg.git "$scratch/mozjpeg"
[ -d "$scratch/libjxl/.git" ] || git clone --depth 1 --branch v0.11.1 --recurse-submodules --shallow-submodules https://github.com/libjxl/libjxl.git "$scratch/libjxl"
[ "$(git -C "$scratch/libjpeg-turbo" rev-parse HEAD)" = 7723f50f3f66b9da74376e6d8badb6162464212c ]
[ "$(git -C "$scratch/mozjpeg" rev-parse HEAD)" = 6c9f0897afa1c2738d7222a0a9ab49e8b536a267 ]
[ "$(git -C "$scratch/libjxl" rev-parse HEAD)" = 794a5dcf0d54f9f0b20d288a12e87afb91d20dfc ]
cmake -S "$scratch/libjpeg-turbo" -B "$scratch/turbo-build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DENABLE_SHARED=OFF -DCMAKE_INSTALL_LIBDIR=lib
cmake --build "$scratch/turbo-build" -j4
cmake --install "$scratch/turbo-build" --prefix "$scratch/turbo-install"
cmake -S "$scratch/libjxl" -B "$scratch/jxl-build" -G Ninja -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF -DJPEGXL_ENABLE_BENCHMARK=OFF -DJPEGXL_ENABLE_EXAMPLES=OFF -DJPEGXL_ENABLE_MANPAGES=OFF -DJPEGXL_ENABLE_DOXYGEN=OFF -DJPEGXL_ENABLE_OPENEXR=OFF -DJPEGXL_ENABLE_SJPEG=OFF -DJPEGXL_BUNDLE_LIBPNG=ON -DBUILD_SHARED_LIBS=OFF -DCMAKE_DISABLE_FIND_PACKAGE_GIF=ON -DJPEG_LIBRARY="$scratch/turbo-install/lib/libjpeg.a" -DJPEG_INCLUDE_DIR="$scratch/turbo-install/include" '-DCMAKE_C_FLAGS=-include math.h' -DCMAKE_CXX_FLAGS="-I$scratch/jxl-build/third_party/libpng"
if [ "${DECODE_ONLY:-0}" = 1 ]; then
  cmake --build "$scratch/jxl-build" --target jpegli-static hwy -j4
  set -- -DPNG_SUPPORTED=OFF
else
  cmake --build "$scratch/jxl-build" --target cjpegli djpegli -j4
  set -- -DPNG_SUPPORTED=ON \
    "-DPNG_PNG_INCLUDE_DIR=$scratch/libjxl/third_party/libpng" \
    "-DZLIB_INCLUDE_DIR=$scratch/libjxl/third_party/zlib" \
    "-DCMAKE_LIBRARY_PATH=$scratch/jxl-build/third_party/libpng;$scratch/jxl-build/third_party/zlib" \
    "-DCMAKE_C_FLAGS=-I$scratch/jxl-build/third_party/libpng -I$scratch/jxl-build/third_party/zlib"
fi
cmake -S "$scratch/mozjpeg" -B "$scratch/moz-local" -G Ninja -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_BUILD_TYPE=Release -DENABLE_SHARED=OFF "$@"
cmake --build "$scratch/moz-local" -j4
[ "${DECODE_ONLY:-0}" = 1 ] && exit 0
mkdir -p "$scratch/decode"
cat > "$scratch/decode/Cargo.toml" <<EOF
[package]
name = "jpeg-candidate-decode"
version = "0.1.0"
edition = "2021"
[[bin]]
name = "jpeg-candidate-decode"
path = "$repo/benchmarks/codecs/jpeg/decode.rs"
[dependencies]
zune-jpeg = "=0.5.15"
zenjpeg = "=0.8.4"
enough = "=0.4.5"
EOF
cargo build --release -j4 --manifest-path "$scratch/decode/Cargo.toml" --target-dir "$scratch/decode-target"
mkdir -p "$scratch/encode"
cat > "$scratch/encode/Cargo.toml" <<EOF
[package]
name = "jpeg-candidate-encode"
version = "0.1.0"
edition = "2021"
[[bin]]
name = "jpeg-candidate-encode"
path = "$repo/benchmarks/codecs/jpeg/encode.rs"
[dependencies]
mozjpeg-rs = "=0.9.2"
zenjpeg = "=0.8.4"
enough = "=0.4.5"
libc = "=0.2.183"
EOF
cargo build --release -j4 --manifest-path "$scratch/encode/Cargo.toml" --target-dir "$scratch/decode-target"
c++ -std=c++17 -O3 -DUSE_JPEGLI -I"$scratch/libjxl" -I"$scratch/turbo-install/include" "$repo/benchmarks/codecs/jpeg/encode.cc" "$scratch/jxl-build/lib/libjpegli-static.a" "$scratch/jxl-build/third_party/highway/libhwy.a" -o "$scratch/encode-jpegli"
c++ -std=c++17 -O3 -I"$scratch/mozjpeg" -I"$scratch/moz-local" "$repo/benchmarks/codecs/jpeg/encode.cc" "$scratch/moz-local/libjpeg.a" -o "$scratch/encode-moz"
root=$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)
mkdir -p "$scratch/integrated"
cat > "$scratch/integrated/Cargo.toml" <<EOF2
[package]
name = "jpegli-integrated-measure"
version = "0.1.0"
edition = "2024"
[[bin]]
name = "encode-integrated"
path = "$root/benchmarks/codecs/jpeg/encode-integrated.rs"
[dependencies]
img = { path = "$root", features = ["build-binary"] }
libc = "0.2"
[profile.release]
opt-level = 3
lto = "thin"
panic = "abort"
strip = false
[profile.dist]
inherits = "release"
lto = "fat"
codegen-units = 1
strip = true
[patch.crates-io]
oxipng = { path = "$root/vendor/oxipng" }
libdeflater = { path = "$root/vendor/libdeflater" }
libdeflate-sys = { path = "$root/vendor/libdeflate-sys" }
fast-ssim2 = { path = "$root/vendor/fast-ssim2" }
EOF2
cp "$root/Cargo.lock" "$scratch/integrated/Cargo.lock"
cargo build --profile dist -j4 --manifest-path "$scratch/integrated/Cargo.toml" --target-dir "$scratch/integrated-target"
cp "$scratch/integrated-target/dist/encode-integrated" "$scratch/encode-integrated"
mkdir -p "$scratch/encode-loop"
cat > "$scratch/encode-loop/Cargo.toml" <<EOF3
[package]
name = "jpeg-encode-loop"
version = "0.1.0"
edition = "2024"
[[bin]]
name = "jpeg-encode-loop"
path = "$root/benchmarks/codecs/jpeg/encode-loop.rs"
[dependencies]
img = { path = "$root", features = ["build-binary"] }
zenjpeg = { version = "=0.8.4", default-features = false, features = ["decoder", "zencodec", "yuv"] }
enough = "=0.4.5"
[profile.release]
lto = "thin"
codegen-units = 1
[patch.crates-io]
oxipng = { path = "$root/vendor/oxipng" }
libdeflater = { path = "$root/vendor/libdeflater" }
libdeflate-sys = { path = "$root/vendor/libdeflate-sys" }
fast-ssim2 = { path = "$root/vendor/fast-ssim2" }
EOF3
cargo build --release -j4 --manifest-path "$scratch/encode-loop/Cargo.toml" --target-dir "$scratch/encode-loop-target"
JPEG_SCRATCH="$scratch" "$root/benchmarks/codecs/jpeg/decode-build.sh"
