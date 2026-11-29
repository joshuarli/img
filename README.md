# WebP lane archive

`lanes.tsv` maps each linked checkout in the November 2026 vacation audit to its original base and restorable snapshot. A distinct staged commit preserves the original index tree where applicable. The snapshot includes tracked and untracked changes inventoried by Git. The archive commit keeps those revisions reachable.

Restore an experiment in a clean clone with `git fetch origin refs/heads/archive/webp-lanes:refs/remotes/origin/archive/webp-lanes`, then `git worktree add --detach .work/wt/restored-webp SNAPSHOT` using the selected snapshot ID. Use `git diff BASE SNAPSHOT` to inspect the full saved change. The WebP roadmap and measurements give the supported resume path.

`trials.tsv` inventories divergent trial branches, merge bases, change sizes and commit subjects. Keep them on their published branches as experiment history. They still need their applicable parity gates before any integration. Start qualification with the compact candidate in the roadmap.
