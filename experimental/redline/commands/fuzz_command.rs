// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/fuzz_command.cc

use std::ptr;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::json_pretty;
use crate::experimental::redline::base::log::{redline_error, redline_warn};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::imports::{_exit_2, fputs, stdout, write};
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::allocator;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{SigactionUnion, sigaction};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use rt::{Place as _, Ptr, Text as _};

// redline fuzz: the coverage-guided fuzzing session.

pub static LOG: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub static USAGE: rt::Const<[i8; 6899]> = rt::Const::new(rt::chars(b"usage: redline fuzz --d8=PATH [options]\n\nRuns a coverage-guided fuzzing session against the instrumented d8:\nimports the seed programs, then repeatedly picks a corpus program,\nmutates it, executes it, and keeps it if it reaches new deterministic\nedges (after minimization). Stops on --duration/--max-execs or Ctrl-C\n(a second Ctrl-C aborts immediately).\n\noutput (--out=DIR, default redline-out):\n  DIR/corpus/NNNNNN.js   every corpus program with its lineage header\n  DIR/crashes/*.js|.txt  crashing programs (minimized) and their reports;\n                         *.orig.js the unminimized program, *.history/\n                         the programs a state-dependent crash needs first\n  DIR/crashes/signatures.txt  one line per distinct crash signature\n  DIR/events.jsonl       one JSON object per event (start, import,\n                         corpus_add, crash, flaky, stats, end)\n\nsession options:\n  --import=DIR|FILE,...    seed programs (directories are searched for\n                           .js files; load() calls are inlined)\n  --import-root=DIR        base directory for load(\"test/...\") paths\n  --import-all             keep seeds that run fine but add no coverage\n  --jobs=N                 worker threads, one d8 each (default 1)\n  --seed=S                 run seed (default: clock); --jobs=1 runs are\n                           reproducible given a deterministic target\n  --duration=SEC           stop after SEC seconds\n  --max-execs=N            stop after N target executions\n  --out=DIR                output directory\n  --preset=NAME|FILE       a configuration for one use case, applied before\n                           --config and the flags: default, maglev,\n                           turbolev, runtime, parser, builtins, wasm\n                           (experimental/redline/presets/NAME.json) or a file\n  --config=FILE|'{json}'   JSON configuration (see --help-config); inline\n                           JSON sets any key without a dedicated flag\n  --stats-interval=SEC     print statistics every SEC seconds (30)\n  --no-component-stats     omit the per-mutator/reducer tables\n  --quiet                  no periodic statistics\n  --prelude=FILE|none      JS prepended at execution time (default: the\n                           mjsunit assertion shim)\n  --v8-flags=\"...\"         flags for the in-process V8 syntax oracle\n  --syntax-check           parse every mutant and minimizer probe in-process\n                           before running it (off: the target's SyntaxError\n                           counts it as invalid; saves ~1 ms of CPU per mutant)\n  --no-introspect          do not enumerate the target's globals at startup\n                           (the DiscoveredApi generator then has nothing)\n\npolicy options (all also settable in the config file):\n  --scheduler=NAME         uniform (default), recency, tournament,\n                           productive, rarity (--preset=default)\n  --mutator-weights=Name=W,...    override mutator weights (0 disables)\n  --generator-weights=Name=W,...  override generator weights\n  --disable-mutator=Name,...      shorthand for weight 0\n  --disable-generator=Name,...\n  --consecutive-mutations=N  mutations chained per picked parent (5)\n  --rounds=N               sub-mutations per mutation (0: 1..7 at random,\n                           1..3 for CodeGen, like Fuzzilli)\n  --min-reruns=N           re-runs of every candidate (5)\n  --min-stable-reruns=N    consecutive re-runs without edge loss that end\n                           the determinism check (1)\n  --max-reruns=N           re-run budget per candidate (50; a candidate\n                           that has not converged by then is dropped)\n  --flaky-threshold=N      suppress an edge after N determinism\n                           failures (50; suppressed edges do not count)\n  --no-value-prefix        do not prepend fresh values to mutation parents\n  --prefix-min-values=N    fresh values of the prefix: N plus 0..M (10)\n  --prefix-extra-values=M  (5)\n  --no-prefix-from-scratch  do not prefix the empty program of a chain\n                           from scratch\n  --scratch-codegen=N      a chain from scratch uses only CodeGen until N\n                           links ran without an error (3)\n  --capture=RULE[;RULE]    save the programs of a stage when a trigger fires:\n                           STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]\n                           e.g. mutate:timeout:Splice:50 or check:flaky:20;\n                           files go to OUT/captures/<stage>/ (see --help-config)\n  --stage-log=STAGE,...    one JSONL event per occurrence of a stage\n                           (pick, prefix, mutate, check, minimize, publish)\n  --tunable=NAME=V,...     set numbers inside generators/mutators/reducers\n  --help-tunables          list them with defaults, ranges and documentation\n  --no-minimize            do not minimize new corpus programs\n  --no-minimize-crashes    do not minimize crashes\n  --minimize-imports       minimize imported seeds too\n  --minimizer-max-tests=N  oracle executions per minimization (300)\n  --minimizer-max-time-ms=N  wall-clock bound per minimization (30000)\n  --minimizer-target-time-ms=N  scale the test budget of slow programs\n                           down to about N ms per minimization (6000;\n                           0 = always max-tests)\n  --crash-reruns=N         fresh-target re-executions to check whether a\n                           crash reproduces (3)\n  --max-crashes-per-signature=N  crash files kept per crash signature\n                           (5; further ones are only counted)\n  --minimize-crashes-per-signature=N  ... of which N are minimized (2)\n  --crash-history=N        for crashes that do not reproduce alone: replay\n                           up to N preceding programs of the same target\n                           to find state-dependent crashes (100; 0 = off)\n  --crash-history-budget=SEC  time limit for that replay (90)\n  --crash-bundle-runs=N    plain d8 runs of NAME.bundle.js, the one-file\n                           reproducer of a state-dependent crash (3)\n  --crash-minimizer-max-tests=N, --crash-minimizer-max-time-ms=N\n                           minimization budget for crashes (1000, 120000)\n  --initial-programs=N     bootstrap from generated programs until the\n                           corpus has N entries (32)\n  --no-save-corpus         do not write DIR/corpus\n  --randomize-d8-flags     give each new d8 process random extra flags\n                           (flags.* tunables, off without a preset)\n  --d8-flag-profile=NAME   the random flags: maglev (default) or turbolev\n  --help-config            print the config file format and exit\n  --dump-config            print the complete effective configuration (every\n                           key, tunable and strategy parameter, defaults\n                           included) as JSON and exit; needs no target\n\n"));

pub static G_FUZZER: rt::Global<AtomicPtr<Ptr<Fuzzer>>> = rt::Global::zeroed();

pub static G_INTERRUPTS: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

pub unsafe fn handle_interrupt(p1: i32) {
    let count = G_INTERRUPTS.p().fetch_add(1, MEMORY_ORDER_SEQ_CST).wrapping_add(1);
    if count >= 2 {
        _exit_2(130);
    }
    let fuzzer = G_FUZZER.p().load(MEMORY_ORDER_SEQ_CST);
    if !fuzzer.is_null() {
        fuzzer.request_stop();
    }
    write(2, HANDLE_INTERRUPT_MESSAGE.p().raw() as *const rt::c_void, rt::len(HANDLE_INTERRUPT_MESSAGE.p()) - 1);
}

pub static HANDLE_INTERRUPT_MESSAGE: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"\n[redline] stopping (press Ctrl-C again to abort)\n"));

pub unsafe fn run(flags: Ptr<Flags>) -> i32 {
    if flags.get_bool(string_view::of(c"help-config"), false) {
        {
            rt::object!(string, t = FuzzConfig::json_help());
            fputs(t.c_str().raw(), (*stdout.p()).raw());
        }
        return EXIT_OK;
    }
    if flags.get_bool(string_view::of(c"help-tunables"), false) {
        rt::printf(
            c"tunables (set with \"tunables\": {name: value} in --config or --tunable=name=value,...):\n".p(),
            rt::va!(),
        );
        {
            rt::object!(string, t = TunableRegistry::instance().help());
            fputs(t.c_str().raw(), (*stdout.p()).raw());
        }
        return EXIT_OK;
    }
    rt::object!(config = FuzzConfig::construct());
    rt::scoped!(string, error = string::new());
    let dump = flags.get_bool(string_view::of(c"dump-config"), false);
    if !FuzzConfig::load(flags, config, error.p(), /* for_run= */ !dump) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    if dump {
        {
            rt::object!(string, t = config.to_json(FuzzConfigDetail::Full));
            rt::object!(string, t_2 = json_pretty(t.to_basic_string_view(), 2));
            rt::printf(c"%s\n".p(), rt::va!(t_2.c_str()));
        }
        return EXIT_OK;
    }
    rt::object!(vector<string, allocator<string>>, unused = flags.unused_flags());
    for flag in rt::each(unused.begin_mut().__i, unused.end_mut().__i) {
        if eq_str(flag, c"log-level".p()) || eq_str(flag, c"verbose".p()) {
            continue;
        }
        redline_warn!(LOG.p().cast(), c"unknown flag --%s (ignored)".p(), flag.c_str());
    }
    rt::local!(fuzzer, Fuzzer);
    {
        rt::object!(t = FuzzConfig::construct_copy(config));
        fuzzer.construct(t);
    }
    let _fuzzer = rt::guard(fuzzer);
    if !fuzzer.initialize(error.p()) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    G_FUZZER.p().store(fuzzer, MEMORY_ORDER_SEQ_CST);
    let mut action = sigaction {
        __sigaction_handler: SigactionUnion { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 1024 / (8 * size_of::<usize>())] },
        sa_flags: 0,
        sa_restorer: None,
    };
    action.__sigaction_handler.sa_handler = rt::c_callback(Some(handle_interrupt as unsafe fn(i32)));
    rt::sigaction(2i32, action.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
    rt::sigaction(15i32, action.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
    let result = fuzzer.run();
    G_FUZZER.p().store(Ptr::null(), MEMORY_ORDER_SEQ_CST);
    if result == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub unsafe fn run_plain(p0: *const Flags) -> i32 { run(Ptr::new(p0)) }

pub static FUZZ_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"fuzz".as_ptr()),
    summary: Ptr::new(c"Run a coverage-guided fuzzing session (the main command)".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_plain),
});
