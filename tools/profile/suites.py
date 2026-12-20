"""What d8 gets to run JetStream 3 and Octane, whole or one part, as bench/run.py measures them. Both lie in $SUITES (default: .work/bench/suites), in the folders jetstream3 and octane."""
import os, subprocess
from pathlib import Path

root = Path(__file__).resolve().parent.parent.parent
is_tree = (root / 'v8.rs').exists()  # V8 in Rattle as source, and not the project that makes it from C++
folder = Path(os.environ.get('SUITES', root / '.work/bench/suites')).absolute()
v8 = Path(os.environ.get('V8', root if is_tree else Path.home() / 'v8'))  # who has V8's tests
SUITES = {'jetstream3': ['cli.js', '--', '--dump-json-results'], 'octane': ['run.js']}
# Nothing of the caller's environment reaches a d8.
ENV = {'PATH': '/usr/bin:/bin', 'HOME': '/nonexistent', 'LC_ALL': 'C.UTF-8', 'TZ': 'UTC'}
# The programs of Octane and their files, without the .js.
OCTANE = {it: [it] for it in 'richards deltablue crypto raytrace earley-boyer regexp splay navier-stokes pdfjs mandreel code-load box2d'.split()}
OCTANE |= {'gbemu': ['gbemu-part1', 'gbemu-part2'], 'zlib': ['zlib', 'zlib-data'], 'typescript': ['typescript', 'typescript-input', 'typescript-compiler']}


def arguments(suite, part=None):
    if part is None:
        return SUITES[suite]
    if suite == 'octane':  # what its run.js does with all of them
        report = "BenchmarkSuite.RunSuites({NotifyResult: (name, score) => print(name + ': ' + score), NotifyError: (name, error) => {throw error}, "
        return ['base.js', *(f'{it}.js' for it in OCTANE[part]), '-e', report + "NotifyScore: () => print('Score (version 9): of one part')})"]
    return [*SUITES[suite], f'--test={part}']


def parts_of(suite, d8):
    if suite == 'octane':
        return list(OCTANE)
    return subprocess.run([d8, 'cli.js', '--', '--dump-test-list'], cwd=folder / suite, env=ENV, capture_output=True, text=True, check=True).stdout.split()
