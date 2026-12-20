// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/amplify_command.cc

use std::ptr;
use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, redline_error};
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::engine::amplifier::{
    AmplifyRequest, AmplifyResult, AmplifyStrategy, create_amplify_strategy,
};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{__errno_location, close, mkstemps, remove, strerror, strtol};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{add_string_copy, add_string_string_copy, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorStringPairString, vector};

// "redline amplify": runs the amplify step (DESIGN.md 5.8) on one program and
// prints the d8 flags that reproduce its crash, if any. The same code runs in
// the fuzzer's crash triage.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"amplify".as_ptr());

/// The value of a "key: value" line of a crash report header, or "".
pub unsafe fn report_field(ret: *mut string, report: *const string, key: *const string) {
    let mut prefix = rt::room!(string);
    add_string_copy(&raw mut prefix, key, c": ".as_ptr());
    let _prefix = rt::guard(&raw mut prefix);
    let mut pos: usize = 0;
    while pos < string::size(report) {
        let mut end = string::find_2(report, b'\n' as i8, pos);
        if end == usize::MAX {
            end = string::size(report);
        }
        if string::compare_usize_value(report, pos, 4, c"--- ".as_ptr()) == 0 {
            break;
        }
        if string::compare_usize(report, pos, string::size(&raw const prefix), &raw const prefix) == 0 {
            string::substr(
                ret,
                report,
                pos.wrapping_add(string::size(&raw const prefix)),
                end.wrapping_sub(pos).wrapping_sub(string::size(&raw const prefix)),
            );
            return;
        }
        pos = end.wrapping_add(1);
    }
    *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

/// The text between "--- stderr ---" and "--- stdout ---" of a crash report.
pub unsafe fn report_stderr(ret: *mut string, report: *const string) {
    rt::scoped!(string, open = string::with_value(c"--- stderr ---\n".as_ptr(), rt::zeroed!(allocator<i8>)));
    let mut from = string::find(report, &raw const open, 0);
    if from == usize::MAX {
        *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    from = from.wrapping_add(string::size(&raw const open));
    let to = string::find_str(report, c"\n--- stdout ---".as_ptr(), from);
    string::substr(ret, report, from, if to == usize::MAX { usize::MAX } else { to.wrapping_sub(from) });
}

pub unsafe fn run_amplify(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, &raw mut error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_USAGE;
    }
    if vector::<string, allocator<string>>::size_string(Flags::positional(flags)) != 1 {
        log(LogLevel::Error, *LOG.p(), c"Give exactly one JavaScript file".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::scoped!(string, program = string::new());
    if !read_file_to_string(
        vector::<string, allocator<string>>::index_string(Flags::positional(flags), 0),
        &raw mut program,
        &raw mut error,
    ) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_FAILURE;
    }
    // The prelude: "default" (Redline's), "none", or a file.
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = Flags::get_string(
            flags,
            string_view::of(c"prelude"),
            &mut rt::scoped(string::with_value(c"default".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if eq_str(prelude_flag, c"default".as_ptr()) {
        string::assign_move(
            &raw mut prelude,
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        );
    } else if !eq_str(prelude_flag, c"none".as_ptr())
        && !read_file_to_string(prelude_flag, &raw mut prelude, &raw mut error)
    {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_FAILURE;
    }
    // The strategy: {"strategy": NAME, "params": {...}}, default flags.
    rt::scoped!(JsonValue, amplify = JsonValue::new());
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::has(flags, string_view::of(c"amplify"))
            && !JsonValue::parse(
                string::to_basic_string_view({
                    Flags::get_string(t_2.p(), flags, string_view::of(c"amplify"), {
                        *t.p() = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                }),
                &raw mut amplify,
                &raw mut error,
            )
    } {
        redline_error!(*LOG.p(), c"--amplify: %s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>>, strategy = {
        rt::temp!(t, string);
        JsonValue::get_string(t.p(), &raw const amplify, string_view::of(c"strategy"), string_view::of(c"flags"));
        create_amplify_strategy(string::to_basic_string_view(t.live()), JsonValue::get(&raw const amplify, string_view::of(c"params")), &raw mut error)
    });
    if eq_unique_ptr(strategy, ptr::null_mut()) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_USAGE;
    }
    rt::object!(request = AmplifyRequest::construct());
    TargetOptions::assign(&raw mut (*request).target, target);
    string::assign_str_str_2(&raw mut (*request).program, &raw const program);
    string::assign_str_str_2(&raw mut (*request).prelude, &raw const prelude);
    let mut remove_script_on_exit = false;
    if Flags::has(flags, string_view::of(c"work-file")) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"work-file"), {
                *t.p() = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            string::assign_move(&raw mut (*request).script_path, t_2.live());
        }
    } else {
        let mut tmpl: [i8; 31] = const { rt::chars(b"/tmp/redline_amplify_XXXXXX.js") };
        let fd = mkstemps(&raw mut tmpl as *mut i8, 3);
        if fd < 0 {
            redline_error!(*LOG.p(), c"mkstemps failed: %s".as_ptr(), strerror(*__errno_location()));
            return EXIT_FAILURE;
        }
        close(fd);
        string::assign_str_2(&raw mut (*request).script_path, &raw mut tmpl as *const i8);
        remove_script_on_exit = true;
    }
    let _script_guard = rt::scoped(ScriptFileGuard {
        path: string::new_copy(&raw const (*request).script_path),
        active: remove_script_on_exit,
    });
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        if string::empty(&raw const prelude) {
            *t_2.p() = string::new_copy(&raw const program);
        } else {
            add_string_string_copy(
                t_2.p(),
                {
                    add_string_copy(t.p(), &raw const prelude, c"\n".as_ptr());
                    t.live()
                },
                &raw const program,
            );
        }
        !write_string_to_file(
            &raw const (*request).script_path,
            string::to_basic_string_view(t_2.live()),
            &raw mut error,
        )
    } {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
        return EXIT_FAILURE;
    }
    // One plain run without extra flags: its time sets --stress-runs, and
    // without --crash its crash is the one to amplify.
    rt::scoped!(vector<string, allocator<string>>, args = vector::<string, allocator<string>>::new_copy_string_basic_string(&raw const (*target).args));
    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
        &raw mut args,
        &raw const (*request).script_path,
    );
    rt::local!(first, ProcessResult);
    {
        rt::temp!(t, VectorStringPairString);
        TargetOptions::plain_environment(t.p(), target);
        run_process(first, &raw const (*target).executable, &raw const args, t.live(), 60 * 1000 * 1000, 256 * 1024);
    }
    let _first = rt::guard(first);
    if !(*first).started {
        redline_error!(*LOG.p(), c"Cannot start d8: %s".as_ptr(), string::c_str_i8(&raw const (*first).error));
        return EXIT_FAILURE;
    }
    (*request).exec_time_us = (*first).wall_us;
    if Flags::has(flags, string_view::of(c"crash")) {
        rt::scoped!(string, report = string::new());
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"crash"), {
                *t.p() = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            !read_file_to_string(t_2.live(), &raw mut report, &raw mut error)
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, string);
            report_stderr(t.p(), &raw const report);
            string::assign_move(&raw mut (*request).stderr_text, t.live());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, CrashSignature);
            CrashSignature::from_output(
                t_5.p(),
                strtol(
                    string::c_str_i8({
                        report_field(t_2.p(), &raw const report, {
                            *t.p() = string::with_value(c"signal".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    }),
                    ptr::null_mut(),
                    10,
                ) as i32,
                strtol(
                    string::c_str_i8({
                        report_field(t_4.p(), &raw const report, {
                            *t_3.p() = string::with_value(c"exit_code".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        });
                        t_4.live()
                    }),
                    ptr::null_mut(),
                    10,
                ) as i32,
                &raw const (*request).stderr_text,
            );
            CrashSignature::assign_move(&raw mut (*request).signature, t_5.live());
        }
        rt::object!(
            string,
            recorded = report_field(
                &raw const report,
                &rt::scoped(string::with_value(c"signature".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        if {
            rt::temp!(t, string);
            !string::empty(recorded)
                && string::rfind(
                    &raw const (*request).signature.text,
                    {
                        string::substr(t.p(), recorded, 0, 40);
                        t.live()
                    },
                    0,
                ) != 0
        } {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"signature from the report's stderr (%s) differs from its header (%s)".as_ptr(),
                rt::va!(string::c_str_i8(&raw const (*request).signature.text), string::c_str_i8(recorded)),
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
        string::assign_str_str_2(&raw mut (*request).stderr_text, &raw const (*first).stderr_text);
    }
    rt::printf(
        c"signature: %s\nfirst plain run: %.0f ms\n".as_ptr(),
        rt::va!(string::c_str_i8(&raw const (*request).signature.text), (*first).wall_us as f64 / 1000.0),
    );
    let mut rng = Random::new(Flags::get_int(flags, string_view::of(c"seed"), wall_clock_now_ms() as isize) as usize);
    rt::local!(result, AmplifyResult);
    AmplifyStrategy::amplify(result, strategy.arrow(), request, &raw mut rng);
    let _result = rt::guard(result);
    rt::printf(c"amplified: %s\n%s: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\nprogram_wrapped: %s\ntried: %s\n".as_ptr(), rt::va!(if (*result).amplified { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*result).amplified { rt::literal(b"amplified_args\0") } else { rt::literal(b"best_candidate\0") } as *const i8, string::c_str_i8(&raw const (*result).args), (*result).hits, (*result).processes, (*result).total_processes, (*result).time_sec, if string::empty(&raw const (*result).program) { c"no".as_ptr() } else { c"yes".as_ptr() }, string::c_str_i8(&raw const (*result).note)));
    // The changed program, which the amplified flags reproduce.
    if !string::empty(&raw const (*result).program) && Flags::has(flags, string_view::of(c"out")) {
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"out"), {
                *t.p() = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            !write_string_to_file(
                t_2.live(),
                string::to_basic_string_view(&raw const (*result).program),
                &raw mut error,
            )
        } {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str_i8(&raw const error));
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::printf(
                c"wrapped program: %s\n".as_ptr(),
                rt::va!(string::c_str_i8({
                    Flags::get_string(t_2.p(), flags, string_view::of(c"out"), {
                        *t.p() = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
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
    pub path: string,
    pub active: bool,
}

impl ScriptFileGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).active && !string::empty(&raw const (*this).path) {
            remove(string::c_str_i8(&raw const (*this).path));
        }
        string::destroy(&raw mut (*this).path);
    }
}

impl rt::Destroy for ScriptFileGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptFileGuard) { ScriptFileGuard::destroy(this) }
}

pub static AMPLIFY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"amplify".as_ptr(), summary: c"Search d8 flags that reproduce a flaky crash".as_ptr(), usage: c"usage: redline amplify --d8=PATH [options] FILE.js\n\nRuns the amplify step of crash triage on one program: candidate d8 flags\n(from stack rules, then the plain loop) each run in fresh plain d8\nprocesses with --stress-runs. Prints the flags that reproduce the crash.\nExit code 0 if amplified, 1 otherwise.\n\noptions:\n  --crash=REPORT.txt   the crash to reproduce (a Redline crash report);\n                       default: the crash of one plain run\n  --prelude=FILE       the prelude to put before the program, \"default\"\n                       (Redline's) or \"none\" (default: default)\n  --amplify=JSON       {\"strategy\": \"flags\", \"params\": {...}}\n  --seed=N             random seed (the --random-seed values of d8)\n  --work-file=PATH     where to write the script for d8\n  --out=FILE           write the wrapped program here, if the step wrapped\n                       it in try/catch (the amplified flags reproduce it)\n".as_ptr(), run: Some(run_amplify) });
