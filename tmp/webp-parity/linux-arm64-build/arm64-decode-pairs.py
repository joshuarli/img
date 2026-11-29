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
img = out / 'target/dist/examples/webp-decode'
reference = out.parent / 'linux-arm64-reference/libwebp-1.6.0-linux-aarch64/bin/dwebp'
fixtures = sorted((out / 'decode-inputs').glob('*.webp'))
assert len(fixtures) == 10
assert platform.machine() == 'aarch64' and os.sched_getaffinity(0) == {0, 1, 2, 3}
assert gated()


def command(label, source, output, mode):
    if label == 'img':
        return [img, source, output]
    threads = ['-mt'] if mode == 'default' else []
    return [reference, source, '-quiet', '-pam', *threads, '-o', output]


def completed_hash(source, label, output, mode):
    subprocess.run(command(label, source, output, mode), check=True)
    return sha256(output)


document = dict(platform=platform.platform(), cores=sorted(os.sched_getaffinity(0)),
                tools={'img': sha256(img), 'dwebp': sha256(reference)}, modes={})
for mode in ('single', 'default'):
    print(mode, flush=True)
    environment = dict(os.environ)
    environment.pop('RAYON_NUM_THREADS', None)
    if mode == 'single':
        environment['RAYON_NUM_THREADS'] = '1'
    with tempfile.TemporaryDirectory(dir=out, prefix='arm64-decode-') as temp:
        scratch = Path(temp)
        pam = scratch / 'pair.pam'
        expected = {}
        for fixture in fixtures:
            expected[fixture] = completed_hash(fixture, 'dwebp', pam, mode)
            assert completed_hash(fixture, 'img', pam, mode) == expected[fixture], fixture

        def run_round(round_number):
            samples = []
            for index, source in enumerate(fixtures):
                labels = ['img', 'dwebp']
                if (round_number + index) % 2:
                    labels.reverse()
                for label in labels:
                    pam.unlink(missing_ok=True)
                    start = time.perf_counter_ns()
                    with subprocess.Popen(
                        command(label, source, pam, mode),
                        env=environment,
                        stdout=subprocess.DEVNULL,
                    ) as process:
                        _, status, usage = os.wait4(process.pid, 0)
                        process.returncode = os.waitstatus_to_exitcode(status)
                    wall = (time.perf_counter_ns() - start) / 1e9
                    assert process.returncode == 0, (label, source, process.returncode)
                    digest = sha256(pam)
                    assert digest == expected[source], (label, source, digest)
                    samples.append(dict(tool=label, fixture=source.name, round=round_number,
                                        wall=wall, rss_bytes=usage.ru_maxrss * 1024, rgba=digest))
            return samples

        kept, dispositions = run_rounds(9, run_round, wait=10)
        document['modes'][mode] = dict(expected={fixture.name: digest for fixture, digest in expected.items()},
                                      dispositions=dispositions, rounds=kept)
        (out / 'arm64-decode-pairs.json').write_text(json.dumps(document, indent=2) + '\n')
