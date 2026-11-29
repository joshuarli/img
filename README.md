# WebP scratch archive

This orphan branch preserves small scripts, patches, and records from the November 2026 WebP trials. The paths are relative to `.work/`. They may contain host-specific assumptions. The measured conclusions and supported rebuild steps are in the default branch's WebP measurements and roadmap.

Fetch this archive with `git fetch origin refs/heads/archive/webp-scratch:refs/remotes/origin/archive/webp-scratch`. Restore a selected path by running `git archive origin/archive/webp-scratch PATH | tar -x -C .work` after creating `.work`. `inventory.tsv` lists historical duplicates by Git blob ID and repository path. Fetch the campaign refs, then use `git cat-file blob OID` for those items. See `archive/webp-lanes` for linked checkout snapshots and trial branch tips.

Build products, source copies with a tracked or pinned producer, profiling trace payloads, image outputs, and worker bridge transcripts are excluded. The previous qualification recipes remain on `archive/img-scratch`.
