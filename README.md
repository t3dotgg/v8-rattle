# V8 in Rattle

> [!CAUTION]
> ## EXPERIMENTAL. DO NOT USE THIS.
>
> This is a research experiment and a benchmark, **not a JavaScript engine to use for anything**. Not in production, not in a side project, and never with code that you don't trust.
>
> - **It is not secure.** 135 changes were made to V8's engine, and nobody has finished checking whether they weaken V8's sandbox. Because of them, two of V8's own sandbox test programs end differently than in stock V8, and nobody has looked into why.
> - **No person has reviewed it.** AI agents wrote the translator, the changes and the code by hand within two days. AI agents also did all of the checking.
> - **Nothing is proved.** It is built with Rattle's proofs turned off, so none of Rattle's guarantees hold. Nearly all of the code is `unsafe`.
> - **It is not maintained.** It gets no security fixes, neither its own nor V8's.
>
> It has nothing to do with Google, the V8 team or Anthropic. **Please don't report problems with it to V8 or Chromium.** `SECURITY.md` and `docs/` are V8's own files and speak about V8, not about this repository.
>
> If you want a JavaScript engine, use [the real V8](https://v8.dev).

V8 15.9.128.73 for x64 Linux, with its C++ in the Rust dialect of [Rattle](https://github.com/anthropics/rattle): the parser, Ignition, Sparkplug, Maglev, TurboFan, the
garbage collector, WebAssembly, regular expressions, Intl, the inspector, the snapshot, Torque, `d8`, V8's tests in C++ (cctest, unittests and the others), its fuzzers, samples
and tools. The builtins are V8's own, in Torque's language (`.tq`), and are compiled by the Torque and the compilers in this tree. About a tenth of the inline
functions in V8's headers isn't here: nothing in V8 uses them, and a C++ compiler makes nothing of them either. V8's API is here whole, and programs in C++ can use it: `libv8.so` takes the place of V8's own library.

It isn't V8 as Google ships it: changes that make the engine faster are in this source, and `CHANGES.md` lists them.

No C++ of V8 is here, and none is needed to build it, but for the headers of its API (`include/`), which programs in C++ are compiled with and the build doesn't read. What else
is in C and C++ are libraries of others in `third_party/` (ICU, abseil, zlib and so on, as V8 uses them), and a few files for what Linux wants from C (`rt/native/`, `natives.c`).

## Build

You need x64 Linux with a processor from 2013 or later, 16 GB of memory, glibc's headers and static libraries (`libc6-dev` on Debian and Ubuntu), Python 3, and three compilers:

- **Rattle,** commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` of [its repository](https://github.com/anthropics/rattle). There is no download: `rattle/bootstrap.sh` there builds the compiler with itself,
  in four to six hours on 12 cores with 32 GB. The folder `rattle/` of the checkout, with `build/rattle` and `library/` in it, is what this build wants.
- **clang 24,** for the libraries in C and C++ and to link. No distribution has it yet. The one that V8 takes is a download of 59 MB, and this build is made and tested with it:

      mkdir ~/clang24
      curl -sSfL https://commondatastorage.googleapis.com/chromium-browser-clang/Linux_x64/clang-llvmorg-24-init-17044-gc3223914-1.tar.xz | tar -xJ -C ~/clang24

- **rustc,** for the libraries in Rust. 1.97.1 works; older ones than that nobody has tried.

Then:

    export RATTLE=~/rattle/rattle CLANG=~/clang24      # or --rattle and --clang each time
    ./build.py d8
    out/release/d8 -e 'print(6 * 7)'

| Command | What it makes | Time on 16 CPUs | Memory |
|---|---|---|---|
| `./build.py d8 --dev` | `out/dev/d8`: not optimized. An overflow or an index out of bounds ends it | 2 minutes | 10 GB |
| `./build.py d8 --dev --dchecks` | `out/dev-dchecks/d8`: the same with V8's debug assertions, its `DCHECK`s | 2 minutes | 10 GB |
| `./build.py d8` | `out/release/d8`: optimized | 3 minutes | 14 GB |
| `./build.py` | `d8` and the 16 other programs that V8's tests run, optimized | 23 minutes | 24 GB |
| `./build.py all` | all 44 programs of V8's build, one that only this build needs (`metagen`), and `libv8.so` | 50 minutes | 24 GB |
| `./build.py libv8.so` | `out/release/libv8.so`: V8 for programs in C++ (below) | 4 minutes | 14 GB |

Without the libraries in `third_party/`, which are compiled only once, it is a minute less. After a change of the source `./build.py d8 --dev` takes about a minute, since the programs that make the builtins and
the snapshot have changed, too; with `--keep-builtins`, which leaves those as they were, it takes 15 s. An error of a type shows after 9 s. `./build.py --help` has the rest.

The programs are in `out/release` and `out/dev`, each with the files that it reads (`snapshot_blob.bin`, `icudtl.dat`). All else is in `out/work`: 34 GB after `./build.py`. You may delete it at any time.

### What a program is made from

    tools/origin.py d8

builds from nothing once more and writes down each file that any process of the build opens (it needs `strace`, and takes 6 minutes). It fails if there is C++ of V8 among them, or anything from outside of this
tree and the compilers, or a piece of the builtins or of the snapshot that wasn't made by this build. It ends with

    All of it is from this tree, by the compilers above.

The same source gives the same bytes each time, on another computer and with another number of threads too, if the compilers and the C library are the same. So anybody can see whether a finished program
is made from this source. The programs of the release are made with the clang above, with V8's own rustc, with V8's files of Debian 11 (for the libraries in C and C++, and for `libv8.so`), and on
Ubuntu 24.04, whose C library is in each program: package `libc6-dev`, version 2.39-0ubuntu8.13. With another version of it the bytes are others.

    mkdir ~/rust ~/debian11
    curl -sSfL https://commondatastorage.googleapis.com/chromium-browser-clang/Linux_x64/rust-toolchain-96a18bf5ffa2b24f9cf3d1c731a9eb121c1acad9-4-llvmorg-24-init-17044-gc3223914.tar.xz | tar -xJ -C ~/rust
    curl -sSfL https://commondatastorage.googleapis.com/chrome-linux-sysroot/f851add76bdae472fb6c94b4f920bc4a132d85ac607951391297f636af7e934e | tar -xJ -C ~/debian11
    ./build.py d8 --out ~/again --rustc ~/rust/bin/rustc --sysroot ~/debian11
    sha256sum ~/again/release/d8    # c78f5b9ee7c5fe24e961e3c12dedecf7334311ee383bef6423f77a4a0a7a7401

## How the code reads

It is V8's code, statement by statement, with V8's comments, and with names as Rust has them. One function in V8's `src/utils/identity-map.cc`, and in `src/utils/identity_map.rs` here:

```cpp
IdentityMapBase::RawEntry IdentityMapBase::FindEntry(Address key) const {
  DCHECK_NE(heap_->gc_state(), Heap::MARK_COMPACT);
  // Don't allow find by key while iterable (might rehash).
  CHECK(!is_iterable());
  if (size_ == 0) return nullptr;
  int index = Lookup(key);
  return index >= 0 ? &values_[index] : nullptr;
}
```

```rust
pub unsafe fn find_entry(&self, key: usize) -> Ptr<usize> {
    rt::dcheck!(!matches!(self.heap.gc_state(), HeapState::MARK_COMPACT));
    // Don't allow find by key while iterable (might rehash).
    check!(!self.is_iterable(), c"!is_iterable()");
    if self.size == 0 {
        return Ptr::null();
    }
    let index = self.lookup(key);
    if index >= 0 { self.values.offset(index as isize) } else { Ptr::null() }
}
```

To find something, write V8's name as Rust would: `EnsureCanContainElements` is `ensure_can_contain_elements`, `kMaxLength` is `MAX_LENGTH`, and `length_` is `length`.

- **`Ptr<T>`** is C++'s `T*` and `T&`: one word, null or not, that may be copied. `p.x` and `p.f()` go through it, `p.m().x = 1` writes through it, `*p` is what is there, and `x.p()` is the address of `x`.
  V8's objects live in V8's own heap, and nothing here knows how long. Pointers are `*mut T` only where C or the code that V8 makes is on the other side, and in tables of functions.
- **`&self` says that it isn't null and that an object of this class is there. It doesn't say that nobody writes to the object.** V8 changes objects by one pointer while their methods run with another, all the time. For Rattle that is
  fine: a reference is a pointer that isn't null, and no more ("There is no aliasing model", `logic/semantics/README.md` there). For rustc a `&` is a promise that nobody writes. Its optimizer counts on it, and the program goes wrong without
  a word. That is why `./build.py --by rustc` doesn't optimize, and turns off the passes that rustc runs all the same and that count on it (`-Zmir-enable-passes`). A rustc that optimizes would have to hear of each struct here that it may change behind a `&` (`impl !Freeze`,
  `impl !Unpin`), and nothing here says so.
- **Overloaded functions:** the one with the fewest parameters has the name, the others say in what they differ: `jmp`, `jmp_register`, `jmp_operand`.
- **Constructors** are `new` where they return an object (if there are several, `with_size(n)`, `from_smi(x)`), and `construct` where they make it in its place (`construct_with_key`). Destructors are
  `destroy`, `a == b` is `eq`, `a[i]` is `index`, `*a` is `deref` and `a->` is `arrow`.
- **Other words** have only these: a static `New` is `make`, and V8's own `Destroy` is `dispose`. A class inside of a class has the outer one's name in front if its own is a single word: `GCTracer::Scope` is `GCTracerScope`. What is a word of Rust gets a
  `_`: `type_`, `move_`. `RUNTIME_FUNCTION(Runtime_StringSplit)` is `runtime_string_split`, with what it does in `runtime_string_split_impl`. `BUILTIN(ArrayPush)` is `CppBuiltin::ArrayPush` and `builtin_impl_array_push`, `TF_BUILTIN(CloneObjectIC, ..)` is
  `Generate::CloneObjectIC`. `dyn_f` calls the virtual `f` of a class that has an `f` of its own, and `Kind::from_raw(n)` makes an enumerator from its number. That finds all but 300 of the 180,000 names in V8's `src/` and `include/`; most of those have no name in C++ (`CodeEnum`).
- **`check!(ok, c"text")`** is `CHECK(ok)`. **`rt::dcheck!(ok);`** is `DCHECK(ok)`: nothing at all, but with `./build.py --dchecks` the programs look. Where a DCHECK is only a comment, `// DCHECK(ok);`, it is in a template, or it
  needs something that is there only in V8's debug build.
- **`const _: () = assert!(ok);`**, or in a function `const { assert!(ok) };`, is `static_assert(ok)`: a size or a number that no longer fits is an error of the compiler, as in C++. There are 2,700 of these; those in templates are left out.
- **A base class** is a field `base`, and `rt::derives!(HeapObjectRef, base: ObjectRef);` lets `self.x` and `self.f()` find what the base has. `rt::leads!` does the same for the `->` of handles and smart pointers: `handle.map()`. The second base of a class that the code around doesn't know is `rt::base_after!(self.asm(), AssemblerData, Stack)`: what C++'s `Asm()` leads to in Turboshaft. A class with virtual functions has a table, `ROOT_VISITOR_VTABLE` of the type `RootVisitorVtable`.
- **A template** is one generic item where one text is right for all of its arguments: `vector<T>`. Where it isn't, since another function is called or a number is another one, there is a copy for each set
  of arguments, with what differs in its name.
- **Macros and lambdas:** V8's macros are macros of Rust with the same arguments, in the file that has the `#define` in V8: `assign_return_failure_on_exception!(isolate, string.p(), ..)`. Where one text doesn't
  fit each use, there are several (`.._2!`, `.._3!`). A lambda is a closure.
- **`rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ToString>: process(..) = Self::process_to_string);`** behind a class is an `impl` of a trait with one function, in one line: what generic items call of that class.
- **`rt/`** has what C++ has and Rust doesn't. Each file there begins with what stands for what: `object.rs` for local objects, temporaries and what destroys them, `global.rs` and `guard.rs` for variables that
  live as long as the program, `function.rs` for pointers to functions, `machine_code.rs` for calls between this code and the code that the compilers in it write, `exception.rs`, `bits.rs`, `atomic.rs`, `text.rs` and so on.

**Nothing here is proved.** Rattle can prove that a program has no undefined behavior. For this one `build.py` turns that off (`--unproved`), so none of Rattle's guarantees hold. In an optimized build
`tools/layout` also changes the machine code after the compiler. It takes out the compiler's tests for the end of the stack, for instance: a page without rights behind each stack stops the program in their place. What speaks
for this program is that it passes V8's tests.

**`malloc` is another one.** `malloc`, `free`, `new` and `delete` are those of `rt/heap.rs`, for the libraries in C and C++ too, where V8's `d8` has Chrome's PartitionAlloc. They stop at the same mistakes in nearly all
cases, but they use freed memory of 8 KB to 2 MB again for blocks of any size, and PartitionAlloc only for blocks of the same one. glibc is linked into each program, so `LD_PRELOAD` does nothing.
`libv8.so` takes the `malloc` of the program that loads it.

## Test

V8's tests, expectations and runner are as they are in V8. A part of them needs `filecheck`, which V8's runner starts with `vpython3`, a program of Chrome's tools. Without those tools, once:

    python3 -m venv ~/venv && ~/venv/bin/pip install filecheck==1.0.1
    printf '#!/bin/sh\nexec ~/venv/bin/python3 "$@"\n' > ~/bin/vpython3 && chmod +x ~/bin/vpython3     # or any other folder in your $PATH

After `./build.py`:

    tools/run-tests.py --outdir out/release                                              # V8's default suites: 24,000 tests, a minute on 16 CPUs
    tools/run-tests.py --outdir out/release webkit bigint test262 mozilla benchmarks     # the others: 106,000 tests, 3 minutes
    tools/run-tests.py --outdir out/release mjsunit/array-sort                           # one test. It needs only `./build.py d8`

`--variants=stress,future` and so on runs them with other flags, as V8's test computers do; `infra/testing/builders.pyl` says which computer runs what.

Some suites have data that isn't in V8's repository either. Without it their tests aren't found. These are the versions that belong to this V8:

    get() { git init -q $1 && git -C $1 fetch -q --depth 1 $2 $3 && git -C $1 checkout -q FETCH_HEAD; }
    get test/test262/data https://chromium.googlesource.com/external/github.com/tc39/test262.git d53ebc8b1931d9f1541e43d59650776e4b766248
    get test/mozilla/data https://chromium.googlesource.com/v8/deps/third_party/mozilla-tests.git f6c578a10ea707b1a8ab0b88943fe5115ce2b9be
    get test/benchmarks/data https://chromium.googlesource.com/v8/deps/third_party/benchmarks.git 05d7188267b4560491ff9155c5ee13e207ecd65f
    for s in wasm-js wasm-spec-tests; do curl -sSfL https://storage.googleapis.com/v8-wasm-spec-tests/$(cat test/$s/tests.tar.gz.sha1) | tar -xz -C test/$s; done

## When something goes wrong

- **Build it with `--dev --dchecks` first.** V8's debug assertions then say where it began, and a failed one, an index out of bounds or an overflow ends the program with its file and line. All of V8's default suites pass with it:
  `./build.py --dev --dchecks`, eight minutes, then `tools/run-tests.py --outdir out/dev-dchecks`, one minute. So whatever fails there is yours. With `d8` alone take the suites that need nothing else, `mjsunit message webkit intl debugger`.
  One check may fail though nothing is wrong: `self.interrupt_requested(..)` at the start of `handle_stack_overflow_and_termination_request` in `src/execution/isolate.rs`, if a recursion fills the stack just there. V8 asks a function where the
  stack is, this code takes the address of a variable, which can be a little higher the second time.
- **gdb and perf** know the names of functions and no lines: `break v8::src::heap::heap::impl-Heap-16::collect_garbage`, or `rbreak Heap.*collect_garbage$` if you don't know the number. In an
  optimized program `bt` and `perf record --call-graph dwarf` find the callers, up to the first code that JavaScript made: `tools/layout` writes the tables for that (`--no-unwind`: without, 3 MB less). In a `--dev`
  program a list of calls ends after one or two.
- **A crash** of an optimized program prints the calls as addresses, `v8-rattle(+0x210146c)`. `addr2line -f -e out/release/v8-rattle 0x210146c` says the function.
- **rustc compiles this source, too:** `./build.py d8 --by rustc` for gdb with files and lines (`break heap.rs:1234`), `--by address` with AddressSanitizer (memory that is used after it is gone, also a variable of a block or a function that is left),
  `--by thread` with ThreadSanitizer (races). They go to `out/rustc`, `out/address`, `out/thread`, aren't optimized, and take 4 to 5 minutes and 19 GB each. V8's C++ is clean under both sanitizers, so what one of them reports is a mistake of
  yours or ours. `RUSTC` in the environment, or `--rustc`, names the compiler; it was tried with 1.100.1. With a sanitizer each run of d8 needs `--flag-processing-mode=ignore-contradictions --no-sandbox-prohibit-insecure-mode`, since the
  sanitizer has the addresses that V8's sandbox asks for: `tools/run-tests.py --outdir out/address --extra-flags="--flag-processing-mode=ignore-contradictions --no-sandbox-prohibit-insecure-mode"`. Some ten tests of deep recursion then find that the
  stack is too small. With `--by thread` add `--no-memory-protection-keys`: the runtime of ThreadSanitizer doesn't give a thread its rights back that a signal handler has changed. So V8 turns these keys off in its own build for it
  (`src/common/code-memory-access.cc`), and this source has them on.
- **An editor:** build once, then open `out/work/crate` with rust-analyzer. That folder has links to the source here, and beside them what the generators write, which rust-analyzer doesn't find from here. All of `d8` is
  read in 15 seconds and 5 GB, without a false error. For that `build.py` writes `out/work/rust-project.json`, and Rust's own library has to be there as source: `rustup component add rust-src`.

## Use it in a program in C++

    ./build.py libv8.so
    tools/embed/pack.py ~/v8-embed

The first one is needed also if `out/release/libv8.so` is there already: `pack.py` takes V8's libc++, which the program gets, from `out/work/`.

`v8-embed/` has V8's headers, `libv8.so` and what else such a program needs, in 100 MB. It can go to each x64 Linux whose C library is as new as the one here. With `./build.py libv8.so --sysroot FOLDER`,
the files of an old Linux, it is linked with that one's: with V8's own (Debian 11) it asks for glibc 2.27, as V8's library does. A program is compiled by a clang as new as V8's (24), for instance
one of those in `test/embed/`:

    export PKG_CONFIG_PATH=~/v8-embed/lib/pkgconfig
    $CLANG/bin/clang++ $(pkg-config --cflags v8) test/embed/functions.cc -o functions -fuse-ld=lld $(pkg-config --libs v8)
    cp ~/v8-embed/share/* .    # icudtl.dat and snapshot_blob.bin, in the folder whose path the program gives to V8
    ./functions

It is written as for V8's own library: V8's samples (`hello-world.cc`, `shell.cc`, `process.cc`) and its page for embedders are right for it. `test/embed/` has ten programs that call
most of the API, and `test/embed/run.sh ~/v8-embed` compares what they print with what they print with V8's library. What there is to know:

- **The C++ library is V8's, and `v8.pc` says so.** `std::unique_ptr`, `std::string` and `std::vector` are in the API, and V8's libc++ has names of its own for them (`std::__Cr`). With
  GCC's library or the system's libc++ no program links. The program gets that libc++ itself, linked in; `libv8.so` needs nothing but libc and libgcc_s.
- **`-fno-rtti`**, if a class of the program inherits from one of V8's. V8 has no type_info. And exceptions can't pass through V8.
- The program may have its own `operator new` and `delete`. V8 uses them, too, since one side frees what the other one has allocated.
- There is no archive (`libv8.a`): Rattle's linker writes programs and shared libraries only.

`embed/` has what the library has in another form than `d8`: functions with C++'s calling convention, tables of virtual functions that both sides call, and the types of pointers to
functions. `libv8.so` is the crate with the feature `libv8.so`, and no other program reads that folder.

## Where things are

Each file of V8 is where V8 has it. `src/heap/heap.rs` has what is in `heap.h`, `heap-inl.h` and `heap.cc`, and its first lines say so. A `-` in the name of a file is a `_`, as
Rust wants it. All files are modules of one crate, whose root is `v8.rs`. A program is this crate with other features: `build.json` lists them.

| | |
|---|---|
| `src/`, `include/` | V8 and its API |
| `test/` | V8's tests: in JavaScript as they are, those in C++ in Rust |
| `docs/` | V8's own documents. What they say about building with GN isn't true here |
| `src/**/*.tq` | the builtins in Torque's language |
| `lib/` | the parts of the C++ standard library and of other libraries' headers that V8's code has inside of it (`std::vector`, `std::unordered_map`) |
| `embed/`, `include/**/*.h`, `gen/include/` | only for `libv8.so`: what programs in C++ call, and the headers for them |
| `copies/`, `*/copies/` | instances of templates that only certain programs use |
| `gen/` | what V8's build makes with scripts in Python: the inspector's protocol, constants for debuggers. Source now: change it by hand |
| `imports.rs`, `natives.c` | the functions and variables of libraries that the code calls |
| `opaque.rs`, `builtin.rs` | types that the code has only pointers to, and C's `va_list` |
| `rt/` | what C++ has and Rust doesn't: vtables, exceptions, `memcpy` over anything, atomics on plain fields, signals, threads |
| `third_party/` | libraries of others, and `libraries.json`: which files, with which options |
| `build.py`, `build.json` | the build, and what it has to know |
| `tools/profile/`, `tools/layout/` | which code runs often, and the tool that works on the machine code after the compiler: it puts it into the order in which it runs, makes one of equal functions, shortens instructions, makes a jump of a call with which a function ends, and takes out the compiler's tests for the end of the stack and the room in frames that nobody uses |
| `tools/frames/` | changes Rattle's compiler so that it says what lies in each frame |

Some comments in `rt/` and `tools/` name files of the project in which this tree was made (`tools/port/`, `tools/cpp2rt/`, `tools/swap/`, `tests/rt/`, `docs/notes/`). They aren't here.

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

## Add something

V8 keeps lists in macros (`FOR_EACH_INTRINSIC`, `READ_ONLY_ROOT_LIST`, `DEFINE_BOOL`), and here each place that uses such a list has it written out. So take a neighbour that is like yours, find all
places that name it (`git grep -n -e StringEscapeQuotes -e string_escape_quotes -- '*.rs'`), and put yours behind it in each of them. The order has to be the same
everywhere. The compiler finds a table that has another length than its enum, a `match` without an arm for the new one, and a wrong number in a type (`[Flag; 999]`).

| | Places in `src/` |
|---|---|
| Builtin in Torque | its `.tq` file, a line in `builtins/torque_builtins.rs`, and `init/bootstrapper.rs` if programs should see it |
| Runtime function | its `runtime/runtime_*.rs`; `runtime/runtime.rs` (`FunctionId`, `INTRINSIC_FUNCTIONS`), `logging/runtime_call_stats.rs`, `codegen/external_reference_table.rs` (twice), `wasm/wasm_serialization.rs`; `Runtime_kName` in `gen/torque_generated/torque_border.rs` if a `.tq` file calls it |
| External reference | `codegen/external_reference.rs`, `codegen/external_reference_table.rs` (twice), `wasm/wasm_serialization.rs` |
| Field of `IsolateData` | `execution/isolate_data.rs` (the field, its offsets, and those of the one behind it; the padding follows), `execution/isolate_data_fields.rs`, and its name in `codegen/external_reference.rs` and `external_reference_table.rs` |
| Flag | `flags/flag_definitions.rs`, `flags/save_flags.rs`, and five lists in `flags/flags.rs` |
| Message | `common/message_template.rs`, `execution/messages.rs` |
| Counter | `logging/counters.rs` |
| Read-only root | `roots/roots.rs`, `heap/factory_base.rs`, `heap/setup_heap_internal.rs`, `snapshot/static_roots_gen.rs`, then `./build.py --renew` |

Two lists of numbers the compiler can't check. V8's own tests do: `./build.py v8_unittests --dev`, then `out/dev/v8_unittests --gtest_filter='FlagInternalsTest.*'`.

- **Flags:** `SORTED_FLAG_INDICES` has the flags in the order of their names, with `-` for `_`, and `PRIMARY_TO_ALL_INDICES` which entries of `FLAGS_METADATA` aren't the second name of another flag. A new flag at
  the end of all lists is one more number in each.

What isn't in a list:

- **A macro of `CodeStubAssembler` that no `.tq` file has named before** (`extern macro IsJSGeneratorMap(Map): bool;`): the build stops with ``nothing named `IsJSGeneratorMap` is in scope``. The builtins call
  such macros through functions with plain types in `gen/torque_generated/torque_border.rs`. Copy one that has the same parameters: it is four lines.
- **A new field in a class of V8 (not one of a heap object):** the struct has it, and each `Self { .. }` that the compiler points to. Nothing else depends on it: the text has no size, length or offset as a
  number, but `size_of::<T>()`, `offset_of!(CancelableTask, base_task)`, `rt::len(array)` for how many elements an array has, and `rt::Room<T>` for a place where a `T` is built later. Keep it that way: a number
  would go wrong without a word.
- **Another text, or one more element of an array:** `string_view::of(c"text")` and `initializer_list::of(&[a, b])` take the length from what they get. The names of what is in V8's lists stand
  also in a `match` over a number (`Some(IrOpcodeValue::Int64MulWithOverflow) =>`) and in arguments (`::<{ builtin::ToObject }>`), so that one more line in a list changes nothing there.

## Which code runs often

An optimized build reads two profiles. Both are from runs of programs that count.

- **`tools/profile/profile.txt`, for the code in Rattle:** how often each block and each call ran in JetStream 3, Octane, SunSpider, Kraken, V8's js-perf-test and a part of mjsunit, and the
  best order for the machine code. It knows functions by their names and the shape of their code, so it lives through changes: a function that has changed is compiled as one
  without a profile. The line `layout: ..` of the build says how many those are. `tools/profile/README.md` says how to make it again.
- **`tools/builtins-pgo/profiles/x64.profile`, for the builtins,** in V8's own form: a hash of each builtin's graph, and which way its branches go. It is from a d8 whose builtins count
  (`mksnapshot --turbo-profiling`), in JetStream 3 and Octane. After a change of a builtin, `mksnapshot` makes this one without its profile, and leaves all builtins in the order of
  their numbers. The line `snapshot` of the build says which it were.

Two more are for the stack:

- **`tools/profile/frames.txt` and `frames-library.txt`:** what lies in the frame of each function of `d8` and of `libv8.so`. The compiler leaves room in a frame also for variables that it then
  keeps in registers, and a function's whole frame stays while another one runs. `tools/layout` takes out what nobody uses, lets a function that is called run over what its caller doesn't
  need any more, and makes a jump of a call with which a function ends, so that functions that call themselves come about as deep as V8's do in C++. Such a file is right for the machine code of one
  source only. After any change the build doesn't read it, and its line `order` says so: the program then runs as fast, with larger frames and without these jumps. `./build.py d8 libv8.so --frames` writes both anew. That needs a second build of the compiler,
  which makes the same code and says what it does (`tools/profile/compiler.sh recording`).

## License

V8's: see `LICENSE`, and the first lines of each file. Libraries have their own in their folders.
The finished programs also contain Rattle's library (Apache 2.0) and glibc (LGPL 2.1), which aren't in this repository.
