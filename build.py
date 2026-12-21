#!/usr/bin/env python3
"""build.py [PROGRAM]... [OPTION]...: V8's programs from the source in this folder. Without a PROGRAM: d8 and those that V8's tests run. `all`: every one.

  --dev             a quick build: no optimization, and debug assertions
  --profile FILE    how often each part of the code ran in a training (default: tools/profile/profile.txt; `no`: optimize without). The compiler optimizes by it,
                    and tools/layout puts the code into the order in which it runs. Not with --dev
  --count WHAT      programs that count how often each part of them runs, for a new profile (tools/profile/README.md): `blocks` by a compiler with counters
                    ($RATTLE_COUNTING, default: ~/rattle/counting), `order` for tools/layout, or `builtins` with a counter in each block of V8's builtins. Into out/count-WHAT
  --frames          of d8 and libv8.so, also writes what lies in the frame of each function: tools/profile/frames.txt and frames-library.txt. With that tools/layout makes the
                    frames smaller, so that functions that call themselves come as deep as V8's in C++. It is right only for just this machine code, and any other
                    build leaves it unread. It is from a compiler that is Rattle's own but tells what it does (tools/profile/compiler.sh; $RATTLE_RECORDING,
                    default: ~/rattle/recording)
  --dchecks         the programs test each `rt::dcheck!(..)` in the source, V8's DCHECKs, and stop at the first that doesn't hold. Without this they are nothing.
                    Into out/dev-dchecks or out/release-dchecks. The programs that the build runs are as always
  --no-unwind       without the tables by which debuggers, perf and the report of a crash find who called a function (tools/layout/unwind.rs), 3 MB in d8
  --by WHAT         d8, or what else you ask for, by another compiler, to find a mistake: `rustc`, `address` or `thread`, which is rustc with AddressSanitizer or
                    ThreadSanitizer. All of them aren't optimized, and know the lines of the source. The programs of the build, the builtins and the snapshot
                    are Rattle's as always. Into out/rustc, out/address, out/thread. README.md says more under "When something goes wrong"
  --renew           programs of the build write four lists that are source: Torque's builtins, the bytecodes' handlers, the instance types and the static roots. If a change makes
                    them others, this puts the new ones into the source and builds again. Without it that is an error
  --keep-builtins   the builtins and the snapshot stay as they are, if they are there. That saves half a minute after a change that can't matter to them. It is
                    wrong after one of the layout of heap objects, of what the builtins call, or of a compiler that makes them
  --out FOLDER      where all goes (default: out)
  --rattle FOLDER   Rattle, with build/rattle and library/ ($RATTLE, default: ~/rattle/now)
  --clang FOLDER    LLVM with bin/clang, bin/clang++, bin/ld.lld and clang's runtime, for C and C++ and to link ($CLANG, default: the folder of the `clang` in $PATH)
  --rustc PROGRAM   a Rust compiler for the third-party crates ($RUSTC, default: rustc)
  --sysroot FOLDER  C's headers for the third-party libraries, and the C library that libv8.so is linked with ($SYSROOT, default: this system's)
  -j N              how many processes and threads

What it does, each step only if something that it reads has changed:
  libraries   third_party/: ICU, abseil and the others as they are, in C, C++ and Rust, by third_party/libraries.json. Nothing in there is V8's
  rattle      Rattle's own library and rt/
  generators  programs from this source that write source for the next ones: gen-regexp-special-case, metagen (where the fields of heap objects are) and torque
              (the builtins in src/**/*.tq, in Rattle). `mksnapshot` has them, runs them once, and writes their machine code and V8's snapshot.
              These are compiled as with --dev, since each runs only for seconds
  programs    all of them are the crate v8.rs with other features. build.json says which, and has the arguments of the generators

out/release or out/dev has the programs with what they read: snapshot_blob.bin, icudtl.dat and, for the test runner, v8_build_config.json. `v8-rattle` is d8, by its
own name. All else is in out/work, most of it for both kinds of build. The programs don't need it, and what is gone gets built again.
"""
import argparse, concurrent.futures, fcntl, filecmp, hashlib, json, os, re, shlex, shutil, subprocess, sys, time

source = os.path.dirname(os.path.realpath(__file__))
# Rattle's crates, and which of the others each uses.
library = {'core': [], 'os': ['core'], 'access': ['core', 'os'], 'heap': ['core', 'access', 'os'], 'global': ['core'], 'alloc': ['core', 'global'],
           'std': ['core', 'access', 'alloc', 'global', 'heap', 'os']}
# Modules that programs of the build write, and the feature of the crate that wants them. It finds them beside its other modules.
generated = {'regexp_special_case.rs': 'v8', 'torque_generated': 'builtins'}
# The library that programs in C++ use has their conventions where they call it or it calls them. What it has in another form for that, or alone, is in this folder.
for_cxx = {'embed': 'libv8.so'}
# Of the third-party libraries, what is not in a library of ours: a `malloc` that the whole program would get which loads it. And what others have to see in it:
# `operator new` and `delete`, since one side frees what the other has allocated, and the program may have its own.
only_programs, always_shown = 'third_party/partition_alloc/src/partition_alloc/shim/', 'third_party/libc++/src/src/new.cpp'
# For --by address and thread, what the sanitizers' runtimes ask a program for. `new` is C's `malloc` here. What ThreadSanitizer shall not say: the order of two locks that
# depends on who calls (V8's own list, tools/sanitizers/tsan_suppressions.txt); a new page, which V8 makes known to other threads by a fence, and only its build for this
# sanitizer by something that it sees; a byte in the bytecode that may be the old or the new one.
for_sanitizers = '''#define SYMBOLIZER " external_symbolizer_path=%s/bin/llvm-symbolizer"
const char *__asan_default_options(void) { return "detect_stack_use_after_return=1 alloc_dealloc_mismatch=0 detect_leaks=0" SYMBOLIZER; }
const char *__tsan_default_options(void) { return "second_deadlock_stack=1 report_signal_unsafe=0 report_thread_leaks=0 history_size=7" SYMBOLIZER; }
const char *__tsan_default_suppressions(void) {
  return "deadlock:enter_global_safepoint_scope\\n" "deadlock:LockAndUnlockDifferentIsolatesThread\\n"
         "race:heap::memory_chunk::MemoryChunk>::construct\\n" "race:raw_set_trusted_and_untrusted_flags\\n"
         "race:racy_decode_embedded_feedback\\n";
}
'''


class Failed(Exception):
    pass


class Renewed(Exception):
    """The source has a new list, so the build begins again."""


def files_below(path):
    if not os.path.isdir(path):
        return [path]
    return [f'{at}/{it}' for at, _, files in os.walk(path) for it in files]


def thread_register(image):
    """Where the thread local `rt_r14` (rt/native/machine_code.S) is, counted from the thread pointer: from the image's segment and its list of symbols."""
    with open(image, 'rb') as f:
        data = f.read()

    def word(at, size=8):
        return int.from_bytes(data[at:at + size], 'little')

    [(room, align)] = [(word(it + 40), word(it + 48)) for it in range(word(32), word(32) + 56 * word(56, 2), 56) if word(it, 4) == 7]
    sections = [word(40) + 64 * i for i in range(word(60, 2))]
    for it in sections:
        if word(it + 4, 4) == 2:
            names = word(sections[word(it + 40, 4)] + 24)
            for at in range(word(it + 24), word(it + 24) + word(it + 32), 24):
                if data.startswith(b'rt_r14\0', names + word(at, 4)):
                    return word(at + 8) - (room + align - 1) // align * align
    raise Failed(f'{image} has no rt_r14')


def missing(options):
    """What a build needs from outside of this folder and doesn't find, in the words of --help."""
    rattle, found, version = os.path.abspath(os.path.expanduser(options.rattle)), [], 0
    if not os.path.isfile(f'{rattle}/build/rattle') or not os.path.isdir(f'{rattle}/library'):
        found.append(f'Rattle ({rattle} has no build/rattle or no library/; --rattle FOLDER)')
    clang = f'{clang_of(options)}/bin'
    if os.path.exists(f'{clang}/clang'):
        version = int(re.search(r'version (\d+)', subprocess.run([f'{clang}/clang', '--version'], capture_output=True, text=True).stdout + 'version 0')[1])
    if version < 24:
        found.append(f'clang 24 ({clang} has {f"clang {version}" if version else "no clang"}; --clang FOLDER)')
    else:
        found += [f'{it} beside clang ({clang}; --clang FOLDER)' for it in ('clang++', 'ld.lld', 'llvm-ar') if not os.path.exists(f'{clang}/{it}')]
        if '/' not in subprocess.run([f'{clang}/clang', '-print-file-name=libc.a'], capture_output=True, text=True).stdout:
            found.append("glibc's static library, libc.a")
    if not shutil.which(options.rustc):
        found.append(f'a Rust compiler (no program {options.rustc}; --rustc PROGRAM)')
    for kind, is_wanted in ('counting', options.count == 'blocks'), ('recording', options.frames):
        if is_wanted and not os.path.exists(f'{special(kind)}/build/rattle'):
            found.append(f'the {kind} compiler (none in {special(kind)}; tools/profile/compiler.sh makes it)')
    return found


def special(kind):
    """Where one of the two compilers is that only look: tools/profile/compiler.sh."""
    return os.path.abspath(os.path.expanduser(os.environ.get(f'RATTLE_{kind.upper()}', f'~/rattle/{kind}')))


def clang_of(options):
    return os.path.abspath(options.clang) if options.clang else os.path.dirname(os.path.dirname(os.path.realpath(shutil.which('clang') or '/usr/bin/clang')))


def write(path, text):
    """Leaves a file that says that already as it is, with its time."""
    if os.path.exists(path):
        with open(path) as f:
            if f.read() == text:
                return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w') as f:
        f.write(text)


class Build:
    def __init__(self, options):
        self.options, self.how, self.count = options, options.by or ('dev' if options.dev else 'release'), options.count
        self.out = os.path.abspath(options.out or f'{source}/out')
        self.work = f'{self.out}/work'
        self.crate, self.third, self.tools, self.together = f'{self.work}/crate', f'{self.work}/third_party', f'{self.work}/tools', f'{self.out}/{f"count-{self.count}" if self.count else self.how + "-dchecks" * options.dchecks}'
        self.profile = None if options.dev or options.by or options.profile == 'no' else os.path.abspath(options.profile or f'{source}/tools/profile/profile.txt')
        self.builtins = f'{self.work}/count-builtins' if self.count == 'builtins' else self.work  # where mksnapshot puts their machine code and the snapshot
        self.threads = options.j or os.cpu_count()
        self.rattle = os.path.abspath(os.path.expanduser(options.rattle))
        self.counting, self.recording = special('counting'), special('recording')
        self.clang = clang_of(options)
        with open(f'{source}/build.json') as f:
            self.plan = json.load(f)
        self.features_of_rt = self.plan.get('features of rt', [])  # of a source that cpp2rt wrote in another form than the usual one
        for it in f'{self.work}/log', self.tools, self.together, self.builtins:
            os.makedirs(it, exist_ok=True)
        self.lock = open(f'{self.work}/lock', 'w')
        fcntl.flock(self.lock, fcntl.LOCK_EX)  # until this process ends
        self.roots_are_right = False  # with --renew: the list of static roots isn't why mksnapshot stops
        self.keys, self.contents = {}, {}  # of each step what it read, and of each file that a step wrote its size and time with a hash
        if os.path.exists(f'{self.work}/steps.json'):
            with open(f'{self.work}/steps.json') as f:
                self.keys, self.contents = json.load(f)

    # ------------------------------------------------------------------------------------------------------------ steps

    def state(self, path):
        """What a file has to keep to count as the same: its size and time, or if a step of the build wrote it, its content. After a small change that is often as before."""
        about = os.stat(path)
        now = f'{about.st_size} {about.st_mtime_ns}'
        if not path.startswith(f'{self.out}/'):
            return now
        if self.contents.get(path, [None])[0] != now:
            with open(path, 'rb') as f:
                self.contents[path] = now, hashlib.file_digest(f, 'sha256').hexdigest()
        return self.contents[path][1]

    def step(self, name, reads, work, writes):
        """Calls `work` unless a run with the same `reads`, files or texts, ended well. With another build.py too all but the libraries is made again, whose options are in `reads`."""
        key = hashlib.blake2b(digest_size=16)
        for it in reads if name.startswith('third_party/') else [*reads, os.path.abspath(__file__)]:
            for path in sorted(files_below(it)) if it.startswith('/') else []:
                key.update(f'{path} {self.state(path)}\n'.encode())
            key.update(f'{it}\n'.encode())
        key = key.hexdigest()
        if self.keys.get(name) == key and all(map(os.path.exists, writes)):
            return False
        self.keys.pop(name, None)
        start, self.memory = time.time(), 0
        with open(f'{self.work}/log/{name.replace("/", ".")}', 'w') as self.log:
            note = work()
        print(f'{time.time() - start:7.1f} s {self.memory / 1e6:5.1f} GB  {name}{f": {note}" if note else ""}', flush=True)
        self.keys[name] = key
        write(f'{self.work}/steps.json', json.dumps([self.keys, self.contents], indent=0))
        return True

    def run(self, command, cwd=source, env=None):
        shown = shlex.join(command)
        process = subprocess.Popen(command, cwd=cwd, env={**os.environ, **env} if env else None, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace')
        text = process.stdout.read()
        _, status, used = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        self.memory = max(self.memory, used.ru_maxrss)  # in KB
        self.log.write(f'$ {shown[:3000]}\n{text}')
        if process.returncode:
            print(text[-6000:])
            raise Failed(f'{shown[:300]} ended with {process.returncode}; {self.log.name} has all that it said')
        return text

    def at_once(self, work, items):
        with concurrent.futures.ThreadPoolExecutor(self.threads) as pool:
            return list(pool.map(work, items))

    # -------------------------------------------------------------------------------------------------------- libraries

    def libraries(self, third=None, *more):
        third = third or self.third
        with open(f'{source}/third_party/libraries.json') as f:
            recipe = json.load(f)
        self.objects, self.only_programs, self.always_shown = [], [], []
        for n, group in enumerate(recipe['groups']):
            to = {it: f'{third}/{n}/{it.replace("/", "_")}.o' for it in group['files']}
            self.objects += to.values()
            self.only_programs += [path for it, path in to.items() if it.startswith(only_programs)]
            self.always_shown += [path for it, path in to.items() if it == always_shown]
            kinds = {'.c': 'c', '.S': 'assembly'}

            def compile(file):
                kind = kinds.get(os.path.splitext(file)[1], 'c++')
                given = [f'--sysroot={self.options.sysroot}'] if self.options.sysroot else []
                self.run([f'{self.clang}/bin/clang{"++" if kind == "c++" else ""}', '-w', *recipe['options'][kind], *group['options'], *given, *more, '-c', file, '-o', to[file]])

            def all_of_them():
                os.makedirs(f'{third}/{n}', exist_ok=True)
                self.at_once(compile, group['files'])
                return f'{len(to)} files'

            self.step(f'{group["library"]}/{" ".join([str(n), *more])}', [f'{source}/{group["library"]}', json.dumps([recipe['options'], group]), f'by {self.clang} {self.options.sysroot}'], all_of_them, to.values())
        self.rust(recipe['rust'])

    def rust(self, recipe):
        """One archive of all third-party crates and Rust's own library."""
        folder, archive = f'{self.third}/rust', f'{self.third}/librust.a'
        crates = {it['id']: it for it in recipe['crates']}

        def output(it):
            return f'{folder}/{it["id"].replace(" ", "_")}/lib{it["name"]}.{"so" if it["kind"] == "proc-macro" else "rlib"}'

        def below(id, found):
            for it in crates[id]['uses'].values():
                if it not in found:
                    found.add(it)
                    below(it, found)
            return found

        def one(it):
            os.makedirs(os.path.dirname(output(it)), exist_ok=True)
            # What only the compiler runs may unwind, as its own library does.
            how = ['-Copt-level=1'] if it['id'].endswith(' for the compiler') else ['-Copt-level=3', '-Cpanic=abort', '-Crelocation-model=pic', '-Cforce-frame-pointers=yes', '-Ctarget-cpu=x86-64-v3']
            self.run([self.options.rustc, '--crate-name', it['name'], '--crate-type', it['kind'], '--edition', it['edition'], *how, '--cap-lints=allow', f'-Cmetadata={it["id"]}',
                      *(word for cfg in it['cfg'] for word in ('--cfg', cfg)), *(word for name, id in it['uses'].items() for word in ('--extern', f'{name}={output(crates[id])}')),
                      *(f'-Ldependency={os.path.dirname(output(crates[id]))}' for id in sorted(below(it['id'], set()))), *(['--extern', 'proc_macro'] if it['kind'] == 'proc-macro' else []),
                      f'-Clinker={self.clang}/bin/clang', '-Clink-arg=-fuse-ld=lld', '-o', output(it), it['root']], env={**it['env'], 'OUT_DIR': f'{source}/{it["env"]["OUT_DIR"]}', 'CARGO_MANIFEST_DIR': os.path.dirname(os.path.dirname(f'{source}/{it["root"]}'))})

        def all_of_them():
            waiting, done = dict(crates), set()
            with concurrent.futures.ThreadPoolExecutor(self.threads) as pool:
                running = {}
                while waiting or running:
                    for id in [id for id, it in waiting.items() if done.issuperset(it['uses'].values())]:
                        running[pool.submit(one, waiting.pop(id))] = id
                    ended, _ = concurrent.futures.wait(running, return_when=concurrent.futures.FIRST_COMPLETED)
                    for it in ended:
                        it.result()
                        done.add(running.pop(it))
            root = f'{folder}/libraries.rs'
            write(root, ''.join(f'extern crate {crates[it]["name"]};\n' for it in recipe['roots']))
            self.run([self.options.rustc, '--crate-name', 'libraries', '--crate-type', 'staticlib', '--edition', '2021', '-Copt-level=3', '-Cpanic=abort', '-Crelocation-model=pic',
                      *(word for id in recipe['roots'] for word in ('--extern', f'{crates[id]["name"]}={output(crates[id])}')), *(f'-Ldependency={os.path.dirname(output(it))}' for it in crates.values()),
                      '-o', archive, root])
            return f'{len(crates)} crates'

        self.step('third_party/rust', [f'{source}/third_party/rust', json.dumps(recipe), f'by {self.options.rustc}'], all_of_them, [archive])
        self.objects.append(archive)

    # ----------------------------------------------------------------------------------------------------------- rattle

    def compile(self, step, crate, *arguments, cwd=source, by=None):
        """The root of a crate is given from the folder `cwd`: a program has the paths of its source in the messages of what can't happen, and is the same wherever this tree is."""
        return self.run([f'{by or self.rattle}/build/rattle', step, '--crate-name', crate, '--library-crates', ','.join(library), '--threads', str(self.threads), *arguments], cwd=cwd)

    @staticmethod
    def interfaces(paths):
        return [word for it in paths for word in ('--interface', f'{it}.rti', '--codegen-interface', f'{it}.rtc')]

    def runtime(self):
        """Rattle's own library."""
        at = f'{self.work}/rattle'
        self.library = [f'{at}/{it}' for it in library]
        os.makedirs(at, exist_ok=True)

        def rattle_library():
            for crate, uses in library.items():
                root, below = f'{self.rattle}/library/{crate}/src/lib.rt', [f'{at}/{it}' for it in uses]
                self.compile('interface', crate, '--output', f'{at}/{crate}.rti', '--codegen-output', f'{at}/{crate}.rtc', *self.interfaces(below), root)
                self.compile('bodies', crate, '--output', f'{at}/{crate}.rtb', '--export-output', f'{at}/{crate}.rtg', *self.interfaces(below), root)
                self.compile('object', crate, '-O3', '--output', f'{at}/{crate}.rts', f'{at}/{crate}.rtb', *(f'{it}.rtb' for it in below))

        self.step('rattle', [f'{self.rattle}/build/rattle', f'{self.rattle}/library'], rattle_library, [f'{it}.rts' for it in self.library])

    def rt(self, how, is_library):
        """rt/: what C++ and libc have, for V8's code. In a program it also has the heap for all of it, C's `malloc` included. A library takes the heap of the program that loads it."""
        name = 'rt-of-libraries' if is_library else 'rt'
        to = f'{self.work}/{how}/{name}/rt'

        def work():
            os.makedirs(os.path.dirname(to), exist_ok=True)
            uses = [f'{self.work}/rattle/{it}' for it in ('core', 'std', *([] if is_library else ['heap']))]
            features = ['rattle', *([] if is_library else ['heap']), *self.features_of_rt]
            flags = [*(word for it in features for word in ('--feature', f'rt/{it}')), *(['--no-debug-assertions', 'rt'] if how == 'release' else []), *self.interfaces(uses)]
            self.compile('interface', 'rt', *flags, '--output', f'{to}.rti', '--codegen-output', f'{to}.rtc', 'rt/lib.rs')
            self.compile('bodies', 'rt', *flags, '--output', f'{to}.rtb', '--export-output', f'{to}.rtg', 'rt/lib.rs')
            if how == 'dev':
                self.compile('object', 'rt', '--output', f'{to}.rts', f'{to}.rtb', *(f'{it}.rtg' for it in self.library))

        self.step(f'{how}/{name}', [f'{it}.rti' for it in self.library] + [f'{source}/rt', f'{self.rattle}/build/rattle', *self.features_of_rt], work, [f'{to}.rtb'])
        return to

    def modules(self):
        """A folder with the crate as one: links to the source, and beside them what the generators write. An editor opens this folder, too."""
        os.makedirs(self.crate, exist_ok=True)
        wanted = {it for it in os.listdir(source) if it.endswith('.rs') or it in for_cxx or os.path.exists(f'{source}/{it}/mod.rs')}
        for it in os.listdir(self.crate):
            link = f'{self.crate}/{it}'
            if it in wanted and os.path.islink(link) and os.readlink(link) == f'{source}/{it}':
                wanted.remove(it)
            elif it not in generated:  # Another worktree may have used the same --out.
                os.remove(link)
        for it in wanted:
            os.symlink(f'{source}/{it}', f'{self.crate}/{it}')
        # rust-analyzer looks for this file, in the folder that it opens or above. All programs are this crate with other features, and these are d8's.
        sysroot = subprocess.run([self.options.rustc, '--print', 'sysroot'], capture_output=True, text=True).stdout.strip()
        crates = [{'root_module': f'{source}/rt/lib.rs', 'deps': [], 'cfg': [f'feature="{it}"' for it in self.features_of_rt]},
                  {'root_module': f'{self.crate}/v8.rs', 'deps': [{'crate': 0, 'name': 'rt'}], 'cfg': [f'feature="{it}"' for it in self.plan['programs']['d8']]}]
        write(f'{self.work}/rust-project.json', json.dumps({'sysroot': sysroot, 'sysroot_src': f'{sysroot}/lib/rustlib/src/rust/library',
                                                            'crates': [{**it, 'edition': '2024', 'is_workspace_member': True} for it in crates]}, indent=1))

    def of_profile(self):
        """The profile with the numbers that the compiler has for the functions of this source: what it optimizes by, and the order of the code. And the tool for the order."""
        at, names, layout = f'{self.work}/profile', f'{source}/tools/profile/names.py', f'{source}/tools/layout'
        os.makedirs(at, exist_ok=True)
        self.counts, self.order, self.layout = f'{at}/counts.txt', f'{at}/order.txt', f'{at}/layout'

        def tool():
            self.compile('bodies', 'layout', '--no-debug-assertions', 'layout', '--output', f'{at}/layout.rtb', '--export-output', f'{at}/layout.rtg', *self.interfaces([self.library[0], self.library[-1]]), 'tools/layout/main.rs')
            self.compile('object', 'layout', '-O3', '--whole-program', '--output', f'{at}/layout.rts', f'{at}/layout.rtb', *(f'{it}.rtb' for it in self.library))
            self.compile('link', 'layout', '--unproved', '--output', self.layout, f'{at}/layout.rts')
            os.chmod(self.layout, 0o755)

        self.step('layout', [layout, *(f'{it}.rtb' for it in self.library), f'{self.rattle}/build/rattle'], tool, [self.layout])
        self.step('profile', [self.profile, names, *self.code()], lambda: self.run([sys.executable, names, 'unpack', self.profile, self.crate, self.counts, self.order]).strip(), [self.counts, self.order])

    def profile_for(self, features):
        """Its two files, for a program with these features. What `embed/` has in place of a function has the counts of that."""
        for folder, feature in for_cxx.items():
            if feature in features:
                names, both = f'{source}/tools/profile/names.py', [f'{self.work}/profile/{folder}/{it}' for it in ('counts.txt', 'order.txt')]
                os.makedirs(os.path.dirname(both[0]), exist_ok=True)
                self.step(f'profile/{folder}', [self.profile, names, *self.code()], lambda: self.run([sys.executable, names, 'unpack', self.profile, self.crate, *both, folder]).strip(), both)
                return both
        return self.counts, self.order

    def code(self, features=None):
        """The files and folders of the crate that a program with these features is made of."""
        some = {**generated, **for_cxx}
        return [os.path.realpath(f'{self.crate}/{it}') for it in sorted(os.listdir(self.crate)) if it not in some or not features or some[it] in features]

    def program(self, name, how, to):
        """Makes a program, or finds that it is as it should be, and puts it into the folder `to`. Gives its path."""
        count = self.count if to == self.together else None
        kind = how + '-dchecks' * (self.options.dchecks and to == self.together and not count)
        way = f'count-{count}' if count else kind
        if count == 'builtins':
            count = None  # all of our own code is as always
        is_library = name.endswith('.so')
        features, by, rt = [*self.plan['programs'][name], *(['dchecks'] if kind != how else [])], f'count-{count}' if count else kind, self.rt(how, is_library)
        at, code, checked = f'{self.work}/{way}/{name}', f'{self.work}/{by}/{name}', f'{self.work}/{kind}/{name}/v8.rtb'
        for it in at, code, os.path.dirname(checked):
            os.makedirs(it, exist_ok=True)
        builtins = f'{self.builtins}/embedded.S' if name in self.plan['with builtins'] else f'{source}/src/snapshot/embedded/embedded-empty.S'
        ours_in_c = [f'{source}/natives.c', *(f'{source}/{folder}/for_cxx.c' for folder, feature in for_cxx.items() if feature in features)]
        by_profile = how == 'release' and self.profile is not None
        counts, order_of_code = self.profile_for(features) if by_profile else (None, None)
        by_order = by_profile and count != 'blocks'
        compiler = self.counting if count == 'blocks' else self.rattle
        pointers = f'{source}/tools/pointers.py'
        objects, laid, frames = [f'{code}/v8.rts'] + ([f'{it}.rts' for it in [rt, *self.library]] if how == 'dev' else []), f'{at}/laid.rts', f'{source}/tools/profile/frames{"-library" if is_library else ""}.txt'
        has_frames = name in ('d8', 'libv8.so') and not count

        def bodies():
            self.compile('bodies', 'v8', *(word for it in ('rattle', *features) for word in ('--feature', f'v8/{it}')), *(['--no-debug-assertions', 'v8'] if how == 'release' else []),
                         '--max-expanded-bytes', str(16 << 30), '--max-macro-steps', str(1 << 26), '--output', checked, '--export-output', f'{checked[:-1]}g',
                         *self.interfaces([self.library[0], self.library[-1], rt]), 'v8.rs', cwd=self.crate)

        def optimized(to):
            by = ['--profile', counts] if by_profile else []
            return ['-O3', '--whole-program', *by, '--output', to, checked, f'{rt}.rtb', *(f'{it}.rtb' for it in self.library)]

        def machine_code():
            if how == 'release':
                self.compile('object', 'v8', *optimized(objects[0]), by=compiler)
            else:
                self.compile('object', 'v8', '--output', objects[0], checked, *(f'{it}.rtg' for it in [*self.library, rt]))

        def image():
            self.compile('imports', 'v8', '--output', f'{at}/imports.o', *objects)
            native = [it for it in files_below(f'{source}/rt/native') if it.endswith(('.c', '.S')) and not (is_library and '/heap/' in it)] + [*ours_in_c, builtins, *([f'{source}/tools/profile/counters.c'] if count else [])]
            own = [f'{at}/{os.path.basename(it)}.o' for it in native]
            flags = ['-O2', '-fPIC', '-fno-omit-frame-pointer', '-ffunction-sections', '-fdata-sections', *(['-DRT_LIBRARY', '-fvisibility=hidden'] if is_library else [])]
            kind, libraries = ['-static-pie', '-Wl,-z,pack-relative-relocs'], ['-Wl,--start-lib', *self.objects, '-Wl,--end-lib']
            if is_library:  # Other programs see its functions, but not those of the libraries in it, which they may have themselves. The linker hides what is from an archive.
                kind = ['-shared', '-rdynamic', '-Wl,-z,defs', '-Wl,-z,nodelete', f'-Wl,-soname={name}', '-Wl,--exclude-libs,ALL']
                kind += [f'--sysroot={self.options.sysroot}'] if self.options.sysroot else []  # it then runs with any C library that is as new as that one
                archive, apart = f'{at}/libraries.a', {*self.only_programs, *self.always_shown}
                libraries = ['-Wl,--start-lib', *self.always_shown, '-Wl,--end-lib', '-Wl,--start-group', archive, *(it for it in self.objects if it.endswith('.a')), '-Wl,--end-group']
                if os.path.exists(archive):  # llvm-ar only adds
                    os.remove(archive)
                self.run([f'{self.clang}/bin/llvm-ar', 'rcsT', archive, *(it for it in self.objects if it.endswith('.o') and it not in apart)])
            self.at_once(lambda it: self.run([f'{self.clang}/bin/clang', *flags, '-c', it[0], '-o', it[1]]), list(zip(native, own)))
            runtime = self.run([f'{self.clang}/bin/clang', '--target=x86_64-unknown-linux-gnu', '--rtlib=compiler-rt', '-print-libgcc-file-name']).strip()
            self.run([f'{self.clang}/bin/clang++', f'{at}/imports.o', *own, *self.plan['link'], *kind, '-Wl,--icf=all', f'-Wl,-Map={at}/image.map',
                      *libraries, runtime, '-ldl', '-lpthread', '-lrt', '-lm', '-o', f'{at}/image'])

        def code_and_source():
            """What the list of frames has to be for."""
            return 'of ' + hashlib.sha256(' '.join(map(self.state, [checked, f'{rt}.rtb', *(f'{it}.rtb' for it in self.library), objects[0]])).encode()).hexdigest()

        def look():
            new = f'{at}/frames.txt'
            words = [f'{self.recording}/build/rattle', 'object', '--crate-name', 'v8', '--library-crates', ','.join(library), '--threads', str(self.threads), *optimized(f'{at}/again.rts')]
            self.run(['bash', '-c', f'FRAMES={shlex.quote(new)} exec {shlex.join(words)} > /dev/null'])  # it also prints from where each instruction is
            if not filecmp.cmp(f'{at}/again.rts', objects[0], shallow=False):
                raise Failed(f'{self.recording} makes other machine code than {self.rattle}')
            os.remove(f'{at}/again.rts')
            with open(new) as f:
                write(frames, code_and_source() + '\n' + ''.join(sorted(f)))

        def order():
            if count:
                return self.run([self.layout, 'count', objects[0], counts, laid]).strip().replace('\n', '; ')
            # With `--thread` no function needs r14 or r15 any more, and V8's machine code calls ours without a stub.
            write(f'{at}/constants.txt', self.run([sys.executable, pointers, '--constants', f'v8={self.crate}', f'rt={source}/rt']))
            how = [*([] if is_library else [f'--thread={thread_register(f"{at}/image")}']), *(['--no-fold'] if name in self.plan['not folded'] else []), *(f'--frames={it}' for it in known),
                   f'--constants={at}/constants.txt']
            said = self.run([self.layout, 'apply', *how, objects[0], order_of_code, laid]).strip().replace('\n', '; ')
            return said + f'; {frames} is for other code, so frames stay as large as they are' * (has_frames and os.path.exists(frames) and not known)

        def link():
            command = [f'{compiler}/build/rattle', 'link', '--crate-name', 'v8', '--library-crates', ','.join(library), '--threads', str(self.threads), '--unproved',
                       '--image', f'{at}/image', '--output', f'{at}/{name}', '--table-space', str(16 << 20)]  # without that it is 256 MB, which count for `ulimit -d`
            if by_order:
                # What tools/layout writes has no list of its items, and the linker takes such a file only from a pipe.
                self.run(['bash', '-c', f'exec {shlex.join(command)} <(cat {shlex.quote(laid)})'])
                if not count:
                    self.run([self.layout, 'check', laid, f'{at}/{name}'])
            else:
                self.run([*command, *objects])
            said = self.run([sys.executable, pointers, f'{at}/{name}']).strip()
            if by_order and not count and not self.options.no_unwind:
                said += '; ' + self.run([self.layout, 'unwind', f'{at}/{name}']).strip()
            os.chmod(f'{at}/{name}', 0o755)
            return f'{os.path.getsize(f"{at}/{name}") / 1e6:.0f} MB; {said}'

        self.step(f'{kind}/{name}/bodies', [*self.code(features), f'{rt}.rti', f'{self.rattle}/build/rattle', ' '.join(features)], bodies, [checked])
        self.step(f'{by}/{name}/machine code', [checked, f'{rt}.rtb', f'{compiler}/build/rattle', *([counts] if by_profile else [])], machine_code, [objects[0]])
        self.step(f'{way}/{name}/image', [*objects, *self.objects, builtins, f'{source}/rt/native', *ours_in_c, f'by {self.clang}', *self.plan['link']], image, [f'{at}/image'])
        if by_order:
            if self.options.frames and has_frames:
                self.step(f'{way}/{name}/frames', [f'{self.recording}/build/rattle', objects[0]], look, [frames])
            known = []
            if has_frames and os.path.exists(frames):
                with open(frames) as f:
                    known = [frames] * (f.readline().strip() == code_and_source())
            self.step(f'{way}/{name}/order', [objects[0], counts if count else order_of_code, self.layout, f'{at}/image', pointers, *known], order, [laid])
        self.step(f'{way}/{name}/link', [laid if by_order else objects[0], *objects[1:], f'{at}/image', pointers, *([self.layout, f'no unwind: {self.options.no_unwind}'] if by_order else [])], link, [f'{at}/{name}'])
        self.link(f'{at}/{name}', f'{to}/{name}')
        return f'{to}/{name}'

    def by_rustc(self, name, by):
        """The same program by rustc, where each variable has a place in memory of its own, as a debugger and the sanitizers want it."""
        if name.endswith('.so'):
            raise Failed(f'{name} is only for Rattle: the entries for C++ call its functions by registers')
        kind, sanitizer = by + '-dchecks' * self.options.dchecks, None if by == 'rustc' else by
        at, features = f'{self.work}/{kind}/{name}', [*self.plan['programs'][name], *(['dchecks'] if self.options.dchecks else [])]
        os.makedirs(at, exist_ok=True)
        rt, program = f'{at}/librt.rlib', f'{at}/{name}'
        # In C++ two functions that do the same have two addresses, and V8 has tables from addresses to names. It also loads from any address, writes to what it has lent with a `&`, and
        # asks a null pointer for its first base, which is null, too.
        rustc = [self.options.rustc, '--edition', '2024', '-Awarnings', '-Copt-level=0', '-Cdebuginfo=line-tables-only', '-Cpanic=abort', '-Ctarget-cpu=x86-64-v3', '-Cforce-frame-pointers=yes',
                 f'--remap-path-prefix={self.crate}={source}', *(f'--remap-path-prefix={self.crate}/{it}={self.crate}/{it}' for it in generated),
                 '-Zcrate-attr=recursion_limit="4096"', '-Zmerge-functions=disabled', '-Zcross-crate-inline-threshold=never', '-Zinline-mir=no',
                 '-Zmir-enable-passes=-CheckAlignment,-GVN,-CopyProp,-ReferencePropagation,-DataflowConstProp,-CheckNull',
                 *([f'-Zsanitizer={by}', '-Zexternal-clangrt', '-Zcrate-attr=feature(sanitize)', '-Cunsafe-allow-abi-mismatch=sanitizer', '--cfg', 'sanitizer'] if sanitizer else [])]
        with_nightly_options = {'RUSTC_BOOTSTRAP': '1', 'MALLOC_CONF': 'dirty_decay_ms:0,muzzy_decay_ms:0'}  # the second one is for less memory
        builtins = f'{self.work}/embedded.S' if name in self.plan['with builtins'] else f'{source}/src/snapshot/embedded/embedded-empty.S'
        native = [it for it in files_below(f'{source}/rt/native') if it.endswith(('.c', '.S')) and '/heap/' not in it] + [f'{source}/natives.c', builtins]
        if sanitizer:
            native.append(f'{at}/options.c')
            write(native[-1], for_sanitizers % self.clang)
        own, given = [f'{at}/{os.path.basename(it)}.o' for it in native], f'{at}/link.txt'
        instrument = [f'-fsanitize={by}'] if sanitizer else []
        objects = [it for it in self.objects if not (sanitizer and it.endswith('_allocator_shim.cc.o'))]  # a sanitizer brings its own `malloc`

        def runtime():
            self.run([*rustc, '-Ccodegen-units=1', '--crate-type', 'rlib', '--crate-name', 'rt', *(word for it in self.features_of_rt for word in ('--cfg', f'feature="{it}"')), '-o', rt, 'rt/lib.rs'], env=with_nightly_options)

        def compile():
            self.at_once(lambda it: self.run([f'{self.clang}/bin/clang', '-O2', '-g1', '-fPIC', '-fno-omit-frame-pointer', *instrument, '-c', it[0], '-o', it[1]]), list(zip(native, own)))
            builtins_of_clang = self.run([f'{self.clang}/bin/clang', '--target=x86_64-unknown-linux-gnu', '--rtlib=compiler-rt', '-print-libgcc-file-name']).strip()
            write(given, '\n'.join(map(shlex.quote, [*own, *self.plan['link'], *instrument, '-pie', '-rdynamic', '-Wl,--allow-multiple-definition', '-Wl,--start-lib', *objects, '-Wl,--end-lib',
                                                     builtins_of_clang, '-ldl', '-lpthread', '-lrt', '-lm'])))
            self.run([*rustc, '-Ccodegen-units=400', '--crate-type', 'bin', '--crate-name', 'v8', *(word for it in features for word in ('--cfg', f'feature="{it}"')), '--extern', f'rt={rt}',
                      '-Clinker-features=-lld', f'-Clinker={self.clang}/bin/clang++', f'-Clink-arg=@{given}', '-o', program, 'v8.rs'], cwd=self.crate, env=with_nightly_options)
            return f'{os.path.getsize(program) / 1e6:.0f} MB'

        self.step(f'{kind}/{name}/rt', [f'{source}/rt', f'by {self.options.rustc}'], runtime, [rt])
        self.step(f'{kind}/{name}', [*self.code(features), rt, *native, *objects, f'by {self.options.rustc} {self.clang}', ' '.join(features)], compile, [program])
        self.link(program, f'{self.together}/{name}')

    @staticmethod
    def link(path, name):
        """Gives a file one more name."""
        if not os.path.exists(name) or not os.path.samefile(name, path):
            if os.path.lexists(name):
                os.remove(name)
            os.link(path, name)

    # ------------------------------------------------------------------------------------------------------- generators

    def tool(self, name):
        return self.program(name, 'dev', self.tools)

    def listed(self, written, why):
        """Four lists that programs of the build write are source, since these programs are made with them. Is one what it would be now?"""
        place = self.plan['lists'][os.path.basename(written)]
        if filecmp.cmp(written, f'{source}/{place}', shallow=False):
            return
        if not self.options.renew:
            raise Failed(f'{place} is out of date: {why}. If that is right, build with --renew, which puts {written} there')
        shutil.copyfile(written, f'{source}/{place}')
        raise Renewed(f'{place} is new: {why}')

    def generators(self):
        special_case = self.tool('gen-regexp-special-case')
        to = f'{self.crate}/regexp_special_case.rs'
        self.step('special case', [special_case], lambda: self.run([special_case, to]) and '', [to])

        lists = f'{self.work}/lists'
        os.makedirs(lists, exist_ok=True)
        handlers, of_handlers = self.tool('bytecode_builtins_list_generator'), f'{lists}/bytecode_handlers.rs'
        self.step('bytecodes', [handlers], lambda: self.run([handlers, of_handlers]) and '', [of_handlers])
        self.listed(of_handlers, 'src/interpreter/bytecodes.rs has other bytecodes')

        metagen, layouts = self.tool('metagen'), f'{self.work}/layouts'
        os.makedirs(layouts, exist_ok=True)
        of_types = f'{layouts}/instance_types_of_classes.rs'
        self.step('layouts', [metagen], lambda: self.run([metagen, layouts]) and '', [f'{layouts}/layouts.json', of_types])
        self.listed(of_types, 'src/objects/metagen.rs has other classes')

        torque, builtins, new, files = self.tool('torque'), f'{self.crate}/torque_generated', f'{self.work}/torque_generated', self.plan['torque files']
        of_builtins = f'{new}/torque_builtins.rs'

        def of_torque():
            shutil.rmtree(new, ignore_errors=True)
            for it in files:  # Torque makes no folders
                os.makedirs(f"{new}/{os.path.dirname(it.removeprefix('src/')).replace('-', '_')}", exist_ok=True)
            self.run([torque, '-output-rust', '-o', new, '-v8-root', source, '-layout-json', f'{layouts}/layouts.json', '-use-cpp-layouts', *files])
            of = {os.path.relpath(it, new) for it in files_below(new) if it.endswith('.rs') and it != of_builtins}
            for it in files_below(builtins) if os.path.isdir(builtins) else []:
                if os.path.relpath(it, builtins) not in of:
                    os.remove(it)
            for it in of:
                with open(f'{new}/{it}') as f:
                    write(f'{builtins}/{it}', f.read())
            return f'{len(of)} files from {len(files)}'

        self.step('builtins in Rattle', [torque, f'{layouts}/layouts.json', *(f'{source}/{it}' for it in files)], of_torque, [f'{builtins}/mod.rs', of_builtins])
        self.listed(of_builtins, 'the .tq files have other builtins')

    def snapshot(self):
        """The builtins' machine code and the heap of a new context."""
        mksnapshot, arguments = self.tool('mksnapshot'), [it.replace('$SOURCE', source) for it in self.plan['mksnapshot']]
        if self.count == 'builtins':  # what V8's BUILD.gn does with v8_enable_builtins_profiling
            at = arguments.index('--turbo-profiling-input')
            arguments[at:at + 2] = ['--turbo-profiling']
            arguments.remove('--reorder-builtins')

        roots, of_source = f'{self.builtins}/static_roots.rs', f'{source}/{self.plan["lists"]["static_roots.rs"]}'

        def work():
            if os.path.exists(roots):
                os.remove(roots)
            try:
                said = self.run([mksnapshot, *arguments], cwd=self.builtins)
            except Failed:
                if not self.options.renew or self.roots_are_right:
                    raise
                # Perhaps the list is wrong. mksnapshot only writes a right one if it makes the heap without the list, and stops after that.
                with open(of_source) as f:
                    text = f.read()
                if 'IS_OUT_OF_DATE: bool = true' not in text:
                    write(of_source, text.replace('IS_OUT_OF_DATE: bool = false', 'IS_OUT_OF_DATE: bool = true'))
                    raise Renewed(f'{of_source} says that it is out of date')
                text = text.replace('IS_OUT_OF_DATE: bool = true', 'IS_OUT_OF_DATE: bool = false')
                if os.path.exists(roots):
                    with open(roots) as f:
                        if f.read() != text:
                            self.listed(roots, 'the read-only heap has other objects')
                write(of_source, text)
                self.roots_are_right = True
                raise Renewed(f'{of_source} was right, so mksnapshot has another mistake')
            changed = sorted(set(re.findall(r'Rejected profile data for (\S+) due', said)))
            return f'{len(changed)} builtins have changed since their profile was made (README.md): {", ".join(changed)}'[:300] if changed else ''

        self.step('count-builtins/snapshot' if self.count == 'builtins' else 'snapshot', [mksnapshot, f'{source}/tools/builtins-pgo', ' '.join(arguments)], work,
                  [f'{self.builtins}/embedded.S', f'{self.builtins}/snapshot_blob.bin', roots])
        self.listed(roots, 'the read-only heap has other objects')

    def all(self, programs):
        self.libraries()
        self.runtime()
        self.modules()
        for it in self.tools, self.together:  # each program looks for it in its own folder
            shutil.copy2(f'{source}/third_party/icu/common/icudtl.dat', f'{it}/icudtl.dat')
        sanitizer = {'address': ['asan', 'use_sanitizer'], 'thread': ['tsan', 'use_sanitizer']}.get(self.options.by, [])
        write(f'{self.together}/v8_build_config.json', json.dumps({**self.plan['configuration'], **dict.fromkeys(sanitizer, True)}, indent=1))
        made = [f'{self.builtins}/embedded.S', f'{self.builtins}/snapshot_blob.bin']
        if self.options.keep_builtins and all(map(os.path.exists, made)):
            print(f'The builtins and the snapshot are of {time.ctime(os.path.getmtime(made[1]))}')
        elif any(it not in self.plan['early'] for it in programs):
            self.generators()
            if any(it in self.plan['with builtins'] for it in programs):
                self.snapshot()
        if os.path.exists(made[1]):
            shutil.copy2(made[1], f'{self.together}/snapshot_blob.bin')
        if self.profile:
            self.of_profile()
        if self.options.by == 'thread':
            self.libraries(f'{self.third}-thread', '-fsanitize=thread')  # absl has V8's locks
        for it in programs:
            if self.options.by:
                self.by_rustc(it, self.options.by)
            else:
                self.program(it, self.how, self.together)
        if 'd8' in programs:
            self.link(f'{self.together}/d8', f'{self.together}/v8-rattle')


def arguments(words=None):
    p = argparse.ArgumentParser(usage=__doc__, add_help=False)
    p.add_argument('programs', nargs='*')
    p.add_argument('--out')
    p.add_argument('--dev', action='store_true')
    p.add_argument('--profile')
    p.add_argument('--count', choices=['blocks', 'order', 'builtins'])
    p.add_argument('--frames', action='store_true')
    p.add_argument('--dchecks', action='store_true')
    p.add_argument('--no-unwind', action='store_true')
    p.add_argument('--by', choices=['rustc', 'address', 'thread'])
    p.add_argument('--renew', action='store_true')
    p.add_argument('--keep-builtins', action='store_true')
    p.add_argument('--rattle', default=os.environ.get('RATTLE', '~/rattle/now'))
    p.add_argument('--clang', default=os.environ.get('CLANG'))
    p.add_argument('--rustc', default=os.environ.get('RUSTC', 'rustc'))
    p.add_argument('--sysroot', default=os.environ.get('SYSROOT'))
    p.add_argument('-j', type=int)
    return p.parse_args(words)


def main():
    if '-h' in sys.argv or '--help' in sys.argv:
        sys.exit(__doc__)
    options = arguments()
    if gone := missing(options):
        sys.exit(f'build.py: this is missing: {", and ".join(gone)}. README.md says under "Build" where to get it')
    start = time.time()
    try:
        build = Build(options)
        every = build.plan['programs']
        if unknown := [it for it in options.programs if it not in every and it != 'all']:
            raise Failed(f"no program {', '.join(unknown)}. There are: {', '.join(every)}")
        while True:
            try:
                build.all(list(every) if 'all' in options.programs else options.programs or build.plan['tested'])
                break
            except Renewed as it:
                print(f'{it}. Again from the start')
    except Failed as failure:
        sys.exit(f'build.py: {failure}')
    print(f'{time.time() - start:7.1f} s in all; {build.together}')


if __name__ == '__main__':
    main()
