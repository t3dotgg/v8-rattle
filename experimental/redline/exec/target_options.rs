// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/target_options.cc, experimental/redline/exec/target_options.h

use crate::copies::lib::istream::istream;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::exec::reprl::ReprlChildOptions;
use crate::imports::{__errno_location, access, getenv, strerror};
use crate::lib::functional::function;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorStringPairString, vector};
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::sstream::istringstream;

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
    pub executable: string,
    pub args: vector<string, allocator<string>>,
    pub extra_env: VectorStringPairString,
    pub timeout_us: usize,
    pub max_execs_before_respawn: i32,
    pub capture_output: bool,
    /// Edges to watch with hit count buckets, and whether to watch the
    /// optimized code region (coverage counters only, see exec/coverage.h).
    pub watch_edges: vector<u32, allocator<u32>>,
    pub watch_optimized: bool,
    /// If set, each new target process gets these flags before `args`
    /// (ReprlChild::Options::random_args). A fuzzing session sets it when the
    /// configuration has randomize_d8_flags.
    pub random_args: function<*mut vector<string, allocator<string>>>,
}

impl TargetOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).executable = string::new();
        (*this).args = vector::<string, allocator<string>>::new();
        (*this).extra_env = VectorStringPairString::new();
        (*this).timeout_us = 1000 * 1000;
        (*this).max_execs_before_respawn = 1000;
        (*this).capture_output = true;
        (*this).watch_edges = vector::<u32, allocator<u32>>::new();
        (*this).watch_optimized = true;
        (*this).random_args = <function<*mut vector<string, allocator<string>>>>::new();
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).executable = string::new_copy(&raw const (*other).executable);
        (*this).args = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).args);
        (*this).extra_env = VectorStringPairString::new_copy_string(&raw const (*other).extra_env);
        (*this).timeout_us = (*other).timeout_us;
        (*this).max_execs_before_respawn = (*other).max_execs_before_respawn;
        (*this).capture_output = (*other).capture_output;
        (*this).watch_edges = vector::<u32, allocator<u32>>::new_copy(&raw const (*other).watch_edges);
        (*this).watch_optimized = (*other).watch_optimized;
        (*this).random_args =
            <function<*mut vector<string, allocator<string>>>>::new_copy(&raw const (*other).random_args);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).executable = string::new_move(&raw mut (*other).executable);
        (*this).args = vector::<string, allocator<string>>::new_move(&raw mut (*other).args);
        (*this).extra_env = VectorStringPairString::new_move(&raw mut (*other).extra_env);
        (*this).timeout_us = (*other).timeout_us;
        (*this).max_execs_before_respawn = (*other).max_execs_before_respawn;
        (*this).capture_output = (*other).capture_output;
        (*this).watch_edges = vector::<u32, allocator<u32>>::new_move(&raw mut (*other).watch_edges);
        (*this).watch_optimized = (*other).watch_optimized;
        (*this).random_args =
            <function<*mut vector<string, allocator<string>>>>::new_move(&raw mut (*other).random_args);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        string::assign_str_str_2(&raw mut (*this).executable, &raw const (*other).executable);
        vector::<string, allocator<string>>::assign_x_vector_2(&raw mut (*this).args, &raw const (*other).args);
        VectorStringPairString::assign_x_string(&raw mut (*this).extra_env, &raw const (*other).extra_env);
        (*this).timeout_us = (*other).timeout_us;
        (*this).max_execs_before_respawn = (*other).max_execs_before_respawn;
        (*this).capture_output = (*other).capture_output;
        vector::<u32, allocator<u32>>::assign_x(&raw mut (*this).watch_edges, &raw const (*other).watch_edges);
        (*this).watch_optimized = (*other).watch_optimized;
        <function<*mut vector<string, allocator<string>>>>::assign(
            &raw mut (*this).random_args,
            &raw const (*other).random_args,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).executable, &raw mut (*other).executable);
        vector::<string, allocator<string>>::assign_move_move(&raw mut (*this).args, &raw mut (*other).args);
        VectorStringPairString::assign_move_string(&raw mut (*this).extra_env, &raw mut (*other).extra_env);
        (*this).timeout_us = (*other).timeout_us;
        (*this).max_execs_before_respawn = (*other).max_execs_before_respawn;
        (*this).capture_output = (*other).capture_output;
        vector::<u32, allocator<u32>>::assign_move(&raw mut (*this).watch_edges, &raw mut (*other).watch_edges);
        (*this).watch_optimized = (*other).watch_optimized;
        <function<*mut vector<string, allocator<string>>>>::assign_move(
            &raw mut (*this).random_args,
            &raw mut (*other).random_args,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function<*mut vector<string, allocator<string>>>>::destroy(&raw mut (*this).random_args);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).watch_edges);
        VectorStringPairString::destroy_6(&raw mut (*this).extra_env);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).args);
        string::destroy(&raw mut (*this).executable);
    }
}

impl rt::Destroy for TargetOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetOptions) { TargetOptions::destroy(this) }
}

pub unsafe fn split_whitespace(ret: *mut vector<string, allocator<string>>, text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _result = rt::guard(ret);
    rt::object!(stream = istringstream::construct_copy(text, ios_base::IN));
    rt::scoped!(string, piece = string::new());
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(shr(stream as *mut istream, &raw mut piece), -3)) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, &raw const piece);
    }
    core::mem::forget(_result);
}

impl TargetOptions {
    /// The flags Fuzzilli's V8 profile passes to d8 (without the randomized
    /// part), so that coverage numbers are comparable.
    pub unsafe fn default_args(ret: *mut vector<string, allocator<string>>) {
        // Keep in sync with v8ProcessArgs() in Fuzzilli's V8CommonProfile.swift.
        *ret = {
            rt::temp!(t, [string; 12]);
            let a = t.p() as *mut string;
            *a = string::with_s(c"--expose-gc".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(1) = string::with_s(c"--expose-externalize-string".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(2) = string::with_s(c"--omit-quit".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(3) = string::with_s(c"--allow-natives-syntax".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(4) = string::with_s(c"--fuzzing".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(5) = string::with_s(c"--harmony".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(6) = string::with_s(c"--experimental-fuzzing".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(7) = string::with_s(c"--js-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(8) = string::with_s(c"--wasm-staging".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(9) = string::with_s(c"--wasm-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(10) = string::with_s(c"--expose-fast-api".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(11) = string::with_s(c"--wasm-test-streaming".as_ptr(), rt::zeroed!(allocator<i8>));
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(t.live()),
            )
        };
    }

    /// Parses the shared target flags. Returns false with a message if the
    /// target is not usable.
    pub unsafe fn from_flags(flags: *const Flags, out: *mut Self, error: *mut string) -> bool {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"d8"), {
                *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            string::assign_move(&raw mut (*out).executable, t_2.live());
        }
        if string::empty(&raw const (*out).executable) {
            let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
            if !from_env.is_null() {
                string::assign_str_2(&raw mut (*out).executable, from_env);
            }
        }
        if string::empty(&raw const (*out).executable) {
            string::assign_str_2(error, c"No target given: pass --d8=PATH or set $REDLINE_D8".as_ptr());
            return false;
        }
        if access(string::c_str(&raw const (*out).executable), 1) != 0 {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"--d8=%s is not an executable file: %s".as_ptr(),
                    rt::va!(string::c_str(&raw const (*out).executable), strerror(*__errno_location())),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
        if Flags::has(flags, string_view::of(c"d8-args")) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, vector<string, allocator<string>>);
                split_whitespace(t_3.p(), {
                    Flags::get_string(t_2.p(), flags, string_view::of(c"d8-args"), {
                        *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
                vector::<string, allocator<string>>::assign_move_move(&raw mut (*out).args, t_3.live());
            }
        } else {
            {
                rt::temp!(t, vector<string, allocator<string>>);
                Self::default_args(t.p());
                vector::<string, allocator<string>>::assign_move_move(&raw mut (*out).args, t.live());
            }
        }
        {
            rt::local!(range, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                Flags::get_string(t_2.p(), flags, string_view::of(c"d8-extra-args"), {
                    *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                split_whitespace(range, t_2.live());
            }
            let _range = rt::guard(range);
            for arg in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*out).args, arg);
            }
        }
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"d8-env"), b',' as i8));
            for entry in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                let eq = string::find_2(entry, b'=' as i8, 0);
                if eq == usize::MAX {
                    {
                        rt::temp!(t, string);
                        string_printf(
                            t.p(),
                            c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                            rt::va!(string::c_str(entry)),
                        );
                        string::assign_move(error, t.live());
                    }
                    return false;
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    string::substr(t.p(), entry, 0, eq);
                    VectorStringPairString::emplace_back::<*mut string, *mut string, string, string>(
                        &raw mut (*out).extra_env,
                        t.live(),
                        {
                            string::substr(t_2.p(), entry, eq + 1, usize::MAX);
                            t_2.live()
                        },
                    );
                }
            }
        }
        let timeout_ms = Flags::get_int(flags, string_view::of(c"timeout-ms"), 1000);
        if timeout_ms <= 0 {
            string::assign_str_2(error, c"--timeout-ms must be positive".as_ptr());
            return false;
        }
        (*out).timeout_us = (timeout_ms as usize).wrapping_mul(1000);
        (*out).max_execs_before_respawn =
            Flags::get_int(flags, string_view::of(c"max-execs-before-respawn"), 1000) as i32;
        (*out).capture_output = Flags::get_bool(flags, string_view::of(c"capture-output"), true);
        true
    }

    /// Builds the REPRL options for a child whose coverage bitmap is named
    /// `shm_name`. The environment is deliberately minimal: a small allowlist
    /// inherited from this process, SHM_ID, and extra_env.
    pub unsafe fn to_reprl_options(ret: *mut ReprlChildOptions, this: *const Self, shm_name: *const string) {
        *ret = ReprlChildOptions::new();
        let _options = rt::guard(ret);
        string::assign_str_str_2(&raw mut (*ret).executable, &raw const (*this).executable);
        vector::<string, allocator<string>>::assign_x_vector_2(&raw mut (*ret).args, &raw const (*this).args);
        (*ret).capture_stdout = (*this).capture_output;
        (*ret).capture_stderr = (*this).capture_output;
        (*ret).max_execs_before_respawn = (*this).max_execs_before_respawn;
        <function<*mut vector<string, allocator<string>>>>::assign(
            &raw mut (*ret).random_args,
            &raw const (*this).random_args,
        );
        {
            rt::temp!(t, VectorStringPairString);
            Self::inherited_environment(t.p());
            VectorStringPairString::assign_move_string(&raw mut (*ret).env, t.live());
        }
        VectorStringPairString::emplace_back::<*const [i8; 7], *const string, *const [i8; 7], *const string>(
            &raw mut (*ret).env,
            rt::literal(b"SHM_ID\0"),
            shm_name,
        );
        for kv in rt::each(
            VectorStringPairString::begin(&raw const (*this).extra_env).__i,
            VectorStringPairString::end(&raw const (*this).extra_env).__i,
        ) {
            VectorStringPairString::push_back_copy_string_pair(&raw mut (*ret).env, kv);
        }
        core::mem::forget(_options);
    }

    /// The variables a target inherits from this process (allowlist).
    pub unsafe fn inherited_environment(ret: *mut VectorStringPairString) {
        *ret = VectorStringPairString::new();
        let _env = rt::guard(ret);
        for mut name in rt::values_in(INHERITED_VARIABLES.p()) {
            let mut value = getenv(name) as *const i8;
            if !value.is_null() {
                VectorStringPairString::emplace_back_8::<*const i8, *mut *const i8, *mut *const i8, *mut *const i8>(
                    ret,
                    &raw mut name,
                    &raw mut value,
                );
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
    pub unsafe fn plain_environment(ret: *mut VectorStringPairString, this: *const Self) {
        Self::inherited_environment(ret);
        let _env = rt::guard(ret);
        for kv in rt::each(
            VectorStringPairString::begin(&raw const (*this).extra_env).__i,
            VectorStringPairString::end(&raw const (*this).extra_env).__i,
        ) {
            VectorStringPairString::push_back_copy_string_pair(ret, kv);
        }
        core::mem::forget(_env);
    }

    pub unsafe fn command_line(ret: *mut string, this: *const Self) {
        *ret = string::new_copy(&raw const (*this).executable);
        let _result = rt::guard(ret);
        for arg in rt::each(
            vector::<string, allocator<string>>::begin(&raw const (*this).args).__i,
            vector::<string, allocator<string>>::end(&raw const (*this).args).__i,
        ) {
            string::add_assign_i8(ret, b' ' as i8);
            string::add_assign(ret, arg);
        }
        core::mem::forget(_result);
    }
}
