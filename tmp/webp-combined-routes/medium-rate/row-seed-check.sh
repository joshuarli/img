set -eu
root="$HOME/repos/joshuarli/img"
run="$root/.work/tmp/webp-row-seed"
source="$root/.work/tmp/webp-photopea-long-guard/ordinary-z6/measured.pam"
reference="$root/.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" TMPDIR="$root/.work/tmp"
export RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=4 RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cd "$run/direct"
taskset -c 0-3 cargo build --offline --locked --profile dist
cd "$run/codecs/webpkit"
export CARGO_TARGET_DIR="$root/.work/tmp/webp-suffix-offsets/test-target"
taskset -c 0-3 cargo test --offline --locked --release --features rayon --lib lossless::vp8l::backref::tests
taskset -c 0-3 cargo check --offline --locked --no-default-features --features alloc
unset CARGO_TARGET_DIR
export WEBP_PHOTO_COMPOSITION=0-0-sg WEBP_PHOTO_PARSE=optimal-quad WEBP_PHOTO_META_BITS=5 WEBP_PHOTO_CACHE=7
export WEBP_ENTROPY_MAP_LABELS=reverse WEBP_PARSE_ENTROPY_MAP=1 WEBP_COPY_INTERVALS=both RAYON_NUM_THREADS=1
trial="$run/direct/target/dist/webp-pam-direct"
mkdir -p "$run/rate"
WEBP_PHOTO_CHAIN_CAP=8 WEBP_TRIAL_FLAT_RUN_STRIDE=32 taskset -c 0-3 "$trial" "$source" 1 "$run/rate/control.webp"
cmp "$run/rate/control.webp" "$root/.work/tmp/webp-flat-run-parse/rate/8-32.webp"
printf 'seed\thop\tstride\tbytes\n' > "$run/rate/sweep.tsv"
for seed in rle lookahead extended; do
  export WEBP_TRIAL_ROW_SEED="$seed"
  for cap in 3 4 8 16; do
    export WEBP_PHOTO_CHAIN_CAP="$cap"
    for stride in 4 16 32; do
      file="$run/rate/$seed-$cap-$stride.webp"
      WEBP_TRIAL_FLAT_RUN_STRIDE="$stride" taskset -c 0-3 "$trial" "$source" 1 "$file"
      "$reference/dwebp" -quiet "$file" -pam -o "$run/rate/decoded.pam"
      cmp "$source" "$run/rate/decoded.pam"
      printf '%s\t%s\t%s\t%s\n' "$seed" "$cap" "$stride" "$(wc -c < "$file" | tr -d ' ')" >> "$run/rate/sweep.tsv"
    done
  done
done
cat "$run/rate/sweep.tsv"
