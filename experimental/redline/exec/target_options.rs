// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/target_options.cc, experimental/redline/exec/target_options.h

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::exec::reprl::ReprlChild_Options;
use crate::imports::{__errno_location, access, getenv, strerror};
use crate::lib::__functional::function::__Cr_function_703b7;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_pair_string_string, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::istream::op_shr_i8_char_traits_i8_allocator_i8;
use crate::src::copies::lib::sstream::istringstream;

pub unsafe fn SplitWhitespace(ret: *mut vector_string, text: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    rt::local!(stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(stream, text, ios_base::in_);
    let _stream = rt::guard(stream);
    rt::local!(piece, basic_string<i8>);
    <basic_string<i8>>::ctor(piece);
    let _piece = rt::guard(piece);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        op_shr_i8_char_traits_i8_allocator_i8(stream as *mut istream, piece),
        -3,
    )) {
        vector_string::__Cr_push_back_string_ref_ccded(ret, piece);
    }
    core::mem::forget(_result);
}

impl TargetOptions {
    /// The flags Fuzzilli's V8 profile passes to d8 (without the randomized
    /// part), so that coverage numbers are comparable.
    pub unsafe fn DefaultArgs(ret: *mut vector_string) {
        // Keep in sync with v8ProcessArgs() in Fuzzilli's V8CommonProfile.swift.
        {
            rt::temp!(t_1, [basic_string<i8>; 12]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"--expose-gc".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), c"--expose-externalize-string".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(2), c"--omit-quit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(3), c"--allow-natives-syntax".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(4), c"--fuzzing".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(5), c"--harmony".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(6), c"--experimental-fuzzing".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(7), c"--js-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(8), c"--wasm-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(9), c"--wasm-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(10), c"--expose-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(11), c"--wasm-test-streaming".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                ret,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 12 },
            );
        }
    }

    /// Parses the shared target flags. Returns false with a message if the
    /// target is not usable.
    pub unsafe fn FromFlags(flags: *const Flags, out: *mut Self, error: *mut basic_string<i8>) -> bool {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            Flags::GetString(
                t_1.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*out).executable, t_1.live());
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*out).executable) {
            let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
            if !from_env.is_null() {
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*out).executable, from_env);
            }
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*out).executable) {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"No target given: pass --d8=PATH or set $REDLINE_D8".as_ptr());
            return false;
        }
        if access(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*out).executable), 1) != 0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                StringPrintf(
                    t_3.p(),
                    c"--d8=%s is not an executable file: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*out).executable),
                        strerror(*__errno_location())
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            return false;
        }
        if Flags::Has(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8-args".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, vector_string);
                SplitWhitespace(t_4.p(), {
                    Flags::GetString(
                        t_5.p(),
                        flags,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"d8-args".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_6.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_6.live()
                        },
                    );
                    t_5.live()
                });
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*out).args, t_4.live());
            }
        } else {
            {
                rt::temp!(t_7, vector_string);
                Self::DefaultArgs(t_7.p());
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*out).args, t_7.live());
            }
        }
        {
            rt::local!(range_1, vector_string);
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                Flags::GetString(
                    t_8.p(),
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d8-extra-args".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_9.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    },
                );
                SplitWhitespace(range_1, t_8.live());
            }
            let _range_1 = rt::guard(range_1);
            for arg in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*out).args, arg);
            }
        }
        {
            rt::local!(range_2, vector_string);
            Flags::GetList(
                range_2,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8-env".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            let _range_2 = rt::guard(range_2);
            for entry in rt::each(vector_string::begin(range_2).__i_, vector_string::end(range_2).__i_) {
                let eq = <basic_string<i8>>::find(entry, b'=' as i8, 0);
                if eq == usize::MAX {
                    {
                        rt::temp!(t_10, basic_string<i8>);
                        StringPrintf(
                            t_10.p(),
                            c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(entry)),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_10.live());
                    }
                    return false;
                }
                {
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_11.p(), entry, 0, eq);
                    vector_pair_string_string::emplace_back_string_string(&raw mut (*out).extra_env, t_11.live(), {
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                            t_12.p(),
                            entry,
                            eq.wrapping_add(1),
                            usize::MAX,
                        );
                        t_12.live()
                    });
                }
            }
        }
        let timeout_ms = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"timeout-ms".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            1000,
        );
        if timeout_ms <= 0 {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"--timeout-ms must be positive".as_ptr());
            return false;
        }
        (*out).timeout_us = (timeout_ms as usize).wrapping_mul(1000);
        (*out).max_execs_before_respawn = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max-execs-before-respawn".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            1000,
        ) as i32;
        (*out).capture_output = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"capture-output".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            true,
        );
        true
    }

    /// Builds the REPRL options for a child whose coverage bitmap is named
    /// `shm_name`. The environment is deliberately minimal: a small allowlist
    /// inherited from this process, SHM_ID, and extra_env.
    pub unsafe fn ToReprlOptions(ret: *mut ReprlChild_Options, this: *const Self, shm_name: *const basic_string<i8>) {
        ReprlChild_Options::ctor(ret);
        let _options = rt::guard(ret);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).executable, &raw const (*this).executable);
        vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*ret).args, &raw const (*this).args);
        (*ret).capture_stdout = (*this).capture_output;
        (*ret).capture_stderr = (*this).capture_output;
        (*ret).max_execs_before_respawn = (*this).max_execs_before_respawn;
        <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_function_fn_ref_b9da7(
            &raw mut (*ret).random_args,
            &raw const (*this).random_args,
        );
        {
            rt::temp!(t_1, vector_pair_string_string);
            Self::InheritedEnvironment(t_1.p());
            vector_pair_string_string::__Cr_op_assign_vector_pair_string_string_ref_781a2(
                &raw mut (*ret).env,
                t_1.live(),
            );
        }
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_string_ref_i8_array_ref_string_ref_1091_d28a5(
            &raw mut (*ret).env,
            c"SHM_ID".as_ptr() as *const [i8; 7],
            shm_name,
        );
        for kv in rt::each(
            vector_pair_string_string::begin_const(&raw const (*this).extra_env).__i_,
            vector_pair_string_string::end_const(&raw const (*this).extra_env).__i_,
        ) {
            vector_pair_string_string::__Cr_push_back_pair_string_string_ref_7cf50(&raw mut (*ret).env, kv);
        }
        core::mem::forget(_options);
    }

    /// The variables a target inherits from this process (allowlist).
    pub unsafe fn InheritedEnvironment(ret: *mut vector_pair_string_string) {
        *ret = vector_pair_string_string::new();
        let _env = rt::guard(ret);
        for mut name in rt::values_in(TargetOptions_InheritedEnvironment_kInheritedVariables.p()) {
            let mut value = getenv(name) as *const i8;
            if !value.is_null() {
                vector_pair_string_string::emplace_back_i8_ptr_ref_i8_ptr_ref(ret, &raw mut name, &raw mut value);
            }
        }
        core::mem::forget(_env);
    }
}

pub static TargetOptions_InheritedEnvironment_kInheritedVariables: rt::Const<[*const i8; 10]> = rt::Const::new([
    c"PATH".as_ptr(),
    c"HOME".as_ptr(),
    c"TMPDIR".as_ptr(),
    c"LANG".as_ptr(),
    c"ASAN_OPTIONS".as_ptr(),
    c"MSAN_OPTIONS".as_ptr(),
    c"UBSAN_OPTIONS".as_ptr(),
    c"TSAN_OPTIONS".as_ptr(),
    c"LSAN_OPTIONS".as_ptr(),
    c"LD_LIBRARY_PATH".as_ptr(),
]);

impl TargetOptions {
    /// The environment of a plain (non-REPRL) d8 run: the same allowlist as
    /// ToReprlOptions plus extra_env, without SHM_ID.
    pub unsafe fn PlainEnvironment(ret: *mut vector_pair_string_string, this: *const Self) {
        Self::InheritedEnvironment(ret);
        let _env = rt::guard(ret);
        for kv in rt::each(
            vector_pair_string_string::begin_const(&raw const (*this).extra_env).__i_,
            vector_pair_string_string::end_const(&raw const (*this).extra_env).__i_,
        ) {
            vector_pair_string_string::__Cr_push_back_pair_string_string_ref_7cf50(ret, kv);
        }
        core::mem::forget(_env);
    }

    pub unsafe fn CommandLine(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).executable);
        let _result = rt::guard(ret);
        for arg in rt::each(
            vector_string::begin_const(&raw const (*this).args).__i_,
            vector_string::end_const(&raw const (*this).args).__i_,
        ) {
            <basic_string<i8>>::op_add_assign(ret, b' ' as i8);
            <basic_string<i8>>::op_add_assign_string_ref(ret, arg);
        }
        core::mem::forget(_result);
    }
}

/// Everything needed to start and talk to the target: the d8 binary, its
/// flags and environment, and the execution timeout. All commands that run
/// scripts share these flags:
///
///   --d8=PATH                 the instrumented d8 (or $REDLINE_D8)
///   --d8-args="--a --b"       replaces the default d8 flags
///   --d8-extra-args="--c"     appended to the (default or given) d8 flags
///   --d8-env=K=V,K2=V2        extra environment variables for d8
///   --timeout-ms=N            per-execution timeout (default 1000)
///   --max-execs-before-respawn=N  respawn d8 after N executions (1000)
///   --capture-output          capture d8 stdout/stderr (default true)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TargetOptions {
    pub executable: basic_string<i8>,
    pub args: vector_string,
    pub extra_env: vector_pair_string_string,
    pub timeout_us: usize,
    pub max_execs_before_respawn: i32,
    pub capture_output: bool,
    /// Edges to watch with hit count buckets, and whether to watch the
    /// optimized code region (coverage counters only, see exec/coverage.h).
    pub watch_edges: vector_BigO,
    pub watch_optimized: bool,
    /// If set, each new target process gets these flags before `args`
    /// (ReprlChild::Options::random_args). A fuzzing session sets it when the
    /// configuration has randomize_d8_flags.
    pub random_args: __Cr_function_703b7<*mut vector_string>,
}

impl rt::Destroy for TargetOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetOptions) { TargetOptions::dtor(this) }
}

impl TargetOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).executable);
        (*this).args = vector_string::new();
        (*this).extra_env = vector_pair_string_string::new();
        (*this).timeout_us = 1000 * 1000;
        (*this).max_execs_before_respawn = 1000;
        (*this).capture_output = true;
        (*this).watch_edges = vector_BigO::new();
        (*this).watch_optimized = true;
        (*this).random_args = <__Cr_function_703b7<*mut vector_string>>::__Cr_new_268cf();
    }

    #[inline]
    pub unsafe fn redline_ctor_TargetOptions_ref_5ac21(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).executable, &raw const (*p1).executable);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).args, &raw const (*p1).args);
        vector_pair_string_string::ctor_vector_pair_string_string_ref(
            &raw mut (*this).extra_env,
            &raw const (*p1).extra_env,
        );
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).watch_edges, &raw const (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).random_args =
            <__Cr_function_703b7<*mut vector_string>>::__Cr_new_function_fn_ref_591e5(&raw const (*p1).random_args);
    }

    #[inline]
    pub unsafe fn redline_ctor_TargetOptions_ref_c0f63(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).executable, &raw mut (*p1).executable);
        (*this).args = vector_string::__Cr_new_T_8c437(&raw mut (*p1).args);
        (*this).extra_env = vector_pair_string_string::__Cr_new_T_8c437(&raw mut (*p1).extra_env);
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        (*this).watch_edges = vector_BigO::__Cr_new_T_8c437(&raw mut (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).random_args =
            <__Cr_function_703b7<*mut vector_string>>::__Cr_new_function_fn_ref_2f61b(&raw mut (*p1).random_args);
    }

    #[inline]
    pub unsafe fn redline_op_assign_TargetOptions_ref_18ced(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).executable, &raw const (*p1).executable);
        vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*this).args, &raw const (*p1).args);
        vector_pair_string_string::__Cr_op_assign_vector_pair_string_string_ref_bbaa3(
            &raw mut (*this).extra_env,
            &raw const (*p1).extra_env,
        );
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        vector_BigO::__Cr_op_assign_T_d372b(&raw mut (*this).watch_edges, &raw const (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_function_fn_ref_b9da7(
            &raw mut (*this).random_args,
            &raw const (*p1).random_args,
        );
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_TargetOptions_ref_ead44(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).executable, &raw mut (*p1).executable);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).args, &raw mut (*p1).args);
        vector_pair_string_string::__Cr_op_assign_vector_pair_string_string_ref_781a2(
            &raw mut (*this).extra_env,
            &raw mut (*p1).extra_env,
        );
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*this).watch_edges, &raw mut (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_function_fn_ref_83cfe(
            &raw mut (*this).random_args,
            &raw mut (*p1).random_args,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <__Cr_function_703b7<*mut vector_string>>::__Cr_dtor_a99a7(&raw mut (*this).random_args);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).watch_edges);
        vector_pair_string_string::__Cr_dtor_5f2f3(&raw mut (*this).extra_env);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).args);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).executable);
    }
}
