// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/amplifier.cc, experimental/redline/engine/amplifier.h

use crate::copies::lib::istream::istream;
use crate::experimental::redline::base::file_util::write_string_to_file;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::copies::lib::algorithm::none_of_param_spec;
use crate::experimental::redline::core_::ast_builder::try_;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{ParamSpec, ParamSpecType};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{ExpressionStatement, Node, Statement};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::algorithm::clamp;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    Delete, NewWithData, allocator, default_delete, eq_unique_ptr, make_unique, make_unique_with_args_move, unique_ptr,
};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairJsonValue, VectorStringPairString, vector};
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::sstream::istringstream;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyRequest {
    /// executable, args (with the session's flags), extra env
    pub target: TargetOptions,
    /// the crashing program, without the prelude
    pub program: string,
    /// put in front of the program (empty: none)
    pub prelude: string,
    /// where to write the script for the plain runs
    pub script_path: string,
    /// the crash to reproduce
    pub signature: CrashSignature,
    /// of the original crash (stack frames for the rules)
    pub stderr_text: string,
    /// the longest execution seen for this program
    pub exec_time_us: usize,
    /// optional: true when the fuzzer stops
    pub stopping: function_2<bool>,
}

impl AmplifyRequest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TargetOptions::construct(&raw mut (*this).target);
        (*this).program = string::new();
        (*this).prelude = string::new();
        (*this).script_path = string::new();
        (*this).signature = CrashSignature::new();
        (*this).stderr_text = string::new();
        (*this).exec_time_us = 0;
        (*this).stopping = function_2::<bool>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<bool>::destroy(&raw mut (*this).stopping);
        string::destroy(&raw mut (*this).stderr_text);
        CrashSignature::destroy(&raw mut (*this).signature);
        string::destroy(&raw mut (*this).script_path);
        string::destroy(&raw mut (*this).prelude);
        string::destroy(&raw mut (*this).program);
        TargetOptions::destroy(&raw mut (*this).target);
    }
}

impl rt::Destroy for AmplifyRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyRequest) { AmplifyRequest::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyResult {
    pub amplified: bool,
    /// extra d8 flags that reproduce it, with --stress-runs=K
    pub args: string,
    /// crashes with the same signature, best candidate
    pub hits: i32,
    /// processes run for the best candidate
    pub processes: i32,
    /// all processes of the search
    pub total_processes: i32,
    pub time_sec: f64,
    /// one line: what was tried
    pub note: string,
    /// Set if the step changed the program: its statements wrapped in
    /// try/catch, because an uncaught exception ends the --stress-runs loop.
    /// The args reproduce this program, not the original.
    pub program: string,
}

impl AmplifyResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            amplified: false,
            args: string::new(),
            hits: 0,
            processes: 0,
            total_processes: 0,
            time_sec: 0.0,
            note: string::new(),
            program: string::new(),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).amplified = (*other).amplified;
        string::assign_move(&raw mut (*this).args, &raw mut (*other).args);
        (*this).hits = (*other).hits;
        (*this).processes = (*other).processes;
        (*this).total_processes = (*other).total_processes;
        (*this).time_sec = (*other).time_sec;
        string::assign_move(&raw mut (*this).note, &raw mut (*other).note);
        string::assign_move(&raw mut (*this).program, &raw mut (*other).program);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).program);
        string::destroy(&raw mut (*this).note);
        string::destroy(&raw mut (*this).args);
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
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(AMPLIFY_STRATEGY_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AmplifyStrategyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn amplify(ret: *mut AmplifyResult, this: *mut Self, request: *const AmplifyRequest, rng: *mut Random) {
        ((**(this as *const *const AmplifyStrategyVtable)).amplify)(ret, this, request, rng)
    }

    #[inline(always)]
    pub unsafe fn dyn_per_signature(this: *const Self) -> i32 {
        ((**(this as *const *const AmplifyStrategyVtable)).per_signature)(this)
    }

    /// How many times the step may run for one signature in one session.
    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategyVtable {
    pub destroy: unsafe fn(*mut AmplifyStrategy),
    pub delete: unsafe fn(*mut AmplifyStrategy),
    pub name: unsafe fn(*const AmplifyStrategy) -> string_view,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut AmplifyStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const AmplifyStrategy),
    pub per_signature: unsafe fn(*const AmplifyStrategy) -> i32,
}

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

rt::forward!(AmplifyStrategy as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Name, parameters and documentation of every strategy, for --help-config.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategyInfo {
    pub name: string_view,
    pub doc: string_view,
    pub params: vector<ParamSpec, allocator<ParamSpec>>,
}

impl AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            name: (*other).name,
            doc: (*other).doc,
            params: vector::<ParamSpec, allocator<ParamSpec>>::new_copy(&raw const (*other).params),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ParamSpec, allocator<ParamSpec>>::destroy(&raw mut (*this).params);
    }
}

rt::forward!(AmplifyStrategyInfo as NewWithZone<*const AmplifyStrategyInfo, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(AmplifyStrategyInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::destroy(this) }
}

pub static LOG: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"amplify"));

pub unsafe fn split_args(ret: *mut vector<string, allocator<string>>, text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _out = rt::guard(ret);
    rt::object!(stream = istringstream::construct_copy(text, ios_base::IN));
    rt::scoped!(string, piece = string::new());
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(shr(stream as *mut istream, &raw mut piece), -3)) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, &raw const piece);
    }
    core::mem::forget(_out);
}

/// A stack rule: if one of `frames` occurs in the crash output, try `args`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub frames: vector<string, allocator<string>>,
    pub args: string,
}

impl Rule {
    #[inline]
    pub unsafe fn new() -> Self { Self { frames: vector::<string, allocator<string>>::new(), args: string::new() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            frames: vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).frames),
            args: string::new_copy(&raw const (*other).args),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            frames: vector::<string, allocator<string>>::new_move(&raw mut (*other).frames),
            args: string::new_move(&raw mut (*other).args),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).args);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).frames);
    }
}

rt::forward!(Rule as NewWithZone<*const Rule, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(Rule as NewWithZone<*mut Rule, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Rule as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::destroy(this) }
}

pub unsafe fn default_rules(ret: *mut vector<Rule, allocator<Rule>>) {
    *ret = {
        vector::<Rule, allocator<Rule>>::from_initializer_list_initializer_list_2(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule {
                    frames: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"HandleProfilerSignal".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"CpuSampler".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"TickSample".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ),
                    args: string::with_s(
                        c"--cpu-profiler --cpu-profiler-sampling-interval=10".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ),
                },
                Rule {
                    frames: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"MarkCompactCollector".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"Scavenger".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"ConcurrentMarking".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"Sweeper".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ),
                    args: string::with_s(c"--stress-compaction".as_ptr(), rt::zeroed!(allocator<i8>)),
                },
            ])
            .0,
        ))
    };
}

pub unsafe fn rules_json(ret: *mut string, rules: *const vector<Rule, allocator<Rule>>) {
    rt::scoped!(string, out = string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>)));
    let mut i: usize = 0;
    while i < vector::<Rule, allocator<Rule>>::size(rules) {
        {
            rt::scoped!(JsonObject, o = JsonObject::new());
            JsonObject::add_array_string(
                &raw mut o,
                string_view::of(c"frames"),
                &raw const (*vector::<Rule, allocator<Rule>>::index(rules, i)).frames,
            );
            JsonObject::add(
                &raw mut o,
                string_view::of(c"args"),
                string::to_string_view(&raw const (*vector::<Rule, allocator<Rule>>::index(rules, i)).args),
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str(t_2.p(), if i > 0 { c",".as_ptr() } else { rt::EMPTY.as_ptr() }, {
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                });
                string::add_assign(&raw mut out, t_2.live());
            }
        }
        i += 1;
    }
    add_copy_copy_str(ret, &raw const out, c"]".as_ptr());
}

/// The session's flags with a new --random-seed (appended if absent), then
/// the candidate's flags, then --stress-runs.
pub unsafe fn process_args(
    ret: *mut vector<string, allocator<string>>,
    base: *const vector<string, allocator<string>>,
    extra: *const string,
    stress_runs: i32,
    rng: *mut Random,
) {
    let mut seed = rt::room!(string);
    {
        rt::temp!(t, string);
        add_str(&raw mut seed, c"--random-seed=".as_ptr(), {
            to_string_usize(t.p(), 1usize.wrapping_add(Random::index(rng, 2000000000)));
            t.live()
        });
    }
    let _seed = rt::guard(&raw mut seed);
    *ret = vector::<string, allocator<string>>::new();
    let _args = rt::guard(ret);
    let mut seeded = false;
    for arg in rt::each(
        vector::<string, allocator<string>>::begin(base).__i,
        vector::<string, allocator<string>>::end(base).__i,
    ) {
        if string::starts_with_str(arg, c"--random-seed=".as_ptr())
            || string::starts_with_str(arg, c"--random_seed=".as_ptr())
        {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, &raw const seed);
            seeded = true;
        } else if !string::starts_with_str(arg, c"--stress-runs=".as_ptr())
            && !string::starts_with_str(arg, c"--stress_runs=".as_ptr())
        {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, arg);
        }
    }
    if !seeded {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, &raw const seed);
    }
    {
        rt::object!(vector<string, allocator<string>>, range = split_args(extra));
        for arg in rt::each(
            vector::<string, allocator<string>>::begin_mut(range).__i,
            vector::<string, allocator<string>>::end_mut(range).__i,
        ) {
            vector::<string, allocator<string>>::push_back(ret, arg);
        }
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_str(t_2.p(), c"--stress-runs=".as_ptr(), {
            to_string(t.p(), stress_runs);
            t.live()
        });
        vector::<string, allocator<string>>::push_back(ret, t_2.live());
    }
    core::mem::forget(_args);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategy {
    pub base: AmplifyStrategy,
}

impl NoneStrategy {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AmplifyStrategy::new() };
        this.base.vptr = rt::table!(NONE_STRATEGY_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NoneStrategyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AmplifyStrategy::destroy(this as *mut AmplifyStrategy); }
}

rt::forward!(NoneStrategy as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl NoneStrategy {
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { string_view::of(c"none") }

    #[inline]
    pub unsafe fn amplify(ret: *mut AmplifyResult, this: *mut Self, p1: *const AmplifyRequest, p2: *mut Random) {
        *ret = AmplifyResult::new();
        let _r = rt::guard(ret);
        string::assign_str_2(&raw mut (*ret).note, c"amplify strategy none".as_ptr());
        core::mem::forget(_r);
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) { *ret = JsonObject::new(); }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategyVtable {
    pub destroy: unsafe fn(*mut NoneStrategy),
    pub delete: unsafe fn(*mut NoneStrategy),
    pub name: unsafe fn(*const NoneStrategy) -> string_view,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut NoneStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const NoneStrategy),
    pub per_signature: unsafe fn(*const NoneStrategy) -> i32,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy {
    pub base: AmplifyStrategy,
    pub s: FlagsStrategySettings,
}

impl FlagsStrategy {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FlagsStrategyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagsStrategySettings::destroy(&raw mut (*this).s);
        AmplifyStrategy::destroy(this as *mut AmplifyStrategy);
    }
}

rt::forward!(FlagsStrategy as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub rules: vector<Rule, allocator<Rule>>,
}

impl rt::Destroy for FlagsStrategySettings {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagsStrategySettings) { FlagsStrategySettings::destroy(this) }
}

impl FlagsStrategySettings {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            budget_sec: 1.8e02,
            processes: 5,
            min_hits: 4,
            loop_time_sec: 1e01,
            max_loops: 100,
            run_timeout_sec: 3e01,
            per_signature: 1,
            wrap: true,
            rules: rt::zeroed!(vector<Rule, allocator<Rule>>),
        };
        default_rules(&raw mut this.rules);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            budget_sec: (*other).budget_sec,
            processes: (*other).processes,
            min_hits: (*other).min_hits,
            loop_time_sec: (*other).loop_time_sec,
            max_loops: (*other).max_loops,
            run_timeout_sec: (*other).run_timeout_sec,
            per_signature: (*other).per_signature,
            wrap: (*other).wrap,
            rules: vector::<Rule, allocator<Rule>>::new_move(&raw mut (*other).rules),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<Rule, allocator<Rule>>::destroy_2(&raw mut (*this).rules); }
}

impl FlagsStrategy {
    #[inline]
    pub unsafe fn specs(ret: *mut vector<ParamSpec, allocator<ParamSpec>>) {
        *ret = vector::<ParamSpec, allocator<ParamSpec>>::from_initializer_list(initializer_list::of(&[
            ParamSpec {
                name: string_view::of(c"budget_sec"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"180"),
                doc: string_view::of(c"time limit of the search for one crash"),
            },
            ParamSpec {
                name: string_view::of(c"processes"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"5"),
                doc: string_view::of(c"fresh d8 processes per candidate"),
            },
            ParamSpec {
                name: string_view::of(c"min_hits"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"4"),
                doc: string_view::of(c"processes with the same signature that make it amplified"),
            },
            ParamSpec {
                name: string_view::of(c"loop_time_sec"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"10"),
                doc: string_view::of(c"target duration of one process (sets --stress-runs)"),
            },
            ParamSpec {
                name: string_view::of(c"max_loops"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"100"),
                doc: string_view::of(c"largest --stress-runs value"),
            },
            ParamSpec {
                name: string_view::of(c"run_timeout_sec"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"30"),
                doc: string_view::of(c"a process is killed after this time"),
            },
            ParamSpec {
                name: string_view::of(c"per_signature"),
                type_: ParamSpecType::Number,
                default_value: string_view::of(c"1"),
                doc: string_view::of(c"searches per signature and session"),
            },
            ParamSpec {
                name: string_view::of(c"wrap"),
                type_: ParamSpecType::Bool,
                default_value: string_view::of(c"true"),
                doc: string_view::of(c"if the program throws an uncaught exception, wrap its statements in try/catch"),
            },
            ParamSpec {
                name: string_view::of(c"rules"),
                type_: ParamSpecType::Object,
                default_value: string_view::of(c"built-in"),
                doc: string_view::of(
                    c"[{\"frames\": [substrings], \"args\": \"extra d8 flags\"}, ...]: candidates from the crash stack",
                ),
            },
        ]));
    }

    #[inline]
    pub unsafe fn read(params: *const JsonValue, s: *mut FlagsStrategySettings, error: *mut string) -> bool {
        if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
            string::assign_str_2(error, c"amplify.params must be an object".as_ptr());
            return false;
        }
        if JsonValue::is_object(params) {
            let range = JsonValue::as_object(params);
            let mut begin = VectorStringPairJsonValue::begin(range);
            let end = VectorStringPairJsonValue::end(range);
            while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
                {
                    let parts = begin.deref();
                    let key = &raw const (*parts).first;
                    let mut specs = rt::room!(vector<ParamSpec, allocator<ParamSpec>>);
                    Self::specs(&raw mut specs);
                    let _specs = rt::guard(&raw mut specs);
                    if none_of_param_spec(
                        vector::<ParamSpec, allocator<ParamSpec>>::begin(&raw const specs),
                        vector::<ParamSpec, allocator<ParamSpec>>::end(&raw const specs),
                        move |p: *const ParamSpec| eq((*p).name, string::to_string_view(key)),
                    ) {
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"unknown amplify param \"".as_ptr(), key);
                                    t.live()
                                },
                                c"\" for strategy flags".as_ptr(),
                            );
                            string::assign_move(error, t_2.live());
                        }
                        return false;
                    }
                }
                __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
            }
        }
        (*s).budget_sec = JsonValue::get_number(params, string_view::of(c"budget_sec"), (*s).budget_sec);
        (*s).processes = JsonValue::get_int(params, string_view::of(c"processes"), (*s).processes as isize) as i32;
        (*s).min_hits = JsonValue::get_int(params, string_view::of(c"min_hits"), (*s).min_hits as isize) as i32;
        (*s).loop_time_sec = JsonValue::get_number(params, string_view::of(c"loop_time_sec"), (*s).loop_time_sec);
        (*s).max_loops = JsonValue::get_int(params, string_view::of(c"max_loops"), (*s).max_loops as isize) as i32;
        (*s).run_timeout_sec = JsonValue::get_number(params, string_view::of(c"run_timeout_sec"), (*s).run_timeout_sec);
        (*s).per_signature =
            JsonValue::get_int(params, string_view::of(c"per_signature"), (*s).per_signature as isize) as i32;
        (*s).wrap = JsonValue::get_bool(params, string_view::of(c"wrap"), (*s).wrap);
        let rules = JsonValue::get(params, string_view::of(c"rules"));
        if !JsonValue::is_null(rules) {
            if !JsonValue::is_array(rules) {
                string::assign_str_2(error, c"amplify.params.rules must be a list".as_ptr());
                return false;
            }
            vector::<Rule, allocator<Rule>>::clear_2(&raw mut (*s).rules);
            let range = JsonValue::as_array(rules);
            for rule in rt::each(
                vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
                vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
            ) {
                if !JsonValue::is_object(rule) || !JsonValue::is_array(JsonValue::get(rule, string_view::of(c"frames")))
                {
                    string::assign_str_2(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                rt::scoped!(Rule, r = Rule::new());
                {
                    rt::temp!(t, string);
                    JsonValue::get_string(
                        t.p(),
                        rule,
                        string_view::of(c"args"),
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    );
                    string::assign_move(&raw mut r.args, t.live());
                }
                let range_2 = JsonValue::as_array(JsonValue::get(rule, string_view::of(c"frames")));
                for frame in rt::each(
                    vector::<JsonValue, allocator<JsonValue>>::begin(range_2).__i,
                    vector::<JsonValue, allocator<JsonValue>>::end(range_2).__i,
                ) {
                    if JsonValue::is_string(frame) && !string::empty(JsonValue::as_string(frame)) {
                        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                            &raw mut r.frames,
                            JsonValue::as_string(frame),
                        );
                    }
                }
                if vector::<string, allocator<string>>::empty(&raw const r.frames) || string::empty(&raw const r.args) {
                    string::assign_str_2(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                vector::<Rule, allocator<Rule>>::push_back_move_6(&raw mut (*s).rules, &raw mut r);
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
            string::assign_str_2(error, c"amplify flags: need budget_sec > 0, 1 <= min_hits <= processes, loop_time_sec > 0, max_loops >= 2, run_timeout_sec > 0, per_signature >= 0".as_ptr());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn new(settings: *mut FlagsStrategySettings) -> Self {
        let mut this = Self { base: AmplifyStrategy::new(), s: FlagsStrategySettings::new_move(settings) };
        this.base.vptr = rt::table!(FLAGS_STRATEGY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { string_view::of(c"flags") }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { (*this).s.per_signature }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        *ret = JsonObject::new();
        let _o = rt::guard(ret);
        JsonObject::add_i32(
            JsonObject::add_i32(
                JsonObject::add_f64(ret, string_view::of(c"budget_sec"), (*this).s.budget_sec),
                string_view::of(c"processes"),
                (*this).s.processes,
            ),
            string_view::of(c"min_hits"),
            (*this).s.min_hits,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(ret, string_view::of(c"loop_time_sec"), (*this).s.loop_time_sec),
            string_view::of(c"max_loops"),
            (*this).s.max_loops,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(ret, string_view::of(c"run_timeout_sec"), (*this).s.run_timeout_sec),
            string_view::of(c"per_signature"),
            (*this).s.per_signature,
        );
        JsonObject::add_bool(ret, string_view::of(c"wrap"), (*this).s.wrap);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                ret,
                string_view::of(c"rules"),
                string::to_string_view({
                    rules_json(t.p(), &raw const (*this).s.rules);
                    t.live()
                }),
            );
        }
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn amplify(ret: *mut AmplifyResult, this: *mut Self, request: *const AmplifyRequest, rng: *mut Random) {
        *ret = AmplifyResult::new();
        let _result = rt::guard(ret);
        let clock = Stopwatch::new();
        let timeout_us: usize = rt::f64_to_usize((*this).s.run_timeout_sec * 1e6);
        rt::object!(VectorStringPairString, env = TargetOptions::plain_environment(&raw const (*request).target));
        let write = move |program: *const string| -> bool {
            let mut script = rt::room!(string);
            {
                rt::temp!(t, string);
                if string::empty(&raw const (*request).prelude) {
                    script = string::new_copy(program);
                } else {
                    add_copy_copy_str(t.p(), &raw const (*request).prelude, c"\n".as_ptr());
                    add_copy(&raw mut script, t.live(), program);
                }
            }
            let _script = rt::guard(&raw mut script);
            rt::scoped!(string, write_error = string::new());
            if !write_string_to_file(
                &raw const (*request).script_path,
                string::to_string_view(&raw const script),
                &raw mut write_error,
            ) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    add_copy(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_copy(t.p(), c"cannot write ".as_ptr(), &raw const (*request).script_path);
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_3.live()
                        },
                        &raw const write_error,
                    );
                    string::assign_move(&raw mut (*ret).note, t_2.live());
                }
                return false;
            }
            true
        };
        if !write(&raw const (*request).program) {
            core::mem::forget(_result);
            return;
        }
        // One plain run without extra flags: if the program ends with an
        // uncaught exception, d8 would end every --stress-runs loop after the
        // first run. Then the candidates run on the wrapped program.
        rt::scoped!(string, wrapped = string::new());
        if (*this).s.wrap {
            rt::scoped!(vector<string, allocator<string>>, args = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*request).target.args));
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                &raw mut args,
                &raw const (*request).script_path,
            );
            rt::object!(
                ProcessResult,
                probe =
                    run_process(&raw const (*request).target.executable, &raw const args, env, timeout_us, 256 * 1024)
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
                    rt::temp!(t, string);
                    wrap_in_try(t.p(), &raw const (*request).program);
                    string::assign_move(&raw mut wrapped, t.live());
                }
                if !string::empty(&raw const wrapped) && !write(&raw const wrapped) {
                    core::mem::forget(_result);
                    return;
                }
            }
        }
        // Candidates: the matching rules in their order, then the plain loop.
        rt::scoped!(vector<string, allocator<string>>, candidates = vector::<string, allocator<string>>::new());
        for rule in rt::each(
            vector::<Rule, allocator<Rule>>::begin_mut(&raw mut (*this).s.rules).__i,
            vector::<Rule, allocator<Rule>>::end_mut(&raw mut (*this).s.rules).__i,
        ) {
            for frame in rt::each(
                vector::<string, allocator<string>>::begin(&raw const (*rule).frames).__i,
                vector::<string, allocator<string>>::end(&raw const (*rule).frames).__i,
            ) {
                if string::find(&raw const (*request).stderr_text, frame, 0) != usize::MAX {
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                        &raw mut candidates,
                        &raw const (*rule).args,
                    );
                    break;
                }
            }
        }
        vector::<string, allocator<string>>::emplace_back_2(&raw mut candidates);
        let loops = stress_runs_for((*request).exec_time_us, (*this).s.loop_time_sec, (*this).s.max_loops);
        let budget_us: usize = rt::f64_to_usize((*this).s.budget_sec * 1e6);
        rt::scoped!(
            string,
            tried = string::with_s(
                if string::empty(&raw const wrapped) {
                    rt::EMPTY.as_ptr()
                } else {
                    c"program wrapped in try/catch; ".as_ptr()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        for extra in rt::each(
            vector::<string, allocator<string>>::begin_mut(&raw mut candidates).__i,
            vector::<string, allocator<string>>::end_mut(&raw mut candidates).__i,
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
                    rt::object!(vector<string, allocator<string>>, args = process_args(&raw const (*request).target.args, extra, loops, rng));
                    rt::scoped!(vector<string, allocator<string>>, with_script = vector::<string, allocator<string>>::new_copy_vector_2(args));
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                        &raw mut with_script,
                        &raw const (*request).script_path,
                    );
                    rt::object!(
                        ProcessResult,
                        run = run_process(
                            &raw const (*request).target.executable,
                            &raw const with_script,
                            env,
                            timeout_us,
                            256 * 1024
                        )
                    );
                    (*ret).total_processes = (*ret).total_processes.wrapping_add(1);
                    if !(*run).started {
                        {
                            rt::temp!(t, string);
                            add_str_copy(t.p(), c"cannot start d8: ".as_ptr(), &raw const (*run).error);
                            string::assign_move(&raw mut (*ret).note, t.live());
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
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"%s[%s]: %d/%d".as_ptr(),
                    rt::va!(
                        if string::empty(&raw const tried) || *string::back_mut(&raw mut tried) as u8 == b' ' {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"; ".as_ptr()
                        },
                        if string::empty(extra) { c"loop".as_ptr() } else { string::c_str(extra) },
                        hits,
                        runs
                    ),
                );
                string::add_assign(&raw mut tried, t.live());
            }
            if hits > (*ret).hits || (*ret).processes == 0 {
                (*ret).hits = hits;
                (*ret).processes = runs;
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    add(
                        t_4.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    if string::empty(extra) {
                                        *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                    } else {
                                        add_copy_copy_str(t.p(), extra, c" ".as_ptr());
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
                    string::assign_move(&raw mut (*ret).args, t_4.live());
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
        string::assign_str_str_2(&raw mut (*ret).note, &raw const tried);
        if (*ret).amplified {
            string::assign_str_str_2(&raw mut (*ret).program, &raw const wrapped); // empty if the program did not change
        }
        log(
            LogLevel::Info,
            LOG.p() as *const i8,
            c"%s after %d processes in %.0f s: %s".as_ptr(),
            rt::va!(
                if (*ret).amplified { c"amplified".as_ptr() } else { c"not amplified".as_ptr() },
                (*ret).total_processes,
                (*ret).time_sec,
                string::c_str(&raw const tried)
            ),
        );
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategyVtable {
    pub destroy: unsafe fn(*mut FlagsStrategy),
    pub delete: unsafe fn(*mut FlagsStrategy),
    pub name: unsafe fn(*const FlagsStrategy) -> string_view,
    pub amplify: unsafe fn(*mut AmplifyResult, *mut FlagsStrategy, *const AmplifyRequest, *mut Random),
    pub params: unsafe fn(*mut JsonObject, *const FlagsStrategy),
    pub per_signature: unsafe fn(*const FlagsStrategy) -> i32,
}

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

rt::forward!(FlagsStrategySettings as NewWithZone<*mut FlagsStrategySettings, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(FlagsStrategy as NewWithData<FlagsStrategySettings>: new(settings: *mut FlagsStrategySettings) -> Self = Self::new);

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
pub unsafe fn wrap_in_try(ret: *mut string, program: *const string) {
    rt::scoped!(ParseError, error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(string::to_string_view(program), &ParseOptions::new(), &raw mut error));
    if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>())
        || Tree::root(tree.arrow()).is_null()
    {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let root = Tree::root(tree.arrow());
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        head = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    for statement in rt::values(
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*root).body).__i,
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*root).body).__i,
    ) {
        let expression =
            Node::as_mut::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *mut Node)
                as *const ExpressionStatement;
        if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const body)
            && !expression.is_null()
            && (*expression).is_directive
        {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut head, statement); // the directive prologue stays in front
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut body, statement);
        }
    }
    if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const body) {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut head,
        try_(
            tree.get(),
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(&raw const body)).0,
            string_view::of(c"redline_exception"),
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement,
    );
    vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut (*root).body, &raw mut head);
    print(ret, root as *const Node, &PrintOptions::new());
}

/// Builds a strategy from its name and params; nullptr with a message if the
/// name or a parameter is unknown or out of range.
pub unsafe fn create_amplify_strategy(
    name: string_view,
    params: *const JsonValue,
    error: *mut string,
) -> unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>> {
    if name.empty() || eq(name, string_view::of(c"flags")) {
        rt::scoped!(FlagsStrategySettings, settings = FlagsStrategySettings::new());
        if !FlagsStrategy::read(params, &raw mut settings, error) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::from_unique_ptr::<
            unique_ptr<FlagsStrategy, default_delete<FlagsStrategy>>,
            FlagsStrategy,
        >(
            &mut rt::scoped(make_unique_with_args_move::<FlagsStrategySettings, FlagsStrategy>(&raw mut settings)).0,
        );
    }
    if eq(name, string_view::of(c"none")) {
        if JsonValue::is_object(params) && !VectorStringPairJsonValue::empty(JsonValue::as_object(params)) {
            string::assign_str_2(error, c"amplify strategy none takes no params".as_ptr());
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::from_unique_ptr::<
            unique_ptr<NoneStrategy, default_delete<NoneStrategy>>,
            NoneStrategy,
        >(
            &mut rt::scoped(make_unique::<NoneStrategy, unique_ptr<NoneStrategy, default_delete<NoneStrategy>>>(
                NoneStrategy::new(),
            ))
            .0,
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_str_string(
            t_3.p(),
            {
                add_str(t_2.p(), c"unknown amplify strategy \"".as_ptr(), {
                    *t.p() = string::with_t(name, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            },
            c"\" (known: flags, none)".as_ptr(),
        );
        string::assign_move(error, t_3.live());
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn amplify_strategies(ret: *mut vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>) {
    *ret = {
        rt::temp!(t, [AmplifyStrategyInfo; 2]);
        let a = t.p() as *mut AmplifyStrategyInfo;
        (*a).name = string_view::of(c"flags");
        (*a).doc = string_view::of(c"extra d8 flags from stack rules, then the plain loop; each candidate runs fresh processes with --stress-runs");
        FlagsStrategy::specs(&raw mut (*a).params);
        *a.add(1) = AmplifyStrategyInfo {
            name: string_view::of(c"none"),
            doc: string_view::of(c"the amplify step is off"),
            params: vector::<ParamSpec, allocator<ParamSpec>>::new(),
        };
        vector::<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>::from_initializer_list_initializer_list_2(
            initializer_list::<AmplifyStrategyInfo>::of(t.live()),
        )
    };
}
