import json
import os
from pathlib import Path
import subprocess
import sys
import time

repo, out, root = map(Path, sys.argv[1:])
sys.path.insert(0, str(repo / 'benchmarks/codecs'))
from evidence import gated, run_rounds, sha256

assert gated()
fixtures = root / '.work/wt/webp-optimize-reference/.work/tmp/webp-optimize-inputs'
reference = root / '.work/tmp/webp-reference/libwebp-1.6.0-linux-x86-64/bin/dwebp'
tools = {'baseline': out / 'img-base', 'trial': out / 'img-trial'}
environment = dict(os.environ, LC_ALL='C')
environment.pop('RAYON_NUM_THREADS', None)
record = dict(cores=sorted(os.sched_getaffinity(0)), threads='default',
              tools={key: sha256(path) for key, path in tools.items()}, cases=[])

for name in ('large', 'mm-logo-alpha', 'photopea-ui', 'photo-01', 'coffee'):
    encoded = fixtures / f'{name}-vp8l.webp'
    source = out / f'{name}.pam'
    subprocess.run([reference, '-quiet', '-pam', encoded, '-o', source], check=True)
    print(name, flush=True)
    expected = None
    for label, executable in tools.items():
        result = out / f'{name}-{label}.webp'
        rebuilt = out / f'{name}-{label}.pam'
        subprocess.run([executable, source, '1', result], env=environment, check=True)
        subprocess.run([reference, '-quiet', '-pam', result, '-o', rebuilt], check=True)
        assert sha256(rebuilt) == sha256(source), name
        digest = sha256(result)
        if expected is None:
            expected = digest
        assert digest == expected, name

    def measure(round_index):
        order = list(tools) if round_index % 2 == 0 else list(reversed(tools))
        samples = []
        for label in order:
            result = out / f'{name}-{label}.webp'
            start = time.perf_counter_ns()
            child = subprocess.run(['/usr/bin/time', '-f', '%M', tools[label], source, '1', result],
                                   env=environment, capture_output=True, text=True, check=True)
            wall = (time.perf_counter_ns() - start) / 1e9
            digest = sha256(result)
            assert digest == expected, (name, label, digest)
            samples.append(dict(tool=label, round=round_index, wall=wall, rss=int(child.stderr.splitlines()[-1]) * 1024,
                                sha256=digest, bytes=result.stat().st_size))
        return samples

    kept, dispositions = run_rounds(5, measure, wait=10)
    record['cases'].append(dict(fixture=name, samples=[r for pair in kept for r in pair], dispositions=dispositions))
    (out / 'capture.json').write_text(json.dumps(record, indent=2) + '\n')
