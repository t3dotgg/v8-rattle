// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/amplifier.cc, experimental/redline/engine/amplifier.h

use std::marker::PhantomData;
use std::ptr;
use crate::copies::lib::istream::istream;
use crate::experimental::redline::base::file_util::write_string_to_file;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::core_::ast_builder::try_;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{ParamSpec, ParamSpecType};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{ExpressionStatement, Statement};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::{clamp, none_of};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    NewWithData, allocator, default_delete, eq_unique_ptr, make_unique, make_unique_with_args_3, unique_ptr,
};
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringPairString, vector};
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::sstream::istringstream;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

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
    pub stopping: function_3<bool>,
}

impl AmplifyRequest {
    #[inline]
    pub unsafe fn construct(&self) {
        self.target.construct();
        self.m().program = string::new();
        self.m().prelude = string::new();
        self.m().script_path = string::new();
        self.m().signature = CrashSignature::new();
        self.m().stderr_text = string::new();
        self.m().exec_time_us = 0;
        self.m().stopping = function_3::<bool>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.stopping.destroy();
        self.stderr_text.destroy();
        self.signature.destroy();
        self.script_path.destroy();
        self.prelude.destroy();
        self.program.destroy();
        self.target.destroy();
    }
}

impl rt::Destroy for AmplifyRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyRequest) { AmplifyRequest::destroy(&*this) }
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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().amplified = other.amplified;
        self.args.assign_move(other.args.p());
        self.m().hits = other.hits;
        self.m().processes = other.processes;
        self.m().total_processes = other.total_processes;
        self.m().time_sec = other.time_sec;
        self.note.assign_move(other.note.p());
        self.program.assign_move(other.program.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.program.destroy();
        self.note.destroy();
        self.args.destroy();
    }
}

impl rt::Destroy for AmplifyResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyResult) { AmplifyResult::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategy {
    pub vptr: Ptr<rt::Table>,
}

impl AmplifyStrategy {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(AMPLIFY_STRATEGY_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AmplifyStrategyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn amplify(&self, ret: Ptr<AmplifyResult>, request: Ptr<AmplifyRequest>, rng: Ptr<Random>) {
        ((*self.p().cast::<Ptr<AmplifyStrategyVtable>>()).amplify)(ret.raw(), self.p().raw(), request.raw(), rng.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_per_signature(&self) -> i32 {
        ((*self.p().cast::<Ptr<AmplifyStrategyVtable>>()).per_signature)(self.p().raw())
    }

    /// How many times the step may run for one signature in one session.
    #[inline]
    pub unsafe fn per_signature(&self) -> i32 { 1 }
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
    type_info: ptr::null(),
    slots: AmplifyStrategyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| rt::pure_virtual(),
        amplify: |p0, p1, p2, p3| rt::pure_virtual(),
        params: |p0, p1| rt::pure_virtual(),
        per_signature: |p0| unsafe { (*p0).per_signature() },
    },
},));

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { name: other.name, doc: other.doc, params: vector::new_copy(other.params.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.params.destroy(); }
}

rt::forward!(AmplifyStrategyInfo as NewWithZone<Ptr<AmplifyStrategyInfo>, false, (), (), (), false>: new(other: Ptr<AmplifyStrategyInfo>) -> Self = Self::new_copy);

impl rt::Destroy for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::destroy(&*this) }
}

pub static LOG: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"amplify"));

pub unsafe fn split_args(ret: Ptr<vector<string, allocator<string>>>, text: Ptr<string>) {
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    rt::object!(stream = istringstream::construct_copy(text, ios_base::IN));
    rt::scoped!(string, piece = string::new());
    while rt::virtual_base::<istream, ios>(shr(stream.cast(), piece.p()), -3).to_bool() {
        ret.push_back_copy_3(piece.p());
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
    pub unsafe fn new() -> Self { Self { frames: vector::new(), args: string::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { frames: vector::new_move(other.frames.p()), args: string::new_move(other.args.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { frames: vector::new_copy_vector(other.frames.p()), args: string::new_copy(other.args.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.args.destroy();
        self.frames.destroy_2();
    }
}

rt::forward!(Rule as NewWithZone<Ptr<Rule>, false, (), (), (), false>: new(other: Ptr<Rule>) -> Self = Self::new_copy);

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::destroy(&*this) }
}

pub unsafe fn default_rules(ret: Ptr<vector<Rule, allocator<Rule>>>) {
    *ret.m() = {
        vector::from_initializer_list_initializer_list(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule {
                    frames: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"HandleProfilerSignal".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"CpuSampler".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"TickSample".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    )),
                    args: string::with_value(
                        c"--cpu-profiler --cpu-profiler-sampling-interval=10".p(),
                        rt::zeroed!(allocator<i8>),
                    ),
                },
                Rule {
                    frames: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"MarkCompactCollector".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"Scavenger".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"ConcurrentMarking".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"Sweeper".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    )),
                    args: string::with_value(c"--stress-compaction".p(), rt::zeroed!(allocator<i8>)),
                },
            ])
            .0,
        ))
    };
}

pub unsafe fn rules_json(ret: Ptr<string>, rules: Ptr<vector<Rule, allocator<Rule>>>) {
    rt::scoped!(string, out = string::with_value(c"[".p(), rt::zeroed!(allocator<i8>)));
    let mut i: usize = 0;
    while i < rules.size() {
        {
            rt::scoped!(JsonObject, o = JsonObject::new());
            o.add_array_string(string_view::of(c"frames"), rules.index(i).frames.p());
            o.add(string_view::of(c"args"), rules.index(i).args.to_basic_string_view());
            rt::temp!(t, string);
            rt::object!(
                string,
                t_2 = add_str(if i > 0 { c",".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }, {
                    o.to_string(t.p());
                    t.live()
                })
            );
            out.add_assign(t_2);
        }
        i += 1;
    }
    add_string_copy(ret, out.p(), c"]".p());
}

/// The session's flags with a new --random-seed (appended if absent), then
/// the candidate's flags, then --stress-runs.
pub unsafe fn process_args(
    ret: Ptr<vector<string, allocator<string>>>,
    base: Ptr<vector<string, allocator<string>>>,
    extra: Ptr<string>,
    stress_runs: i32,
    rng: Ptr<Random>,
) {
    let mut seed = rt::room!(string);
    {
        rt::temp!(t, string);
        to_string_usize(t.p().raw(), 1usize.wrapping_add(rng.index(2000000000)));
        add_str(seed.p(), c"--random-seed=".p(), t.live());
    }
    let _seed = rt::guard(seed.p());
    *ret.m() = vector::new();
    let _args = rt::guard(ret);
    let mut seeded = false;
    for arg in rt::each(base.begin().__i, base.end().__i) {
        if arg.starts_with_str(c"--random-seed=".p()) || arg.starts_with_str(c"--random_seed=".p()) {
            ret.push_back_copy_3(seed.p());
            seeded = true;
        } else if !arg.starts_with_str(c"--stress-runs=".p()) && !arg.starts_with_str(c"--stress_runs=".p()) {
            ret.push_back_copy_3(arg);
        }
    }
    if !seeded {
        ret.push_back_copy_3(seed.p());
    }
    {
        rt::object!(vector<string, allocator<string>>, range = split_args(extra));
        for arg in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            ret.push_back(arg);
        }
    }
    {
        rt::temp!(t, string);
        to_string(t.p().raw(), stress_runs);
        rt::object!(string, t_2 = add_str(c"--stress-runs=".p(), t.live()));
        ret.push_back(t_2);
    }
    core::mem::forget(_args);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategy {
    pub base: AmplifyStrategy,
}

rt::derives!(NoneStrategy, base: AmplifyStrategy);

impl NoneStrategy {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AmplifyStrategy::new() };
        this.vptr = Ptr::new(rt::table!(NONE_STRATEGY_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NoneStrategyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { AmplifyStrategy::destroy(self); }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"none") }

    #[inline]
    pub unsafe fn amplify(&self, ret: Ptr<AmplifyResult>, p1: Ptr<AmplifyRequest>, p2: Ptr<Random>) {
        *ret.m() = AmplifyResult::new();
        let _r = rt::guard(ret);
        ret.note.assign_str_2(c"amplify strategy none".p());
        core::mem::forget(_r);
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) { *ret.m() = JsonObject::new(); }

    #[inline]
    pub unsafe fn per_signature(&self) -> i32 { 0 }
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
    type_info: ptr::null(),
    slots: NoneStrategyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        amplify: |p0, p1, p2, p3| unsafe { (*p1).amplify(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
        per_signature: |p0| unsafe { (*p0).per_signature() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy {
    pub base: AmplifyStrategy,
    pub s: FlagsStrategySettings,
}

rt::derives!(FlagsStrategy, base: AmplifyStrategy);

impl FlagsStrategy {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FlagsStrategyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.s.destroy();
        AmplifyStrategy::destroy(self);
    }
}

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
    unsafe fn destroy(this: *mut FlagsStrategySettings) { FlagsStrategySettings::destroy(&*this) }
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
        default_rules(this.rules.p());
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            budget_sec: other.budget_sec,
            processes: other.processes,
            min_hits: other.min_hits,
            loop_time_sec: other.loop_time_sec,
            max_loops: other.max_loops,
            run_timeout_sec: other.run_timeout_sec,
            per_signature: other.per_signature,
            wrap: other.wrap,
            rules: vector::new_move(other.rules.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.rules.destroy_2(); }
}

impl FlagsStrategy {
    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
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
    pub unsafe fn read(params: Ptr<JsonValue>, s: Ptr<FlagsStrategySettings>, error: Ptr<string>) -> bool {
        if !(*params).is_null() && !params.is_object() {
            error.assign_str_2(c"amplify.params must be an object".p());
            return false;
        }
        if params.is_object() {
            let range = params.as_object();
            let begin = range.begin();
            let end = range.end();
            while !eq_wrap_iter(begin, end) {
                {
                    let parts = begin.deref();
                    let key = parts.first.p();
                    rt::object!(vector<ParamSpec, allocator<ParamSpec>>, mut specs = Self::specs());
                    if none_of(specs.begin(), specs.end(), move |p: Ptr<ParamSpec>| {
                        eq(p.name, key.to_basic_string_view())
                    }) {
                        {
                            rt::object!(string, t = add_str_copy(c"unknown amplify param \"".p(), key));
                            rt::object!(string, t_2 = add_string(t, c"\" for strategy flags".p()));
                            error.assign_move(t_2);
                        }
                        return false;
                    }
                }
                begin.inc();
            }
        }
        s.m().budget_sec = params.get_number(string_view::of(c"budget_sec"), s.budget_sec);
        s.m().processes = params.get_int(string_view::of(c"processes"), s.processes as isize) as i32;
        s.m().min_hits = params.get_int(string_view::of(c"min_hits"), s.min_hits as isize) as i32;
        s.m().loop_time_sec = params.get_number(string_view::of(c"loop_time_sec"), s.loop_time_sec);
        s.m().max_loops = params.get_int(string_view::of(c"max_loops"), s.max_loops as isize) as i32;
        s.m().run_timeout_sec = params.get_number(string_view::of(c"run_timeout_sec"), s.run_timeout_sec);
        s.m().per_signature = params.get_int(string_view::of(c"per_signature"), s.per_signature as isize) as i32;
        s.m().wrap = params.get_bool(string_view::of(c"wrap"), s.wrap);
        let rules = params.get(string_view::of(c"rules"));
        if !(*rules).is_null() {
            if !rules.is_array() {
                error.assign_str_2(c"amplify.params.rules must be a list".p());
                return false;
            }
            s.rules.clear_2();
            let range = rules.as_array();
            for rule in rt::each(range.begin().__i, range.end().__i) {
                if !rule.is_object() || !rule.get(string_view::of(c"frames")).is_array() {
                    error.assign_str_2(c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".p());
                    return false;
                }
                rt::scoped!(Rule, r = Rule::new());
                {
                    rt::object!(
                        string,
                        t = rule.get_string(
                            string_view::of(c"args"),
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
                        )
                    );
                    r.args.assign_move(t);
                }
                let range_2 = rule.get(string_view::of(c"frames")).as_array();
                for frame in rt::each(range_2.begin().__i, range_2.end().__i) {
                    if frame.is_string() && !frame.as_string().empty() {
                        r.frames.push_back_copy_3(frame.as_string());
                    }
                }
                if r.frames.empty() || r.args.empty() {
                    error.assign_str_2(c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".p());
                    return false;
                }
                s.rules.push_back_move_2(r.p());
            }
        }
        if s.budget_sec <= 0.0
            || s.processes < 1
            || s.min_hits < 1
            || s.min_hits > s.processes
            || s.loop_time_sec <= 0.0
            || s.max_loops < 2
            || s.run_timeout_sec <= 0.0
            || s.per_signature < 0
        {
            error.assign_str_2(c"amplify flags: need budget_sec > 0, 1 <= min_hits <= processes, loop_time_sec > 0, max_loops >= 2, run_timeout_sec > 0, per_signature >= 0".p());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn new(settings: Ptr<FlagsStrategySettings>) -> Self {
        let mut this = Self { base: AmplifyStrategy::new(), s: FlagsStrategySettings::new_move(settings) };
        this.vptr = Ptr::new(rt::table!(FLAGS_STRATEGY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view { string_view::of(c"flags") }

    #[inline]
    pub unsafe fn per_signature(&self) -> i32 { self.s.per_signature }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        *ret.m() = JsonObject::new();
        let _o = rt::guard(ret);
        (*(*(*ret).add_f64(string_view::of(c"budget_sec"), self.s.budget_sec))
            .add_i32(string_view::of(c"processes"), self.s.processes))
        .add_i32(string_view::of(c"min_hits"), self.s.min_hits);
        (*(*ret).add_f64(string_view::of(c"loop_time_sec"), self.s.loop_time_sec))
            .add_i32(string_view::of(c"max_loops"), self.s.max_loops);
        (*(*ret).add_f64(string_view::of(c"run_timeout_sec"), self.s.run_timeout_sec))
            .add_i32(string_view::of(c"per_signature"), self.s.per_signature);
        (*ret).add_bool(string_view::of(c"wrap"), self.s.wrap);
        {
            let a = string_view::of(c"rules");
            rt::object!(string, t = rules_json(self.s.rules.p()));
            ret.add_raw(a, t.to_basic_string_view());
        }
        core::mem::forget(_o);
    }

    #[inline]
    pub unsafe fn amplify(&self, ret: Ptr<AmplifyResult>, request: Ptr<AmplifyRequest>, rng: Ptr<Random>) {
        *ret.m() = AmplifyResult::new();
        let _result = rt::guard(ret);
        let clock = Stopwatch::new();
        let timeout_us: usize = rt::f64_to_usize(self.s.run_timeout_sec * 1e6);
        rt::object!(VectorStringPairString, env = request.target.plain_environment());
        let write = move |program: Ptr<string>| -> bool {
            let mut script = rt::room!(string);
            if request.prelude.empty() {
                script = string::new_copy(program);
            } else {
                rt::object!(string, t = add_string_copy(request.prelude.p(), c"\n".p()));
                add_string_string_copy(script.p(), t, program);
            }
            let _script = rt::guard(script.p());
            rt::scoped!(string, write_error = string::new());
            if !write_string_to_file(request.script_path.p(), script.to_basic_string_view(), write_error.p()) {
                {
                    rt::object!(string, t = add_str_copy(c"cannot write ".p(), request.script_path.p()));
                    rt::object!(string, t_3 = add_string(t, c": ".p()));
                    rt::object!(string, t_2 = add_string_string_copy(t_3, write_error.p()));
                    ret.note.assign_move(t_2);
                }
                return false;
            }
            true
        };
        if !write(request.program.p()) {
            core::mem::forget(_result);
            return;
        }
        // One plain run without extra flags: if the program ends with an
        // uncaught exception, d8 would end every --stress-runs loop after the
        // first run. Then the candidates run on the wrapped program.
        rt::scoped!(string, wrapped = string::new());
        if self.s.wrap {
            rt::scoped!(vector<string, allocator<string>>, args = vector::new_copy_vector(request.target.args.p()));
            args.push_back_copy_3(request.script_path.p());
            rt::object!(
                ProcessResult,
                probe = run_process(request.target.executable.p(), args.p(), env, timeout_us, 256 * 1024)
            );
            ret.m().total_processes = ret.total_processes.wrapping_add(1);
            let throws = probe.started && !probe.timed_out && probe.signal == 0 && probe.exit_code != 0 && {
                rt::object!(t = CrashSignature::from_output(probe.signal, probe.exit_code, probe.stderr_text.p()));
                !(*t).eq(request.signature.p())
            };
            if throws {
                {
                    rt::object!(string, t = wrap_in_try(request.program.p()));
                    wrapped.assign_move(t);
                }
                if !wrapped.empty() && !write(wrapped.p()) {
                    core::mem::forget(_result);
                    return;
                }
            }
        }
        // Candidates: the matching rules in their order, then the plain loop.
        rt::scoped!(vector<string, allocator<string>>, candidates = vector::<string, allocator<string>>::new());
        for rule in rt::each(self.s.rules.begin_mut().__i, self.s.rules.end_mut().__i) {
            for frame in rt::each(rule.frames.begin().__i, rule.frames.end().__i) {
                if request.stderr_text.find(frame, 0) != usize::MAX {
                    candidates.push_back_copy_3(rule.args.p());
                    break;
                }
            }
        }
        candidates.emplace_back();
        let loops = stress_runs_for(request.exec_time_us, self.s.loop_time_sec, self.s.max_loops);
        let budget_us: usize = rt::f64_to_usize(self.s.budget_sec * 1e6);
        rt::scoped!(
            string,
            tried = string::with_value(
                if wrapped.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c"program wrapped in try/catch; ".p() },
                rt::zeroed!(allocator<i8>)
            )
        );
        for extra in rt::each(candidates.begin_mut().__i, candidates.end_mut().__i) {
            let mut hits: i32 = 0;
            let mut runs: i32 = 0;
            while runs < self.s.processes {
                {
                    if clock.elapsed_us() > budget_us || (request.stopping.to_bool() && request.stopping.call()) {
                        break;
                    }
                    // Stop when this candidate can no longer reach min_hits.
                    if hits.wrapping_add(self.s.processes.wrapping_sub(runs)) < self.s.min_hits {
                        break;
                    }
                    rt::object!(vector<string, allocator<string>>, args = process_args(request.target.args.p(), extra, loops, rng));
                    rt::scoped!(vector<string, allocator<string>>, with_script = vector::new_copy_vector(args));
                    with_script.push_back_copy_3(request.script_path.p());
                    rt::object!(
                        ProcessResult,
                        run = run_process(request.target.executable.p(), with_script.p(), env, timeout_us, 256 * 1024)
                    );
                    ret.m().total_processes = ret.total_processes.wrapping_add(1);
                    if !run.started {
                        {
                            rt::object!(string, t = add_str_copy(c"cannot start d8: ".p(), run.error.p()));
                            ret.note.assign_move(t);
                        }
                        core::mem::forget(_result);
                        return;
                    }
                    if !run.timed_out && {
                        rt::object!(t = CrashSignature::from_output(run.signal, run.exit_code, run.stderr_text.p()));
                        (*t).eq(request.signature.p())
                    } {
                        hits = hits.wrapping_add(1);
                    }
                }
                runs += 1;
            }
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"%s[%s]: %d/%d".p(),
                        rt::va!(
                            if tried.empty() || *tried.back_mut() as u8 == b' ' {
                                Ptr::new(rt::EMPTY.as_ptr())
                            } else {
                                c"; ".p()
                            },
                            if extra.empty() { c"loop".p() } else { extra.c_str() },
                            hits,
                            runs
                        )
                    )
                );
                tried.add_assign(t);
            }
            if hits > ret.hits || ret.processes == 0 {
                ret.m().hits = hits;
                ret.m().processes = runs;
                rt::temp!(t, string);
                if extra.empty() {
                    *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                } else {
                    add_string_copy(t.p(), extra, c" ".p());
                }
                rt::object!(string, t_2 = add_string(t.live(), c"--stress-runs=".p()));
                rt::temp!(t_3, string);
                rt::object!(
                    string,
                    t_4 = add_string_string(t_2, {
                        to_string(t_3.p().raw(), loops);
                        t_3.live()
                    })
                );
                ret.args.assign_move(t_4);
            }
            if hits >= self.s.min_hits {
                ret.m().amplified = true;
                break;
            }
            if clock.elapsed_us() > budget_us || (request.stopping.to_bool() && request.stopping.call()) {
                break;
            }
        }
        ret.m().time_sec = clock.elapsed_us() as f64 / 1e6;
        ret.note.assign_str_str_2(tried.p());
        if ret.amplified {
            ret.program.assign_str_str_2(wrapped.p()); // empty if the program did not change
        }
        log(
            LogLevel::Info,
            LOG.p().cast(),
            c"%s after %d processes in %.0f s: %s".p(),
            rt::va!(
                if ret.amplified { c"amplified".p() } else { c"not amplified".p() },
                ret.total_processes,
                ret.time_sec,
                tried.c_str()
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
    type_info: ptr::null(),
    slots: FlagsStrategyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name() },
        amplify: |p0, p1, p2, p3| unsafe { (*p1).amplify(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
        params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
        per_signature: |p0| unsafe { (*p0).per_signature() },
    },
},));

rt::forward!(FlagsStrategySettings as NewWithZone<Ptr<FlagsStrategySettings>, false, (), (), (), false>: new(other: Ptr<FlagsStrategySettings>) -> Self = Self::new_move);
rt::forward!(FlagsStrategy as NewWithData<FlagsStrategySettings>: new(settings: Ptr<FlagsStrategySettings>) -> Self = Self::new);

/// The --stress-runs count for one process: about loop_time_sec of runs,
/// between 2 and max_loops.
pub unsafe fn stress_runs_for(exec_time_us: usize, loop_time_sec: f64, max_loops: i32) -> i32 {
    let one: f64 = rt::max(exec_time_us as f64, 1000.0f64);
    let n = loop_time_sec * 1e6 / one;
    rt::f64_to_i32(*clamp(n.p(), Ptr::to(&mut 2.0), Ptr::to(&mut (max_loops as f64))))
}

/// `program` with its statements inside try { ... } catch (e) {} (a directive
/// prologue stays in front), so that an uncaught exception does not end a
/// --stress-runs loop. Empty if the program does not parse or is empty.
pub unsafe fn wrap_in_try(ret: Ptr<string>, program: Ptr<string>) {
    rt::scoped!(ParseError, error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(program.to_basic_string_view(), Ptr::to(&mut ParseOptions::new()), error.p()));
    if eq_unique_ptr(tree, Ptr::null()) || tree.root().is_null() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let root = tree.root();
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        head = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    for statement in rt::values(root.body.begin_mut().__i, root.body.end_mut().__i) {
        let expression = statement.as_mut::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
        if body.empty() && !expression.is_null() && expression.is_directive {
            head.push_back_copy(statement); // the directive prologue stays in front
        } else {
            body.push_back_copy(statement);
        }
    }
    if body.empty() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    head.push_back_move(
        try_(
            tree.get(),
            Ptr::to(&mut rt::scoped(vector::new_copy(body.p())).0),
            string_view::of(c"redline_exception"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast(),
    );
    root.body.assign_move(head.p());
    print(ret, root.cast(), Ptr::to(&mut PrintOptions::new()));
}

/// Builds a strategy from its name and params; nullptr with a message if the
/// name or a parameter is unknown or out of range.
pub unsafe fn create_amplify_strategy(
    name: string_view,
    params: Ptr<JsonValue>,
    error: Ptr<string>,
) -> unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>> {
    if name.empty() || eq(name, string_view::of(c"flags")) {
        rt::scoped!(FlagsStrategySettings, settings = FlagsStrategySettings::new());
        if !FlagsStrategy::read(params, settings.p(), error) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        return unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_3::<FlagsStrategy, _>(settings.p())).0,
        ));
    }
    if eq(name, string_view::of(c"none")) {
        if params.is_object() && !params.as_object().empty() {
            error.assign_str_2(c"amplify strategy none takes no params".p());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        return unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<NoneStrategy, default_delete<NoneStrategy>>>(
                NoneStrategy::new(),
            ))
            .0,
        ));
    }
    {
        rt::scoped!(string, t = string::with_string_view(name, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_str(c"unknown amplify strategy \"".p(), t.p()));
        rt::object!(string, t_3 = add_string(t_2, c"\" (known: flags, none)".p()));
        error.assign_move(t_3);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn amplify_strategies(ret: Ptr<vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>>) {
    *ret.m() = {
        rt::temp!(t, [AmplifyStrategyInfo; 2]);
        let a = t.p().cast::<AmplifyStrategyInfo>();
        a.m().name = string_view::of(c"flags");
        a.m().doc = string_view::of(c"extra d8 flags from stack rules, then the plain loop; each candidate runs fresh processes with --stress-runs");
        FlagsStrategy::specs(a.params.p());
        *a.add(1).m() = AmplifyStrategyInfo {
            name: string_view::of(c"none"),
            doc: string_view::of(c"the amplify step is off"),
            params: vector::new(),
        };
        vector::from_initializer_list_initializer_list(initializer_list::<AmplifyStrategyInfo>::of(t.live().raw()))
    };
}
