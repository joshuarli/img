set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-flat-run-parse"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
export RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=4 RUSTFLAGS="-C link-arg=-fuse-ld=mold -C force-frame-pointers=yes"
export CARGO_TARGET_DIR="$run/profile-target" CARGO_PROFILE_DIST_STRIP=false CARGO_PROFILE_DIST_DEBUG=1
cd "$run/direct"
taskset -c 0-3 cargo build --offline --locked --profile dist
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
export WEBP_TRIAL_FLAT_RUN_STRIDE=32 WEBP_PHOTO_CHAIN_CAP=8
mkdir -p "$run/profile"
taskset -c 0-3 perf record -e instructions:u -F 997 --call-graph fp -o "$run/profile/instructions.perf.data" -- \
  sh -c 'for i in $(seq 1 32); do "$1" "$2" 1 "$3" || exit; done' sh \
  "$CARGO_TARGET_DIR/dist/webp-pam-direct" "$source" "$run/profile/flat.webp"
cmp "$run/profile/flat.webp" "$run/rate/8-32.webp"
perf report --stdio --no-children -g none --percent-limit 2 -i "$run/profile/instructions.perf.data" | tee "$run/profile/summary.txt"
