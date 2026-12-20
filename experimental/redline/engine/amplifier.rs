// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/amplifier.cc, experimental/redline/engine/amplifier.h

use crate::experimental::redline::base::file_util::WriteStringToFile;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::copies::lib::__algorithm::none_of::none_of_82ff;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_string_JsonValue_ptr, op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_FlagsStrategy_Settings_0, make_unique_NoneStrategy_0, op_eq_Tree_default_delete_Tree,
    unique_ptr_AmplifyStrategy,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    get_0_string_JsonValue, get_1_string_JsonValue, pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_AmplifyStrategyInfo, vector_JsonValue, vector_ParamSpec, vector_Rule, vector_Statement_ptr,
    vector_pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_AmplifyStrategyInfo, initializer_list_ParamSpec, initializer_list_Rule,
};
use crate::experimental::redline::core_::ast_builder::Try;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{ParamSpec, param_spec_type};
use crate::experimental::redline::engine::crash::CrashSignature;
use crate::experimental::redline::exec::process_run::{ProcessResult, RunProcess};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{ExpressionStatement, Node, Statement};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_d717d;
use crate::src::copies::lib::istream::op_shr_i8_char_traits_i8_allocator_i8;
use crate::src::copies::lib::sstream::istringstream;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};

pub static kLog: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"amplify"));

pub unsafe fn SplitArgs(ret: *mut vector_string, text: *const string) {
    *ret = vector_string::__Cr_new_5aa64();
    let _out = rt::guard(ret);
    rt::large!(stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(stream, text, ios_base::in_);
    let _stream = rt::guard(stream);
    let mut piece = rt::room!(string);
    string::ctor(&raw mut piece);
    let _piece = rt::guard(&raw mut piece);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        op_shr_i8_char_traits_i8_allocator_i8(stream as *mut istream, &raw mut piece),
        -3,
    )) {
        vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const piece);
    }
    _out.forget();
}

// A stack rule: if one of `frames` occurs in the crash output, try `args`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub frames: vector_string,
    pub args: string,
}

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::dtor(this) }
}

impl Rule {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).frames = vector_string::__Cr_new_5aa64();
        string::ctor(&raw mut (*this).args);
    }

    #[inline]
    pub unsafe fn local_ctor_Rule_ref_5b682(this: *mut Self, p1: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).frames, &raw const (*p1).frames);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).args, &raw const (*p1).args);
    }

    #[inline]
    pub unsafe fn local_ctor_Rule_ref_79449(this: *mut Self, p1: *mut Self) {
        (*this).frames = vector_string::__Cr_new_vector_string_ref_d24a5(&raw mut (*p1).frames);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).args, &raw mut (*p1).args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).args);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).frames);
    }
}

pub unsafe fn DefaultRules(ret: *mut vector_Rule) {
    {
        rt::temp!(t_3, [string; 3]);
        rt::temp!(t_6, [string; 4]);
        rt::temp!(t_1, [Rule; 2]);
        let a_2 = t_1.p() as *mut Rule;
        let a_4 = t_3.p() as *mut string;
        string::ctor_0(a_4, c"HandleProfilerSignal".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(1), c"CpuSampler".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(2), c"TickSample".as_ptr(), rt::zeroed!(allocator_i8));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*a_2).frames,
            initializer_list_string { __begin_: t_3.live() as *const string, __size_: 3 },
        );
        string::ctor_0(
            &raw mut (*a_2).args,
            c"--cpu-profiler --cpu-profiler-sampling-interval=10".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let v_5 = a_2.add(1);
        let a_7 = t_6.p() as *mut string;
        string::ctor_0(a_7, c"MarkCompactCollector".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_7.add(1), c"Scavenger".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_7.add(2), c"ConcurrentMarking".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_7.add(3), c"Sweeper".as_ptr(), rt::zeroed!(allocator_i8));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*v_5).frames,
            initializer_list_string { __begin_: t_6.live() as *const string, __size_: 4 },
        );
        string::ctor_0(&raw mut (*v_5).args, c"--stress-compaction".as_ptr(), rt::zeroed!(allocator_i8));
        vector_Rule::ctor(ret, initializer_list_Rule { __begin_: t_1.live() as *const Rule, __size_: 2 });
    }
}

pub unsafe fn RulesJson(ret: *mut string, rules: *const vector_Rule) {
    let mut out = rt::room!(string);
    string::ctor_0(&raw mut out, c"[".as_ptr(), rt::zeroed!(allocator_i8));
    let _out = rt::guard(&raw mut out);
    let mut i: usize = 0;
    while i < vector_Rule::size(rules) {
        {
            let mut o = rt::room!(JsonObject);
            JsonObject::ctor(&raw mut o);
            let _o = rt::guard(&raw mut o);
            JsonObject::AddArray_vector_string_ref(
                &raw mut o,
                string_view { __data_: c"frames".as_ptr(), __size_: 6 },
                &raw const (*vector_Rule::op_index(rules, i)).frames,
            );
            JsonObject::Add_string_view(
                &raw mut o,
                string_view { __data_: c"args".as_ptr(), __size_: 4 },
                string::to_string_view(&raw const (*vector_Rule::op_index(rules, i)).args),
            );
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(
                    t_1.p(),
                    if i > 0 { c",".as_ptr() } else { rt::EMPTY.as_ptr() },
                    {
                        JsonObject::ToString(t_2.p(), &raw const o);
                        t_2.live()
                    },
                );
                string::op_add_assign_string_ref(&raw mut out, t_1.live())
            };
        }
        i = i.wrapping_add(1);
    }
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, &raw const out, c"]".as_ptr());
}

// The session's flags with a new --random-seed (appended if absent), then
// the candidate's flags, then --stress-runs.
pub unsafe fn ProcessArgs(
    ret: *mut vector_string,
    base: *const vector_string,
    extra: *const string,
    stress_runs: i32,
    rng: *mut Random,
) {
    let mut seed = rt::room!(string);
    {
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut seed, c"--random-seed=".as_ptr(), {
            to_string_usize(t_1.p(), 1usize.wrapping_add(Random::Index(rng, 2000000000)));
            t_1.live()
        });
    }
    let _seed = rt::guard(&raw mut seed);
    *ret = vector_string::__Cr_new_5aa64();
    let _args = rt::guard(ret);
    let mut seeded: bool = false;
    for arg in
        rt::each(vector_string::__Cr_begin_const_912fb(base).__i_, vector_string::__Cr_end_const_a4519(base).__i_)
    {
        if string::starts_with(arg, c"--random-seed=".as_ptr()) || string::starts_with(arg, c"--random_seed=".as_ptr())
        {
            vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const seed);
            seeded = true;
        } else if !string::starts_with(arg, c"--stress-runs=".as_ptr())
            && !string::starts_with(arg, c"--stress_runs=".as_ptr())
        {
            vector_string::__Cr_push_back_string_ref_ccded(ret, arg);
        }
    }
    if !seeded {
        vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const seed);
    }
    {
        let mut range_2 = rt::room!(vector_string);
        SplitArgs(&raw mut range_2, extra);
        let ___range2 = rt::guard(&raw mut range_2);
        for arg in rt::each(
            vector_string::__Cr_begin_03773(&raw mut range_2).__i_,
            vector_string::__Cr_end_a9b74(&raw mut range_2).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_206d1(ret, arg);
        }
    }
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"--stress-runs=".as_ptr(), {
            to_string_i32(t_3.p(), stress_runs);
            t_3.live()
        });
        vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
    }
    _args.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategy {
    pub base: AmplifyStrategy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoneStrategy_vtable {
    pub destroy: unsafe fn(*mut NoneStrategy),
    pub delete: unsafe fn(*mut NoneStrategy),
    pub name: unsafe fn(*const NoneStrategy) -> string_view,
    pub Amplify: unsafe fn(*mut AmplifyResult, *mut NoneStrategy, *const AmplifyRequest, *mut Random),
    pub Params: unsafe fn(*mut JsonObject, *const NoneStrategy),
    pub per_signature: unsafe fn(*const NoneStrategy) -> i32,
}

pub static NoneStrategy_VTABLE: rt::Const<(rt::VTable<NoneStrategy_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoneStrategy_vtable {
        destroy: NoneStrategy::dtor,
        delete: |p0| unsafe {
            NoneStrategy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: NoneStrategy::name,
        Amplify: NoneStrategy::Amplify,
        Params: NoneStrategy::Params,
        per_signature: NoneStrategy::per_signature,
    },
},));

impl NoneStrategy {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AmplifyStrategy::new() };
        this.base.vptr = &raw const NoneStrategy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AmplifyStrategy::dtor(this as *mut AmplifyStrategy); }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { string_view { __data_: c"none".as_ptr(), __size_: 4 } }

    #[inline]
    pub unsafe fn Amplify(ret: *mut AmplifyResult, this: *mut Self, p1: *const AmplifyRequest, p2: *mut Random) {
        AmplifyResult::ctor(ret);
        let _r = rt::guard(ret);
        string::op_assign_i8_ptr(&raw mut (*ret).note, c"amplify strategy none".as_ptr());
        _r.forget();
    }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) { JsonObject::ctor(ret); }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy {
    pub base: AmplifyStrategy,
    pub s_: FlagsStrategy_Settings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy_vtable {
    pub destroy: unsafe fn(*mut FlagsStrategy),
    pub delete: unsafe fn(*mut FlagsStrategy),
    pub name: unsafe fn(*const FlagsStrategy) -> string_view,
    pub Amplify: unsafe fn(*mut AmplifyResult, *mut FlagsStrategy, *const AmplifyRequest, *mut Random),
    pub Params: unsafe fn(*mut JsonObject, *const FlagsStrategy),
    pub per_signature: unsafe fn(*const FlagsStrategy) -> i32,
}

pub static FlagsStrategy_VTABLE: rt::Const<(rt::VTable<FlagsStrategy_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlagsStrategy_vtable {
        destroy: FlagsStrategy::dtor,
        delete: |p0| unsafe {
            FlagsStrategy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: FlagsStrategy::name,
        Amplify: FlagsStrategy::Amplify,
        Params: FlagsStrategy::Params,
        per_signature: FlagsStrategy::per_signature,
    },
},));

impl FlagsStrategy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagsStrategy_Settings::dtor(&raw mut (*this).s_);
        AmplifyStrategy::dtor(this as *mut AmplifyStrategy);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy_Settings {
    pub budget_sec: f64,
    pub processes: i32,
    pub min_hits: i32,
    pub loop_time_sec: f64,
    pub max_loops: i32,
    pub run_timeout_sec: f64,
    pub per_signature: i32,
    pub wrap: bool,
    pub rules: vector_Rule,
}

impl rt::Destroy for FlagsStrategy_Settings {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagsStrategy_Settings) { FlagsStrategy_Settings::dtor(this) }
}

impl FlagsStrategy_Settings {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            budget_sec: (*p1).budget_sec,
            processes: (*p1).processes,
            min_hits: (*p1).min_hits,
            loop_time_sec: (*p1).loop_time_sec,
            max_loops: (*p1).max_loops,
            run_timeout_sec: (*p1).run_timeout_sec,
            per_signature: (*p1).per_signature,
            wrap: (*p1).wrap,
            rules: vector_Rule::new(&raw mut (*p1).rules),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).budget_sec = 1.8e02;
        (*this).processes = 5;
        (*this).min_hits = 4;
        (*this).loop_time_sec = 1e01;
        (*this).max_loops = 100;
        (*this).run_timeout_sec = 3e01;
        (*this).per_signature = 1;
        (*this).wrap = true;
        DefaultRules(&raw mut (*this).rules);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Rule::dtor(&raw mut (*this).rules); }
}

impl FlagsStrategy {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::ctor_initializer_list_ParamSpec(ret, initializer_list_ParamSpec { __begin_: &[ParamSpec { name: string_view { __data_: c"budget_sec".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"180".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"time limit of the search for one crash".as_ptr(), __size_: 38 } }, ParamSpec { name: string_view { __data_: c"processes".as_ptr(), __size_: 9 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"5".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"fresh d8 processes per candidate".as_ptr(), __size_: 32 } }, ParamSpec { name: string_view { __data_: c"min_hits".as_ptr(), __size_: 8 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"4".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"processes with the same signature that make it amplified".as_ptr(), __size_: 56 } }, ParamSpec { name: string_view { __data_: c"loop_time_sec".as_ptr(), __size_: 13 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"10".as_ptr(), __size_: 2 }, doc: string_view { __data_: c"target duration of one process (sets --stress-runs)".as_ptr(), __size_: 51 } }, ParamSpec { name: string_view { __data_: c"max_loops".as_ptr(), __size_: 9 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"100".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"largest --stress-runs value".as_ptr(), __size_: 27 } }, ParamSpec { name: string_view { __data_: c"run_timeout_sec".as_ptr(), __size_: 15 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"30".as_ptr(), __size_: 2 }, doc: string_view { __data_: c"a process is killed after this time".as_ptr(), __size_: 35 } }, ParamSpec { name: string_view { __data_: c"per_signature".as_ptr(), __size_: 13 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"1".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"searches per signature and session".as_ptr(), __size_: 34 } }, ParamSpec { name: string_view { __data_: c"wrap".as_ptr(), __size_: 4 }, type_: param_spec_type::kBool, default_value: string_view { __data_: c"true".as_ptr(), __size_: 4 }, doc: string_view { __data_: c"if the program throws an uncaught exception, wrap its statements in try/catch".as_ptr(), __size_: 77 } }, ParamSpec { name: string_view { __data_: c"rules".as_ptr(), __size_: 5 }, type_: param_spec_type::kObject, default_value: string_view { __data_: c"built-in".as_ptr(), __size_: 8 }, doc: string_view { __data_: c"[{\"frames\": [substrings], \"args\": \"extra d8 flags\"}, ...]: candidates from the crash stack".as_ptr(), __size_: 90 } }] as *const [ParamSpec; 9] as *const ParamSpec, __size_: 9 });
    }

    #[inline]
    pub unsafe fn Read(params: *const JsonValue, s: *mut FlagsStrategy_Settings, error: *mut string) -> bool {
        if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
            string::op_assign_i8_ptr(error, c"amplify.params must be an object".as_ptr());
            return false;
        }
        if JsonValue::is_object(params) {
            let range_1: *const vector_pair_string_JsonValue = JsonValue::as_object(params);
            let mut begin_1 = vector_pair_string_JsonValue::begin(range_1);
            let end_1 = vector_pair_string_JsonValue::end_const(range_1);
            while !op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref(begin_1, end_1) {
                {
                    let parts: *const pair_string_JsonValue = begin_1.op_deref();
                    let key: *const string = get_0_string_JsonValue(parts);
                    let value: *const JsonValue = get_1_string_JsonValue(parts);
                    let mut specs = rt::room!(vector_ParamSpec);
                    Self::Specs(&raw mut specs);
                    let _specs = rt::guard(&raw mut specs);
                    if none_of_82ff(
                        vector_ParamSpec::begin(&raw const specs),
                        vector_ParamSpec::end(&raw const specs),
                        FlagsStrategy_Read_Lambda { key },
                    ) {
                        {
                            rt::temp!(t_2, string);
                            rt::temp!(t_1, string);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_1.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_2.p(),
                                        c"unknown amplify param \"".as_ptr(),
                                        key,
                                    );
                                    t_2.live()
                                },
                                c"\" for strategy flags".as_ptr(),
                            );
                            string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                        };
                        return false;
                    }
                }
                __wrap_iter_const_pair_string_JsonValue_ptr::op_inc(&raw mut begin_1);
            }
        }
        (*s).budget_sec =
            JsonValue::GetNumber(params, string_view { __data_: c"budget_sec".as_ptr(), __size_: 10 }, (*s).budget_sec);
        (*s).processes = JsonValue::GetInt(
            params,
            string_view { __data_: c"processes".as_ptr(), __size_: 9 },
            (*s).processes as isize,
        ) as i32;
        (*s).min_hits = JsonValue::GetInt(
            params,
            string_view { __data_: c"min_hits".as_ptr(), __size_: 8 },
            (*s).min_hits as isize,
        ) as i32;
        (*s).loop_time_sec = JsonValue::GetNumber(
            params,
            string_view { __data_: c"loop_time_sec".as_ptr(), __size_: 13 },
            (*s).loop_time_sec,
        );
        (*s).max_loops = JsonValue::GetInt(
            params,
            string_view { __data_: c"max_loops".as_ptr(), __size_: 9 },
            (*s).max_loops as isize,
        ) as i32;
        (*s).run_timeout_sec = JsonValue::GetNumber(
            params,
            string_view { __data_: c"run_timeout_sec".as_ptr(), __size_: 15 },
            (*s).run_timeout_sec,
        );
        (*s).per_signature = JsonValue::GetInt(
            params,
            string_view { __data_: c"per_signature".as_ptr(), __size_: 13 },
            (*s).per_signature as isize,
        ) as i32;
        (*s).wrap = JsonValue::GetBool(params, string_view { __data_: c"wrap".as_ptr(), __size_: 4 }, (*s).wrap);
        let rules: *const JsonValue = JsonValue::Get(params, string_view { __data_: c"rules".as_ptr(), __size_: 5 });
        if !JsonValue::is_null(rules) {
            if !JsonValue::is_array(rules) {
                string::op_assign_i8_ptr(error, c"amplify.params.rules must be a list".as_ptr());
                return false;
            }
            vector_Rule::clear(&raw mut (*s).rules);
            let range_2: *const vector_JsonValue = JsonValue::as_array(rules);
            for rule in rt::each(vector_JsonValue::begin(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
                if !JsonValue::is_object(rule)
                    || !JsonValue::is_array(JsonValue::Get(
                        rule,
                        string_view { __data_: c"frames".as_ptr(), __size_: 6 },
                    ))
                {
                    string::op_assign_i8_ptr(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                let mut r = rt::room!(Rule);
                Rule::ctor(&raw mut r);
                let _r = rt::guard(&raw mut r);
                {
                    rt::temp!(t_3, string);
                    JsonValue::GetString(
                        t_3.p(),
                        rule,
                        string_view { __data_: c"args".as_ptr(), __size_: 4 },
                        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut r.args, t_3.live())
                };
                let range_3: *const vector_JsonValue =
                    JsonValue::as_array(JsonValue::Get(rule, string_view { __data_: c"frames".as_ptr(), __size_: 6 }));
                for frame in rt::each(vector_JsonValue::begin(range_3).__i_, vector_JsonValue::end_const(range_3).__i_)
                {
                    if JsonValue::is_string(frame) && !string::empty(JsonValue::as_string(frame)) {
                        vector_string::__Cr_push_back_string_ref_ccded(&raw mut r.frames, JsonValue::as_string(frame));
                    }
                }
                if vector_string::__Cr_empty_const_18faa(&raw const r.frames) || string::empty(&raw const r.args) {
                    string::op_assign_i8_ptr(
                        error,
                        c"every amplify rule needs \"frames\" (non-empty strings) and \"args\"".as_ptr(),
                    );
                    return false;
                }
                vector_Rule::push_back(&raw mut (*s).rules, &raw mut r);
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
            string::op_assign_i8_ptr(error, c"amplify flags: need budget_sec > 0, 1 <= min_hits <= processes, loop_time_sec > 0, max_loops >= 2, run_timeout_sec > 0, per_signature >= 0".as_ptr());
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy_Read_Lambda {
    pub key: *const string,
}

impl FlagsStrategy_Read_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const ParamSpec) -> bool {
        op_eq_i8_char_traits_i8_1((*p).name, string::to_string_view((*this).key))
    }
}

impl FlagsStrategy {
    #[inline]
    pub unsafe fn new(settings: *mut FlagsStrategy_Settings) -> Self {
        let mut this = Self { base: AmplifyStrategy::new(), s_: FlagsStrategy_Settings::new(settings) };
        this.base.vptr = &raw const FlagsStrategy_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { string_view { __data_: c"flags".as_ptr(), __size_: 5 } }

    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { (*this).s_.per_signature }

    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        JsonObject::ctor(ret);
        let _o = rt::guard(ret);
        JsonObject::Add_i32(
            JsonObject::Add_i32(
                JsonObject::Add(
                    ret,
                    string_view { __data_: c"budget_sec".as_ptr(), __size_: 10 },
                    (*this).s_.budget_sec,
                ),
                string_view { __data_: c"processes".as_ptr(), __size_: 9 },
                (*this).s_.processes,
            ),
            string_view { __data_: c"min_hits".as_ptr(), __size_: 8 },
            (*this).s_.min_hits,
        );
        JsonObject::Add_i32(
            JsonObject::Add(
                ret,
                string_view { __data_: c"loop_time_sec".as_ptr(), __size_: 13 },
                (*this).s_.loop_time_sec,
            ),
            string_view { __data_: c"max_loops".as_ptr(), __size_: 9 },
            (*this).s_.max_loops,
        );
        JsonObject::Add_i32(
            JsonObject::Add(
                ret,
                string_view { __data_: c"run_timeout_sec".as_ptr(), __size_: 15 },
                (*this).s_.run_timeout_sec,
            ),
            string_view { __data_: c"per_signature".as_ptr(), __size_: 13 },
            (*this).s_.per_signature,
        );
        JsonObject::Add_bool(ret, string_view { __data_: c"wrap".as_ptr(), __size_: 4 }, (*this).s_.wrap);
        {
            rt::temp!(t_1, string);
            JsonObject::AddRaw(
                ret,
                string_view { __data_: c"rules".as_ptr(), __size_: 5 },
                string::to_string_view({
                    RulesJson(t_1.p(), &raw const (*this).s_.rules);
                    t_1.live()
                }),
            )
        };
        _o.forget();
    }

    #[inline]
    pub unsafe fn Amplify(ret: *mut AmplifyResult, this: *mut Self, request: *const AmplifyRequest, rng: *mut Random) {
        AmplifyResult::ctor(ret);
        let _result = rt::guard(ret);
        let clock = Stopwatch::new();
        let timeout_us: usize = rt::f64_to_usize((*this).s_.run_timeout_sec * 1e6);
        let mut env = rt::room!(vector_pair_string_string);
        TargetOptions::PlainEnvironment(&raw mut env, &raw const (*request).target);
        let _env = rt::guard(&raw mut env);
        let write = FlagsStrategy_Amplify_Lambda { request, result: ret };
        if !FlagsStrategy_Amplify_Lambda::call(&raw const write, &raw const (*request).program) {
            _result.forget();
            return;
        }
        // One plain run without extra flags: if the program ends with an
        // uncaught exception, d8 would end every --stress-runs loop after the
        // first run. Then the candidates run on the wrapped program.
        let mut wrapped = rt::room!(string);
        string::ctor(&raw mut wrapped);
        let _wrapped = rt::guard(&raw mut wrapped);
        if (*this).s_.wrap {
            let mut args = rt::room!(vector_string);
            vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut args, &raw const (*request).target.args);
            let _args = rt::guard(&raw mut args);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut args, &raw const (*request).script_path);
            let mut probe = rt::room!(ProcessResult);
            RunProcess(
                &raw mut probe,
                &raw const (*request).target.executable,
                &raw const args,
                &raw const env,
                timeout_us,
                256 * 1024,
            );
            let _probe = rt::guard(&raw mut probe);
            (*ret).total_processes = (*ret).total_processes.wrapping_add(1);
            let throws: bool = {
                rt::temp!(t_1, CrashSignature);
                probe.started
                    && !probe.timed_out
                    && probe.signal == 0
                    && probe.exit_code != 0
                    && !CrashSignature::op_eq(
                        {
                            CrashSignature::FromOutput(
                                t_1.p(),
                                probe.signal,
                                probe.exit_code,
                                &raw const probe.stderr_text,
                            );
                            t_1.live()
                        },
                        &raw const (*request).signature,
                    )
            };
            if throws {
                {
                    rt::temp!(t_2, string);
                    WrapInTry(t_2.p(), &raw const (*request).program);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut wrapped, t_2.live())
                };
                if !string::empty(&raw const wrapped)
                    && !FlagsStrategy_Amplify_Lambda::call(&raw const write, &raw const wrapped)
                {
                    _result.forget();
                    return;
                }
            }
        }
        // Candidates: the matching rules in their order, then the plain loop.
        let mut candidates = vector_string::__Cr_new_5aa64();
        let _candidates = rt::guard(&raw mut candidates);
        for rule in rt::each(
            vector_Rule::begin(&raw mut (*this).s_.rules).__i_,
            vector_Rule::end(&raw mut (*this).s_.rules).__i_,
        ) {
            for frame in rt::each(
                vector_string::__Cr_begin_const_912fb(&raw const (*rule).frames).__i_,
                vector_string::__Cr_end_const_a4519(&raw const (*rule).frames).__i_,
            ) {
                if string::find_string_ref(&raw const (*request).stderr_text, frame, 0) != usize::MAX {
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut candidates, &raw const (*rule).args);
                    break;
                }
            }
        }
        vector_string::__Cr_emplace_back_1084_e8fc2(&raw mut candidates);
        let loops = StressRunsFor((*request).exec_time_us, (*this).s_.loop_time_sec, (*this).s_.max_loops);
        let budget_us: usize = rt::f64_to_usize((*this).s_.budget_sec * 1e6);
        let mut tried = rt::room!(string);
        string::ctor_0(
            &raw mut tried,
            if string::empty(&raw const wrapped) {
                rt::EMPTY.as_ptr()
            } else {
                c"program wrapped in try/catch; ".as_ptr()
            },
            rt::zeroed!(allocator_i8),
        );
        let _tried = rt::guard(&raw mut tried);
        for extra in rt::each(
            vector_string::__Cr_begin_03773(&raw mut candidates).__i_,
            vector_string::__Cr_end_a9b74(&raw mut candidates).__i_,
        ) {
            let mut hits: i32 = 0;
            let mut runs: i32 = 0;
            while runs < (*this).s_.processes {
                {
                    if Stopwatch::ElapsedUs(&raw const clock) > budget_us
                        || (__Cr_function_fn_d717d::to_bool(&raw const (*request).stopping)
                            && __Cr_function_fn_d717d::call(&raw const (*request).stopping))
                    {
                        break;
                    }
                    // Stop when this candidate can no longer reach min_hits.
                    if hits.wrapping_add((*this).s_.processes.wrapping_sub(runs)) < (*this).s_.min_hits {
                        break;
                    }
                    let mut args = rt::room!(vector_string);
                    ProcessArgs(&raw mut args, &raw const (*request).target.args, extra, loops, rng);
                    let _args_2 = rt::guard(&raw mut args);
                    let mut with_script = rt::room!(vector_string);
                    vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut with_script, &raw const args);
                    let _with_script = rt::guard(&raw mut with_script);
                    vector_string::__Cr_push_back_string_ref_ccded(
                        &raw mut with_script,
                        &raw const (*request).script_path,
                    );
                    let mut run = rt::room!(ProcessResult);
                    RunProcess(
                        &raw mut run,
                        &raw const (*request).target.executable,
                        &raw const with_script,
                        &raw const env,
                        timeout_us,
                        256 * 1024,
                    );
                    let _run = rt::guard(&raw mut run);
                    (*ret).total_processes = (*ret).total_processes.wrapping_add(1);
                    if !run.started {
                        {
                            rt::temp!(t_3, string);
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                c"cannot start d8: ".as_ptr(),
                                &raw const run.error,
                            );
                            string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).note, t_3.live())
                        };
                        _result.forget();
                        return;
                    }
                    if {
                        rt::temp!(t_4, CrashSignature);
                        !run.timed_out
                            && CrashSignature::op_eq(
                                {
                                    CrashSignature::FromOutput(
                                        t_4.p(),
                                        run.signal,
                                        run.exit_code,
                                        &raw const run.stderr_text,
                                    );
                                    t_4.live()
                                },
                                &raw const (*request).signature,
                            )
                    } {
                        hits = hits.wrapping_add(1);
                    }
                }
                runs = runs.wrapping_add(1);
            }
            {
                rt::temp!(t_5, string);
                StringPrintf(
                    t_5.p(),
                    c"%s[%s]: %d/%d".as_ptr(),
                    rt::va!(
                        if string::empty(&raw const tried) || *string::back(&raw mut tried) as u8 == b' ' {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"; ".as_ptr()
                        },
                        if string::empty(extra) { c"loop".as_ptr() } else { string::c_str(extra) },
                        hits,
                        runs
                    ),
                );
                string::op_add_assign_string_ref(&raw mut tried, t_5.live())
            };
            if hits > (*ret).hits || (*ret).processes == 0 {
                (*ret).hits = hits;
                (*ret).processes = runs;
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_9, string);
                    rt::temp!(t_6, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_6.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_7.p(),
                                {
                                    if string::empty(extra) {
                                        string::ctor_0(t_8.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                                    } else {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_8.p(),
                                            extra,
                                            c" ".as_ptr(),
                                        );
                                    }
                                    t_8.live()
                                },
                                c"--stress-runs=".as_ptr(),
                            );
                            t_7.live()
                        },
                        {
                            to_string_i32(t_9.p(), loops);
                            t_9.live()
                        },
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).args, t_6.live())
                };
            }
            if hits >= (*this).s_.min_hits {
                (*ret).amplified = true;
                break;
            }
            if Stopwatch::ElapsedUs(&raw const clock) > budget_us
                || (__Cr_function_fn_d717d::to_bool(&raw const (*request).stopping)
                    && __Cr_function_fn_d717d::call(&raw const (*request).stopping))
            {
                break;
            }
        }
        (*ret).time_sec = Stopwatch::ElapsedUs(&raw const clock) as f64 / 1e6;
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).note, &raw const tried);
        if (*ret).amplified {
            string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).program, &raw const wrapped);
        }
        Log(
            log_level::kInfo,
            kLog.p() as *const i8,
            c"%s after %d processes in %.0f s: %s".as_ptr(),
            rt::va!(
                if (*ret).amplified { c"amplified".as_ptr() } else { c"not amplified".as_ptr() },
                (*ret).total_processes,
                (*ret).time_sec,
                string::c_str(&raw const tried)
            ),
        );
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsStrategy_Amplify_Lambda {
    pub request: *const AmplifyRequest,
    pub result: *mut AmplifyResult,
}

impl FlagsStrategy_Amplify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, program: *const string) -> bool {
        let mut script = rt::room!(string);
        {
            rt::temp!(t_1, string);
            if string::empty(&raw const (*(*this).request).prelude) {
                string::__Cr_ctor_string_ref_366d5(&raw mut script, program);
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_1.p(),
                    &raw const (*(*this).request).prelude,
                    c"\n".as_ptr(),
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(&raw mut script, t_1.live(), program);
            }
        }
        let _script = rt::guard(&raw mut script);
        let mut write_error = rt::room!(string);
        string::ctor(&raw mut write_error);
        let _write_error = rt::guard(&raw mut write_error);
        if !WriteStringToFile(
            &raw const (*(*this).request).script_path,
            string::to_string_view(&raw const script),
            &raw mut write_error,
        ) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*(*this).result).note, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_4.p(),
                                        c"cannot write ".as_ptr(),
                                        &raw const (*(*this).request).script_path,
                                    );
                                    t_4.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_3.live()
                        },
                        &raw const write_error,
                    );
                    t_2.live()
                })
            };
            return false;
        }
        true
    }
}

pub unsafe fn StressRunsFor(exec_time_us: usize, loop_time_sec: f64, max_loops: i32) -> i32 {
    let one: f64 = rt::max(exec_time_us as f64, 1000.0f64);
    let n: f64 = loop_time_sec * 1e6 / one;
    rt::f64_to_i32(rt::clamp(n, 2.0f64, max_loops as f64))
}

pub unsafe fn WrapInTry(ret: *mut string, program: *const string) {
    let mut error = rt::room!(ParseError);
    ParseError::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    let mut tree = Parser::ParseScript(string::to_string_view(program), &ParseOptions::new(), &raw mut error);
    let _tree = rt::guard(&raw mut tree);
    if op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) || Tree::root(tree.op_arrow()).is_null()
    {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let root = Tree::root(tree.op_arrow());
    let mut head = vector_Statement_ptr::new();
    let _head = rt::guard(&raw mut head);
    let mut body = vector_Statement_ptr::new();
    let _body = rt::guard(&raw mut body);
    let range_1: *mut vector_Statement_ptr = &raw mut (*root).body;
    for statement in rt::values(vector_Statement_ptr::begin(range_1).__i_, vector_Statement_ptr::end(range_1).__i_) {
        let expression = Node::As_ExpressionStatement(statement as *mut Node) as *const ExpressionStatement;
        if vector_Statement_ptr::empty(&raw const body) && !expression.is_null() && (*expression).is_directive {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut head, &raw const statement);
        } else {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut body, &raw const statement);
        }
    }
    if vector_Statement_ptr::empty(&raw const body) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    {
        rt::temp!(t_1, vector_Statement_ptr);
        rt::temp!(t_2, vector_Statement_ptr);
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut head,
            &mut (Try(
                tree.get(),
                {
                    vector_Statement_ptr::ctor(t_1.p(), &raw const body);
                    t_1.live()
                },
                string_view { __data_: c"redline_exception".as_ptr(), __size_: 17 },
                {
                    *t_2.p() = vector_Statement_ptr::new();
                    t_2.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement),
        );
    }
    vector_Statement_ptr::op_assign(&raw mut (*root).body, &raw mut head);
    Print(ret, root as *const Node, &PrintOptions::new());
}

pub unsafe fn CreateAmplifyStrategy(
    name: string_view,
    params: *const JsonValue,
    error: *mut string,
) -> unique_ptr_AmplifyStrategy {
    if name.__Cr_empty_const_13357()
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"flags".as_ptr(), __size_: 5 })
    {
        let mut settings = rt::room!(FlagsStrategy_Settings);
        FlagsStrategy_Settings::ctor(&raw mut settings);
        let _settings = rt::guard(&raw mut settings);
        if !FlagsStrategy::Read(params, &raw mut settings, error) {
            return unique_ptr_AmplifyStrategy::new_default_delete_AmplifyStrategy_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        return unique_ptr_AmplifyStrategy::new_FlagsStrategy_0e08(
            &mut rt::scoped(make_unique_FlagsStrategy_Settings_0(&raw mut settings)).0,
        );
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"none".as_ptr(), __size_: 4 }) {
        if JsonValue::is_object(params) && !vector_pair_string_JsonValue::empty(JsonValue::as_object(params)) {
            string::op_assign_i8_ptr(error, c"amplify strategy none takes no params".as_ptr());
            return unique_ptr_AmplifyStrategy::new_default_delete_AmplifyStrategy_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        return unique_ptr_AmplifyStrategy::new_NoneStrategy_02d7(&mut rt::scoped(make_unique_NoneStrategy_0()).0);
    }
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"unknown amplify strategy \"".as_ptr(), {
                    string::ctor_string_view_0(t_3.p(), name, rt::zeroed!(allocator_i8));
                    t_3.live()
                });
                t_2.live()
            },
            c"\" (known: flags, none)".as_ptr(),
        );
        string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
    };
    unique_ptr_AmplifyStrategy::new_default_delete_AmplifyStrategy_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn AmplifyStrategies(ret: *mut vector_AmplifyStrategyInfo) {
    {
        rt::temp!(t_1, [AmplifyStrategyInfo; 2]);
        let a_2 = t_1.p() as *mut AmplifyStrategyInfo;
        (*a_2).name = string_view { __data_: c"flags".as_ptr(), __size_: 5 };
        (*a_2).doc = string_view { __data_: c"extra d8 flags from stack rules, then the plain loop; each candidate runs fresh processes with --stress-runs".as_ptr(), __size_: 108 };
        FlagsStrategy::Specs(&raw mut (*a_2).params);
        *a_2.add(1) = AmplifyStrategyInfo {
            name: string_view { __data_: c"none".as_ptr(), __size_: 4 },
            doc: string_view { __data_: c"the amplify step is off".as_ptr(), __size_: 23 },
            params: vector_ParamSpec::new(),
        };
        vector_AmplifyStrategyInfo::ctor(
            ret,
            initializer_list_AmplifyStrategyInfo { __begin_: t_1.live() as *const AmplifyStrategyInfo, __size_: 2 },
        );
    }
}

// One crash to amplify.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyRequest {
    pub target: TargetOptions,
    pub program: string,
    pub prelude: string,
    pub script_path: string,
    pub signature: CrashSignature,
    pub stderr_text: string,
    pub exec_time_us: usize,
    pub stopping: __Cr_function_fn_d717d,
}

impl rt::Destroy for AmplifyRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyRequest) { AmplifyRequest::dtor(this) }
}

impl AmplifyRequest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TargetOptions::ctor(&raw mut (*this).target);
        string::ctor(&raw mut (*this).program);
        string::ctor(&raw mut (*this).prelude);
        string::ctor(&raw mut (*this).script_path);
        CrashSignature::ctor(&raw mut (*this).signature);
        string::ctor(&raw mut (*this).stderr_text);
        (*this).exec_time_us = 0;
        (*this).stopping = __Cr_function_fn_d717d::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d717d::dtor(&raw mut (*this).stopping);
        string::dtor(&raw mut (*this).stderr_text);
        CrashSignature::dtor(&raw mut (*this).signature);
        string::dtor(&raw mut (*this).script_path);
        string::dtor(&raw mut (*this).prelude);
        string::dtor(&raw mut (*this).program);
        TargetOptions::dtor(&raw mut (*this).target);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyResult {
    pub amplified: bool,
    pub args: string,
    pub hits: i32,
    pub processes: i32,
    pub total_processes: i32,
    pub time_sec: f64,
    pub note: string,
    // Set if the step changed the program: its statements wrapped in
    // try/catch, because an uncaught exception ends the --stress-runs loop.
    // The args reproduce this program, not the original.
    pub program: string,
}

impl rt::Destroy for AmplifyResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyResult) { AmplifyResult::dtor(this) }
}

impl AmplifyResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).amplified = false;
        string::ctor(&raw mut (*this).args);
        (*this).hits = 0;
        (*this).processes = 0;
        (*this).total_processes = 0;
        (*this).time_sec = 0.0;
        string::ctor(&raw mut (*this).note);
        string::ctor(&raw mut (*this).program);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).amplified = (*p1).amplified;
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).hits = (*p1).hits;
        (*this).processes = (*p1).processes;
        (*this).total_processes = (*p1).total_processes;
        (*this).time_sec = (*p1).time_sec;
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).note, &raw mut (*p1).note);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).program, &raw mut (*p1).program);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).program);
        string::dtor(&raw mut (*this).note);
        string::dtor(&raw mut (*this).args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategy_vtable {
    pub destroy: unsafe fn(*mut AmplifyStrategy),
    pub delete: unsafe fn(*mut AmplifyStrategy),
    pub name: unsafe fn(*const AmplifyStrategy) -> string_view,
    pub Amplify: unsafe fn(*mut AmplifyResult, *mut AmplifyStrategy, *const AmplifyRequest, *mut Random),
    pub Params: unsafe fn(*mut JsonObject, *const AmplifyStrategy),
    pub per_signature: unsafe fn(*const AmplifyStrategy) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategy {
    pub vptr: *const rt::Table,
}

pub static AmplifyStrategy_VTABLE: rt::Const<(rt::VTable<AmplifyStrategy_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AmplifyStrategy_vtable {
        destroy: AmplifyStrategy::dtor,
        delete: |p0| unsafe {
            AmplifyStrategy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| rt::pure_virtual(),
        Amplify: |p0, p1, p2, p3| rt::pure_virtual(),
        Params: |p0, p1| rt::pure_virtual(),
        per_signature: AmplifyStrategy::per_signature,
    },
},));

impl AmplifyStrategy {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AmplifyStrategy_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // How many times the step may run for one signature in one session.
    #[inline]
    pub unsafe fn per_signature(this: *const Self) -> i32 { 1 }
}

// Name, parameters and documentation of every strategy, for --help-config.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifyStrategyInfo {
    pub name: string_view,
    pub doc: string_view,
    pub params: vector_ParamSpec,
}

impl rt::Destroy for AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::dtor(this) }
}

impl AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        (*this).doc = (*p1).doc;
        vector_ParamSpec::ctor(&raw mut (*this).params, &raw const (*p1).params);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ParamSpec::dtor(&raw mut (*this).params); }
}
