// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/fuzz_command.cc

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::JsonPretty;
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::engine::config::{FuzzConfig, fuzz_config_detail};
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::imports::{_exit, fputs, stdout, write};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d8969, __atomic_base_Fuzzer_ptr_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::sigaction::{sigaction, sigaction_Union};
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;

// redline fuzz: the coverage-guided fuzzing session.

pub static kLog: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub static kUsage: rt::Const<[i8; 6899]> = rt::Const::new(rt::chars(b"usage: redline fuzz --d8=PATH [options]\n\nRuns a coverage-guided fuzzing session against the instrumented d8:\nimports the seed programs, then repeatedly picks a corpus program,\nmutates it, executes it, and keeps it if it reaches new deterministic\nedges (after minimization). Stops on --duration/--max-execs or Ctrl-C\n(a second Ctrl-C aborts immediately).\n\noutput (--out=DIR, default redline-out):\n  DIR/corpus/NNNNNN.js   every corpus program with its lineage header\n  DIR/crashes/*.js|.txt  crashing programs (minimized) and their reports;\n                         *.orig.js the unminimized program, *.history/\n                         the programs a state-dependent crash needs first\n  DIR/crashes/signatures.txt  one line per distinct crash signature\n  DIR/events.jsonl       one JSON object per event (start, import,\n                         corpus_add, crash, flaky, stats, end)\n\nsession options:\n  --import=DIR|FILE,...    seed programs (directories are searched for\n                           .js files; load() calls are inlined)\n  --import-root=DIR        base directory for load(\"test/...\") paths\n  --import-all             keep seeds that run fine but add no coverage\n  --jobs=N                 worker threads, one d8 each (default 1)\n  --seed=S                 run seed (default: clock); --jobs=1 runs are\n                           reproducible given a deterministic target\n  --duration=SEC           stop after SEC seconds\n  --max-execs=N            stop after N target executions\n  --out=DIR                output directory\n  --preset=NAME|FILE       a configuration for one use case, applied before\n                           --config and the flags: default, maglev,\n                           turbolev, runtime, parser, builtins, wasm\n                           (experimental/redline/presets/NAME.json) or a file\n  --config=FILE|'{json}'   JSON configuration (see --help-config); inline\n                           JSON sets any key without a dedicated flag\n  --stats-interval=SEC     print statistics every SEC seconds (30)\n  --no-component-stats     omit the per-mutator/reducer tables\n  --quiet                  no periodic statistics\n  --prelude=FILE|none      JS prepended at execution time (default: the\n                           mjsunit assertion shim)\n  --v8-flags=\"...\"         flags for the in-process V8 syntax oracle\n  --syntax-check           parse every mutant and minimizer probe in-process\n                           before running it (off: the target's SyntaxError\n                           counts it as invalid; saves ~1 ms of CPU per mutant)\n  --no-introspect          do not enumerate the target's globals at startup\n                           (the DiscoveredApi generator then has nothing)\n\npolicy options (all also settable in the config file):\n  --scheduler=NAME         uniform (default), recency, tournament,\n                           productive, rarity (--preset=default)\n  --mutator-weights=Name=W,...    override mutator weights (0 disables)\n  --generator-weights=Name=W,...  override generator weights\n  --disable-mutator=Name,...      shorthand for weight 0\n  --disable-generator=Name,...\n  --consecutive-mutations=N  mutations chained per picked parent (5)\n  --rounds=N               sub-mutations per mutation (0: 1..7 at random,\n                           1..3 for CodeGen, like Fuzzilli)\n  --min-reruns=N           re-runs of every candidate (5)\n  --min-stable-reruns=N    consecutive re-runs without edge loss that end\n                           the determinism check (1)\n  --max-reruns=N           re-run budget per candidate (50; a candidate\n                           that has not converged by then is dropped)\n  --flaky-threshold=N      suppress an edge after N determinism\n                           failures (50; suppressed edges do not count)\n  --no-value-prefix        do not prepend fresh values to mutation parents\n  --prefix-min-values=N    fresh values of the prefix: N plus 0..M (10)\n  --prefix-extra-values=M  (5)\n  --no-prefix-from-scratch  do not prefix the empty program of a chain\n                           from scratch\n  --scratch-codegen=N      a chain from scratch uses only CodeGen until N\n                           links ran without an error (3)\n  --capture=RULE[;RULE]    save the programs of a stage when a trigger fires:\n                           STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]\n                           e.g. mutate:timeout:Splice:50 or check:flaky:20;\n                           files go to OUT/captures/<stage>/ (see --help-config)\n  --stage-log=STAGE,...    one JSONL event per occurrence of a stage\n                           (pick, prefix, mutate, check, minimize, publish)\n  --tunable=NAME=V,...     set numbers inside generators/mutators/reducers\n  --help-tunables          list them with defaults, ranges and documentation\n  --no-minimize            do not minimize new corpus programs\n  --no-minimize-crashes    do not minimize crashes\n  --minimize-imports       minimize imported seeds too\n  --minimizer-max-tests=N  oracle executions per minimization (300)\n  --minimizer-max-time-ms=N  wall-clock bound per minimization (30000)\n  --minimizer-target-time-ms=N  scale the test budget of slow programs\n                           down to about N ms per minimization (6000;\n                           0 = always max-tests)\n  --crash-reruns=N         fresh-target re-executions to check whether a\n                           crash reproduces (3)\n  --max-crashes-per-signature=N  crash files kept per crash signature\n                           (5; further ones are only counted)\n  --minimize-crashes-per-signature=N  ... of which N are minimized (2)\n  --crash-history=N        for crashes that do not reproduce alone: replay\n                           up to N preceding programs of the same target\n                           to find state-dependent crashes (100; 0 = off)\n  --crash-history-budget=SEC  time limit for that replay (90)\n  --crash-bundle-runs=N    plain d8 runs of NAME.bundle.js, the one-file\n                           reproducer of a state-dependent crash (3)\n  --crash-minimizer-max-tests=N, --crash-minimizer-max-time-ms=N\n                           minimization budget for crashes (1000, 120000)\n  --initial-programs=N     bootstrap from generated programs until the\n                           corpus has N entries (32)\n  --no-save-corpus         do not write DIR/corpus\n  --randomize-d8-flags     give each new d8 process random extra flags\n                           (flags.* tunables, off without a preset)\n  --d8-flag-profile=NAME   the random flags: maglev (default) or turbolev\n  --help-config            print the config file format and exit\n  --dump-config            print the complete effective configuration (every\n                           key, tunable and strategy parameter, defaults\n                           included) as JSON and exit; needs no target\n\n"));

pub static g_fuzzer: rt::Global<__Cr_atomic_d8969<*mut Fuzzer>> = rt::Global::zeroed();

pub static g_interrupts: rt::Global<atomic_i32> = rt::Global::zeroed();

pub unsafe fn HandleInterrupt(p1: i32) {
    let count = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
        g_interrupts.p() as *mut __Cr___atomic_base_b8bb1<i32>,
        1,
        memory_order_seq_cst,
    )
    .wrapping_add(1);
    if count >= 2 {
        _exit(130);
    }
    let fuzzer = __atomic_base_Fuzzer_ptr_0::__Cr_load_memory_order_const_a0a8f(
        g_fuzzer.p() as *const __atomic_base_Fuzzer_ptr_0,
        memory_order_seq_cst,
    );
    if !fuzzer.is_null() {
        Fuzzer::RequestStop(fuzzer);
    }
    write(2, HandleInterrupt_message.p() as *const rt::c_void, size_of::<[i8; 51]>() - 1);
}

pub static HandleInterrupt_message: rt::Const<[i8; 51]> =
    rt::Const::new(rt::chars(b"\n[redline] stopping (press Ctrl-C again to abort)\n"));

pub unsafe fn Run(flags: *const Flags) -> i32 {
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"help-config".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FuzzConfig::JsonHelp(t_1.p());
            fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()), *stdout.p());
        }
        return kExitOk;
    }
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"help-tunables".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        rt::printf(
            c"tunables (set with \"tunables\": {name: value} in --config or --tunable=name=value,...):\n".as_ptr(),
            rt::va!(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            TunableRegistry::Help(t_2.p(), TunableRegistry::Instance());
            fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live()), *stdout.p());
        }
        return kExitOk;
    }
    rt::local!(config, FuzzConfig);
    FuzzConfig::ctor(config);
    let _config = rt::guard(config);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    let dump = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"dump-config".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        false,
    );
    if !FuzzConfig::Load(flags, config, error, /* for_run= */ !dump) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitUsage;
    }
    if dump {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::printf(
                c"%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    JsonPretty(
                        t_3.p(),
                        <basic_string<i8>>::to_string_view({
                            FuzzConfig::ToJson(t_4.p(), config, fuzz_config_detail::kFull);
                            t_4.live()
                        }),
                        2,
                    );
                    t_3.live()
                })),
            );
        }
        return kExitOk;
    }
    rt::local!(unused, vector_string);
    Flags::UnusedFlags(unused, flags);
    let _unused = rt::guard(unused);
    for flag in rt::each(vector_string::begin(unused).__i_, vector_string::end(unused).__i_) {
        if op_eq_i8_char_traits_i8_allocator_i8(flag, c"log-level".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(flag, c"verbose".as_ptr())
        {
            continue;
        }
        Log(
            log_level::kWarning,
            kLog.p() as *const i8,
            c"unknown flag --%s (ignored)".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(flag)),
        );
    }
    rt::local!(fuzzer, Fuzzer);
    {
        rt::temp!(t_5, FuzzConfig);
        FuzzConfig::redline_ctor_FuzzConfig_ref_25e1d(t_5.p(), config);
        Fuzzer::ctor(fuzzer, t_5.live());
    }
    let _fuzzer = rt::guard(fuzzer);
    if !Fuzzer::Initialize(fuzzer, error) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    __atomic_base_Fuzzer_ptr_0::store(g_fuzzer.p() as *mut __atomic_base_Fuzzer_ptr_0, fuzzer, memory_order_seq_cst);
    let mut action = sigaction {
        __sigaction_handler: sigaction_Union { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 1024 / (8 * size_of::<usize>())] },
        sa_flags: 0,
        sa_restorer: None,
    };
    action.__sigaction_handler.sa_handler = rt::c_callback(Some(HandleInterrupt as unsafe fn(i32)));
    rt::sigaction(2i32, &raw const action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    rt::sigaction(15i32, &raw const action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    let result = Fuzzer::Run(fuzzer);
    __atomic_base_Fuzzer_ptr_0::store(
        g_fuzzer.p() as *mut __atomic_base_Fuzzer_ptr_0,
        std::ptr::null_mut::<Fuzzer>(),
        memory_order_seq_cst,
    );
    if result == 0 { kExitOk } else { kExitFailure }
}

pub static kFuzzCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"fuzz".as_ptr(),
    summary: c"Run a coverage-guided fuzzing session (the main command)".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(Run),
});
