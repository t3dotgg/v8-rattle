#!/usr/bin/env python3
"""train.py PROGRAM OUT: runs a counting d8 on the training set, and leaves files with counts in OUT. See README.md.

The set is what our opponent's own profile was made from (tools/stock/pgo.sh: JetStream 3, Octane, empty scripts), and general programs beside it, so that
nothing depends on those two: SunSpider, Kraken, V8's js-perf-test and a part of its tests.

Each run has one CPU, since threads on several would lose counts to each other: a counter's addition isn't atomic. All runs on one CPU go into one file.
"""
import collections, concurrent.futures, json, os, queue, re, subprocess, sys, time
from pathlib import Path

import suites
from counts import Program
from suites import v8


def perf_tests(folder, it, path='', main=None, flags=(), arguments=()):
    """The programs of a file such as js-perf-test/JSTests1.json, which V8's own performance bots read."""
    path, main = os.path.join(path, *it.get('path', [])), it.get('main', main)
    flags, arguments = [*flags, *filter(None, it.get('flags', []))], [*arguments, *it.get('test_flags', [])]
    tests = it.get('tests', [])
    if any(set(test) & {'tests', 'path', 'main', 'test_flags'} for test in tests):
        for test in tests:
            yield from perf_tests(folder, test, path, main, flags, arguments)
    else:
        yield f'perf {path} {" ".join(arguments)}', folder / path, [*flags, main, *(['--', *arguments] if arguments else [])]


def jobs(program):
    """(name, folder, arguments), those that take longest first."""
    found = [(f'jetstream3 whole', suites.folder / 'jetstream3', suites.arguments('jetstream3'))]
    found += [(f'octane whole {i}', suites.folder / 'octane', suites.arguments('octane')) for i in range(2)]
    found += [(f'{suite} {part}', suites.folder / suite, suites.arguments(suite, part)) for suite in suites.SUITES for part in suites.parts_of(suite, program)]
    data = v8 / 'test/benchmarks/data'
    for it in sorted((data / 'kraken').glob('*-data.js')):
        found.append((f'kraken {it.stem}', data / 'kraken', [it.name, it.name.replace('-data.js', '.js')]))
    # A SunSpider program takes a few milliseconds, as a script in a page does. So its first run counts most.
    found += [(f'sunspider {it.stem}', data / 'sunspider', [it.name]) for it in sorted((data / 'sunspider').glob('*.js'))] * 5
    for it in sorted((v8 / 'test/js-perf-test').glob('JSTests*.json')):
        found += perf_tests(it.parent, json.loads(it.read_text()))
    tests = sorted((v8 / 'test/mjsunit').rglob('*.js'))
    for it in tests[::12]:
        text = it.read_text(errors='replace')
        if not re.search(r'Flags:|%[A-Z]\w+\(|MODULE|mjsunit\.js', text):
            found.append((f'mjsunit {it.stem}', v8, ['test/mjsunit/mjsunit.js', str(it)]))
    return found + [('start', suites.folder, ['-e', ''])] * 40


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    program, out = os.path.abspath(sys.argv[1]), Path(sys.argv[2]).absolute()
    out.mkdir(parents=True, exist_ok=True)
    for it in out.iterdir():
        it.unlink()
    it = Program(program)
    where, cpus = f'{it.low:x} {it.high:x}', queue.Queue()
    for cpu in sorted(os.sched_getaffinity(0)):
        cpus.put(cpu)
    ends, seconds = collections.defaultdict(collections.Counter), collections.Counter()

    def one(job):
        name, folder, arguments = job
        cpu, start = cpus.get(), time.time()
        group = name.split(' ')[0]
        try:
            done = subprocess.run(['taskset', '-c', str(cpu), program, *arguments], cwd=folder, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors='replace', timeout=1500,
                                  env={**suites.ENV, 'COUNTERS': f'{where} {out}/{group}-{cpu}.counts'})
            code, text = done.returncode, done.stdout + done.stderr
        except subprocess.TimeoutExpired:
            code, text = 'none', 'took too long'
        finally:
            cpus.put(cpu)
        ends[group][code] += 1
        seconds[group] += time.time() - start
        if code and group != 'mjsunit' or time.time() - start > 200:
            print(f'{name}: exit code {code} after {time.time() - start:.0f} s: {" ".join(text.split())[-300:] if code else ""}', flush=True)

    start = time.time()
    with concurrent.futures.ThreadPoolExecutor(cpus.qsize()) as pool:
        list(pool.map(one, jobs(program)))
    for group, codes in ends.items():
        print(f'{group:12} {sum(codes.values()):5} runs, {seconds[group]:6.0f} s, exit codes: ' + ', '.join(f'{code}: {n}' for code, n in codes.items()))
    print(f'{time.time() - start:.0f} s in all')


if __name__ == '__main__':
    main()
