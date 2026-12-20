// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/amplify_command.cc

use crate::experimental::redline::base::file_util::{ReadFileToString, WriteStringToFile};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::base::time_util::WallClockNowMs;
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::engine::amplifier::{
    AmplifyRequest, AmplifyResult, AmplifyStrategy, AmplifyStrategy_vtable, CreateAmplifyStrategy,
};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::exec::process_run::{ProcessResult, RunProcess};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{__errno_location, close, mkstemps, remove, strerror, strtol};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_AmplifyStrategy};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;

// "redline amplify": runs the amplify step (DESIGN.md 5.8) on one program and
// prints the d8 flags that reproduce its crash, if any. The same code runs in
// the fuzzer's crash triage.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"amplify".as_ptr());

/// The value of a "key: value" line of a crash report header, or "".
pub unsafe fn ReportField(ret: *mut basic_string<i8>, report: *const basic_string<i8>, key: *const basic_string<i8>) {
    let mut prefix = rt::room!(basic_string<i8>);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(&raw mut prefix, key, c": ".as_ptr());
    let _prefix = rt::guard(&raw mut prefix);
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::__Cr_size_const_a6eef(report) {
        let mut end = <basic_string<i8>>::find(report, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(report);
        }
        if <basic_string<i8>>::compare_usize_usize_i8_ptr_const(report, pos, 4, c"--- ".as_ptr()) == 0 {
            break;
        }
        if <basic_string<i8>>::compare_usize_usize_string_ref_const(
            report,
            pos,
            <basic_string<i8>>::__Cr_size_const_a6eef(&raw const prefix),
            &raw const prefix,
        ) == 0
        {
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                ret,
                report,
                pos.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const prefix)),
                end.wrapping_sub(pos).wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const prefix)),
            );
            return;
        }
        pos = end.wrapping_add(1);
    }
    <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

/// The text between "--- stderr ---" and "--- stdout ---" of a crash report.
pub unsafe fn ReportStderr(ret: *mut basic_string<i8>, report: *const basic_string<i8>) {
    rt::local!(open, basic_string<i8>);
    <basic_string<i8>>::ctor_0(open, c"--- stderr ---\n".as_ptr(), rt::zeroed!(allocator<i8>));
    let _open = rt::guard(open);
    let mut from = <basic_string<i8>>::find_string_ref(report, open, 0);
    if from == usize::MAX {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    from = from.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(open));
    let to = <basic_string<i8>>::find_i8_ptr_usize_const(report, c"\n--- stdout ---".as_ptr(), from);
    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
        ret,
        report,
        from,
        if to == usize::MAX { usize::MAX } else { to.wrapping_sub(from) },
    );
}

pub unsafe fn RunAmplify(flags: *const Flags) -> i32 {
    rt::local!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !TargetOptions::FromFlags(flags, target, error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitUsage;
    }
    if vector_string::size(Flags::positional(flags)) != 1 {
        Log(log_level::kError, *kLog.p(), c"Give exactly one JavaScript file".as_ptr(), rt::va!());
        return kExitUsage;
    }
    rt::local!(program, basic_string<i8>);
    <basic_string<i8>>::ctor(program);
    let _program = rt::guard(program);
    if !ReadFileToString(vector_string::op_index_const(Flags::positional(flags), 0), program, error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    // The prelude: "default" (Redline's), "none", or a file.
    rt::local!(prelude, basic_string<i8>);
    <basic_string<i8>>::ctor(prelude);
    let _prelude = rt::guard(prelude);
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            prelude_flag,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_1.p(), c"default".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            },
        );
    }
    let _prelude_flag = rt::guard(prelude_flag);
    if op_eq_i8_char_traits_i8_allocator_i8(prelude_flag, c"default".as_ptr()) {
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_2.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(prelude, t_2.live());
        }
    } else if !op_eq_i8_char_traits_i8_allocator_i8(prelude_flag, c"none".as_ptr())
        && !ReadFileToString(prelude_flag, prelude, error)
    {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    // The strategy: {"strategy": NAME, "params": {...}}, default flags.
    rt::local!(amplify, JsonValue);
    JsonValue::ctor(amplify);
    let _amplify = rt::guard(amplify);
    if {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        Flags::Has(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"amplify".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) && !JsonValue::Parse(
            <basic_string<i8>>::to_string_view({
                Flags::GetString(
                    t_3.p(),
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"amplify".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                );
                t_3.live()
            }),
            amplify,
            error,
        )
    } {
        Log(
            log_level::kError,
            *kLog.p(),
            c"--amplify: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitUsage;
    }
    let mut strategy: unique_ptr_AmplifyStrategy = {
        rt::temp!(t_5, basic_string<i8>);
        JsonValue::GetString(
            t_5.p(),
            amplify,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"strategy".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flags".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        );
        CreateAmplifyStrategy(
            <basic_string<i8>>::to_string_view(t_5.live()),
            JsonValue::Get(
                amplify,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"params".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ),
            error,
        )
    };
    let _strategy = rt::guard(&raw mut strategy);
    if op_eq::<AmplifyStrategy, __Cr_default_delete_b7b17<AmplifyStrategy>>(
        strategy,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitUsage;
    }
    rt::local!(request, AmplifyRequest);
    AmplifyRequest::ctor(request);
    let _request = rt::guard(request);
    TargetOptions::redline_op_assign_TargetOptions_ref_18ced(&raw mut (*request).target, target);
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*request).program, program);
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*request).prelude, prelude);
    let mut remove_script_on_exit = false;
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"work-file".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            Flags::GetString(
                t_6.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"work-file".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_7.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*request).script_path, t_6.live());
        }
    } else {
        let mut tmpl: [i8; 31] = const { rt::chars(b"/tmp/redline_amplify_XXXXXX.js") };
        let fd = mkstemps(&raw mut tmpl as *mut i8, 3);
        if fd < 0 {
            Log(log_level::kError, *kLog.p(), c"mkstemps failed: %s".as_ptr(), rt::va!(strerror(*__errno_location())));
            return kExitFailure;
        }
        close(fd);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*request).script_path, &raw mut tmpl as *const i8);
        remove_script_on_exit = true;
    }
    let mut script_guard = rt::room!(RunAmplify_ScriptFileGuard);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut script_guard.path, &raw const (*request).script_path);
    script_guard.active = remove_script_on_exit;
    let _script_guard = rt::guard(&raw mut script_guard);
    if {
        rt::temp!(t_9, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        if <basic_string<i8>>::__Cr_empty_const_672c8(prelude) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_8.p(), program);
        } else {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_8.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_9.p(), prelude, c"\n".as_ptr());
                    t_9.live()
                },
                program,
            );
        }
        !WriteStringToFile(&raw const (*request).script_path, <basic_string<i8>>::to_string_view(t_8.live()), error)
    } {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitFailure;
    }
    // One plain run without extra flags: its time sets --stress-runs, and
    // without --crash its crash is the one to amplify.
    rt::local!(args, vector_string);
    vector_string::__Cr_ctor_vector_string_ref_80f08(args, &raw const (*target).args);
    let _args = rt::guard(args);
    vector_string::__Cr_push_back_string_ref_ccded(args, &raw const (*request).script_path);
    rt::local!(first, ProcessResult);
    {
        rt::temp!(t_10, vector_pair_string_string);
        TargetOptions::PlainEnvironment(t_10.p(), target);
        RunProcess(first, &raw const (*target).executable, args, t_10.live(), 60 * 1000 * 1000, 256 * 1024);
    }
    let _first = rt::guard(first);
    if !(*first).started {
        Log(
            log_level::kError,
            *kLog.p(),
            c"Cannot start d8: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*first).error)),
        );
        return kExitFailure;
    }
    (*request).exec_time_us = (*first).wall_us;
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        rt::local!(report, basic_string<i8>);
        <basic_string<i8>>::ctor(report);
        let _report = rt::guard(report);
        if {
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            Flags::GetString(
                t_11.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"crash".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_12.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_12.live()
                },
            );
            !ReadFileToString(t_11.live(), report, error)
        } {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            ReportStderr(t_13.p(), report);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*request).stderr_text, t_13.live());
        }
        {
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_14, CrashSignature);
            CrashSignature::FromOutput(
                t_14.p(),
                strtol(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        ReportField(t_15.p(), report, {
                            <basic_string<i8>>::ctor_0(t_16.p(), c"signal".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_16.live()
                        });
                        t_15.live()
                    }),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32,
                strtol(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        ReportField(t_17.p(), report, {
                            <basic_string<i8>>::ctor_0(t_18.p(), c"exit_code".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_18.live()
                        });
                        t_17.live()
                    }),
                    std::ptr::null_mut::<*mut i8>(),
                    10,
                ) as i32,
                &raw const (*request).stderr_text,
            );
            CrashSignature::redline_op_assign_CrashSignature_ref_144c6(&raw mut (*request).signature, t_14.live());
        }
        rt::local!(recorded, basic_string<i8>);
        {
            rt::temp!(t_19, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_19.p(), c"signature".as_ptr(), rt::zeroed!(allocator<i8>));
            ReportField(recorded, report, t_19.live());
        }
        let _recorded = rt::guard(recorded);
        if {
            rt::temp!(t_20, basic_string<i8>);
            !<basic_string<i8>>::__Cr_empty_const_672c8(recorded)
                && <basic_string<i8>>::rfind_string_ref(
                    &raw const (*request).signature.text,
                    {
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_20.p(), recorded, 0, 40);
                        t_20.live()
                    },
                    0,
                ) != 0
        } {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"signature from the report's stderr (%s) differs from its header (%s)".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*request).signature.text),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(recorded)
                ),
            );
        }
    } else {
        if (*first).signal == 0 && (*first).exit_code == 0 {
            Log(
                log_level::kError,
                *kLog.p(),
                c"The program does not crash in one plain run: pass --crash=REPORT.txt".as_ptr(),
                rt::va!(),
            );
            return kExitFailure;
        }
        {
            rt::temp!(t_21, CrashSignature);
            CrashSignature::FromOutput(t_21.p(), (*first).signal, (*first).exit_code, &raw const (*first).stderr_text);
            CrashSignature::redline_op_assign_CrashSignature_ref_144c6(&raw mut (*request).signature, t_21.live());
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*request).stderr_text,
            &raw const (*first).stderr_text,
        );
    }
    rt::printf(
        c"signature: %s\nfirst plain run: %.0f ms\n".as_ptr(),
        rt::va!(
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*request).signature.text),
            (*first).wall_us as f64 / 1000.0
        ),
    );
    let mut rng = Random::new(Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seed".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        WallClockNowMs() as isize,
    ) as usize);
    rt::local!(result, AmplifyResult);
    let this_22 = strategy.op_arrow();
    ((**(this_22 as *const *const AmplifyStrategy_vtable)).Amplify)(result, this_22, request, &raw mut rng);
    let _result = rt::guard(result);
    rt::printf(c"amplified: %s\n%s: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\nprogram_wrapped: %s\ntried: %s\n".as_ptr(), rt::va!(if (*result).amplified { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*result).amplified { c"amplified_args".as_ptr() as *const [i8; 15] } else { c"best_candidate".as_ptr() as *const [i8; 15] } as *const i8, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).args), (*result).hits, (*result).processes, (*result).total_processes, (*result).time_sec, if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*result).program) { c"no".as_ptr() } else { c"yes".as_ptr() }, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).note)));
    // The changed program, which the amplified flags reproduce.
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*result).program)
        && Flags::Has(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )
    {
        if {
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            Flags::GetString(
                t_23.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"out".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_24.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_24.live()
                },
            );
            !WriteStringToFile(t_23.live(), <basic_string<i8>>::to_string_view(&raw const (*result).program), error)
        } {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
        {
            rt::temp!(t_26, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            rt::printf(
                c"wrapped program: %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Flags::GetString(
                        t_25.p(),
                        flags,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"out".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_26.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_26.live()
                        },
                    );
                    t_25.live()
                })),
            );
        }
    }
    if (*result).amplified { kExitOk } else { kExitFailure }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunAmplify_ScriptFileGuard {
    pub path: basic_string<i8>,
    pub active: bool,
}

impl rt::Destroy for RunAmplify_ScriptFileGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunAmplify_ScriptFileGuard) { RunAmplify_ScriptFileGuard::dtor(this) }
}

impl RunAmplify_ScriptFileGuard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).active && !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).path) {
            remove(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).path));
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).path);
    }
}

pub static kAmplifyCommand: rt::Const<Command> = rt::Const::new(Command { name: c"amplify".as_ptr(), summary: c"Search d8 flags that reproduce a flaky crash".as_ptr(), usage: c"usage: redline amplify --d8=PATH [options] FILE.js\n\nRuns the amplify step of crash triage on one program: candidate d8 flags\n(from stack rules, then the plain loop) each run in fresh plain d8\nprocesses with --stress-runs. Prints the flags that reproduce the crash.\nExit code 0 if amplified, 1 otherwise.\n\noptions:\n  --crash=REPORT.txt   the crash to reproduce (a Redline crash report);\n                       default: the crash of one plain run\n  --prelude=FILE       the prelude to put before the program, \"default\"\n                       (Redline's) or \"none\" (default: default)\n  --amplify=JSON       {\"strategy\": \"flags\", \"params\": {...}}\n  --seed=N             random seed (the --random-seed values of d8)\n  --work-file=PATH     where to write the script for d8\n  --out=FILE           write the wrapped program here, if the step wrapped\n                       it in try/catch (the amplified flags reproduce it)\n".as_ptr(), run: Some(RunAmplify) });
