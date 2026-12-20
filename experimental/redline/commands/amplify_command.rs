// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/amplify_command.cc

use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, redline_error};
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::engine::amplifier::{
    AmplifyRequest, AmplifyResult, AmplifyStrategy, AmplifyStrategyVtable, create_amplify_strategy,
};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{__errno_location, close, mkstemps, remove, strerror, strtol};
use crate::lib::memory::{UniquePtrAmplifyStrategy, allocator, default_delete, eq_unique_ptr};
use crate::lib::string::{CharTraitsI8, add_move, add_str_string, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorStringPairAllocatorString};

// "redline amplify": runs the amplify step (DESIGN.md 5.8) on one program and
// prints the d8 flags that reproduce its crash, if any. The same code runs in
// the fuzzer's crash triage.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"amplify".as_ptr());

/// The value of a "key: value" line of a crash report header, or "".
pub unsafe fn report_field(ret: *mut basic_string<i8>, report: *const basic_string<i8>, key: *const basic_string<i8>) {
    let mut prefix = rt::room!(basic_string<i8>);
    add_str_string(&raw mut prefix, key, c": ".as_ptr());
    let _prefix = rt::guard(&raw mut prefix);
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::size(report) {
        let mut end = <basic_string<i8>>::find_2(report, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(report);
        }
        if <basic_string<i8>>::compare_usize_s(report, pos, 4, c"--- ".as_ptr()) == 0 {
            break;
        }
        if <basic_string<i8>>::compare_usize(
            report,
            pos,
            <basic_string<i8>>::size(&raw const prefix),
            &raw const prefix,
        ) == 0
        {
            <basic_string<i8>>::substr(
                ret,
                report,
                pos.wrapping_add(<basic_string<i8>>::size(&raw const prefix)),
                end.wrapping_sub(pos).wrapping_sub(<basic_string<i8>>::size(&raw const prefix)),
            );
            return;
        }
        pos = end.wrapping_add(1);
    }
    <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

/// The text between "--- stderr ---" and "--- stdout ---" of a crash report.
pub unsafe fn report_stderr(ret: *mut basic_string<i8>, report: *const basic_string<i8>) {
    rt::object!(
        basic_string<i8>,
        open = <basic_string<i8>>::construct_with_s(c"--- stderr ---\n".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let mut from = <basic_string<i8>>::find(report, open, 0);
    if from == usize::MAX {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    from = from.wrapping_add(<basic_string<i8>>::size(open));
    let to = <basic_string<i8>>::find_str(report, c"\n--- stdout ---".as_ptr(), from);
    <basic_string<i8>>::substr(ret, report, from, if to == usize::MAX { usize::MAX } else { to.wrapping_sub(from) });
}

pub unsafe fn run_amplify(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !TargetOptions::from_flags(flags, target, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    if VectorStringAllocator::size(Flags::positional(flags)) != 1 {
        log(LogLevel::Error, *LOG.p(), c"Give exactly one JavaScript file".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::object!(basic_string<i8>, program = <basic_string<i8>>::construct());
    if !read_file_to_string(VectorStringAllocator::index_const(Flags::positional(flags), 0), program, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    // The prelude: "default" (Redline's), "none", or a file.
    rt::object!(basic_string<i8>, prelude = <basic_string<i8>>::construct());
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            prelude_flag,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prelude".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"default".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _prelude_flag = rt::guard(prelude_flag);
    if eq_str(prelude_flag, c"default".as_ptr()) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(prelude, t.live());
        }
    } else if !eq_str(prelude_flag, c"none".as_ptr()) && !read_file_to_string(prelude_flag, prelude, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    // The strategy: {"strategy": NAME, "params": {...}}, default flags.
    rt::object!(amplify = JsonValue::construct());
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::has(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"amplify".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) && !JsonValue::parse(
            <basic_string<i8>>::to_string_view({
                Flags::get_string(
                    t_2.p(),
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"amplify".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
                t_2.live()
            }),
            amplify,
            error,
        )
    } {
        redline_error!(*LOG.p(), c"--amplify: %s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    rt::scoped!(
        UniquePtrAmplifyStrategy,
        strategy = {
            rt::temp!(t, basic_string<i8>);
            JsonValue::get_string(
                t.p(),
                amplify,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"strategy".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"flags".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
            create_amplify_strategy(
                <basic_string<i8>>::to_string_view(t.live()),
                JsonValue::get(
                    amplify,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"params".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ),
                error,
            )
        }
    );
    if eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(strategy, std::ptr::null_mut::<rt::c_void>()) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    rt::object!(request = AmplifyRequest::construct());
    TargetOptions::assign(&raw mut (*request).target, target);
    <basic_string<i8>>::assign_str_str_2(&raw mut (*request).program, program);
    <basic_string<i8>>::assign_str_str_2(&raw mut (*request).prelude, prelude);
    let mut remove_script_on_exit = false;
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"work-file".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"work-file".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*request).script_path, t_2.live());
        }
    } else {
        let mut tmpl: [i8; 31] = const { rt::chars(b"/tmp/redline_amplify_XXXXXX.js") };
        let fd = mkstemps(&raw mut tmpl as *mut i8, 3);
        if fd < 0 {
            redline_error!(*LOG.p(), c"mkstemps failed: %s".as_ptr(), strerror(*__errno_location()));
            return EXIT_FAILURE;
        }
        close(fd);
        <basic_string<i8>>::assign_str_2(&raw mut (*request).script_path, &raw mut tmpl as *const i8);
        remove_script_on_exit = true;
    }
    let mut script_guard = rt::room!(ScriptFileGuard);
    <basic_string<i8>>::construct_copy(&raw mut script_guard.path, &raw const (*request).script_path);
    script_guard.active = remove_script_on_exit;
    let _script_guard = rt::guard(&raw mut script_guard);
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        if <basic_string<i8>>::empty(prelude) {
            <basic_string<i8>>::construct_copy(t_2.p(), program);
        } else {
            add_move(
                t_2.p(),
                {
                    add_str_string(t.p(), prelude, c"\n".as_ptr());
                    t.live()
                },
                program,
            );
        }
        !write_string_to_file(&raw const (*request).script_path, <basic_string<i8>>::to_string_view(t_2.live()), error)
    } {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    // One plain run without extra flags: its time sets --stress-runs, and
    // without --crash its crash is the one to amplify.
    rt::object!(args = VectorStringAllocator::construct_copy_string(&raw const (*target).args));
    VectorStringAllocator::push_back_string_basic_string_2(args, &raw const (*request).script_path);
    rt::local!(first, ProcessResult);
    {
        rt::temp!(t, VectorStringPairAllocatorString);
        TargetOptions::plain_environment(t.p(), target);
        run_process(first, &raw const (*target).executable, args, t.live(), 60 * 1000 * 1000, 256 * 1024);
    }
    let _first = rt::guard(first);
    if !(*first).started {
        redline_error!(*LOG.p(), c"Cannot start d8: %s".as_ptr(), <basic_string<i8>>::c_str(&raw const (*first).error));
        return EXIT_FAILURE;
    }
    (*request).exec_time_us = (*first).wall_us;
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"crash".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        rt::object!(basic_string<i8>, report = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"crash".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
            !read_file_to_string(t_2.live(), report, error)
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, basic_string<i8>);
            report_stderr(t.p(), report);
            <basic_string<i8>>::assign_move(&raw mut (*request).stderr_text, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CrashSignature);
            CrashSignature::from_output(
                t_5.p(),
                strtol(
                    <basic_string<i8>>::c_str({
                        report_field(t_2.p(), report, {
                            <basic_string<i8>>::construct_with_s(t.p(), c"signal".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    }),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32,
                strtol(
                    <basic_string<i8>>::c_str({
                        report_field(t_4.p(), report, {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"exit_code".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        });
                        t_4.live()
                    }),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32,
                &raw const (*request).stderr_text,
            );
            CrashSignature::assign_move(&raw mut (*request).signature, t_5.live());
        }
        rt::local!(recorded, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"signature".as_ptr(), rt::zeroed!(allocator<i8>));
            report_field(recorded, report, t.live());
        }
        let _recorded = rt::guard(recorded);
        if {
            rt::temp!(t, basic_string<i8>);
            !<basic_string<i8>>::empty(recorded)
                && <basic_string<i8>>::rfind(
                    &raw const (*request).signature.text,
                    {
                        <basic_string<i8>>::substr(t.p(), recorded, 0, 40);
                        t.live()
                    },
                    0,
                ) != 0
        } {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"signature from the report's stderr (%s) differs from its header (%s)".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(&raw const (*request).signature.text),
                    <basic_string<i8>>::c_str(recorded)
                ),
            );
        }
    } else {
        if (*first).signal == 0 && (*first).exit_code == 0 {
            log(
                LogLevel::Error,
                *LOG.p(),
                c"The program does not crash in one plain run: pass --crash=REPORT.txt".as_ptr(),
                rt::va!(),
            );
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, CrashSignature);
            CrashSignature::from_output(t.p(), (*first).signal, (*first).exit_code, &raw const (*first).stderr_text);
            CrashSignature::assign_move(&raw mut (*request).signature, t.live());
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*request).stderr_text, &raw const (*first).stderr_text);
    }
    rt::printf(
        c"signature: %s\nfirst plain run: %.0f ms\n".as_ptr(),
        rt::va!(<basic_string<i8>>::c_str(&raw const (*request).signature.text), (*first).wall_us as f64 / 1000.0),
    );
    let mut rng = Random::new(Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"seed".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        wall_clock_now_ms() as isize,
    ) as usize);
    rt::local!(result, AmplifyResult);
    let object = strategy.arrow();
    ((**(object as *const *const AmplifyStrategyVtable)).amplify)(result, object, request, &raw mut rng);
    let _result = rt::guard(result);
    rt::printf(c"amplified: %s\n%s: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\nprogram_wrapped: %s\ntried: %s\n".as_ptr(), rt::va!(if (*result).amplified { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*result).amplified { rt::literal(b"amplified_args\0") } else { rt::literal(b"best_candidate\0") } as *const i8, <basic_string<i8>>::c_str(&raw const (*result).args), (*result).hits, (*result).processes, (*result).total_processes, (*result).time_sec, if <basic_string<i8>>::empty(&raw const (*result).program) { c"no".as_ptr() } else { c"yes".as_ptr() }, <basic_string<i8>>::c_str(&raw const (*result).note)));
    // The changed program, which the amplified flags reproduce.
    if !<basic_string<i8>>::empty(&raw const (*result).program)
        && Flags::has(
            flags,
            basic_string_view::<i8, CharTraitsI8> { __data: c"out".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )
    {
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"out".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
            !write_string_to_file(t_2.live(), <basic_string<i8>>::to_string_view(&raw const (*result).program), error)
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"wrapped program: %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Flags::get_string(
                        t_2.p(),
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"out".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    );
                    t_2.live()
                })),
            );
        }
    }
    if (*result).amplified { EXIT_OK } else { EXIT_FAILURE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptFileGuard {
    pub path: basic_string<i8>,
    pub active: bool,
}

impl ScriptFileGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).active && !<basic_string<i8>>::empty(&raw const (*this).path) {
            remove(<basic_string<i8>>::c_str(&raw const (*this).path));
        }
        <basic_string<i8>>::destroy(&raw mut (*this).path);
    }
}

impl rt::Destroy for ScriptFileGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptFileGuard) { ScriptFileGuard::destroy(this) }
}

pub static AMPLIFY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"amplify".as_ptr(), summary: c"Search d8 flags that reproduce a flaky crash".as_ptr(), usage: c"usage: redline amplify --d8=PATH [options] FILE.js\n\nRuns the amplify step of crash triage on one program: candidate d8 flags\n(from stack rules, then the plain loop) each run in fresh plain d8\nprocesses with --stress-runs. Prints the flags that reproduce the crash.\nExit code 0 if amplified, 1 otherwise.\n\noptions:\n  --crash=REPORT.txt   the crash to reproduce (a Redline crash report);\n                       default: the crash of one plain run\n  --prelude=FILE       the prelude to put before the program, \"default\"\n                       (Redline's) or \"none\" (default: default)\n  --amplify=JSON       {\"strategy\": \"flags\", \"params\": {...}}\n  --seed=N             random seed (the --random-seed values of d8)\n  --work-file=PATH     where to write the script for d8\n  --out=FILE           write the wrapped program here, if the step wrapped\n                       it in try/catch (the amplified flags reproduce it)\n".as_ptr(), run: Some(run_amplify) });
