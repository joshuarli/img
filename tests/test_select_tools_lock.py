import sys
sys.dont_write_bytecode = True
import json, pathlib, subprocess, tempfile, unittest

SCRIPT = pathlib.Path(__file__).resolve().parent.parent / 'scripts/select-tools-lock.py'


def entry(tag: str) -> dict[str, object]:
    return {'repository': 'owner/tool', 'tag': tag, 'product': 'tool', 'version': '', 'assets': {}}


class SelectToolsLock(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.scratch.name)
        self.source = self.root / 'source.json'
        self.source.write_text(json.dumps({'schema': 1, 'tools': {
            'kache': entry('k'), 'llvm': entry('l'), 'mold': entry('m')}}))
        self.destination = self.root / 'selected.json'

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def run_script(self, *tools: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run([sys.executable, '-I', str(SCRIPT), str(self.source), str(self.destination), *tools],
                              capture_output=True, text=True, check=False)

    def test_keeps_only_the_named_tools_and_the_schema(self) -> None:
        result = self.run_script('mold', 'llvm')
        self.assertEqual(result.returncode, 0, result.stderr)
        selected = json.loads(self.destination.read_text())
        self.assertEqual(selected, {'schema': 1, 'tools': {'mold': entry('m'), 'llvm': entry('l')}})

    def test_a_tool_missing_from_the_source_fails_without_writing(self) -> None:
        result = self.run_script('llvm', 'ffmpeg-play-sdk')
        self.assertEqual(result.returncode, 1)
        self.assertIn('ffmpeg-play-sdk', result.stderr)
        self.assertFalse(self.destination.exists())

    def test_no_tools_is_a_usage_error(self) -> None:
        self.assertEqual(self.run_script().returncode, 2)
        self.assertFalse(self.destination.exists())


if __name__ == '__main__':
    unittest.main()
