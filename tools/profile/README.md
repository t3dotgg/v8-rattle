# The profile

`profile.txt` says how often each block and each call of the code ran in a training, and in which order the finished machine code lies best. An optimized build reads it (`./build.py --profile FILE|no`).
It knows functions by their names and the shape of their code. One that has changed since is compiled as without a profile, and the line `layout: ..` of the build says how many those are. When they are many,
make it again:

    tools/profile/compiler.sh counting RATTLE ~/rattle/counting                    # once: a compiler whose programs count. RATTLE: the folder `rattle` of a checkout after its bootstrap.sh
    git clone https://chromium.googlesource.com/external/github.com/WebKit/JetStream.git suites/jetstream3 && git -C suites/jetstream3 checkout -q ffde597c189c9c781986a6247a5844b1c04e4a8a
    git clone https://github.com/chromium/octane.git suites/octane && git -C suites/octane checkout -q 570ad1ccfe86e3eecba0636c8f932ac08edec517
    SUITES=$PWD/suites tools/profile/make.py -- --rattle .. --clang ..             # writes profile.txt. 14 minutes on 16 CPUs; what stands behind `--` is for build.py

- **`make.py`** builds three programs that count, each with what the ones before it know, and runs the training with each. With `--from builtins` it begins with V8's own profile of the builtins,
  `tools/builtins-pgo/profiles/x64.profile`. mksnapshot has no use for a builtin's part of that one after a change of the builtin.
- **`train.py`** is the training: JetStream 3 and Octane, SunSpider and Kraken from `test/benchmarks/data` (README.md says where that is from), all of V8's `test/js-perf-test`, each twelfth test of mjsunit, and
  empty scripts. **`counts.py`** reads what the runs have counted, and says in `WEIGHTS` how much each of these counts, however long it ran.
- **`names.py`** packs the result with the functions' names, and finds them again in a source that has changed.
- **`counting.patch`** and **`counters.c`**: the compiler puts a counter into each block, and the program maps them to a file, so that all processes count, however they end.
- **`tools/layout`** makes the order, and applies it.
- **`frames.txt`** isn't from a training. `./build.py d8 --frames` writes it, with the second compiler of `compiler.sh`.
