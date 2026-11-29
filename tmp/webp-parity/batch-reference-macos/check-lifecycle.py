import os
from pathlib import Path
import signal
import subprocess
import sys
import time

reference, coffee, ui, output = map(Path, sys.argv[1:])
environment = dict(os.environ, IMG_MEMORY_BUDGET='419430400')
for arguments in ([], [coffee, 'bad', 'single', output], ['batch', '95', 'single', '0', output, coffee], ['batch', '95', 'single', '2', output, coffee, coffee]):
    result = subprocess.run([reference, *arguments], capture_output=True, env=environment, timeout=5)
    assert result.returncode == 2 and b'usage:' in result.stderr and not result.stdout, result

with subprocess.Popen([reference, 'batch', '95', 'single', '1', output, coffee, ui],
                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=environment) as process:
    time.sleep(.15)
    process.send_signal(signal.SIGTERM)
    stdout, stderr = process.communicate(timeout=20)
    assert process.returncode == -signal.SIGTERM, (process.returncode, stdout, stderr)
    assert not output.exists(), list(output.iterdir()) if output.exists() else None
print('four invalid invocations exited 2 with usage; SIGTERM reraised before any output')
