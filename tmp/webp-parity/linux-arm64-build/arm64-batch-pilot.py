import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

repo = Path.cwd()
sys.path.insert(0, str(repo / 'benchmarks/codecs'))
from evidence import gated, run_rounds, sha256

out = Path(__file__).resolve().parent
target = out / 'target/dist'
sources = [
    out.parent / 'score-reference/inputs/coffee-vp8l.webp',
    out.parent / 'batch-reference-macos/ui-text-21-vp8.webp',
]
tools = {'img': target / 'img', 'reference': target / 'webp-in-process-reference'}
ui_hash = '15ba86c9ba6753669f63988f0085a56bcb4844cd0fa960489b69f12eb73e3706'
expected = {
    'img': ['85267186923a9db6baa277241b8a881a8212fd4602a3ece7d4c98ac7bdf67f76', ui_hash],
    'reference': ['c2f3e9f16a6bcd5b090998e4d47c9f6a6f2ecbd1b48a703b27ad6267bfd6c4c5', ui_hash],
}
environment = dict(os.environ, IMG_MEMORY_BUDGET='419430400')
environment.pop('RAYON_NUM_THREADS', None)
assert platform.machine() == 'aarch64' and os.sched_getaffinity(0) == {0, 1, 2, 3}
assert gated()
for source, known_hash in zip(sources, expected['img'], strict=True):
    assert sha256(source) == known_hash


def round_pair(round_number):
    labels = list(tools)
    if round_number % 2:
        labels.reverse()
    pair = []
    for label in labels:
        with tempfile.TemporaryDirectory(dir=out, prefix='arm64-round-') as scratch:
            destination = Path(scratch) / 'out'
            command = (
                [tools[label], 'batch', '95', 'default', '2', destination, *sources]
                if label == 'reference' else
                [tools[label], 'optimize', *sources, '--out-dir', destination,
                 '--score', '95', '--effort', 'fast', '-j', '2', '--json', '--quiet']
            )
            start = time.perf_counter()
            with subprocess.Popen(command, stdout=subprocess.PIPE, env=environment) as process:
                stdout = process.stdout.read()
                _, status, usage = os.wait4(process.pid, 0)
                process.returncode = os.waitstatus_to_exitcode(status)
            wall = time.perf_counter() - start
            assert process.returncode == 0, (label, process.returncode)
            report = json.loads(stdout)
            assert not report['failures'] and len(report['results']) == 2
            if label == 'reference':
                assert report['memoryBudgetBytes'] == 419430400
            by_source = {r['input']: r['output'] for r in report['results']}
            hashes = [sha256(by_source[str(source)]) for source in sources]
            assert hashes == expected[label], hashes
            pair.append(dict(tool=label, round=round_number, wall=wall, rss_bytes=usage.ru_maxrss * 1024,
                             output_hashes=hashes, succeeded=len(hashes)))
    return pair


kept, dispositions = run_rounds(5, round_pair, wait=10)
document = dict(platform=platform.platform(), cores=sorted(os.sched_getaffinity(0)),
                memory_budget_bytes=419430400, image_workers=2, thread_mode='default',
                tools={label: sha256(binary) for label, binary in tools.items()},
                dispositions=dispositions, pairs=kept)
(out / 'arm64-batch-pilot.json').write_text(json.dumps(document, indent=2) + '\n')
