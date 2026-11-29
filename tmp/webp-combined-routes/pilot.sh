. "$PWD/.work/tmp/webp-combined-routes/env.sh"
if [ "${1:-}" != "verify" ]; then
jaq -r --arg prefix "$inputs" '.files[] | [.sha256, ($prefix + "/" + (.path | split("/") | last))] | join("  ")' "$baseline" | shasum -a 256 -c >/dev/null
mkdir -p "$run/pilot"
"$run/img" optimize "$inputs"/*.webp --out-dir "$run/pilot" --score 95 --effort fast -j 2 --quiet --json > "$run/pilot.json"
jaq -e '(.failures | length) == 0 and (.results | length) == 26' "$run/pilot.json"
fi
jaq -r '.results[] | [.input, (.output // .input), "95"] | @tsv' "$run/pilot.json" | "$PWD/.work/bench/loops/target-img/release/verify" > "$run/independent.jsonl"
jaq -se 'length == 26 and all(.[]; .accepted)' "$run/independent.jsonl"
cat "$baseline" "$run/pilot.json" | jaq -se '
  def name: split("/") | last;
  def sizes($tool):
    map(select(.tool == $tool))
    | map(.results | map({key:(.input|name),value:.bytes}) | from_entries)
    | unique
    | if length == 1 and (.[0] | length) == 26 then .[0] else error("inconsistent baseline") end;
  .[0].samples as $samples |
  ($samples | sizes("cwebp-search-optimize")) as $reference |
  ($samples | sizes("img")) as $earlier |
  .[1].results |
  map((.input | name) as $filename | {input:$filename, img:.outputBytes, earlier:$earlier[$filename], cwebp:$reference[$filename], score}) |
  {all:., changed:map(select(.img != .earlier)), larger:map(select(.img > .cwebp))}
' > "$run/winners.json"
jaq '{changed,larger}' "$run/winners.json"
