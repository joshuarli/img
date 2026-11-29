#!/bin/sh
set -eu
root="$PWD"
w3="$root/.work/tmp/webp-w3"
for level in 1 6 9; do
  timed="$w3/single-l$level/timed.json"
  test -s "$timed"
  jaq -f "$w3/paired-ratios.jaq" "$timed" > "$w3/single-l$level/ratios.json"
  shasum -a 256 "$timed"
done
cat "$w3/single-l1/ratios.json" "$w3/single-l6/ratios.json" "$w3/single-l9/ratios.json" | jaq -s '
add | map(select(.tool=="subimage-literal")) |
{cases:length, levels:(group_by(.level)|map({level:.[0].level,count:length,
  largest_wall:max_by(.wall),largest_rss:max_by(.rss),largest_bytes:max_by(.bytes)})),
 wall_over:[.[]|select(.wall>1.05)],rss_over:[.[]|select(.rss>1.1)]}'
