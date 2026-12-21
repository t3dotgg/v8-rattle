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
use rt::{Place as _, Ptr, Text as _};

// "redline amplify": runs the amplify step (DESIGN.md 5.8) on one program and
// prints the d8 flags that reproduce its crash, if any. The same code runs in
// the fuzzer's crash triage.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"amplify".as_ptr()));

/// The value of a "key: value" line of a crash report header, or "".
pub unsafe fn report_field(ret: Ptr<string>, report: Ptr<string>, key: Ptr<string>) {
    rt::object!(string, mut prefix = add_string_copy(key, c": ".p()));
    let mut pos: usize = 0;
    while pos < report.size() {
        let mut end = report.find_2(b'\n' as i8, pos);
        if end == usize::MAX {
            end = report.size();
        }
        if report.compare_usize_value(pos, 4, c"--- ".p()) == 0 {
            break;
        }
        if report.compare_usize(pos, prefix.size(), prefix.p()) == 0 {
            report.substr(ret, pos.wrapping_add(prefix.size()), end.wrapping_sub(pos).wrapping_sub(prefix.size()));
            return;
        }
        pos = end.wrapping_add(1);
    }
    *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
}

/// The text between "--- stderr ---" and "--- stdout ---" of a crash report.
pub unsafe fn report_stderr(ret: Ptr<string>, report: Ptr<string>) {
    rt::scoped!(string, open = string::with_value(c"--- stderr ---\n".p(), rt::zeroed!(allocator<i8>)));
    let mut from = report.find(open.p(), 0);
    if from == usize::MAX {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    from = from.wrapping_add(open.size());
    let to = report.find_str(c"\n--- stdout ---".p(), from);
    report.substr(ret, from, if to == usize::MAX { usize::MAX } else { to.wrapping_sub(from) });
}

pub unsafe fn run_amplify(flags: Ptr<Flags>) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    if flags.positional().size() != 1 {
        log(LogLevel::Error, *LOG.p(), c"Give exactly one JavaScript file".p(), rt::va!());
        return EXIT_USAGE;
    }
    rt::scoped!(string, program = string::new());
    if !read_file_to_string(flags.positional().index(0), program.p(), error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    // The prelude: "default" (Redline's), "none", or a file.
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = flags.get_string(
            string_view::of(c"prelude"),
            Ptr::to(&mut rt::scoped(string::with_value(c"default".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if eq_str(prelude_flag, c"default".p()) {
        prelude.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        ));
    } else if !eq_str(prelude_flag, c"none".p()) && !read_file_to_string(prelude_flag, prelude.p(), error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    // The strategy: {"strategy": NAME, "params": {...}}, default flags.
    rt::scoped!(JsonValue, amplify = JsonValue::new());
    if flags.has(string_view::of(c"amplify")) && {
        let a = string_view::of(c"amplify");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        !JsonValue::parse(t_2.to_basic_string_view(), amplify.p(), error.p())
    } {
        redline_error!(*LOG.p(), c"--amplify: %s".p(), error.c_str());
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>>, strategy = {
        rt::object!(string, t = amplify.get_string(string_view::of(c"strategy"), string_view::of(c"flags")));
        create_amplify_strategy(t.to_basic_string_view(), amplify.get(string_view::of(c"params")), error.p())
    });
    if eq_unique_ptr(strategy, Ptr::null()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    rt::object!(request = AmplifyRequest::construct());
    request.target.assign(target);
    request.program.assign_str_str_2(program.p());
    request.prelude.assign_str_str_2(prelude.p());
    let mut remove_script_on_exit = false;
    if flags.has(string_view::of(c"work-file")) {
        let a = string_view::of(c"work-file");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        request.script_path.assign_move(t_2);
    } else {
        let mut tmpl: [i8; 31] = const { rt::chars(b"/tmp/redline_amplify_XXXXXX.js") };
        let fd = mkstemps(tmpl.p().raw() as *mut i8, 3);
        if fd < 0 {
            redline_error!(*LOG.p(), c"mkstemps failed: %s".p(), Ptr::new(strerror(*__errno_location())));
            return EXIT_FAILURE;
        }
        close(fd);
        request.script_path.assign_str_2(tmpl.p().cast());
        remove_script_on_exit = true;
    }
    let _script_guard =
        rt::scoped(ScriptFileGuard { path: string::new_copy(request.script_path.p()), active: remove_script_on_exit });
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        if prelude.empty() {
            *t_2.p().m() = string::new_copy(program.p());
        } else {
            add_string_copy(t.p(), prelude.p(), c"\n".p());
            add_string_string_copy(t_2.p(), t.live(), program.p());
        }
        !write_string_to_file(request.script_path.p(), t_2.live().to_basic_string_view(), error.p())
    } {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    // One plain run without extra flags: its time sets --stress-runs, and
    // without --crash its crash is the one to amplify.
    rt::scoped!(vector<string, allocator<string>>, args = vector::new_copy_vector(target.args.p()));
    args.push_back_copy_3(request.script_path.p());
    rt::local!(first, ProcessResult);
    {
        rt::object!(VectorStringPairString, t = target.plain_environment());
        run_process(first, target.executable.p(), args.p(), t, 60 * 1000 * 1000, 256 * 1024);
    }
    let _first = rt::guard(first);
    if !first.started {
        redline_error!(*LOG.p(), c"Cannot start d8: %s".p(), first.error.c_str());
        return EXIT_FAILURE;
    }
    request.m().exec_time_us = first.wall_us;
    if flags.has(string_view::of(c"crash")) {
        rt::scoped!(string, report = string::new());
        if {
            let a = string_view::of(c"crash");
            rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            !read_file_to_string(t_2, report.p(), error.p())
        } {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
        {
            rt::object!(string, t = report_stderr(report.p()));
            request.stderr_text.assign_move(t);
        }
        {
            rt::scoped!(string, t = string::with_value(c"signal".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = report_field(report.p(), t.p()));
            let a = strtol(t_2.c_str().raw(), ptr::null_mut(), 10) as i32;
            rt::scoped!(string, t_3 = string::with_value(c"exit_code".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = report_field(report.p(), t_3.p()));
            rt::object!(
                t_5 = CrashSignature::from_output(
                    a,
                    strtol(t_4.c_str().raw(), ptr::null_mut(), 10) as i32,
                    request.stderr_text.p()
                )
            );
            request.signature.assign_move(t_5);
        }
        rt::object!(
            string,
            recorded = report_field(
                report.p(),
                Ptr::to(&mut rt::scoped(string::with_value(c"signature".p(), rt::zeroed!(allocator<i8>))).0)
            )
        );
        if !recorded.empty() && {
            rt::object!(string, t = recorded.substr(0, 40));
            request.signature.text.rfind(t, 0) != 0
        } {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"signature from the report's stderr (%s) differs from its header (%s)".p(),
                rt::va!(request.signature.text.c_str(), recorded.c_str()),
            );
        }
    } else {
        if first.signal == 0 && first.exit_code == 0 {
            log(
                LogLevel::Error,
                *LOG.p(),
                c"The program does not crash in one plain run: pass --crash=REPORT.txt".p(),
                rt::va!(),
            );
            return EXIT_FAILURE;
        }
        {
            rt::object!(t = CrashSignature::from_output(first.signal, first.exit_code, first.stderr_text.p()));
            request.signature.assign_move(t);
        }
        request.stderr_text.assign_str_str_2(first.stderr_text.p());
    }
    rt::printf(
        c"signature: %s\nfirst plain run: %.0f ms\n".p(),
        rt::va!(request.signature.text.c_str(), first.wall_us as f64 / 1000.0),
    );
    let mut rng = Random::new(flags.get_int(string_view::of(c"seed"), wall_clock_now_ms() as isize) as usize);
    rt::local!(result, AmplifyResult);
    strategy.amplify(result, request, rng.p());
    let _result = rt::guard(result);
    rt::printf(c"amplified: %s\n%s: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\nprogram_wrapped: %s\ntried: %s\n".p(), rt::va!(if result.amplified { c"yes".p() } else { c"no".p() }, (if result.amplified { Ptr::new(rt::literal(b"amplified_args\0")) } else { Ptr::new(rt::literal(b"best_candidate\0")) }).cast::<i8>(), result.args.c_str(), result.hits, result.processes, result.total_processes, result.time_sec, if result.program.empty() { c"no".p() } else { c"yes".p() }, result.note.c_str()));
    // The changed program, which the amplified flags reproduce.
    if !result.program.empty() && flags.has(string_view::of(c"out")) {
        if {
            let a = string_view::of(c"out");
            rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            !write_string_to_file(t_2, result.program.to_basic_string_view(), error.p())
        } {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
        let a = string_view::of(c"out");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        rt::printf(c"wrapped program: %s\n".p(), rt::va!(t_2.c_str()));
    }
    if result.amplified { EXIT_OK } else { EXIT_FAILURE }
}

pub unsafe fn run_amplify_plain(p0: *const Flags) -> i32 { run_amplify(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptFileGuard {
    pub path: string,
    pub active: bool,
}

impl ScriptFileGuard {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.active && !self.path.empty() {
            remove(self.path.c_str().raw());
        }
        self.path.destroy();
    }
}

impl rt::Destroy for ScriptFileGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptFileGuard) { ScriptFileGuard::destroy(&*this) }
}

pub static AMPLIFY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: Ptr::new(c"amplify".as_ptr()), summary: Ptr::new(c"Search d8 flags that reproduce a flaky crash".as_ptr()), usage: Ptr::new(c"usage: redline amplify --d8=PATH [options] FILE.js\n\nRuns the amplify step of crash triage on one program: candidate d8 flags\n(from stack rules, then the plain loop) each run in fresh plain d8\nprocesses with --stress-runs. Prints the flags that reproduce the crash.\nExit code 0 if amplified, 1 otherwise.\n\noptions:\n  --crash=REPORT.txt   the crash to reproduce (a Redline crash report);\n                       default: the crash of one plain run\n  --prelude=FILE       the prelude to put before the program, \"default\"\n                       (Redline's) or \"none\" (default: default)\n  --amplify=JSON       {\"strategy\": \"flags\", \"params\": {...}}\n  --seed=N             random seed (the --random-seed values of d8)\n  --work-file=PATH     where to write the script for d8\n  --out=FILE           write the wrapped program here, if the step wrapped\n                       it in try/catch (the amplified flags reproduce it)\n".as_ptr()), run: Some(run_amplify_plain) });
