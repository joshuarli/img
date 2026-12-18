#!/usr/bin/env python3
"""Run `make ci` as root in the img-builder image, then hand the host paths it touched back to the runner.

Environment: PLATFORM and TARGET select the image; KACHE_CACHE_DIR is the host store that
laputa-systems/buildlib/kache-restore selected (kache-save persists it afterwards).
"""
import os
import subprocess
import sys
from pathlib import Path

workspace = Path(os.environ['GITHUB_WORKSPACE'])
cache = Path(os.environ['RUNNER_TEMP']) / 'img-ci'
kache = Path(os.environ['KACHE_CACHE_DIR'])
mounts = [(workspace, '/img'), (kache, '/kache'), (cache / 'cargo-registry', '/root/.cargo/registry'), (cache / 'cargo-git', '/root/.cargo/git')]
for host, _ in mounts:
    host.mkdir(parents=True, exist_ok=True)

command = ['docker', 'run', '--rm', '--init', '--platform', os.environ['PLATFORM'], '-w', '/img', '-e', 'KACHE_CACHE_DIR=/kache']
for host, guest in mounts:
    command += ['-v', f'{host}:{guest}']
command += [f"img-builder:{os.environ['TARGET']}", 'make', 'ci']

try:
    status = subprocess.run(command, check=False).returncode
finally:
    # The container ran as root and scripts/ci-check gave the checkout root, the store and the registries to its verifier user.
    owner = f'{os.getuid()}:{os.getgid()}'
    subprocess.run(['sudo', 'chown', '-R', owner, str(cache), str(kache)], check=True)
    subprocess.run(['sudo', 'chown', owner, str(workspace)], check=True)
sys.exit(status)
