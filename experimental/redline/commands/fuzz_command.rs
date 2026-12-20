// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/fuzz_command.cc

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::json_pretty;
use crate::experimental::redline::base::log::{redline_error, redline_warn};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::imports::{_exit_2, fputs, stdout, write};
use crate::lib::atomic::{AtomicBaseFuzzer, AtomicBaseTrue, AtomicI32, AtomicPtr, MEMORY_ORDER_SEQ_CST};
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{SigactionUnion, sigaction};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;

// redline fuzz: the coverage-guided fuzzing session.

pub static LOG: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub static USAGE: rt::Const<[i8; 6899]> = rt::Const::new(rt::chars(b"usage: redline fuzz --d8=PATH [options]\n\nRuns a coverage-guided fuzzing session against the instrumented d8:\nimports the seed programs, then repeatedly picks a corpus program,\nmutates it, executes it, and keeps it if it reaches new deterministic\nedges (after minimization). Stops on --duration/--max-execs or Ctrl-C\n(a second Ctrl-C aborts immediately).\n\noutput (--out=DIR, default redline-out):\n  DIR/corpus/NNNNNN.js   every corpus program with its lineage header\n  DIR/crashes/*.js|.txt  crashing programs (minimized) and their reports;\n                         *.orig.js the unminimized program, *.history/\n                         the programs a state-dependent crash needs first\n  DIR/crashes/signatures.txt  one line per distinct crash signature\n  DIR/events.jsonl       one JSON object per event (start, import,\n                         corpus_add, crash, flaky, stats, end)\n\nsession options:\n  --import=DIR|FILE,...    seed programs (directories are searched for\n                           .js files; load() calls are inlined)\n  --import-root=DIR        base directory for load(\"test/...\") paths\n  --import-all             keep seeds that run fine but add no coverage\n  --jobs=N                 worker threads, one d8 each (default 1)\n  --seed=S                 run seed (default: clock); --jobs=1 runs are\n                           reproducible given a deterministic target\n  --duration=SEC           stop after SEC seconds\n  --max-execs=N            stop after N target executions\n  --out=DIR                output directory\n  --preset=NAME|FILE       a configuration for one use case, applied before\n                           --config and the flags: default, maglev,\n                           turbolev, runtime, parser, builtins, wasm\n                           (experimental/redline/presets/NAME.json) or a file\n  --config=FILE|'{json}'   JSON configuration (see --help-config); inline\n                           JSON sets any key without a dedicated flag\n  --stats-interval=SEC     print statistics every SEC seconds (30)\n  --no-component-stats     omit the per-mutator/reducer tables\n  --quiet                  no periodic statistics\n  --prelude=FILE|none      JS prepended at execution time (default: the\n                           mjsunit assertion shim)\n  --v8-flags=\"...\"         flags for the in-process V8 syntax oracle\n  --syntax-check           parse every mutant and minimizer probe in-process\n                           before running it (off: the target's SyntaxError\n                           counts it as invalid; saves ~1 ms of CPU per mutant)\n  --no-introspect          do not enumerate the target's globals at startup\n                           (the DiscoveredApi generator then has nothing)\n\npolicy options (all also settable in the config file):\n  --scheduler=NAME         uniform (default), recency, tournament,\n                           productive, rarity (--preset=default)\n  --mutator-weights=Name=W,...    override mutator weights (0 disables)\n  --generator-weights=Name=W,...  override generator weights\n  --disable-mutator=Name,...      shorthand for weight 0\n  --disable-generator=Name,...\n  --consecutive-mutations=N  mutations chained per picked parent (5)\n  --rounds=N               sub-mutations per mutation (0: 1..7 at random,\n                           1..3 for CodeGen, like Fuzzilli)\n  --min-reruns=N           re-runs of every candidate (5)\n  --min-stable-reruns=N    consecutive re-runs without edge loss that end\n                           the determinism check (1)\n  --max-reruns=N           re-run budget per candidate (50; a candidate\n                           that has not converged by then is dropped)\n  --flaky-threshold=N      suppress an edge after N determinism\n                           failures (50; suppressed edges do not count)\n  --no-value-prefix        do not prepend fresh values to mutation parents\n  --prefix-min-values=N    fresh values of the prefix: N plus 0..M (10)\n  --prefix-extra-values=M  (5)\n  --no-prefix-from-scratch  do not prefix the empty program of a chain\n                           from scratch\n  --scratch-codegen=N      a chain from scratch uses only CodeGen until N\n                           links ran without an error (3)\n  --capture=RULE[;RULE]    save the programs of a stage when a trigger fires:\n                           STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]\n                           e.g. mutate:timeout:Splice:50 or check:flaky:20;\n                           files go to OUT/captures/<stage>/ (see --help-config)\n  --stage-log=STAGE,...    one JSONL event per occurrence of a stage\n                           (pick, prefix, mutate, check, minimize, publish)\n  --tunable=NAME=V,...     set numbers inside generators/mutators/reducers\n  --help-tunables          list them with defaults, ranges and documentation\n  --no-minimize            do not minimize new corpus programs\n  --no-minimize-crashes    do not minimize crashes\n  --minimize-imports       minimize imported seeds too\n  --minimizer-max-tests=N  oracle executions per minimization (300)\n  --minimizer-max-time-ms=N  wall-clock bound per minimization (30000)\n  --minimizer-target-time-ms=N  scale the test budget of slow programs\n                           down to about N ms per minimization (6000;\n                           0 = always max-tests)\n  --crash-reruns=N         fresh-target re-executions to check whether a\n                           crash reproduces (3)\n  --max-crashes-per-signature=N  crash files kept per crash signature\n                           (5; further ones are only counted)\n  --minimize-crashes-per-signature=N  ... of which N are minimized (2)\n  --crash-history=N        for crashes that do not reproduce alone: replay\n                           up to N preceding programs of the same target\n                           to find state-dependent crashes (100; 0 = off)\n  --crash-history-budget=SEC  time limit for that replay (90)\n  --crash-bundle-runs=N    plain d8 runs of NAME.bundle.js, the one-file\n                           reproducer of a state-dependent crash (3)\n  --crash-minimizer-max-tests=N, --crash-minimizer-max-time-ms=N\n                           minimization budget for crashes (1000, 120000)\n  --initial-programs=N     bootstrap from generated programs until the\n                           corpus has N entries (32)\n  --no-save-corpus         do not write DIR/corpus\n  --randomize-d8-flags     give each new d8 process random extra flags\n                           (flags.* tunables, off without a preset)\n  --d8-flag-profile=NAME   the random flags: maglev (default) or turbolev\n  --help-config            print the config file format and exit\n  --dump-config            print the complete effective configuration (every\n                           key, tunable and strategy parameter, defaults\n                           included) as JSON and exit; needs no target\n\n"));

pub static G_FUZZER: rt::Global<AtomicPtr<*mut Fuzzer>> = rt::Global::zeroed();

pub static G_INTERRUPTS: rt::Global<AtomicI32> = rt::Global::zeroed();

pub unsafe fn handle_interrupt(p1: i32) {
    let count = AtomicBaseTrue::<i32>::fetch_add(G_INTERRUPTS.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST)
        .wrapping_add(1);
    if count >= 2 {
        _exit_2(130);
    }
    let fuzzer = AtomicBaseFuzzer::load(G_FUZZER.p() as *const AtomicBaseFuzzer, MEMORY_ORDER_SEQ_CST);
    if !fuzzer.is_null() {
        Fuzzer::request_stop(fuzzer);
    }
    write(2, HANDLE_INTERRUPT_MESSAGE.p() as *const rt::c_void, size_of::<[i8; 51]>() - 1);
}

pub static HANDLE_INTERRUPT_MESSAGE: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"\n[redline] stopping (press Ctrl-C again to abort)\n"));

pub unsafe fn run(flags: *const Flags) -> i32 {
    if Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"help-config".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            FuzzConfig::json_help(t.p());
            fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
        }
        return EXIT_OK;
    }
    if Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"help-tunables".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        rt::printf(
            c"tunables (set with \"tunables\": {name: value} in --config or --tunable=name=value,...):\n".as_ptr(),
            rt::va!(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            TunableRegistry::help(t.p(), TunableRegistry::instance());
            fputs(<basic_string<i8>>::c_str(t.live()), *stdout.p());
        }
        return EXIT_OK;
    }
    rt::object!(config = FuzzConfig::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    let dump = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"dump-config".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        false,
    );
    if !FuzzConfig::load(flags, config, error, /* for_run= */ !dump) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    if dump {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    json_pretty(
                        t_2.p(),
                        <basic_string<i8>>::to_string_view({
                            FuzzConfig::to_json(t.p(), config, FuzzConfigDetail::Full);
                            t.live()
                        }),
                        2,
                    );
                    t_2.live()
                })),
            );
        }
        return EXIT_OK;
    }
    rt::object!(VectorStringAllocator, unused = Flags::unused_flags(flags));
    for flag in rt::each(VectorStringAllocator::begin(unused).__i, VectorStringAllocator::end(unused).__i) {
        if eq_str(flag, c"log-level".as_ptr()) || eq_str(flag, c"verbose".as_ptr()) {
            continue;
        }
        redline_warn!(LOG.p() as *const i8, c"unknown flag --%s (ignored)".as_ptr(), <basic_string<i8>>::c_str(flag));
    }
    rt::local!(fuzzer, Fuzzer);
    {
        rt::temp!(t, FuzzConfig);
        FuzzConfig::construct_copy(t.p(), config);
        Fuzzer::construct(fuzzer, t.live());
    }
    let _fuzzer = rt::guard(fuzzer);
    if !Fuzzer::initialize(fuzzer, error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    AtomicBaseFuzzer::store(G_FUZZER.p() as *mut AtomicBaseFuzzer, fuzzer, MEMORY_ORDER_SEQ_CST);
    let mut action = sigaction {
        __sigaction_handler: SigactionUnion { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 1024 / (8 * size_of::<usize>())] },
        sa_flags: 0,
        sa_restorer: None,
    };
    action.__sigaction_handler.sa_handler = rt::c_callback(Some(handle_interrupt as unsafe fn(i32)));
    rt::sigaction(2i32, &raw const action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    rt::sigaction(15i32, &raw const action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    let result = Fuzzer::run(fuzzer);
    AtomicBaseFuzzer::store(
        G_FUZZER.p() as *mut AtomicBaseFuzzer,
        std::ptr::null_mut::<Fuzzer>(),
        MEMORY_ORDER_SEQ_CST,
    );
    if result == 0 { EXIT_OK } else { EXIT_FAILURE }
}

pub static FUZZ_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"fuzz".as_ptr(),
    summary: c"Run a coverage-guided fuzzing session (the main command)".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run),
});
