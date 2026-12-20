# V8 in Rattle

V8 15.9.128.73 for x64 Linux, with its C++ in the Rust dialect of [Rattle](https://github.com/anthropics/rattle): the parser, Ignition, Sparkplug, Maglev, TurboFan, the
garbage collector, WebAssembly, regular expressions, Intl, the inspector, the snapshot, Torque, `d8`, V8's tests in C++ (cctest, unittests and the others), its fuzzers, samples
and tools. The builtins are V8's own, in Torque's language (`.tq`), and are compiled by the Torque and the compilers in this tree. Functions that none of these programs can reach
aren't here: about a tenth of V8's, among them some of its API.

It isn't V8 as Google ships it: changes that make the engine faster are in this source, and `CHANGES.md` lists them.

No C++ of V8 is here, and none is needed to build it. What is in C and C++ are libraries of others in `third_party/` (ICU, abseil, zlib and so on, as V8 uses them), and a few
files for what Linux wants from C (`rt/native/`, `natives.c`).

## Build

    ./build.py                      # d8 and all programs of V8's tests, optimized, into out/release
    ./build.py d8                   # only d8
    ./build.py d8 --dev             # d8 in a quick build with debug assertions, into out/dev
    ./build.py all                  # everything that V8's build makes
    ./build.py --help

It needs x64 Linux with glibc's static libraries, Python 3, Rattle (`--rattle`), clang 24 with lld (`--clang`) for third-party C++ and to link, and a Rust compiler (`--rustc`)
for third-party crates in Rust. On 16 CPUs d8 takes 2 to 3 minutes from nothing. After a change of its source it takes 30 to 45 s with `--dev`, since the programs that make the
builtins and the snapshot have changed, too; `--keep-builtins` takes those of before, and 15 s. An optimized d8 takes a minute more. It wants 10 GB of memory with `--dev` and
14 GB without; `v8_unittests` needs more than twice as much.

    out/release/d8 -e 'print(6 * 7)'

`tools/origin.py` shows what programs were made from: it runs the build from nothing, with a list of all files that any of its processes opens, and fails if there is C++ of V8,
or anything from outside of this tree and the compilers.

### Which code runs often

An optimized build reads two profiles. Both are from runs of programs that count.

- **`tools/profile/profile.txt`, for the code in Rattle:** how often each block and each call ran in JetStream 3, Octane, SunSpider, Kraken, V8's js-perf-test and a part of mjsunit, and the
  best order for the machine code. It knows functions by their names and the shape of their code, so it lives through changes: a function that has changed is compiled as one
  without a profile. The line `layout: ..` of the build says how many those are. `./build.py d8 --count blocks` and `--count order` make the programs that count.
- **`tools/builtins-pgo/profiles/x64.profile`, for the builtins,** in V8's own form: a hash of each builtin's graph, and which way its branches go. It is from a d8 whose builtins count
  (`mksnapshot --turbo-profiling`), in JetStream 3 and Octane. After a change of a builtin, `mksnapshot` makes this one without its profile, and leaves all builtins in the order of
  their numbers. The line `snapshot` of the build says which it were.

A third file is for the stack:

- **`tools/profile/frames.txt`:** what lies in the frame of each function of `d8`. The compiler leaves room in a frame also for variables that it then keeps in registers.
  `tools/layout` takes that room out, so that functions that call themselves come about as deep as V8's do in C++. The file is right for the machine code of one source only. After any
  change the build doesn't read it, and its line `order` says so: `d8` then runs as fast, with larger frames. `./build.py d8 --frames` writes it anew. That needs a second build of the
  compiler, which makes the same code and says what it does (`tools/frames/make.sh`).

## Test

V8's tests, expectations and runner are as they are in V8:

    tools/run-tests.py --outdir out/release                       # all suites
    tools/run-tests.py --outdir out/release mjsunit/array-sort    # one test

Some suites have data that isn't in V8's repository either. Without it their tests aren't found:

| Folder | From | Version |
|---|---|---|
| `test/test262/data` | `https://chromium.googlesource.com/external/github.com/tc39/test262.git` | `d53ebc8b1931d9f1541e43d59650776e4b766248` |
| `test/mozilla/data` | `https://chromium.googlesource.com/v8/deps/third_party/mozilla-tests.git` | `f6c578a10ea707b1a8ab0b88943fe5115ce2b9be` |
| `test/benchmarks/data` | `https://chromium.googlesource.com/v8/deps/third_party/benchmarks.git` | `05d7188267b4560491ff9155c5ee13e207ecd65f` |
| `test/wasm-js/tests`, `test/wasm-spec-tests/tests` | `https://storage.googleapis.com/v8-wasm-spec-tests/SHA1`, a `.tar.gz` | the SHA1 in `tests.tar.gz.sha1` beside it |

## Where things are

Each file of V8 is where V8 has it. `src/heap/heap.rs` has what is in `heap.h`, `heap-inl.h` and `heap.cc`, and its first lines say so. A `-` in the name of a file is a `_`, as
Rust wants it. All files are modules of one crate, whose root is `v8.rs`. A program is this crate with other features: `build.json` lists them.

| | |
|---|---|
| `src/`, `include/` | V8 and its API |
| `test/` | V8's tests: in JavaScript as they are, those in C++ in Rust |
| `src/**/*.tq` | the builtins in Torque's language |
| `lib/` | the parts of the C++ standard library and of other libraries' headers that V8's code has inside of it (`std::vector`, `std::unordered_map`) |
| `copies/`, `*/copies/` | instances of templates that only certain programs use |
| `gen/` | what V8's build makes with scripts in Python: the inspector's protocol, constants for debuggers. Source now: change it by hand |
| `imports.rs`, `natives.c` | the functions and variables of libraries that the code calls |
| `rt/` | what C++ has and Rust doesn't: vtables, exceptions, `memcpy` over anything, atomics on plain fields, signals, threads |
| `third_party/` | libraries of others, and `libraries.json`: which files, with which options |
| `build.py`, `build.json` | the build, and what it has to know |
| `tools/profile/`, `tools/layout/` | which code runs often, and the tool that works on the machine code after the compiler: it puts it into the order in which it runs, makes one of equal functions, shortens instructions, and takes out the compiler's tests for the end of the stack and the room in frames that nobody uses |
| `tools/frames/` | changes Rattle's compiler so that it says what lies in each frame |

The build runs programs of this tree to make more of its source, each time: `metagen` (where each field of a heap object is), `torque` (the builtins, from `.tq` to Rust),
`gen-regexp-special-case`, and `mksnapshot` (the builtins' machine code and the first heap). What they write is in `out/work`.

Four lists that such programs write are source all the same, since the programs themselves are made with them. The build writes each anew, and if it isn't what the source has, it
stops and says so. `./build.py --renew` puts the new one into the source and builds again:

| List | A program writes it | It changes with |
|---|---|---|
| `src/builtins/torque_builtins.rs` | `torque` | a new builtin in a `.tq` file, or other parameters |
| `src/interpreter/bytecode_handlers.rs` | `bytecode_builtins_list_generator` | a new bytecode |
| `src/objects/instance_types_of_classes.rs` | `metagen` | a new class of heap objects, which needs a line in the table of `src/objects/metagen.rs` |
| `src/roots/static_roots.rs` | `mksnapshot` | a new read-only root, or one of another size |

If code already uses what isn't in the list yet, add its line by hand first. `src/builtins/builtin_definitions.rs` has the builtins that aren't written in Torque, and no program writes
that one.

## How the code reads

It is V8's code, statement by statement, with V8's names and most of its comments. A few things are written in a way of their own:

- Methods get `this: *mut T`, and pointers are pointers: V8's objects live in V8's heap, and nothing here knows their lifetime.
- `rt::check!(ok, V8_Fatal, c"message")` is `CHECK(ok)`, `rt::dcheck!` is `DCHECK`, and `const _: () = assert!(ok);` or, in a function, `const { assert!(ok) };` is `static_assert(ok)`. There are 3,000 of these: a size or a
  number that no longer fits is an error of the compiler, as in C++. The ones in templates are left out.
- A base class is a field `base`. A class with virtual functions has a table `NAME_VTABLE`, of a struct `NAME_vtable`.
- An overloaded function has the types that make the difference in its name: `Min_i32`, `Min_usize`.
- A template is one generic item where one text is right for all of its arguments: `vector<T>`. Where it isn't, since another function is called or a number is another one, there is a copy
  for each set of arguments, with these in its name, or a number that stands for them.

What C++ has and Rust doesn't is in `rt/`, and each file there begins with what stands for what: `object.rs` for local objects, temporaries and what destroys them, `global.rs` and `guard.rs` for
variables that live as long as the program, `function.rs` for pointers to functions, `machine_code.rs` for calls between this code and the code that the compilers in it write, `exception.rs`,
`bits.rs`, `atomic.rs`, `text.rs` and so on.

Rattle can prove that a program has no undefined behavior. It has not proved anything about this one: `build.py` links with `--unproved`, so none of Rattle's guarantees hold here.
In an optimized build `tools/layout` also changes what the compiler wrote, and a page behind each stack does what the compiler's tests for its end did. What speaks for this program is that it passes V8's tests.

## License

V8's: see `LICENSE`, and the first lines of each file. Libraries have their own in their folders.
The finished programs also contain Rattle's library (Apache 2.0) and glibc (LGPL 2.1), which aren't in this repository.
