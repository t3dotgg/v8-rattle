// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/amplifier.cc, experimental/redline/engine/amplifier.h

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{ConstructCopy, JsonValue};
use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::algorithm::{clamp, none_of};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, make_unique_with_args_move};
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string,
};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringJsonValue;
use crate::lib::vector::{
    VectorJsonValue, VectorStringAllocator, VectorStringPairAllocatorJsonValue, VectorStringPairAllocatorString,
};
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::sstream::basic_istringstream;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::file_util::write_string_to_file;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json::JsonObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::time_util::Stopwatch;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder::try_;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::{ParamSpec, ParamSpecType};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::crash::CrashSignature;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::target_options::TargetOptions;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{ExpressionStatement, Node, Statement};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::memory::{UniquePtrAmplifyStrategy, UniquePtrFlagsStrategy, UniquePtrNoneStrategy, UniquePtrTree};
#[cfg(feature = "redline")]
use crate::lib::vector::{VectorAmplifyStrategyInfo, VectorParamSpec, VectorRuleAllocator, VectorStatementPtrAllocator};

// Crash amplification (DESIGN.md 5.8). Some crashes do not reproduce in a
// fresh target because they depend on timing: a profiler signal, a concurrent
// compile, a GC at a particular moment. The amplify step searches for a plain
// d8 command line that reproduces such a crash reliably, for example extra
// flags plus --stress-runs=K, which runs the script K times in one process.
// ClusterFuzz accepts a testcase together with its d8 flags, so an amplified
// crash can be uploaded. If the program throws an uncaught exception, the
// step wraps its statements in try/catch (param `wrap`), because d8 ends the
// --stress-runs loop at the first uncaught exception.
//
// Strategies (registry, configured with {"amplify": {"strategy": NAME,
// "params": {...}}}):
//   none   the step is off.
//   flags  candidates from stack rules, then the plain loop (default).

/// One crash to amplify.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyRequest {
    /// executable, args (with the session's flags), extra env
    pub target: TargetOptions,
    /// the crashing program, without the prelude
    pub program: basic_string<i8>,
    /// put in front of the program (empty: none)
    pub prelude: basic_string<i8>,
    /// where to write the script for the plain runs
    pub script_path: basic_string<i8>,
    /// the crash to reproduce
    pub signature: CrashSignature,
    /// of the original crash (stack frames for the rules)
    pub stderr_text: basic_string<i8>,
    /// the longest execution seen for this program
    pub exec_time_us: usize,
    /// optional: true when the fuzzer stops
    pub stopping: function_2<bool>,
}

#[cfg(feature = "redline")]
impl AmplifyRequest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TargetOptions::construct(&raw mut (*this).target);
        <basic_string<i8>>::construct(&raw mut (*this).program);
        <basic_string<i8>>::construct(&raw mut (*this).prelude);
        <basic_string<i8>>::construct(&raw mut (*this).script_path);
        CrashSignature::construct(&raw mut (*this).signature);
        <basic_string<i8>>::construct(&raw mut (*this).stderr_text);
        (*this).exec_time_us = 0;
        (*this).stopping = function_2::<bool>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<bool>::destroy(&raw mut (*this).stopping);
        <basic_string<i8>>::destroy(&raw mut (*this).stderr_text);
        CrashSignature::destroy(&raw mut (*this).signature);
        <basic_string<i8>>::destroy(&raw mut (*this).script_path);
        <basic_string<i8>>::destroy(&raw mut (*this).prelude);
        <basic_string<i8>>::destroy(&raw mut (*this).program);
        TargetOptions::destroy(&raw mut (*this).target);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for AmplifyRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyRequest) { AmplifyRequest::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyResult {
    pub amplified: bool,
    /// extra d8 flags that reproduce it, with --stress-runs=K
    pub args: basic_string<i8>,
    /// crashes with the same signature, best candidate
    pub hits: i32,
    /// processes run for the best candidate
    pub processes: i32,
    /// all processes of the search
    pub total_processes: i32,
    pub time_sec: f64,
    /// one line: what was tried
    pub note: basic_string<i8>,
    /// Set if the step changed the program: its statements wrapped in
    /// try/catch, because an uncaught exception ends the --stress-runs loop.
    /// The args reproduce this program, not the original.
    pub program: basic_string<i8>,
}

impl AmplifyResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).amplified = false;
        <basic_string<i8>>::construct(&raw mut (*this).args);
        (*this).hits = 0;
        (*this).processes = 0;
        (*this).total_processes = 0;
        (*this).time_sec = 0.0;
        <basic_string<i8>>::construct(&raw mut (*this).note);
        <basic_string<i8>>::construct(&raw mut (*this).program);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).amplified = (*p1).amplified;
        <basic_string<i8>>::assign_move(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).hits = (*p1).hits;
        (*this).processes = (*p1).processes;
        (*this).total_processes = (*p1).total_processes;
        (*this).time_sec = (*p1).time_sec;
        <basic_string<i8>>::assign_move(&raw mut (*this).note, &raw mut (*p1).note);
        <basic_string<i8>>::assign_move(&raw mut (*this).program, &raw mut (*p1).program);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).program);
        <basic_string<i8>>::destroy(&raw mut (*this).note);
        <basic_string<i8>>::destroy(&raw mut (*this).args);
    }
}

impl rt::Destroy for AmplifyResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyResult) { AmplifyResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategy {
    pub vptr: *const rt::Table,
}

impl AmplifyStrategy {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AMPLIFY_STRATEGY_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// How many times the step may run for one signature in one session.
    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 1 }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategyVtable {
    pub destroy: unsafe fn(*mut AmplifyStrategy),
    pub delete: unsafe fn(*mut AmplifyStrategy),
    pub name: unsafe fn(*const AmplifyStrategy) -> basic_string_view<i8, CharTraitsI8>,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut AmplifyStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const AmplifyStrategy),
    pub per_signature: unsafe fn(*const AmplifyStrategy) -> i32,
}

#[cfg(feature = "redline")]
pub static AMPLIFY_STRATEGY_VTABLE: rt::Const<(rt::VTable<AmplifyStrategyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AmplifyStrategyVtable {
        destroy: AmplifyStrategy::destroy,
        delete: |p0| unsafe {
            AmplifyStrategy::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| rt::pure_virtual(),
        amplify: |p0, p1, p2, p3| rt::pure_virtual(),
        params: |p0, p1| rt::pure_virtual(),
        per_signature: AmplifyStrategy::per_signature,
    },
},));

/// Name, parameters and documentation of every strategy, for --help-config.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategyInfo {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub doc: basic_string_view<i8, CharTraitsI8>,
    pub params: VectorParamSpec,
}

#[cfg(feature = "redline")]
impl AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        (*this).doc = (*p1).doc;
        VectorParamSpec::construct_copy(&raw mut (*this).params, &raw const (*p1).params);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorParamSpec::destroy(&raw mut (*this).params); }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*const AmplifyStrategyInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { AmplifyStrategyInfo::construct_copy(this, p1) }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AmplifyStrategyInfo::destroy(this) }
}

#[cfg(feature = "redline")]
impl rt::Destroy for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::destroy(this) }
}

pub static LOG: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"amplify"));

pub unsafe fn split_args(ret: *mut VectorStringAllocator, text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _out = rt::guard(ret);
    rt::object!(stream = basic_istringstream::construct(text, ios_base::IN));
    rt::object!(basic_string<i8>, piece = <basic_string<i8>>::construct());
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        shr(stream as *mut basic_istream, piece),
        -3,
    )) {
        VectorStringAllocator::push_back_string_basic_string_2(ret, piece);
    }
    core::mem::forget(_out);
}

/// A stack rule: if one of `frames` occurs in the crash output, try `args`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub frames: VectorStringAllocator,
    pub args: basic_string<i8>,
}

impl Rule {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).frames = VectorStringAllocator::new();
        <basic_string<i8>>::construct(&raw mut (*this).args);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorStringAllocator::construct_copy_string(&raw mut (*this).frames, &raw const (*p1).frames);
        <basic_string<i8>>::construct_copy(&raw mut (*this).args, &raw const (*p1).args);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).frames = VectorStringAllocator::new_move(&raw mut (*p1).frames);
        <basic_string<i8>>::construct_move(&raw mut (*this).args, &raw mut (*p1).args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).args);
        VectorStringAllocator::destroy_2(&raw mut (*this).frames);
    }
}

impl ConstructCopy<*const Rule, 0, (), (), (), (), (), (), (), (), (), (), 0> for Rule {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Rule::construct_copy(this, p1) }
}

impl ConstructCopy<*mut Rule, 0, (), (), (), (), (), (), (), (), (), (), 0> for Rule {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Rule::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Rule::destroy(this) }
}

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::destroy(this) }
}

#[cfg(feature = "redline")]
pub unsafe fn default_rules(ret: *mut VectorRuleAllocator) {
    {
        rt::temp!(t, [basic_string<i8>; 3]);
        rt::temp!(t_2, [basic_string<i8>; 4]);
        rt::temp!(t_3, [Rule; 2]);
        let a = t_3.p() as *mut Rule;
        let a_2 = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_2, c"HandleProfilerSignal".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_2.add(1), c"CpuSampler".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_2.add(2), c"TickSample".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*a).frames,
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*a).args,
            c"--cpu-profiler --cpu-profiler-sampling-interval=10".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let v = a.add(1);
        let a_3 = t_2.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_3, c"MarkCompactCollector".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_3.add(1), c"Scavenger".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_3.add(2), c"ConcurrentMarking".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_3.add(3), c"Sweeper".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*v).frames,
            initializer_list::<basic_string<i8>> { __begin: t_2.live() as *const basic_string<i8>, __size: 4 },
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).args,
            c"--stress-compaction".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        VectorRuleAllocator::construct_from_initializer_list_initializer_list(
            ret,
            initializer_list::<Rule> { __begin: t_3.live() as *const Rule, __size: 2 },
        );
    }
}

#[cfg(feature = "redline")]
pub unsafe fn rules_json(ret: *mut basic_string<i8>, rules: *const VectorRuleAllocator) {
    rt::object!(
        basic_string<i8>,
        out = <basic_string<i8>>::construct_with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let mut i: usize = 0;
    while i < VectorRuleAllocator::size(rules) {
        {
            rt::object!(o = JsonObject::construct());
            JsonObject::add_array_string(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"frames".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                &raw const (*VectorRuleAllocator::index_const(rules, i)).frames,
            );
            JsonObject::add(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"args".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*VectorRuleAllocator::index_const(rules, i)).args),
            );
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), if i > 0 { c",".as_ptr() } else { rt::EMPTY.as_ptr() }, {
                    JsonObject::to_string(t.p(), o);
                    t.live()
                });
                <basic_string<i8>>::add_assign(out, t_2.live());
            }
        }
        i += 1;
    }
    add_str_string(ret, out, c"]".as_ptr());
}

/// The session's flags with a new --random-seed (appended if absent), then
/// the candidate's flags, then --stress-runs.
#[cfg(feature = "redline")]
pub unsafe fn process_args(
    ret: *mut VectorStringAllocator,
    base: *const VectorStringAllocator,
    extra: *const basic_string<i8>,
    stress_runs: i32,
    rng: *mut Random,
) {
    let mut seed = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        add_str_move(&raw mut seed, c"--random-seed=".as_ptr(), {
            to_string_usize(t.p(), 1usize.wrapping_add(Random::index(rng, 2000000000)));
            t.live()
        });
    }
    let _seed = rt::guard(&raw mut seed);
    *ret = VectorStringAllocator::new();
    let _args = rt::guard(ret);
    let mut seeded = false;
    for arg in rt::each(VectorStringAllocator::begin_const(base).__i, VectorStringAllocator::end_const(base).__i) {
        if <basic_string<i8>>::starts_with_str(arg, c"--random-seed=".as_ptr())
            || <basic_string<i8>>::starts_with_str(arg, c"--random_seed=".as_ptr())
        {
            VectorStringAllocator::push_back_string_basic_string_2(ret, &raw const seed);
            seeded = true;
        } else if !<basic_string<i8>>::starts_with_str(arg, c"--stress-runs=".as_ptr())
            && !<basic_string<i8>>::starts_with_str(arg, c"--stress_runs=".as_ptr())
        {
            VectorStringAllocator::push_back_string_basic_string_2(ret, arg);
        }
    }
    if !seeded {
        VectorStringAllocator::push_back_string_basic_string_2(ret, &raw const seed);
    }
    {
        rt::object!(VectorStringAllocator, range = split_args(extra));
        for arg in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
            VectorStringAllocator::push_back_move_string_basic_string(ret, arg);
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_str_move(t_2.p(), c"--stress-runs=".as_ptr(), {
            to_string(t.p(), stress_runs);
            t.live()
        });
        VectorStringAllocator::push_back_move_string_basic_string(ret, t_2.live());
    }
    core::mem::forget(_args);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategy {
    pub base: AmplifyStrategy,
}

impl NoneStrategy {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AmplifyStrategy::new() };
        this.base.vptr = &raw const NONE_STRATEGY_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AmplifyStrategy::destroy(this as *mut AmplifyStrategy); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: c"none".as_ptr(), __size: 4, _of: std::marker::PhantomData }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn amplify(ret: *mut AmplifyResult, this: *mut Self, p1: *const AmplifyRequest, p2: *mut Random) {
        AmplifyResult::construct(ret);
        let _r = rt::guard(ret);
        <basic_string<i8>>::assign_str_2(&raw mut (*ret).note, c"amplify strategy none".as_ptr());
        core::mem::forget(_r);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) { JsonObject::construct(ret); }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 0 }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategyVtable {
    pub destroy: unsafe fn(*mut NoneStrategy),
    pub delete: unsafe fn(*mut NoneStrategy),
    pub name: unsafe fn(*const NoneStrategy) -> basic_string_view<i8, CharTraitsI8>,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut NoneStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const NoneStrategy),
    pub per_signature: unsafe fn(*const NoneStrategy) -> i32,
}

#[cfg(feature = "redline")]
pub static NONE_STRATEGY_VTABLE: rt::Const<(rt::VTable<NoneStrategyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoneStrategyVtable {
        destroy: NoneStrategy::destroy,
        delete: |p0| unsafe {
            NoneStrategy::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: NoneStrategy::name,
        amplify: NoneStrategy::amplify,
        params: NoneStrategy::params,
        per_signature: NoneStrategy::per_signature,
    },
},));

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy {
    pub base: AmplifyStrategy,
    pub s: FlagsStrategySettings,
}

#[cfg(feature = "redline")]
impl FlagsStrategy {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagsStrategySettings::destroy(&raw mut (*this).s);
        AmplifyStrategy::destroy(this as *mut AmplifyStrategy);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategySettings {
    pub budget_sec: f64,
    pub processes: i32,
    pub min_hits: i32,
    pub loop_time_sec: f64,
    pub max_loops: i32,
    pub run_timeout_sec: f64,
    pub per_signature: i32,
    pub wrap: bool,
    pub rules: VectorRuleAllocator,
}

#[cfg(feature = "redline")]
impl rt::Destroy for FlagsStrategySettings {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagsStrategySettings) { FlagsStrategySettings::destroy(this) }
}

#[cfg(feature = "redline")]
impl FlagsStrategySettings {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            budget_sec: (*p1).budget_sec,
            processes: (*p1).processes,
            min_hits: (*p1).min_hits,
            loop_time_sec: (*p1).loop_time_sec,
            max_loops: (*p1).max_loops,
            run_timeout_sec: (*p1).run_timeout_sec,
            per_signature: (*p1).per_signature,
            wrap: (*p1).wrap,
            rules: VectorRuleAllocator::new_move(&raw mut (*p1).rules),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).budget_sec = 1.8e02;
        (*this).processes = 5;
        (*this).min_hits = 4;
        (*this).loop_time_sec = 1e01;
        (*this).max_loops = 100;
        (*this).run_timeout_sec = 3e01;
        (*this).per_signature = 1;
        (*this).wrap = true;
        default_rules(&raw mut (*this).rules);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorRuleAllocator::destroy_2(&raw mut (*this).rules); }
}

#[cfg(feature = "redline")]
impl FlagsStrategy {
    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(ret, initializer_list::<ParamSpec> { __begin: &[ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"budget_sec".as_ptr(), __size: 10, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"180".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"time limit of the search for one crash".as_ptr(), __size: 38, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"processes".as_ptr(), __size: 9, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"5".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"fresh d8 processes per candidate".as_ptr(), __size: 32, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"min_hits".as_ptr(), __size: 8, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"4".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"processes with the same signature that make it amplified".as_ptr(), __size: 56, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"loop_time_sec".as_ptr(), __size: 13, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"10".as_ptr(), __size: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"target duration of one process (sets --stress-runs)".as_ptr(), __size: 51, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"max_loops".as_ptr(), __size: 9, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"100".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"largest --stress-runs value".as_ptr(), __size: 27, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"run_timeout_sec".as_ptr(), __size: 15, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"30".as_ptr(), __size: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"a process is killed after this time".as_ptr(), __size: 35, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"per_signature".as_ptr(), __size: 13, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"1".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"searches per signature and session".as_ptr(), __size: 34, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"wrap".as_ptr(), __size: 4, _of: std::marker::PhantomData }, type_: ParamSpecType::Bool, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"true".as_ptr(), __size: 4, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"if the program throws an uncaught exception, wrap its statements in try/catch".as_ptr(), __size: 77, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"rules".as_ptr(), __size: 5, _of: std::marker::PhantomData }, type_: ParamSpecType::Object, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"built-in".as_ptr(), __size: 8, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"[{\"frames\": [substrings], \"args\": \"extra d8 flags\"}, ...]: candidates from the crash stack".as_ptr(), __size: 90, _of: std::marker::PhantomData } }] as *const [ParamSpec; 9] as *const ParamSpec, __size: 9 });
    }

    #[inline]
    pub unsafe fn read(params: *const JsonValue, s: *mut FlagsStrategySettings, error: *mut basic_string<i8>) -> bool {
        if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
            <basic_string<i8>>::assign_str_2(error, c"amplify.params must be an object".as_ptr());
            return false;
        }
        if JsonValue::is_object(params) {
            let range = JsonValue::as_object(params);
            let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
            let end = VectorStringPairAllocatorJsonValue::end_const(range);
            while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
                {
                    let parts = begin.deref();
                    let key = &raw const (*parts).first;
                    let mut specs = rt::room!(VectorParamSpec);
                    Self::specs(&raw mut specs);
                    let _specs = rt::guard(&raw mut specs);
                    if none_of::<*const ParamSpec, FlagsStrategyReadClosure>(
                        VectorParamSpec::begin_const(&raw const specs),
                        VectorParamSpec::end_const(&raw const specs),
                        FlagsStrategyReadClosure { key },
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"unknown amplify param \"".as_ptr(), key);
                                    t.live()
                                },
                                c"\" for strategy flags".as_ptr(),
                            );
                            <basic_string<i8>>::assign_move(error, t_2.live());
                        }
                        return false;
                    }
                }
                __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
            }
        }
        (*s).budget_sec = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"budget_sec".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*s).budget_sec,
        );
        (*s).processes = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"processes".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*s).processes as isize,
        ) as i32;
        (*s).min_hits = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_hits".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*s).min_hits as isize,
        ) as i32;
        (*s).loop_time_sec = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"loop_time_sec".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*s).loop_time_sec,
        );
        (*s).max_loops = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_loops".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*s).max_loops as isize,
        ) as i32;
        (*s).run_timeout_sec = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"run_timeout_sec".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*s).run_timeout_sec,
        );
        (*s).per_signature = JsonValue::get_int(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"per_signature".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*s).per_signature as isize,
        ) as i32;
        (*s).wrap = JsonValue::get_bool(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"wrap".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*s).wrap,
        );
        let rules = JsonValue::get(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rules".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        );
        if !JsonValue::is_null(rules) {
            if !JsonValue::is_array(rules) {
                <basic_string<i8>>::assign_str_2(error, c"amplify.params.rules must be a list".as_ptr());
                return false;
            }
            VectorRuleAllocator::clear_2(&raw mut (*s).rules);
            let range = JsonValue::as_array(rules);
            for rule in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
                if !JsonValue::is_object(rule)
                    || !JsonValue::is_array(JsonValue::get(
                        rule,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"frames".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ))
                {
                    <basic_string<i8>>::assign_str_2(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                rt::object!(r = Rule::construct());
                {
                    rt::temp!(t, basic_string<i8>);
                    JsonValue::get_string(
                        t.p(),
                        rule,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"args".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*r).args, t.live());
                }
                let range_2 = JsonValue::as_array(JsonValue::get(
                    rule,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"frames".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ));
                for frame in
                    rt::each(VectorJsonValue::begin_const(range_2).__i, VectorJsonValue::end_const(range_2).__i)
                {
                    if JsonValue::is_string(frame) && !<basic_string<i8>>::empty(JsonValue::as_string(frame)) {
                        VectorStringAllocator::push_back_string_basic_string_2(
                            &raw mut (*r).frames,
                            JsonValue::as_string(frame),
                        );
                    }
                }
                if VectorStringAllocator::empty(&raw const (*r).frames)
                    || <basic_string<i8>>::empty(&raw const (*r).args)
                {
                    <basic_string<i8>>::assign_str_2(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                VectorRuleAllocator::push_back_move_move_3(&raw mut (*s).rules, r);
            }
        }
        if (*s).budget_sec <= 0.0
            || (*s).processes < 1
            || (*s).min_hits < 1
            || (*s).min_hits > (*s).processes
            || (*s).loop_time_sec <= 0.0
            || (*s).max_loops < 2
            || (*s).run_timeout_sec <= 0.0
            || (*s).per_signature < 0
        {
            <basic_string<i8>>::assign_str_2(error, c"amplify flags: need budget_sec > 0, 1 <= min_hits <= processes, loop_time_sec > 0, max_loops >= 2, run_timeout_sec > 0, per_signature >= 0".as_ptr());
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategyReadClosure {
    pub key: *const basic_string<i8>,
}

impl FlagsStrategyReadClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const ParamSpec) -> bool {
        eq((*p).name, <basic_string<i8>>::to_string_view((*this).key))
    }
}

#[cfg(feature = "redline")]
impl FlagsStrategy {
    #[inline]
    pub unsafe fn new(settings: *mut FlagsStrategySettings) -> Self {
        let mut this = Self { base: AmplifyStrategy::new(), s: FlagsStrategySettings::new_move(settings) };
        this.base.vptr = &raw const FLAGS_STRATEGY_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: c"flags".as_ptr(), __size: 5, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { (*this).s.per_signature }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::construct(ret);
        let _o = rt::guard(ret);
        JsonObject::add_i32(
            JsonObject::add_i32(
                JsonObject::add_f64(
                    ret,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"budget_sec".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*this).s.budget_sec,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"processes".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*this).s.processes,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_hits".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*this).s.min_hits,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"loop_time_sec".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                (*this).s.loop_time_sec,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_loops".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*this).s.max_loops,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"run_timeout_sec".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                (*this).s.run_timeout_sec,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"per_signature".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).s.per_signature,
        );
        JsonObject::add_bool(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"wrap".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*this).s.wrap,
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rules".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    rules_json(t.p(), &raw const (*this).s.rules);
                    t.live()
                }),
            );
        }
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn amplify(ret: *mut AmplifyResult, this: *mut Self, request: *const AmplifyRequest, rng: *mut Random) {
        AmplifyResult::construct(ret);
        let _result = rt::guard(ret);
        let clock = Stopwatch::new();
        let timeout_us: usize = rt::f64_to_usize((*this).s.run_timeout_sec * 1e6);
        rt::object!(
            VectorStringPairAllocatorString,
            env = TargetOptions::plain_environment(&raw const (*request).target)
        );
        let write = AmplifyClosure { request, result: ret };
        if !AmplifyClosure::call(&raw const write, &raw const (*request).program) {
            core::mem::forget(_result);
            return;
        }
        // One plain run without extra flags: if the program ends with an
        // uncaught exception, d8 would end every --stress-runs loop after the
        // first run. Then the candidates run on the wrapped program.
        rt::object!(basic_string<i8>, wrapped = <basic_string<i8>>::construct());
        if (*this).s.wrap {
            rt::object!(args = VectorStringAllocator::construct_copy_string(&raw const (*request).target.args));
            VectorStringAllocator::push_back_string_basic_string_2(args, &raw const (*request).script_path);
            rt::object!(
                ProcessResult,
                probe = run_process(&raw const (*request).target.executable, args, env, timeout_us, 256 * 1024)
            );
            (*ret).total_processes = (*ret).total_processes.wrapping_add(1);
            let throws: bool = {
                rt::temp!(t, CrashSignature);
                (*probe).started
                    && !(*probe).timed_out
                    && (*probe).signal == 0
                    && (*probe).exit_code != 0
                    && !CrashSignature::eq(
                        {
                            CrashSignature::from_output(
                                t.p(),
                                (*probe).signal,
                                (*probe).exit_code,
                                &raw const (*probe).stderr_text,
                            );
                            t.live()
                        },
                        &raw const (*request).signature,
                    )
            };
            if throws {
                {
                    rt::temp!(t, basic_string<i8>);
                    wrap_in_try(t.p(), &raw const (*request).program);
                    <basic_string<i8>>::assign_move(wrapped, t.live());
                }
                if !<basic_string<i8>>::empty(wrapped) && !AmplifyClosure::call(&raw const write, wrapped) {
                    core::mem::forget(_result);
                    return;
                }
            }
        }
        // Candidates: the matching rules in their order, then the plain loop.
        rt::scoped!(VectorStringAllocator, candidates = VectorStringAllocator::new());
        for rule in rt::each(
            VectorRuleAllocator::begin(&raw mut (*this).s.rules).__i,
            VectorRuleAllocator::end(&raw mut (*this).s.rules).__i,
        ) {
            for frame in rt::each(
                VectorStringAllocator::begin_const(&raw const (*rule).frames).__i,
                VectorStringAllocator::end_const(&raw const (*rule).frames).__i,
            ) {
                if <basic_string<i8>>::find(&raw const (*request).stderr_text, frame, 0) != usize::MAX {
                    VectorStringAllocator::push_back_string_basic_string_2(
                        &raw mut candidates,
                        &raw const (*rule).args,
                    );
                    break;
                }
            }
        }
        VectorStringAllocator::emplace_back_3(&raw mut candidates);
        let loops = stress_runs_for((*request).exec_time_us, (*this).s.loop_time_sec, (*this).s.max_loops);
        let budget_us: usize = rt::f64_to_usize((*this).s.budget_sec * 1e6);
        rt::object!(
            basic_string<i8>,
            tried = <basic_string<i8>>::construct_with_s(
                if <basic_string<i8>>::empty(wrapped) {
                    rt::EMPTY.as_ptr()
                } else {
                    c"program wrapped in try/catch; ".as_ptr()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        for extra in rt::each(
            VectorStringAllocator::begin(&raw mut candidates).__i,
            VectorStringAllocator::end(&raw mut candidates).__i,
        ) {
            let mut hits: i32 = 0;
            let mut runs: i32 = 0;
            while runs < (*this).s.processes {
                {
                    if Stopwatch::elapsed_us(&raw const clock) > budget_us
                        || (function_2::<bool>::to_bool(&raw const (*request).stopping)
                            && function_2::<bool>::call(&raw const (*request).stopping))
                    {
                        break;
                    }
                    // Stop when this candidate can no longer reach min_hits.
                    if hits.wrapping_add((*this).s.processes.wrapping_sub(runs)) < (*this).s.min_hits {
                        break;
                    }
                    rt::object!(
                        VectorStringAllocator,
                        args = process_args(&raw const (*request).target.args, extra, loops, rng)
                    );
                    rt::object!(with_script = VectorStringAllocator::construct_copy_string(args));
                    VectorStringAllocator::push_back_string_basic_string_2(
                        with_script,
                        &raw const (*request).script_path,
                    );
                    rt::object!(
                        ProcessResult,
                        run = run_process(
                            &raw const (*request).target.executable,
                            with_script,
                            env,
                            timeout_us,
                            256 * 1024
                        )
                    );
                    (*ret).total_processes = (*ret).total_processes.wrapping_add(1);
                    if !(*run).started {
                        {
                            rt::temp!(t, basic_string<i8>);
                            add_str(t.p(), c"cannot start d8: ".as_ptr(), &raw const (*run).error);
                            <basic_string<i8>>::assign_move(&raw mut (*ret).note, t.live());
                        }
                        core::mem::forget(_result);
                        return;
                    }
                    if {
                        rt::temp!(t, CrashSignature);
                        !(*run).timed_out
                            && CrashSignature::eq(
                                {
                                    CrashSignature::from_output(
                                        t.p(),
                                        (*run).signal,
                                        (*run).exit_code,
                                        &raw const (*run).stderr_text,
                                    );
                                    t.live()
                                },
                                &raw const (*request).signature,
                            )
                    } {
                        hits = hits.wrapping_add(1);
                    }
                }
                runs += 1;
            }
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"%s[%s]: %d/%d".as_ptr(),
                    rt::va!(
                        if <basic_string<i8>>::empty(tried) || *<basic_string<i8>>::back(tried) as u8 == b' ' {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"; ".as_ptr()
                        },
                        if <basic_string<i8>>::empty(extra) {
                            c"loop".as_ptr()
                        } else {
                            <basic_string<i8>>::c_str(extra)
                        },
                        hits,
                        runs
                    ),
                );
                <basic_string<i8>>::add_assign(tried, t.live());
            }
            if hits > (*ret).hits || (*ret).processes == 0 {
                (*ret).hits = hits;
                (*ret).processes = runs;
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    add_move_move(
                        t_4.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    if <basic_string<i8>>::empty(extra) {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            rt::EMPTY.as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                    } else {
                                        add_str_string(t.p(), extra, c" ".as_ptr());
                                    }
                                    t.live()
                                },
                                c"--stress-runs=".as_ptr(),
                            );
                            t_2.live()
                        },
                        {
                            to_string(t_3.p(), loops);
                            t_3.live()
                        },
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ret).args, t_4.live());
                }
            }
            if hits >= (*this).s.min_hits {
                (*ret).amplified = true;
                break;
            }
            if Stopwatch::elapsed_us(&raw const clock) > budget_us
                || (function_2::<bool>::to_bool(&raw const (*request).stopping)
                    && function_2::<bool>::call(&raw const (*request).stopping))
            {
                break;
            }
        }
        (*ret).time_sec = Stopwatch::elapsed_us(&raw const clock) as f64 / 1e6;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).note, tried);
        if (*ret).amplified {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).program, wrapped); // empty if the program did not change
        }
        log(
            LogLevel::Info,
            LOG.p() as *const i8,
            c"%s after %d processes in %.0f s: %s".as_ptr(),
            rt::va!(
                if (*ret).amplified { c"amplified".as_ptr() } else { c"not amplified".as_ptr() },
                (*ret).total_processes,
                (*ret).time_sec,
                <basic_string<i8>>::c_str(tried)
            ),
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyClosure {
    pub request: *const AmplifyRequest,
    pub result: *mut AmplifyResult,
}

#[cfg(feature = "redline")]
impl AmplifyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, program: *const basic_string<i8>) -> bool {
        let mut script = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            if <basic_string<i8>>::empty(&raw const (*(*this).request).prelude) {
                <basic_string<i8>>::construct_copy(&raw mut script, program);
            } else {
                add_str_string(t.p(), &raw const (*(*this).request).prelude, c"\n".as_ptr());
                add_move(&raw mut script, t.live(), program);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::object!(basic_string<i8>, write_error = <basic_string<i8>>::construct());
        if !write_string_to_file(
            &raw const (*(*this).request).script_path,
            <basic_string<i8>>::to_string_view(&raw const script),
            write_error,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut (*(*this).result).note, {
                    add_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str(
                                        t.p(),
                                        c"cannot write ".as_ptr(),
                                        &raw const (*(*this).request).script_path,
                                    );
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_3.live()
                        },
                        write_error,
                    );
                    t_2.live()
                });
            }
            return false;
        }
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategyVtable {
    pub destroy: unsafe fn(*mut FlagsStrategy),
    pub delete: unsafe fn(*mut FlagsStrategy),
    pub name: unsafe fn(*const FlagsStrategy) -> basic_string_view<i8, CharTraitsI8>,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut FlagsStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const FlagsStrategy),
    pub per_signature: unsafe fn(*const FlagsStrategy) -> i32,
}

#[cfg(feature = "redline")]
pub static FLAGS_STRATEGY_VTABLE: rt::Const<(rt::VTable<FlagsStrategyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagsStrategyVtable {
        destroy: FlagsStrategy::destroy,
        delete: |p0| unsafe {
            FlagsStrategy::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: FlagsStrategy::name,
        amplify: FlagsStrategy::amplify,
        params: FlagsStrategy::params,
        per_signature: FlagsStrategy::per_signature,
    },
},));

#[cfg(feature = "redline")]
impl modules_fuzztest::New<*mut FlagsStrategySettings, false, (), (), (), false> for FlagsStrategySettings {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { FlagsStrategySettings::new_move(p1) }
}

#[cfg(feature = "redline")]
impl Call<*const ParamSpec, bool, 0, (), 0> for FlagsStrategyReadClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const ParamSpec) -> bool { FlagsStrategyReadClosure::call(this, p) }
}

pub trait New<T>: Sized {
    unsafe fn new(data: *mut T) -> Self;
}

#[cfg(feature = "redline")]
impl New<FlagsStrategySettings> for FlagsStrategy {
    #[inline(always)]
    unsafe fn new(settings: *mut FlagsStrategySettings) -> Self { FlagsStrategy::new(settings) }
}

/// The --stress-runs count for one process: about loop_time_sec of runs,
/// between 2 and max_loops.
pub unsafe fn stress_runs_for(exec_time_us: usize, loop_time_sec: f64, max_loops: i32) -> i32 {
    let one: f64 = rt::max(exec_time_us as f64, 1000.0f64);
    let n = loop_time_sec * 1e6 / one;
    rt::f64_to_i32(*clamp::<f64>(&raw const n, &2.0, &(max_loops as f64)))
}

/// `program` with its statements inside try { ... } catch (e) {} (a directive
/// prologue stays in front), so that an uncaught exception does not end a
/// --stress-runs loop. Empty if the program does not parse or is empty.
#[cfg(feature = "redline")]
pub unsafe fn wrap_in_try(ret: *mut basic_string<i8>, program: *const basic_string<i8>) {
    rt::object!(error = ParseError::construct());
    rt::scoped!(
        UniquePtrTree,
        tree = Parser::parse_script(<basic_string<i8>>::to_string_view(program), &ParseOptions::new(), error)
    );
    if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>())
        || Tree::root(tree.arrow()).is_null()
    {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let root = Tree::root(tree.arrow());
    rt::scoped!(VectorStatementPtrAllocator, head = VectorStatementPtrAllocator::new());
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    for statement in rt::values(
        VectorStatementPtrAllocator::begin(&raw mut (*root).body).__i,
        VectorStatementPtrAllocator::end(&raw mut (*root).body).__i,
    ) {
        let expression = Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *mut Node)
            as *const ExpressionStatement;
        if VectorStatementPtrAllocator::empty(&raw const body) && !expression.is_null() && (*expression).is_directive {
            VectorStatementPtrAllocator::push_back(&raw mut head, statement); // the directive prologue stays in front
        } else {
            VectorStatementPtrAllocator::push_back(&raw mut body, statement);
        }
    }
    if VectorStatementPtrAllocator::empty(&raw const body) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t, VectorStatementPtrAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut head,
            try_(
                tree.get(),
                {
                    VectorStatementPtrAllocator::construct_copy(t.p(), &raw const body);
                    t.live()
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"redline_exception".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_2.p() = VectorStatementPtrAllocator::new();
                    t_2.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement,
        );
    }
    VectorStatementPtrAllocator::assign_move(&raw mut (*root).body, &raw mut head);
    print(ret, root as *const Node, &PrintOptions::new());
}

/// Builds a strategy from its name and params; nullptr with a message if the
/// name or a parameter is unknown or out of range.
#[cfg(feature = "redline")]
pub unsafe fn create_amplify_strategy(
    name: basic_string_view<i8, CharTraitsI8>,
    params: *const JsonValue,
    error: *mut basic_string<i8>,
) -> UniquePtrAmplifyStrategy {
    if name.empty()
        || eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"flags".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        )
    {
        rt::object!(settings = FlagsStrategySettings::construct());
        if !FlagsStrategy::read(params, settings, error) {
            return UniquePtrAmplifyStrategy::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return UniquePtrAmplifyStrategy::from_unique_ptr::<UniquePtrFlagsStrategy, FlagsStrategy>(
            &mut rt::scoped(make_unique_with_args_move::<FlagsStrategySettings, FlagsStrategy>(settings)).0,
        );
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"none".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) {
        if JsonValue::is_object(params) && !VectorStringPairAllocatorJsonValue::empty(JsonValue::as_object(params)) {
            <basic_string<i8>>::assign_str_2(error, c"amplify strategy none takes no params".as_ptr());
            return UniquePtrAmplifyStrategy::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return UniquePtrAmplifyStrategy::from_unique_ptr::<UniquePtrNoneStrategy, NoneStrategy>(
            &mut rt::scoped(make_unique::<NoneStrategy>(NoneStrategy::new())).0,
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move_str(
            t_3.p(),
            {
                add_str_move(t_2.p(), c"unknown amplify strategy \"".as_ptr(), {
                    <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            },
            c"\" (known: flags, none)".as_ptr(),
        );
        <basic_string<i8>>::assign_move(error, t_3.live());
    }
    UniquePtrAmplifyStrategy::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[cfg(feature = "redline")]
pub unsafe fn amplify_strategies(ret: *mut VectorAmplifyStrategyInfo) {
    {
        rt::temp!(t, [AmplifyStrategyInfo; 2]);
        let a = t.p() as *mut AmplifyStrategyInfo;
        (*a).name = basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        };
        (*a).doc = basic_string_view::<i8, CharTraitsI8> { __data: c"extra d8 flags from stack rules, then the plain loop; each candidate runs fresh processes with --stress-runs".as_ptr(), __size: 108, _of: std::marker::PhantomData };
        FlagsStrategy::specs(&raw mut (*a).params);
        *a.add(1) = AmplifyStrategyInfo {
            name: basic_string_view::<i8, CharTraitsI8> {
                __data: c"none".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            doc: basic_string_view::<i8, CharTraitsI8> {
                __data: c"the amplify step is off".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            params: VectorParamSpec::new(),
        };
        VectorAmplifyStrategyInfo::construct_from_initializer_list_initializer_list(
            ret,
            initializer_list::<AmplifyStrategyInfo> { __begin: t.live() as *const AmplifyStrategyInfo, __size: 2 },
        );
    }
}
