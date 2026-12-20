#!/usr/bin/env python3
"""origin.py [ARGUMENT OF build.py]...: builds from nothing, and shows what the programs were made from: `origin.py d8 --rattle .. --clang ..`

It runs `build.py` with a new folder (out/origin, or --out) under strace, which writes down each file that any process of the build opens, and then says:

  ran        all programs that ran: the compilers, the system's, and what this build has made
  read       all files that they read, by place: this tree, Rattle, clang, Rust, C's headers, the system. Nothing else may be there
  C and C++  what clang read of this tree, by library: only third_party/, and what is ours for Linux (rt/native, natives.c). V8 has no such file here but the
             headers of its API, for programs in C++ that use libv8.so, and the build doesn't read those
  builtins   that no file that was read has a piece of the builtins' machine code or of the snapshot in it: they are made here
  programs   for each one the origin of all that the C++ linker put into it, and that no library has a name of V8's C++

Exit code 0 only if all of that holds. OUT/origin.txt lists each file that was read: its place, its sha256, and which programs read it.
`--again`: only the report, of the build that is there.
"""
import collections, concurrent.futures, hashlib, os, random, re, shutil, subprocess, sys

source = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
sys.path.insert(0, source)
import build

# C and C++ of others, and C and assembly that was written for this port.
THEIRS = 'third_party/', 'buildtools/third_party/'
OURS = 'rt/native/', 'natives.c', 'embed/for_cxx.c', 'src/snapshot/embedded/embedded-empty.S', 'tools/profile/counters.c'
# For programs in C++ that use libv8.so: V8's headers as they are, and such programs. No program of this build reads them.
FOR_EMBEDDERS = 'include/', 'gen/include/', 'third_party/wasm-api/', 'test/embed/'
C = re.compile(r'\.(c|cc|cpp|cxx|h|hh|hpp|inc|S|s|asm|ipp|tcc)$')
# The namespaces of V8's C++ as a mangled name begins with them, and how V8's own C functions are called.
V8 = re.compile(r'_ZN[KVRO]*(2v8|5cppgc|10heap_base|12v8_inspector|11v8_inspector|8torque|4v8_)|_ZT[VISTC]N?(2v8|5cppgc|10heap_base|12v8_inspector)|v8_|Builtins_')
problems = []


def problem(text):
    problems.append(text)
    print(f'  NOT AS IT SHOULD BE: {text}')


def table(rows):
    widths = [max(len(str(row[i])) for row in rows) for i in range(len(rows[0]))]
    for row in rows:
        print('  ' + '  '.join(f'{cell:<{w}}' if i == 0 else f'{cell:>{w}}' for i, (cell, w) in enumerate(zip(row, widths))))


def trace(command, folder):
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)
    calls = 'execve,open,openat,openat2,creat,fork,vfork,clone,clone3'
    if subprocess.run(['strace', '-ff', '--seccomp-bpf', '-qq', '-y', '-z', '-s', '512', '-e', 'signal=none', '-e', f'trace={calls}', '-o', f'{folder}/of', *command]).returncode:
        sys.exit('origin.py: the build failed')


def opened(folder):
    """What strace wrote, a file for each thread, as {path: names of the programs that read it}, all paths that some program wrote, and {program: how often it ran}."""
    call, start = re.compile(r'(?:open|openat|openat2|creat)\((.*)\) = \d+<(.*)>$'), re.compile(r'(?:fork|vfork|clone|clone3)\(.*\) = (\d+)')
    read, written, ran, program = collections.defaultdict(set), set(), collections.Counter(), {}
    for name in sorted(os.listdir(folder), key=lambda it: os.stat(f'{folder}/{it}').st_ctime_ns):
        program.setdefault(name.rsplit('.', 1)[1], None)
    of, parent = {}, {}
    for thread in program:
        with open(f'{folder}/of.{thread}', errors='replace') as f:
            of[thread] = f.read().splitlines()
        for line in of[thread]:
            if it := start.match(line):
                parent[it[1]] = thread

    def name_of(thread):
        """The program that a thread was started by, or in."""
        while thread:
            names = [line.split('"')[1] for line in of.get(thread, ()) if line.startswith('execve("')]
            if names:
                return os.path.basename(names[-1])
            thread = parent.get(thread)
        return '?'

    for thread, lines in of.items():
        now = name_of(parent.get(thread)) if thread in parent else '?'
        for line in lines:
            if line.startswith('execve("'):
                now = os.path.basename(line.split('"')[1])
                ran[os.path.realpath(line.split('"')[1])] += 1
            elif it := call.match(line):
                path = it[2].removesuffix('<char 1:3>').removesuffix(' (deleted)')
                if re.search(r'O_WRONLY|O_RDWR|O_CREAT', it[1]) or line.startswith('creat'):
                    written.add(path)
                else:
                    read[path].add(now)
    return read, written, ran


def places(here):
    """The folders that a build may read from, and what they are."""
    rust = subprocess.run([here.options.rustc, '--print', 'sysroot'], capture_output=True, text=True, check=True).stdout.strip()
    found = [(here.out, 'made by this build'), (source, 'this tree'), (here.rattle, 'Rattle'), (f'{here.rattle}/build/rattle', 'Rattle'), (f'{here.rattle}/library', 'Rattle'),
             (here.clang, 'clang'), (rust, 'Rust')]
    if here.options.sysroot:
        found.append((here.options.sysroot, "C's headers and libraries"))
    found += [(it, 'the system: Python, glibc, shells') for it in ('/usr', '/lib', '/lib64', '/bin', '/etc', sys.prefix, sys.base_prefix)]
    found += [(it, 'the kernel') for it in ('/proc', '/sys', '/dev', 'pipe:', 'socket:', 'anon_inode:')]
    return [(os.path.realpath(it) if it.startswith('/') else it, what) for it, what in found]


def place_of(path, known):
    return next((what for at, what in known if path == at or path.startswith(at if at[0] != '/' else f'{at}/')), None)


def sha256(path):
    with open(path, 'rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def sha256_if_there(path):
    return sha256(path) if os.path.isfile(path) else 'gone'


def show_ran(here, ran):
    print('Programs that the build ran\n')
    known, rows = places(here), []
    for path, count in sorted(ran.items(), key=lambda it: -it[1]):
        what = place_of(path, known)
        rows.append((os.path.relpath(path, here.out) if what == 'made by this build' else path, f'{count:,}', what, sha256(path)[:16] if os.path.isfile(path) else 'gone'))
        if what is None or what == 'this tree' and not path.endswith('.py'):
            problem(f'{path} ran, and is from no place that is known')
    table([('', 'times', 'from', 'sha256')] + rows)


def show_read(here, read, written):
    print('\nFiles that the build read\n')
    known, of = places(here), collections.defaultdict(list)
    for path in sorted(read):
        if os.path.isdir(path):
            continue
        what = place_of(path, known)
        if what is None:
            what = 'its own temporary files' if path in written and not path.startswith(source) else 'unknown'
        of[what].append(path)
    table([('from', 'files', 'MB')] + [(what, f'{len(of[what]):,}', f'{sum(os.path.getsize(it) for it in of[what] if os.path.isfile(it)) / 1e6:,.0f}') for what in dict.fromkeys([it for _, it in known] + list(of)) if of[what]])
    for it in of['unknown'][:20]:
        problem(f'{it} is from no place that is known')
    tracked = set(subprocess.run(['git', '-C', source, 'ls-files', '-z'], capture_output=True, text=True, check=True).stdout.split('\0'))
    ours = [os.path.relpath(it, source) for it in of['this tree']]
    for it in [it for it in ours if it not in tracked and not it.startswith('.git/') and '__pycache__' not in it][:20]:
        problem(f'{it} is not a file of this repository')
    changed = subprocess.run(['git', '-C', source, 'status', '--porcelain', '-uno'], capture_output=True, text=True, check=True).stdout
    if changed:
        problem(f'{changed.count(chr(10))} files of this repository have changes that are not committed')
    listed = [(what, path) for what in of if what != 'the kernel' for path in of[what]]
    with open(f'{here.out}/origin.txt', 'w') as f, concurrent.futures.ProcessPoolExecutor(here.threads) as pool:
        sums = pool.map(sha256_if_there, [path for _, path in listed], chunksize=50)
        f.writelines(f'{what}\t{it}\t{path}\t{" ".join(sorted(read[path]))}\n' for (what, path), it in zip(listed, sums))
    return of, tracked


def show_c(here, of, read, tracked):
    print('\nC, C++ and assembly of this tree that clang read\n')
    by_clang = {it for it in read if any(re.fullmatch(r'clang(\+\+)?(-\d+)?', who) for who in read[it])}
    names = [os.path.relpath(it, source) for it in of['this tree'] if it in by_clang]
    libraries = collections.Counter('/'.join(it.split('/')[:2]) for it in names if it.startswith(THEIRS))
    table([('', 'files')] + sorted(libraries.items()) + [(it, 1) for it in names if it.startswith(OURS)])
    for it in names:
        if not it.startswith((*THEIRS, *OURS)) or it.startswith(FOR_EMBEDDERS):
            problem(f'clang read {it}')
    print(f'\n  For programs in C++ that use libv8.so, and not read: {sum(bool(C.search(it)) and it.startswith(FOR_EMBEDDERS) for it in tracked)} files')
    others = [it for it in tracked if C.search(it) and not it.startswith((*THEIRS, *OURS, *FOR_EMBEDDERS))]
    print(f'  C and C++ anywhere else in this repository: {len(others)} files')
    for it in others[:20]:
        problem(it)
    made = [os.path.relpath(it, here.out) for it in of['made by this build'] if it in by_clang and not it.endswith(('.o', '.a', '.rlib', '.rmeta'))]
    print(f"  What clang read of the files that this build wrote, besides objects: {', '.join(made) or 'nothing'}")
    for it in made:
        if it != 'work/embedded.S':
            problem(f'the build wrote {it}')


def look(path, samples):
    with open(path, 'rb') as f:
        text = f.read()
    return path, len(text), [what for what, it in samples if it in text]


def show_builtins(here, of):
    """Samples of the builtins and of the snapshot, each as bytes and as the two texts that V8's tools write, looked for in everything that the build read."""
    print("\nPieces of the builtins' machine code and of the snapshot in what the build read\n")
    with open(f'{here.work}/embedded.S') as f:
        lines = [it.strip() for it in f if it.startswith('  .octa ') and it.count(',') == 1 and len(it) > 60]
    with open(f'{here.work}/snapshot_blob.bin', 'rb') as f:
        snapshot = f.read()
    chosen, samples = random.Random(1), []

    def take(what, piece, *texts):
        # What has few different bytes may be anywhere, and the snapshot has names in it that are in the source, too.
        if len(set(piece)) >= 16 and sum(it in b'\t\n' or 32 <= it < 127 for it in piece) < 24:
            numbers = piece[:10]
            texts += tuple(', '.join(form.format(it) for it in numbers) for form in ('{}', '{:#x}', '{:#04x}')) + (','.join(map(str, numbers)),)
            samples.extend([(what, piece), *((f'{what} as text', it.encode()) for it in texts)])

    for _ in range(300):
        line = chosen.choice(lines)
        take('builtins', b''.join(int(it, 16).to_bytes(16, 'little') for it in line.removeprefix('.octa ').split(',')), line)
        at = chosen.randrange(len(snapshot) - 32)
        take('snapshot', snapshot[at:at + 32])
    files = [it for what, paths in of.items() if what not in ('made by this build', 'the kernel') for it in paths if os.path.isfile(it)]

    with concurrent.futures.ProcessPoolExecutor(here.threads) as pool:
        results = list(pool.map(look, files, [samples] * len(files), chunksize=20))
    found = {path: hits for path, _, hits in results if hits}
    print(f'  {len(samples):,} samples in {len(files):,} files with {sum(size for _, size, _ in results) / 1e6:,.0f} MB: {sum(map(len, found.values()))} found')
    for path, hits in found.items():
        problem(f'{path} has {len(hits)} of them: {", ".join(sorted(set(hits)))}')
    for it in 'embedded.S', 'snapshot_blob.bin':
        if (made := f'{here.work}/{it}') and not os.path.getsize(made):
            problem(f'{made} is empty')


def show_programs(here):
    print('\nWhat the C++ linker put into each program, in KB. All the rest is this tree in Rattle, and Rattle\'s library\n')
    part, symbol = (re.compile(rf'\s*([0-9a-f]+)\s+[0-9a-f]+\s+([0-9a-f]+)\s+\d+ {{{n}}}(\S.*?)(?::\((\S*)\))?$') for n in (9, 17))
    with open(f'{source}/third_party/libraries.json') as f:
        groups = [it['library'] for it in build.json.load(f)['groups']]
    rows, kinds = {}, collections.Counter()
    folder = f'{here.work}/{here.how}'
    for name in sorted(os.listdir(folder)):
        if not os.path.exists(f'{folder}/{name}/image.map'):
            continue
        sizes, origin = collections.Counter(), None
        with open(f'{folder}/{name}/image.map', errors='replace') as f:
            for line in f:
                if it := part.match(line):
                    path = it[3]
                    if path.startswith(f'{here.third}/librust.a'):
                        origin = 'Rust crates'
                    elif path.startswith(here.third):
                        origin = groups[int(os.path.relpath(path, here.third).split('/')[0])]
                    elif path.startswith(f'{folder}/{name}/'):
                        file = os.path.basename(path.split('(')[0]).removesuffix('.o')
                        origin = 'embedded.S' if file == 'embedded.S' else 'ours in C'
                    elif path.startswith('<internal>'):
                        origin = 'the linker'
                    elif path.startswith(here.clang):
                        origin = "clang's runtime"
                    elif re.match(r'/(usr/)?lib', path) or here.options.sysroot and path.startswith(here.options.sysroot):
                        origin = 'glibc, libgcc'
                    else:
                        origin = 'unknown'
                        problem(f'{name} has a part of {path}')
                    if int(it[1], 16):
                        sizes[origin] += int(it[2], 16)
                elif origin and origin not in ('ours in C', 'embedded.S') and (it := symbol.match(line)) and V8.match(it[3]):
                    problem(f'{name}: {origin} has a name of V8: {it[3]}')
        rows[name] = sizes
        kinds += sizes
    columns = [it for it, _ in kinds.most_common()]
    table([('', *(it.removeprefix('third_party/') for it in columns), 'all of the program')] +
          [(name, *(f'{sizes[it] / 1e3:,.0f}' if sizes[it] else '' for it in columns), f'{os.path.getsize(f"{folder}/{name}/{name}") / 1e3:,.0f}') for name, sizes in rows.items()])


def main():
    if {'-h', '--help'} & set(sys.argv):
        sys.exit(__doc__)
    sys.stdout.reconfigure(line_buffering=True)
    words = [it for it in sys.argv[1:] if it != '--again']
    options = build.arguments(words)
    options.out = os.path.abspath(options.out or f'{source}/out/origin')
    if '--again' not in sys.argv:
        if gone := build.missing(options) + ([] if shutil.which('strace') else ['strace']):
            sys.exit(f'origin.py: this is missing: {", and ".join(gone)}. It takes the arguments of build.py')
        if os.path.exists(options.out) and os.listdir(options.out):
            sys.exit(f'origin.py: {options.out} has something in it, maybe of an earlier try. All in there has to be of this build: remove it, or name another one with --out')
        trace([sys.executable, f'{source}/build.py', *words, *([] if '--out' in words else ['--out', options.out])], f'{options.out}.trace')
        shutil.move(f'{options.out}.trace', f'{options.out}/trace')
    here = build.Build(options)
    read, written, ran = opened(f'{options.out}/trace')
    show_ran(here, ran)
    of, tracked = show_read(here, read, written)
    show_c(here, of, read, tracked)
    show_builtins(here, of)
    show_programs(here)
    print(f'\n{len(problems)} things are not as they should be' if problems else '\nAll of it is from this tree, by the compilers above.')
    sys.exit(bool(problems))


if __name__ == '__main__':
    main()
