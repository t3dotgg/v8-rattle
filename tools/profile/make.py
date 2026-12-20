#!/usr/bin/env python3
"""make.py OUT [--build NAME | --tree FOLDER] [--from ROUND] [-- ARGUMENT..]: makes the profile of d8 again, from runs of the training set. It takes half an hour on an
xlarge box. See README.md.

Of the d8 that tools/port/build.py makes by the arguments of ~/v8/out/NAME, or of the one that the source tree in FOLDER makes itself (docs/notes/tree.md), with these
ARGUMENTs for its build.py, such as `--clang`. The source tree has this file as well: there `tools/profile/make.py -- ARGUMENT..` is enough, and writes profile.txt beside it.
$PORT and $CPP2RT_OPTIONS are for tools/port/build.py.

Each round builds a d8 that counts, with what the rounds before it know, and runs the training set (train.py):

  builtins    only with `--from builtins` and a source tree: V8's own profile of its builtins (tools/builtins-pgo/profiles/x64.profile), made anew in the tree from
              JetStream 3 and Octane, as tools/stock/series.sh makes it with d8 in C++. mksnapshot ignores it for a builtin that has changed since
  calls       counts blocks and calls. The compiler inlines the hot calls, which gives other functions, with other blocks
  functions   so those are counted after it
  order       the compiler makes other code by the counts. What runs in it gives the order of the code
"""
import argparse, os, subprocess, sys, time
from pathlib import Path

import suites

here = Path(__file__).resolve().parent
rounds = ['builtins', 'calls', 'functions', 'order']


def run(command, out=None):
    start = time.time()
    if out:
        with open(out, 'wb') as f:
            subprocess.run(list(map(str, command)), check=True, stdout=f)
    else:
        subprocess.run(list(map(str, command)), check=True)
    print(f'== {time.time() - start:.0f} s: {" ".join(map(str, command))[:200]}', flush=True)


class Pipeline:
    """d8 from V8's C++, by tools/port/build.py."""

    def __init__(self, build):
        self.build, self.at = build, Path(os.environ.get('PORT', Path.home() / 'port')) / build / 'd8'
        self.layout, self.crate, self.to_order = self.at / 'layout', self.at / 'crate', self.at / 'count-order/v8.rts'

    def make(self, what, profile):
        run([here.parent / 'port/build.py', 'd8', '--build', self.build, '--count', what, '--profile', profile])
        return self.at / f'd8.count-{what}'


class Tree:
    """d8 from the source tree, by its own build."""

    def __init__(self, folder, arguments):
        self.folder, self.arguments = folder.absolute(), arguments
        self.out = Path(arguments[arguments.index('--out') + 1]).absolute() if '--out' in arguments else self.folder / 'out'
        work = self.out / 'work'
        self.layout, self.crate, self.to_order = work / 'profile/layout', work / 'crate', work / 'count-order/d8/v8.rts'

    def make(self, what, profile):
        run([self.folder / 'build.py', 'd8', '--count', what, '--profile', profile, *self.arguments])
        return self.out / f'count-{what}/d8'

    def builtins(self, logs):
        program, tools = self.make('builtins', 'no'), self.folder / 'tools/builtins-pgo'
        logs.mkdir(exist_ok=True)
        weights = {'jetstream3': 1, 'octane': 3}  # with what their counts are multiplied: the first runs longer
        jobs = [subprocess.Popen([program, f'--turbo-profiling-output={logs / it}.log', *suites.arguments(it)], cwd=suites.folder / it, stdout=subprocess.DEVNULL) for it in weights]
        if any([it.wait() for it in jobs]):
            sys.exit('make.py: a run of the counting builtins failed')
        run([here / 'merge-builtin-counts.py' if suites.is_tree else here.parent / 'stock/merge-builtin-counts.py', logs / 'both.log', *(f'{logs / it}.log:{weight}' for it, weight in weights.items())])
        run([sys.executable, tools / 'get_hints.py', logs / 'both.log', tools / 'profiles/x64.profile'])


def main():
    words = sys.argv[1:]
    words, more = (words[:words.index('--')], words[words.index('--') + 1:]) if '--' in words else (words, [])
    p = argparse.ArgumentParser(usage=__doc__, add_help=False)
    p.add_argument('out', **({'nargs': '?', 'default': str(here / 'profile.txt')} if suites.is_tree else {}))
    p.add_argument('--build', default='stock')
    p.add_argument('--tree', type=Path, default=suites.root if suites.is_tree else None)
    p.add_argument('--from', dest='first', default='calls', choices=rounds)
    p.add_argument('--keep', type=Path, default=Path.home() / 'profile')
    options = p.parse_args(words)
    d8, keep = Tree(options.tree, more) if options.tree else Pipeline(options.build), options.keep
    keep.mkdir(exist_ok=True)
    if options.first == 'builtins':
        d8.builtins(keep / 'builtins')
        options.first = 'calls'
    profiles = {'calls': 'no', 'functions': keep / 'calls.txt', 'order': keep / 'compiler.txt'}
    for name in rounds[rounds.index(options.first):]:
        program, counts = d8.make('order' if name == 'order' else 'blocks', profiles[name]), keep / name
        run([here / 'train.py', program, counts])
        files = sorted(counts.glob('*.counts'))
        if name == 'order':
            run([here / 'counts.py', 'after', program, *files], keep / 'order.sums')
            run([here / 'counts.py', 'sums', program, *sorted(counts.glob('start-*.counts'))], keep / 'start.sums')
            run([d8.layout, 'plan', d8.to_order, keep / 'compiler.txt', keep / 'order.sums', keep / 'start.sums'], keep / 'order.txt')
        else:
            run([here / 'counts.py', name, program, *files], keep / f'{name}.txt')
            run([here / 'counts.py', 'names', program], keep / f'{name}.names')
            if name == 'functions':
                (keep / 'compiler.txt').write_bytes((keep / 'calls.txt').read_bytes() + (keep / 'functions.txt').read_bytes())
    (keep / 'all.txt').write_bytes((keep / 'compiler.txt').read_bytes() + (keep / 'order.txt').read_bytes())
    run([here / 'names.py', 'list', d8.crate], keep / 'crate.names')
    run([here / 'names.py', 'pack', keep / 'all.txt', *(keep / f'{it}.names' for it in ('calls', 'functions', 'crate')), keep / 'packed.txt'])
    if options.out.endswith('.zst'):
        run(['zstd', '-19', '-qf', keep / 'packed.txt', '-o', options.out])
    else:
        Path(options.out).write_bytes((keep / 'packed.txt').read_bytes())
    print(f'{options.out}: {os.path.getsize(options.out) / 1e6:.1f} MB', flush=True)
    # At the end, where its warning isn't overlooked.
    run([here / 'names.py', 'check', keep / 'packed.txt', d8.crate])


if __name__ == '__main__':
    main()
