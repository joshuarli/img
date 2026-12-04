"""Write a tools.lock.json holding only the named tools from another lock.

The vendored buildlib (bootstrap/python.lock) rejects tools it does not know, such as the
kache entries in .github/tools.lock.json, so scripts/setup-dev installs from a selection.
Usage: select-tools-lock.py SOURCE DESTINATION TOOL...
"""
import json
import sys


def main(argv: list[str]) -> int:
    if len(argv) < 4:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    source, destination, names = argv[1], argv[2], argv[3:]
    with open(source, encoding='utf-8') as handle:
        lock = json.load(handle)
    missing = [name for name in names if name not in lock['tools']]
    if missing:
        print(f'select-tools-lock: {source} has no entry for {", ".join(missing)}', file=sys.stderr)
        return 1
    lock['tools'] = {name: lock['tools'][name] for name in names}
    with open(destination, 'w', encoding='utf-8') as handle:
        json.dump(lock, handle, indent=2, sort_keys=True)
        handle.write('\n')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
