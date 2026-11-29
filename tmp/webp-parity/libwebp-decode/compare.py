import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

root, out, reference, input_dir, baseline, candidate = map(Path, sys.argv[1:])
sys.path.insert(0, str(root / 'benchmarks/codecs'))
from evidence import gated, run_rounds, sha256
import runpy

measure = runpy.run_path(str(root / 'benchmarks/codecs/webp-decode.py'))['measure']
assert gated()
assert subprocess.check_output([reference, '-version'], text=True).splitlines()[0] == '1.6.0'
tools = {'baseline': baseline, 'trial': candidate, 'dwebp': reference}
fixtures = sorted(input_dir.glob('*.webp'))
assert len(fixtures) == 10
document = dict(
    architecture=platform.machine(), platform=platform.platform(),
    available_cores=sorted(os.sched_getaffinity(0)) if hasattr(os, 'sched_getaffinity') else os.cpu_count(),
    binaries={label: sha256(path) for label, path in tools.items()},
    inputs={source.name: sha256(source) for source in fixtures}, modes={},
)
for mode in ('single', 'default'):
    print(mode, flush=True)
    environment = dict(os.environ, LC_ALL='C')
    environment.pop('RAYON_NUM_THREADS', None)
    if mode == 'single':
        environment['RAYON_NUM_THREADS'] = '1'
    with tempfile.TemporaryDirectory(dir=out, prefix='decode-') as scratch:
        pam = Path(scratch) / 'samples.pam'

        def command(label, source):
            if label != 'dwebp':
                return [tools[label], source, pam]
            mt = ['-mt'] if mode == 'default' else []
            return [reference, '-quiet', '-pam', *mt, source, '-o', pam]

        expected = {}
        for source in fixtures:
            for label in ('dwebp', 'baseline', 'trial'):
                subprocess.run(command(label, source), env=environment, check=True, timeout=30)
                digest = sha256(pam)
                if label == 'dwebp':
                    expected[source.name] = digest
                assert expected[source.name] == digest, (label, source.name, digest)

        def timed(round_number):
            samples = []
            for index, source in enumerate(fixtures):
                order = list(tools)
                shift = (index + round_number) % len(order)
                for label in order[shift:] + order[:shift]:
                    pam.unlink(missing_ok=True)
                    stats = measure(command(label, source), environment)
                    digest = sha256(pam)
                    assert digest == expected[source.name], (label, source, digest)
                    samples.append(dict(fixture=source.name, decoder=label, round=round_number, sha256=digest, **stats))
            return samples

        kept, dispositions = run_rounds(9, timed, wait=10)
        document['modes'][mode] = dict(rounds=kept, dispositions=dispositions, outputs=expected)
        (out / 'capture.json').write_text(json.dumps(document, indent=2) + '\n')
