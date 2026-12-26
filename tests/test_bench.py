import sys
sys.dont_write_bytecode = True
import importlib.machinery, importlib.util, os, pathlib, runpy, shlex, subprocess, sys, tempfile, unittest
import struct, zlib
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parent.parent
loader = importlib.machinery.SourceFileLoader('bench', str(ROOT / 'scripts/bench'))
spec = importlib.util.spec_from_loader('bench', loader)
bench = importlib.util.module_from_spec(spec)
loader.exec_module(bench)


def names(chosen): return [w['name'] for w, _ in chosen]


class Selection(unittest.TestCase):
    def test_webp_holdout_uses_only_the_reserved_originals(self):
        prepare = runpy.run_path(str(ROOT / 'benchmarks/codecs/webp-optimize-inputs.py'))
        manifest = ROOT / 'benchmarks/corpus/qualification/manifest.json'
        sources = prepare['holdout_originals'](ROOT, manifest)
        self.assertEqual({path.name for path, _ in sources}, {pathlib.Path(item).name for item in bench.corpus_set('scenario', 'holdout')})
        self.assertTrue(all(path == ROOT / '.work/qcorpus' / entry['file'] and entry['split'] == 'holdout'
                            for path, entry in sources))

    def test_tier_is_a_ceiling_and_picks_the_highest_level_below_it(self):
        chosen, excluded = bench.select('change')
        self.assertIn('workflow-scored', names(chosen))
        self.assertNotIn('jpeg-decode', names(chosen))
        self.assertIn('jpeg-decode', [n for n, _ in excluded])
        self.assertEqual(dict((w['name'], l) for w, l in bench.select('scenario')[0])['workflow-scored'], 'scenario')
        self.assertEqual(names(bench.select('edit')[0]), ['harness'])

    def test_names_and_areas_are_distinct_selectors(self):
        self.assertEqual(names(bench.select('change', only=['batch'])[0]), ['batch'])
        self.assertEqual(sorted(names(bench.select('full', areas=['decode'])[0])), ['avif-decode', 'jpeg-decode', 'png-decode'])
        with self.assertRaises(SystemExit): bench.select('change', only=['decode'])
        with self.assertRaises(SystemExit): bench.select('change', areas=['batch-throughput'])

    def test_unknown_and_empty_selections_fail(self):
        with self.assertRaises(SystemExit): bench.select('change', only=['nope'])
        with self.assertRaises(SystemExit): bench.select('change', skip=['nope'])
        with self.assertRaises(SystemExit): bench.select('change', only=['png-decode'])
        with self.assertRaises(SystemExit): bench.select('edit', skip=['harness'])

    def test_skips_are_reported_as_exclusions(self):
        chosen, excluded = bench.select('change', skip=['batch'])
        self.assertNotIn('batch', names(chosen))
        self.assertIn(('batch', 'skipped by --skip'), excluded)

    def test_corpus_sets_are_deterministic_dev_files(self):
        smoke = bench.corpus_set('smoke')
        self.assertEqual(len(smoke), len(set(smoke)))
        self.assertTrue(set(smoke) <= set(bench.corpus_set('scenario')) <= set(bench.corpus_set('dev')))
        self.assertFalse(bench.UNSUPPORTED & set(bench.corpus_set('dev')))

    def test_holdout_is_selected_only_explicitly_and_never_overlaps_dev(self):
        dev = set(bench.corpus_set('dev'))
        holdout = set(bench.corpus_set('scenario', split='holdout'))
        self.assertTrue(holdout)
        self.assertFalse(dev & holdout)
        self.assertTrue(set(bench.corpus_set('scenario')) <= dev)


class WebpFidelity(unittest.TestCase):
    def test_decoded_png_preserves_webp_profile_without_changing_pixels(self):
        verify = runpy.run_path(str(ROOT / 'benchmarks/codecs/webp-fidelity.py'))
        png = bytes.fromhex('89504e470d0a1a0a0000000d4948445200000001000000010802000000907753de'
                            '0000000c49444154789c63606060000000040001f61738550000000049454e44ae426082')
        profile = b'profile with odd len!'
        with tempfile.TemporaryDirectory() as directory:
            source, decoded = (pathlib.Path(directory) / name for name in ('source.webp', 'decoded.png'))
            for icc in (None, profile):
                chunk = b'' if icc is None else b'ICCP' + struct.pack('<I', len(icc)) + icc + b'\0'
                body = b'WEBP' + chunk
                source.write_bytes(b'RIFF' + struct.pack('<I', len(body)) + body)
                with patch('subprocess.run', side_effect=lambda *_args, **_kwargs: decoded.write_bytes(png)) as decoder:
                    verify['decode_for_score']('dwebp', source, decoded)
                    decoder.assert_called_once_with(['dwebp', '-quiet', source, '-o', decoded], check=True)
                output = decoded.read_bytes()
                if icc is None:
                    self.assertEqual(output, png)
                else:
                    length = struct.unpack_from('>I', output, 33)[0]
                    name, payload = output[37:41], output[41:41 + length]
                    self.assertEqual(name, b'iCCP')
                    self.assertEqual(zlib.decompress(payload.split(b'\0', 1)[1][1:]), profile)
                    self.assertEqual(struct.unpack_from('>I', output, 41 + length)[0], zlib.crc32(name + payload))
                    self.assertEqual(output[:33] + output[45 + length:], png)


class Guards(unittest.TestCase):
    def run_bench(self, *args, env=None):
        return subprocess.run([sys.executable, str(ROOT / 'scripts/bench'), *args], capture_output=True, text=True,
                              env={**os.environ, **(env or {})}, cwd=ROOT)

    def test_full_tier_needs_explicit_confirmation(self):
        p = self.run_bench('run', '--tier', 'full', '--only', 'historical', '--base', 'HEAD')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('manual-only', p.stderr)

    def test_failed_preflight_runs_nothing(self):
        with tempfile.TemporaryDirectory() as empty:
            runs = bench.WORK / 'runs'
            before = set(runs.iterdir()) if runs.exists() else set()
            p = self.run_bench('run', '--only', 'workflow-lossless', '--base', 'HEAD', env={'BENCH_CORPUS': empty})
            after = set(runs.iterdir()) if runs.exists() else set()
        self.assertEqual(p.returncode, 2, p.stdout + p.stderr)
        self.assertIn('qualification corpus', p.stdout)
        self.assertIn('nothing ran', p.stdout)
        self.assertEqual(before, after)

    def test_dry_run_prints_commands_and_writes_nothing(self):
        runs = bench.WORK / 'runs'
        before = set(runs.iterdir()) if runs.exists() else set()
        p = self.run_bench('run', '--tier', 'scenario', '--only', 'workflow-scored', '--base', 'HEAD', '--dry-run')
        after = set(runs.iterdir()) if runs.exists() else set()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertIn('benchmarks/codecs/workflow.py', p.stdout)
        self.assertIn('WORKFLOW_SCORES=90', p.stdout)
        self.assertIn('WORKFLOW_VERIFIER=', p.stdout)
        self.assertEqual(before, after)

    def test_decode_report_names_candidate_and_reference(self):
        p = self.run_bench('run', '--tier', 'scenario', '--only', 'jpeg-decode', '--base', 'HEAD', '--dry-run')
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertRegex(p.stdout, r'jpeg/decode-report.py \S+run.json new base')

    def test_holdout_dry_run_uses_only_holdout_inputs(self):
        p = self.run_bench('run', '--tier', 'scenario', '--only', 'workflow-lossless', '--base', 'HEAD', '--split', 'holdout', '--dry-run')
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        dev = set(bench.corpus_set('dev'))
        named = {pathlib.Path(w).name for w in p.stdout.split() if w.endswith(('.png', '.jpg'))}
        self.assertTrue(named)
        self.assertFalse(named & dev)



    def test_score_exact_dry_run_uses_the_declared_split(self):
        # Inspect only the manifest metadata and planned arguments. Dry runs
        # must not access held-out image contents or write benchmark evidence.
        sources = __import__('json').loads(bench.MANIFEST.read_text())['sources']
        by_name = {entry['file']: entry for entry in sources}
        dev = bench.corpus_set('smoke', split='dev')
        holdout = [entry['file'] for entry in sources
                   if entry['split'] == 'holdout' and entry['file'] not in bench.UNSUPPORTED]
        self.assertTrue(holdout)
        self.assertFalse(set(dev) & set(holdout))
        runs = bench.WORK / 'runs'
        before = set(runs.iterdir()) if runs.exists() else set()
        for split, expected in ((None, dev), ('dev', dev), ('holdout', holdout)):
            with self.subTest(split=split):
                args = ['run', '--only', 'score-exact', '--base', 'HEAD', '--dry-run']
                if split:
                    args += ['--split', split]
                result = self.run_bench(*args)
                self.assertEqual(result.returncode, 0, 'score-exact planning failed')
                command, = [shlex.split(line) for line in result.stdout.splitlines()
                            if 'benchmarks/codecs/score/score-exact.py ' in line]
                script = next(i for i, part in enumerate(command) if part.endswith('/score-exact.py'))
                destination = pathlib.Path(command[script + 1])
                self.assertEqual(destination.parent.name.endswith('-holdout'), split == 'holdout')
                planned = command[script + 6:]
                wanted = [f'{name}:{"webp" if by_name[name]["alpha"] else "jpeg"}' for name in expected]
                self.assertEqual(len(planned), len(wanted))
                self.assertTrue(planned == wanted, 'score-exact planned another split or format')
        after = set(runs.iterdir()) if runs.exists() else set()
        self.assertEqual(before, after)


sys.path.insert(0, str(ROOT / 'benchmarks/codecs'))
import verdict


class Budgets(unittest.TestCase):
    def test_ci_relative_to_budget_decides_status(self):
        self.assertEqual(verdict.judge('wall', [(str(i), 0.9 + i * 0.001) for i in range(10)])['status'], 'within')
        self.assertEqual(verdict.judge('wall', [(str(i), 1.2 + i * 0.001) for i in range(10)])['status'], 'regression')
        self.assertEqual(verdict.judge('wall', [('a', 0.8), ('b', 1.3), ('c', 0.95), ('d', 1.25)])['status'], 'inconclusive')

    def test_single_cases_over_the_per_case_limit_are_listed(self):
        v = verdict.judge('bytes', [('fine', 1.0), ('bad', 1.2)], disposed={})
        self.assertEqual(v['cases_over'], [('bad', 1.2)])

    def test_cases_over_the_limit_need_a_disposition(self):
        cases = [('fine', 1.0), ('bad', 1.2)]
        with tempfile.TemporaryDirectory() as d:
            path = pathlib.Path(d) / 'v.json'
            self.assertTrue(verdict.write(path, [verdict.judge('bytes', cases, disposed={})]))
            disposed = verdict.judge('bytes', cases, disposed={'bytes': {'bad': 'named size-for-speed tradeoff'}})
            self.assertEqual(disposed['undisposed'], [])
            self.assertEqual(disposed['dispositions'], {'bad': 'named size-for-speed tradeoff'})



FAKE_IMG = r"""#!/usr/bin/env python3
import json, os, subprocess, sys
tool, state = os.path.basename(sys.argv[0]), os.environ['FAKE_STATE']
counter = os.path.join(state, tool + '.calls')
call = int(open(counter).read()) if os.path.exists(counter) else 0
open(counter, 'w').write(str(call + 1))
plan = json.loads(os.environ['FAKE_PLAN'])[tool]
entry = plan[min(call, len(plan) - 1)]
content = lambda source: (entry if isinstance(entry, str) else entry.get(os.path.basename(source), entry['*'])) + ':' + os.path.basename(source)
spawn = os.environ.get('FAKE_SPAWN')
if spawn and not os.path.exists(os.path.join(state, 'spawned')):
    open(os.path.join(state, 'spawned'), 'w').close()
    subprocess.Popen([spawn, '1.5'], start_new_session=True)
args = sys.argv[2:]
budget = {}
if sys.argv[1] == 'batch':
    _, mode, _, dest, *sources = args
    budget = {'memoryBudgetBytes': int(os.environ['IMG_MEMORY_BUDGET'])}
    with open(os.path.join(state, 'reference.threads'), 'w') as thread_log:
        thread_log.write(mode)
elif '--out-dir' in args:
    dest = args[args.index('--out-dir') + 1]
    sources = args[:args.index('--out-dir')]
    if sys.argv[1] == 'optimize':
        with open(os.path.join(state, 'img.threads'), 'w') as thread_log:
            thread_log.write(os.environ.get('RAYON_NUM_THREADS', 'default'))
else:
    dest = None
if dest is not None:
    os.makedirs(dest)
    results = []
    for source in sources:
        out = os.path.join(dest, os.path.basename(source))
        open(out, 'w').write(content(source))
        results.append(dict(input=source, output=out, outputBytes=os.path.getsize(out), format='png'))
    print(json.dumps(dict(schemaVersion=1, results=results, failures=[], **budget)))
else:
    open(args[args.index('-o') + 1], 'w').write(content(args[0]))
"""

FAKE_VERIFIER = r"""#!/usr/bin/env python3
import json, os, sys
log = open(os.path.join(os.environ['FAKE_STATE'], 'verified.log'), 'a')
for line in sys.stdin:
    source, output, requirement = line.rstrip('\n').split('\t')
    log.write(line)
    good = open(output).read().startswith('good')
    print(json.dumps(dict(source=source, output=output, requirement=requirement, exact=None, score=95.0 if good else 10.0, accepted=good, error=None)))
"""


FIXED_RESOURCES = """
import itertools, os, runpy, sys, time, types
wait4 = os.wait4
def fixed_wait4(*args):
    pid, status, usage = wait4(*args)
    return pid, status, types.SimpleNamespace(ru_maxrss=1048576)
os.wait4 = fixed_wait4
time.perf_counter = itertools.count().__next__
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name='__main__')
"""


class Evidence(unittest.TestCase):
    """End-to-end runs of the workflow and batch runners against a scripted img and verifier, ungated."""

    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp(dir=os.environ.get('TMPDIR')))
        self.addCleanup(__import__('shutil').rmtree, self.dir)
        self.state = self.dir / 'state'; self.state.mkdir()
        for name, text in (('new', FAKE_IMG), ('base', FAKE_IMG), ('verify', FAKE_VERIFIER)):
            (self.dir / name).write_text(text); (self.dir / name).chmod(0o755)
        self.inputs = self.dir / 'in'; self.inputs.mkdir()
        for name in ('a.png', 'b.png'):
            (self.inputs / name).write_text('source')

    def env(self, plan, **extra):
        return {**os.environ, 'BENCH_GATE': '0', 'BENCH_DISQUALIFYING': 'no-such-process', 'FAKE_STATE': str(self.state),
                'FAKE_PLAN': __import__('json').dumps(plan), 'WORKFLOW_FORMATS': 'png', 'WORKFLOW_SCORES': '90',
                'WORKFLOW_VERIFIER': str(self.dir / 'verify'), 'BATCH_VERIFIER': str(self.dir / 'verify'), **extra}

    def script(self, name, *args, env):
        # Artifact-verification tests need stable resource samples, independent of process startup noise.
        entry = ['-c', FIXED_RESOURCES] if name in ('workflow.py', 'batch.py') else []
        return subprocess.run([sys.executable, *entry, str(ROOT / 'benchmarks/codecs' / name), *map(str, args)], capture_output=True, text=True, env=env)

    def workflow(self, plan, rounds, **extra):
        env = self.env(plan, **extra)
        run = self.script('workflow.py', self.dir / 'run.json', rounds, 'balanced', f'new={self.dir / "new"}', f'base={self.dir / "base"}', '--',
                          self.inputs / 'a.png', env=env)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        report = self.script('workflow-report.py', self.dir / 'run.json', 'new', 'base', env=env)
        return __import__('json').loads((self.dir / 'run.json').read_text()), report

    def verified_lines(self):
        return (self.state / 'verified.log').read_text().splitlines()

    def test_an_unverified_earlier_round_fails_the_case_even_when_the_last_round_verifies(self):
        doc, report = self.workflow({'new': ['bad', 'good'], 'base': ['good']}, rounds=2)
        self.assertEqual([x['verified'] for x in doc['samples'] if x['tool'] == 'new'], [False, True])
        self.assertIn('failed new a.png png 90 verifier rejected a timed output', report.stdout)
        self.assertEqual(report.returncode, 4, report.stdout)

    def test_zero_jointly_successful_cases_is_insufficient_evidence(self):
        _, report = self.workflow({'new': ['bad'], 'base': ['good']}, rounds=1)
        self.assertIn('INSUFFICIENT EVIDENCE', report.stdout)
        self.assertIn('new failed cases base completed', report.stdout)
        self.assertEqual(report.returncode, 4)

    def test_identical_outputs_are_verified_once_and_distinct_outputs_each(self):
        doc, report = self.workflow({'new': ['good', 'good-variant', 'good'], 'base': ['good']}, rounds=3)
        self.assertEqual(report.returncode, 0, report.stdout + report.stderr)
        self.assertEqual(len(self.verified_lines()), 2)
        self.assertEqual(len({x['sha256'] for x in doc['samples']}), 2)
        self.assertTrue(all(x['verified'] and pathlib.Path(x['output']).exists() for x in doc['samples']))

    def test_workflow_reports_ignore_legacy_cpu_values_and_keep_wall_and_size_gates(self):
        import json
        doc, report = self.workflow({'new': ['good'], 'base': ['good']}, rounds=1)
        self.assertEqual(report.returncode, 0, report.stdout + report.stderr)
        self.assertTrue(all('cpu' not in x for x in doc['samples']))
        path = self.dir / 'run.json'
        verdict_path = path.with_suffix('.verdict.json')
        original_verdict = verdict_path.read_text()
        self.assertEqual({v['metric'] for v in json.loads(original_verdict)}, {'wall', 'peak_rss_bytes', 'bytes'})
        for x in doc['samples']:
            x['cpu'] = 1e9 if x['tool'] == 'new' else 1.0
        path.write_text(json.dumps(doc))
        legacy = self.script('workflow-report.py', path, 'new', 'base', env=self.env({}))
        self.assertEqual(legacy.returncode, 0, legacy.stdout + legacy.stderr)
        self.assertEqual(legacy.stdout, report.stdout)
        self.assertEqual(verdict_path.read_text(), original_verdict)
        for metric in ('wall', 'bytes'):
            with self.subTest(metric=metric):
                regressed = json.loads(json.dumps(doc))
                for x in regressed['samples']:
                    if x['tool'] == 'new': x[metric] *= 2
                path.write_text(json.dumps(regressed))
                failed = self.script('workflow-report.py', path, 'new', 'base', env=self.env({}))
                self.assertEqual(failed.returncode, 3, failed.stdout + failed.stderr)
                self.assertEqual(next(v['status'] for v in json.loads(verdict_path.read_text()) if v['metric'] == metric), 'regression')

    def test_a_round_overlapping_a_build_is_discarded_with_its_disposition(self):
        # A renamed BusyBox sleep symlink is not a valid applet on Alpine.
        build = self.dir / 'fakebuild'
        source = self.dir / 'fakebuild.c'; source.write_text('#include <unistd.h>\nint main(void) { sleep(2); return 0; }\n')
        subprocess.run([*shlex.split(os.environ.get('CC', 'cc')), str(source), '-o', str(build)], check=True, capture_output=True)
        doc, report = self.workflow({'new': ['good'], 'base': ['good']}, rounds=1, BENCH_DISQUALIFYING='fakebuild', FAKE_SPAWN=str(build))
        self.assertRegex(doc['dispositions'][0]['disposition'], r'^discarded: overlapped fakebuild \(pid \d+\)$')
        self.assertEqual(doc['dispositions'][-1], {'attempt': len(doc['dispositions']), 'disposition': 'kept', 'round': 0})
        self.assertEqual(doc['discarded_rounds'], len(doc['dispositions']) - 1)
        self.assertEqual({x['round'] for x in doc['samples']}, {0})
        self.assertIn('overlapped fakebuild', report.stdout)

    def batch(self, plan, rounds):
        return self.script('batch.py', self.dir / 'batch.json', rounds, self.inputs, 'lossless', f'new={self.dir / "new"}', f'base={self.dir / "base"}',
                           '--', 1, 2, env=self.env(plan))

    def test_batch_fails_when_any_timed_run_produced_an_unverified_output(self):
        p = self.batch({'new': ['good', {'a.png': 'bad', '*': 'good'}, 'good'], 'base': ['good']}, rounds=2)
        self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
        self.assertIn('equivalent-work check failed', p.stdout)
        self.assertIn('verified 2/3 distinct outputs covering 15/16 timed outputs', p.stdout)
        self.assertRegex(p.stdout, r'new -j 2 round 0 lacks \S+/a.png\n')

    def test_batch_with_no_commonly_verified_input_is_insufficient_evidence(self):
        p = self.batch({'new': ['bad'], 'base': ['good']}, rounds=1)
        self.assertEqual(p.returncode, 4, p.stdout + p.stderr)
        self.assertIn('INSUFFICIENT EVIDENCE', p.stdout)

    def test_batch_verifies_each_distinct_output_once(self):
        p = self.batch({'new': ['good'], 'base': ['good']}, rounds=3)
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        self.assertEqual(len(self.verified_lines()), 2)
        doc = __import__('json').loads((self.dir / 'batch.json').read_text())
        self.assertTrue(all('cpu' not in x for x in doc['samples']))
        self.assertNotIn('cpu ', p.stdout.lower())

    def test_webp_batch_runs_both_encoders_in_the_requested_thread_mode(self):
        (self.inputs / 'source.webp').write_text('source')
        capture = self.dir / 'batch.json'
        for mode, rayon in [('single', '1'), ('default', 'default')]:
            with self.subTest(mode=mode):
                environment = self.env({'new': ['good'], 'base': ['good']},
                                       WEBP_BATCH_THREADS=mode, RAYON_NUM_THREADS='4',
                                       IMG_MEMORY_BUDGET='4294967296')
                run = self.script('batch.py', capture, 1, self.inputs, 'webp95',
                                  f'img={self.dir / "new"}', f'cwebp-search-optimize={self.dir / "base"}',
                                  '--', 2, env=environment)
                self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
                self.assertEqual((self.state / 'img.threads').read_text(), rayon)
                self.assertEqual((self.state / 'reference.threads').read_text(), mode)
                self.assertEqual(__import__('json').loads(capture.read_text())['codec_threading'], mode)


if __name__ == '__main__':
    unittest.main()
