// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/target_options.cc, experimental/redline/exec/target_options.h

use crate::copies::lib::istream::basic_istream;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::exec::reprl::ReprlChildOptions;
use crate::imports::{__errno_location, access, getenv, strerror};
use crate::lib::functional::function;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorStringPairAllocatorString, VectorU32Allocator};
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::sstream::basic_istringstream;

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
    pub args: VectorStringAllocator,
    pub extra_env: VectorStringPairAllocatorString,
    pub timeout_us: usize,
    pub max_execs_before_respawn: i32,
    pub capture_output: bool,
    /// Edges to watch with hit count buckets, and whether to watch the
    /// optimized code region (coverage counters only, see exec/coverage.h).
    pub watch_edges: VectorU32Allocator,
    pub watch_optimized: bool,
    /// If set, each new target process gets these flags before `args`
    /// (ReprlChild::Options::random_args). A fuzzing session sets it when the
    /// configuration has randomize_d8_flags.
    pub random_args: function<*mut VectorStringAllocator>,
}

impl TargetOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).executable);
        (*this).args = VectorStringAllocator::new();
        (*this).extra_env = VectorStringPairAllocatorString::new();
        (*this).timeout_us = 1000 * 1000;
        (*this).max_execs_before_respawn = 1000;
        (*this).capture_output = true;
        (*this).watch_edges = VectorU32Allocator::new();
        (*this).watch_optimized = true;
        (*this).random_args = <function<*mut VectorStringAllocator>>::new();
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).executable, &raw const (*p1).executable);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).args, &raw const (*p1).args);
        VectorStringPairAllocatorString::construct_copy_vector_3(
            &raw mut (*this).extra_env,
            &raw const (*p1).extra_env,
        );
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        VectorU32Allocator::construct_copy(&raw mut (*this).watch_edges, &raw const (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).random_args = <function<*mut VectorStringAllocator>>::new_copy(&raw const (*p1).random_args);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).executable, &raw mut (*p1).executable);
        (*this).args = VectorStringAllocator::new_move(&raw mut (*p1).args);
        (*this).extra_env = VectorStringPairAllocatorString::new_move(&raw mut (*p1).extra_env);
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        (*this).watch_edges = VectorU32Allocator::new_move(&raw mut (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).random_args = <function<*mut VectorStringAllocator>>::new_move(&raw mut (*p1).random_args);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).executable, &raw const (*p1).executable);
        VectorStringAllocator::assign_x_string_basic_string(&raw mut (*this).args, &raw const (*p1).args);
        VectorStringPairAllocatorString::assign_x_string_pair_vector(
            &raw mut (*this).extra_env,
            &raw const (*p1).extra_env,
        );
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        VectorU32Allocator::assign_x(&raw mut (*this).watch_edges, &raw const (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        <function<*mut VectorStringAllocator>>::assign(&raw mut (*this).random_args, &raw const (*p1).random_args);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).executable, &raw mut (*p1).executable);
        VectorStringAllocator::assign_move_move(&raw mut (*this).args, &raw mut (*p1).args);
        VectorStringPairAllocatorString::assign_move_string(&raw mut (*this).extra_env, &raw mut (*p1).extra_env);
        (*this).timeout_us = (*p1).timeout_us;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).capture_output = (*p1).capture_output;
        VectorU32Allocator::assign_move(&raw mut (*this).watch_edges, &raw mut (*p1).watch_edges);
        (*this).watch_optimized = (*p1).watch_optimized;
        <function<*mut VectorStringAllocator>>::assign_move_fn(
            &raw mut (*this).random_args,
            &raw mut (*p1).random_args,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function<*mut VectorStringAllocator>>::destroy(&raw mut (*this).random_args);
        VectorU32Allocator::destroy(&raw mut (*this).watch_edges);
        VectorStringPairAllocatorString::destroy_5(&raw mut (*this).extra_env);
        VectorStringAllocator::destroy_2(&raw mut (*this).args);
        <basic_string<i8>>::destroy(&raw mut (*this).executable);
    }
}

impl rt::Destroy for TargetOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetOptions) { TargetOptions::destroy(this) }
}

pub unsafe fn split_whitespace(ret: *mut VectorStringAllocator, text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    rt::object!(stream = basic_istringstream::construct(text, ios_base::IN));
    rt::object!(basic_string<i8>, piece = <basic_string<i8>>::construct());
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        shr(stream as *mut basic_istream, piece),
        -3,
    )) {
        VectorStringAllocator::push_back_string_basic_string_2(ret, piece);
    }
    core::mem::forget(_result);
}

impl TargetOptions {
    /// The flags Fuzzilli's V8 profile passes to d8 (without the randomized
    /// part), so that coverage numbers are comparable.
    pub unsafe fn default_args(ret: *mut VectorStringAllocator) {
        // Keep in sync with v8ProcessArgs() in Fuzzilli's V8CommonProfile.swift.
        {
            rt::temp!(t, [basic_string<i8>; 12]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"--expose-gc".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(1),
                c"--expose-externalize-string".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(a.add(2), c"--omit-quit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(3),
                c"--allow-natives-syntax".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(a.add(4), c"--fuzzing".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(5), c"--harmony".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(6),
                c"--experimental-fuzzing".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(a.add(7), c"--js-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(8), c"--wasm-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(9), c"--wasm-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(10), c"--expose-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(11),
                c"--wasm-test-streaming".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                ret,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 12 },
            );
        }
    }

    /// Parses the shared target flags. Returns false with a message if the
    /// target is not usable.
    pub unsafe fn from_flags(flags: *const Flags, out: *mut Self, error: *mut basic_string<i8>) -> bool {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*out).executable, t_2.live());
        }
        if <basic_string<i8>>::empty(&raw const (*out).executable) {
            let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
            if !from_env.is_null() {
                <basic_string<i8>>::assign_str_2(&raw mut (*out).executable, from_env);
            }
        }
        if <basic_string<i8>>::empty(&raw const (*out).executable) {
            <basic_string<i8>>::assign_str_2(error, c"No target given: pass --d8=PATH or set $REDLINE_D8".as_ptr());
            return false;
        }
        if access(<basic_string<i8>>::c_str(&raw const (*out).executable), 1) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"--d8=%s is not an executable file: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(&raw const (*out).executable), strerror(*__errno_location())),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        if Flags::has(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"d8-args".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, VectorStringAllocator);
                split_whitespace(t_3.p(), {
                    Flags::get_string(
                        t_2.p(),
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"d8-args".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    );
                    t_2.live()
                });
                VectorStringAllocator::assign_move_move(&raw mut (*out).args, t_3.live());
            }
        } else {
            {
                rt::temp!(t, VectorStringAllocator);
                Self::default_args(t.p());
                VectorStringAllocator::assign_move_move(&raw mut (*out).args, t.live());
            }
        }
        {
            rt::local!(range, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Flags::get_string(
                    t_2.p(),
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8-extra-args".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
                split_whitespace(range, t_2.live());
            }
            let _range = rt::guard(range);
            for arg in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*out).args, arg);
            }
        }
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8-env".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData
                    },
                    b',' as i8
                )
            );
            for entry in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                let eq = <basic_string<i8>>::find_2(entry, b'=' as i8, 0);
                if eq == usize::MAX {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str(entry)),
                        );
                        <basic_string<i8>>::assign_move(error, t.live());
                    }
                    return false;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::substr(t.p(), entry, 0, eq);
                    VectorStringPairAllocatorString::emplace_back::<
                        *mut basic_string<i8>,
                        *mut basic_string<i8>,
                        basic_string<i8>,
                        basic_string<i8>,
                    >(&raw mut (*out).extra_env, t.live(), {
                        <basic_string<i8>>::substr(t_2.p(), entry, eq + 1, usize::MAX);
                        t_2.live()
                    });
                }
            }
        }
        let timeout_ms = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"timeout-ms".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            1000,
        );
        if timeout_ms <= 0 {
            <basic_string<i8>>::assign_str_2(error, c"--timeout-ms must be positive".as_ptr());
            return false;
        }
        (*out).timeout_us = (timeout_ms as usize).wrapping_mul(1000);
        (*out).max_execs_before_respawn = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max-execs-before-respawn".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            1000,
        ) as i32;
        (*out).capture_output = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"capture-output".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            true,
        );
        true
    }

    /// Builds the REPRL options for a child whose coverage bitmap is named
    /// `shm_name`. The environment is deliberately minimal: a small allowlist
    /// inherited from this process, SHM_ID, and extra_env.
    pub unsafe fn to_reprl_options(ret: *mut ReprlChildOptions, this: *const Self, shm_name: *const basic_string<i8>) {
        ReprlChildOptions::construct(ret);
        let _options = rt::guard(ret);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).executable, &raw const (*this).executable);
        VectorStringAllocator::assign_x_string_basic_string(&raw mut (*ret).args, &raw const (*this).args);
        (*ret).capture_stdout = (*this).capture_output;
        (*ret).capture_stderr = (*this).capture_output;
        (*ret).max_execs_before_respawn = (*this).max_execs_before_respawn;
        <function<*mut VectorStringAllocator>>::assign(&raw mut (*ret).random_args, &raw const (*this).random_args);
        {
            rt::temp!(t, VectorStringPairAllocatorString);
            Self::inherited_environment(t.p());
            VectorStringPairAllocatorString::assign_move_string(&raw mut (*ret).env, t.live());
        }
        VectorStringPairAllocatorString::emplace_back::<
            *const [i8; 7],
            *const basic_string<i8>,
            *const [i8; 7],
            *const basic_string<i8>,
        >(&raw mut (*ret).env, rt::literal(b"SHM_ID\0"), shm_name);
        for kv in rt::each(
            VectorStringPairAllocatorString::begin_const(&raw const (*this).extra_env).__i,
            VectorStringPairAllocatorString::end_const(&raw const (*this).extra_env).__i,
        ) {
            VectorStringPairAllocatorString::push_back_string_pair(&raw mut (*ret).env, kv);
        }
        core::mem::forget(_options);
    }

    /// The variables a target inherits from this process (allowlist).
    pub unsafe fn inherited_environment(ret: *mut VectorStringPairAllocatorString) {
        *ret = VectorStringPairAllocatorString::new();
        let _env = rt::guard(ret);
        for mut name in rt::values_in(INHERITED_VARIABLES.p()) {
            let mut value = getenv(name) as *const i8;
            if !value.is_null() {
                VectorStringPairAllocatorString::emplace_back_24::<
                    *const i8,
                    *mut *const i8,
                    *mut *const i8,
                    *mut *const i8,
                >(ret, &raw mut name, &raw mut value);
            }
        }
        core::mem::forget(_env);
    }
}

pub static INHERITED_VARIABLES: rt::Const<[*const i8; 10]> = rt::Const::new([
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
    /// to_reprl_options plus extra_env, without SHM_ID.
    pub unsafe fn plain_environment(ret: *mut VectorStringPairAllocatorString, this: *const Self) {
        Self::inherited_environment(ret);
        let _env = rt::guard(ret);
        for kv in rt::each(
            VectorStringPairAllocatorString::begin_const(&raw const (*this).extra_env).__i,
            VectorStringPairAllocatorString::end_const(&raw const (*this).extra_env).__i,
        ) {
            VectorStringPairAllocatorString::push_back_string_pair(ret, kv);
        }
        core::mem::forget(_env);
    }

    pub unsafe fn command_line(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).executable);
        let _result = rt::guard(ret);
        for arg in rt::each(
            VectorStringAllocator::begin_const(&raw const (*this).args).__i,
            VectorStringAllocator::end_const(&raw const (*this).args).__i,
        ) {
            <basic_string<i8>>::add_assign_i8(ret, b' ' as i8);
            <basic_string<i8>>::add_assign(ret, arg);
        }
        core::mem::forget(_result);
    }
}
