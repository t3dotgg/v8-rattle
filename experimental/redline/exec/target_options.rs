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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.m().executable = string::new();
        self.m().args = vector::<string, allocator<string>>::new();
        self.m().extra_env = VectorStringPairString::new();
        self.m().timeout_us = 1000 * 1000;
        self.m().max_execs_before_respawn = 1000;
        self.m().capture_output = true;
        self.m().watch_edges = vector::<u32, allocator<u32>>::new();
        self.m().watch_optimized = true;
        self.m().random_args = <function<*mut vector<string, allocator<string>>>>::new();
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().executable = string::new_copy(other.executable.p());
        self.m().args = vector::new_copy_vector(other.args.p());
        self.m().extra_env = VectorStringPairString::new_copy_vector(other.extra_env.p());
        self.m().timeout_us = other.timeout_us;
        self.m().max_execs_before_respawn = other.max_execs_before_respawn;
        self.m().capture_output = other.capture_output;
        self.m().watch_edges = vector::new_copy(other.watch_edges.p());
        self.m().watch_optimized = other.watch_optimized;
        self.m().random_args = function::new_copy(other.random_args.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().executable = string::new_move(other.executable.p());
        self.m().args = vector::new_move(other.args.p());
        self.m().extra_env = VectorStringPairString::new_move(other.extra_env.p());
        self.m().timeout_us = other.timeout_us;
        self.m().max_execs_before_respawn = other.max_execs_before_respawn;
        self.m().capture_output = other.capture_output;
        self.m().watch_edges = vector::new_move(other.watch_edges.p());
        self.m().watch_optimized = other.watch_optimized;
        self.m().random_args = function::new_move(other.random_args.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.executable.assign_move(other.executable.p());
        self.args.assign_move_move(other.args.p());
        self.extra_env.assign_move_move(other.extra_env.p());
        self.m().timeout_us = other.timeout_us;
        self.m().max_execs_before_respawn = other.max_execs_before_respawn;
        self.m().capture_output = other.capture_output;
        self.watch_edges.assign_move(other.watch_edges.p());
        self.m().watch_optimized = other.watch_optimized;
        self.random_args.assign_move(other.random_args.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.executable.assign_str_str_2(other.executable.p());
        self.args.assign_value_vector(other.args.p());
        self.extra_env.assign_value_vector(other.extra_env.p());
        self.m().timeout_us = other.timeout_us;
        self.m().max_execs_before_respawn = other.max_execs_before_respawn;
        self.m().capture_output = other.capture_output;
        self.watch_edges.assign_value(other.watch_edges.p());
        self.m().watch_optimized = other.watch_optimized;
        self.random_args.assign(other.random_args.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.random_args.destroy();
        self.watch_edges.destroy();
        self.extra_env.destroy_2();
        self.args.destroy_2();
        self.executable.destroy();
    }
}

impl rt::Destroy for TargetOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetOptions) { TargetOptions::destroy(&*this) }
}

pub unsafe fn split_whitespace(ret: Ptr<vector<string, allocator<string>>>, text: Ptr<string>) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    rt::object!(stream = istringstream::construct_copy(text, ios_base::IN));
    rt::scoped!(string, piece = string::new());
    while rt::virtual_base::<istream, ios>(shr(stream.cast(), piece.p()), -3).to_bool() {
        ret.push_back_copy_3(piece.p());
    }
    core::mem::forget(_result);
}

impl TargetOptions {
    /// The flags Fuzzilli's V8 profile passes to d8 (without the randomized
    /// part), so that coverage numbers are comparable.
    pub unsafe fn default_args(ret: Ptr<vector<string, allocator<string>>>) {
        // Keep in sync with v8ProcessArgs() in Fuzzilli's V8CommonProfile.swift.
        *ret.m() = {
            rt::temp!(t, [string; 12]);
            let a = t.p().cast::<string>();
            *a.m() = string::with_value(c"--expose-gc".p(), rt::zeroed!(allocator<i8>));
            *a.add(1).m() = string::with_value(c"--expose-externalize-string".p(), rt::zeroed!(allocator<i8>));
            *a.add(2).m() = string::with_value(c"--omit-quit".p(), rt::zeroed!(allocator<i8>));
            *a.add(3).m() = string::with_value(c"--allow-natives-syntax".p(), rt::zeroed!(allocator<i8>));
            *a.add(4).m() = string::with_value(c"--fuzzing".p(), rt::zeroed!(allocator<i8>));
            *a.add(5).m() = string::with_value(c"--harmony".p(), rt::zeroed!(allocator<i8>));
            *a.add(6).m() = string::with_value(c"--experimental-fuzzing".p(), rt::zeroed!(allocator<i8>));
            *a.add(7).m() = string::with_value(c"--js-staging".p(), rt::zeroed!(allocator<i8>));
            *a.add(8).m() = string::with_value(c"--wasm-staging".p(), rt::zeroed!(allocator<i8>));
            *a.add(9).m() = string::with_value(c"--wasm-fast-api".p(), rt::zeroed!(allocator<i8>));
            *a.add(10).m() = string::with_value(c"--expose-fast-api".p(), rt::zeroed!(allocator<i8>));
            *a.add(11).m() = string::with_value(c"--wasm-test-streaming".p(), rt::zeroed!(allocator<i8>));
            vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()))
        };
    }

    /// Parses the shared target flags. Returns false with a message if the
    /// target is not usable.
    pub unsafe fn from_flags(flags: Ptr<Flags>, out: Ptr<Self>, error: Ptr<string>) -> bool {
        {
            let a = string_view::of(c"d8");
            rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            out.executable.assign_move(t_2);
        }
        if out.executable.empty() {
            let from_env = Ptr::new(getenv(c"REDLINE_D8".as_ptr()));
            if !from_env.is_null() {
                out.executable.assign_str_2(from_env);
            }
        }
        if out.executable.empty() {
            error.assign_str_2(c"No target given: pass --d8=PATH or set $REDLINE_D8".p());
            return false;
        }
        if access(out.executable.c_str().raw(), 1) != 0 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"--d8=%s is not an executable file: %s".p(),
                        rt::va!(out.executable.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        if flags.has(string_view::of(c"d8-args")) {
            let a = string_view::of(c"d8-args");
            rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            rt::object!(vector<string, allocator<string>>, t_3 = split_whitespace(t_2));
            out.args.assign_move_move(t_3);
        } else {
            rt::object!(vector<string, allocator<string>>, t = Self::default_args());
            out.args.assign_move_move(t);
        }
        {
            rt::local!(range, vector<string, allocator<string>>);
            {
                let a = string_view::of(c"d8-extra-args");
                rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = flags.get_string(a, t.p()));
                split_whitespace(range, t_2);
            }
            let _range = rt::guard(range);
            for arg in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                out.args.push_back_copy_3(arg);
            }
        }
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"d8-env"), b',' as i8));
            for entry in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                let eq = entry.find_2(b'=' as i8, 0);
                if eq == usize::MAX {
                    {
                        rt::object!(
                            string,
                            t = string_printf(
                                c"--d8-env entry '%s' is not of the form KEY=VALUE".p(),
                                rt::va!(entry.c_str())
                            )
                        );
                        error.assign_move(t);
                    }
                    return false;
                }
                rt::object!(string, t = entry.substr(0, eq));
                rt::object!(string, t_2 = entry.substr(eq.wrapping_add(1), usize::MAX));
                out.extra_env.emplace_back_with_2_args::<string, string, _, _>(t, t_2);
            }
        }
        let timeout_ms = flags.get_int(string_view::of(c"timeout-ms"), 1000);
        if timeout_ms <= 0 {
            error.assign_str_2(c"--timeout-ms must be positive".p());
            return false;
        }
        out.m().timeout_us = (timeout_ms as usize).wrapping_mul(1000);
        out.m().max_execs_before_respawn = flags.get_int(string_view::of(c"max-execs-before-respawn"), 1000) as i32;
        out.m().capture_output = flags.get_bool(string_view::of(c"capture-output"), true);
        true
    }

    /// Builds the REPRL options for a child whose coverage bitmap is named
    /// `shm_name`. The environment is deliberately minimal: a small allowlist
    /// inherited from this process, SHM_ID, and extra_env.
    pub unsafe fn to_reprl_options(&self, ret: Ptr<ReprlChildOptions>, shm_name: Ptr<string>) {
        *ret.m() = ReprlChildOptions::new();
        let _options = rt::guard(ret);
        ret.executable.assign_str_str_2(self.executable.p());
        ret.args.assign_value_vector(self.args.p());
        ret.m().capture_stdout = self.capture_output;
        ret.m().capture_stderr = self.capture_output;
        ret.m().max_execs_before_respawn = self.max_execs_before_respawn;
        ret.random_args.assign(self.random_args.p());
        {
            rt::object!(VectorStringPairString, t = Self::inherited_environment());
            ret.env.assign_move_move(t);
        }
        ret.env.emplace_back_with_2_args::<Ptr<[i8; 7]>, Ptr<string>, Ptr<[i8; 7]>, _>(
            Ptr::new(rt::literal(b"SHM_ID\0")),
            shm_name,
        );
        for kv in rt::each(self.extra_env.begin().__i, self.extra_env.end().__i) {
            ret.env.push_back_copy_3(kv);
        }
        core::mem::forget(_options);
    }

    /// The variables a target inherits from this process (allowlist).
    pub unsafe fn inherited_environment(ret: Ptr<VectorStringPairString>) {
        *ret.m() = VectorStringPairString::new();
        let _env = rt::guard(ret);
        for mut name in rt::values_in(INHERITED_VARIABLES.p()) {
            let mut value = Ptr::new(getenv(name.raw()));
            if !value.is_null() {
                ret.emplace_back_ref_3::<Ptr<Ptr<i8>>, _, _>(name.p(), value.p());
            }
        }
        core::mem::forget(_env);
    }
}

pub static INHERITED_VARIABLES: rt::Const<[Ptr<i8>; 10]> = rt::Const::new([
    Ptr::new(c"PATH".as_ptr()),
    Ptr::new(c"HOME".as_ptr()),
    Ptr::new(c"TMPDIR".as_ptr()),
    Ptr::new(c"LANG".as_ptr()),
    Ptr::new(c"ASAN_OPTIONS".as_ptr()),
    Ptr::new(c"MSAN_OPTIONS".as_ptr()),
    Ptr::new(c"UBSAN_OPTIONS".as_ptr()),
    Ptr::new(c"TSAN_OPTIONS".as_ptr()),
    Ptr::new(c"LSAN_OPTIONS".as_ptr()),
    Ptr::new(c"LD_LIBRARY_PATH".as_ptr()),
]);

impl TargetOptions {
    /// The environment of a plain (non-REPRL) d8 run: the same allowlist as
    /// to_reprl_options plus extra_env, without SHM_ID.
    pub unsafe fn plain_environment(&self, ret: Ptr<VectorStringPairString>) {
        Self::inherited_environment(ret);
        let _env = rt::guard(ret);
        for kv in rt::each(self.extra_env.begin().__i, self.extra_env.end().__i) {
            ret.push_back_copy_3(kv);
        }
        core::mem::forget(_env);
    }

    pub unsafe fn command_line(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.executable.p());
        let _result = rt::guard(ret);
        for arg in rt::each(self.args.begin().__i, self.args.end().__i) {
            ret.add_assign_i8(b' ' as i8);
            ret.add_assign(arg);
        }
        core::mem::forget(_result);
    }
}
