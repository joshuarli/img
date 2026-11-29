set -eu
scratch=$1
rules=$2
name=$3
candidate="$scratch/$name-filter.git"
git clone --no-local --mirror "$scratch/baseline.git" "$candidate"
cd "$candidate"
python3 - "$scratch/git-filter-repo" "$rules" <<'PY'
import pathlib
import subprocess as sp
import sys

filter_repo, rules = sys.argv[1:]
paths = [line.removeprefix('literal:') for line in pathlib.Path(rules).read_text().splitlines()]
def list_refs(namespace):
    return sp.check_output(['git','for-each-ref','--format=%(refname)', namespace],text=True).splitlines()
def affected(ref):
    return bool(sp.check_output(['git','log','-1','--format=%H',ref,'--',*paths]))
tags = list_refs('refs/tags')
if any(affected(tag) for tag in tags):
    raise SystemExit('a published tag reaches a selected path')
heads = list_refs('refs/heads')
rewrite = [ref for ref in heads if affected(ref)]
keep = [ref for ref in heads if ref not in rewrite]
if not rewrite:
    raise SystemExit('no affected branch')
sp.run([sys.executable,filter_repo,'--paths-from-file',rules,'--invert-paths',
        '--prune-empty','never','--prune-degenerate','never','--preserve-commit-hashes',
        '--preserve-commit-encoding','--refs',*rewrite,
        *['^'+ref for ref in tags+keep]], check=True)
PY
git diff --exit-code refs/heads/master refs/heads/master -- .
