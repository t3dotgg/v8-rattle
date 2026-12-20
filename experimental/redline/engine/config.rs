// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/config.cc, experimental/redline/engine/config.h

use crate::experimental::redline::base::file_util::{ReadFileToString, RedlineDataDir};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::base::time_util::WallClockNowMs;
use crate::experimental::redline::copies::lib::__algorithm::find::find_const_string_view_ptr_string;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    JoinNames, ReadWeightOverrides, SelectionConfig, Selector, SelectorRegistry, Selector_vtable,
};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::feature_weights::FeatureWeights_Params;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategies, AmplifyStrategy, CreateAmplifyStrategy};
use crate::experimental::redline::engine::d8_flags::{D8FlagProfile, ParseD8FlagProfile};
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::engine::stages::{
    CaptureRule, ParseStage, Stage, StageName, StageOptions, kNumStages, stage,
};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::imports::{__errno_location, access, getenv, strerror, strtod};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_GeneratorSet, unique_ptr_MutatorSet, unique_ptr_Selector_Generator,
    unique_ptr_Selector_Mutator, unique_ptr_Selector_const_Program,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_f64, pair_string_JsonValue,
};
use crate::lib::__vector::vector::{
    __Cr_vector_pair_string_JsonValue_da383, vector_AmplifyStrategyInfo, vector_JsonValue, vector_ParamSpec,
    vector_pair_string_f64, vector_pair_string_string, vector_string, vector_string_view, vector_unique_ptr_Reducer,
};
use crate::lib::ctype::isspace;
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;

pub unsafe fn SplitWhitespace(ret: *mut vector_string, text: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(text)
            && isspace(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(text, i) as u8 as i32) != 0
        {
            i = i.wrapping_add(1);
        }
        let start = i;
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(text)
            && isspace(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(text, i) as u8 as i32) == 0
        {
            i = i.wrapping_add(1);
        }
        if i > start {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), text, start, i.wrapping_sub(start));
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
        }
    }
    core::mem::forget(_out);
}

// --- selection -------------------------------------------------------------

/// "init": {"strategy": "generate"|"import", "params": {...}} (DESIGN.md 5.1).
/// Both strategies set the fields the engine already uses:
///   generate: {"programs": N}                    -> initial_programs
///   import:   {"paths": [...], "root": DIR,      -> imports, import_root,
///              "keep": "new-coverage"|"all",     -> import_all
///              "minimize": BOOL}                 -> minimize_imports
pub unsafe fn ReadInitConfig(init: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(init) {
        return true;
    }
    rt::local!(usage, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        usage,
        c"config: \"init\" must be {\"strategy\": \"generate\"|\"import\", \"params\": {...}}".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _usage = rt::guard(usage);
    if !JsonValue::is_object(init) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, usage);
        return false;
    }
    let range_1 = JsonValue::as_object(init);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        if !op_eq_i8_char_traits_i8_allocator_i8(key, c"strategy".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"params".as_ptr())
        {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, usage);
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    rt::local!(strategy, basic_string<i8>);
    JsonValue::GetString(
        strategy,
        init,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"strategy".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    );
    let _strategy = rt::guard(strategy);
    let params = JsonValue::Get(
        init,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"params".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, usage);
        return false;
    }
    let mut allowed = vector_string::new();
    let _allowed = rt::guard(&raw mut allowed);
    if op_eq_i8_char_traits_i8_allocator_i8(strategy, c"generate".as_ptr()) {
        {
            rt::temp!(t_1, [basic_string<i8>; 1]);
            <basic_string<i8>>::ctor_0(
                t_1.p() as *mut basic_string<i8>,
                c"programs".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            vector_string::op_assign_initializer_list_string(
                &raw mut allowed,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 1 },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(strategy, c"import".as_ptr()) {
        {
            rt::temp!(t_3, [basic_string<i8>; 4]);
            let a_4 = t_3.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_4, c"paths".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_4.add(1), c"root".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_4.add(2), c"keep".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_4.add(3), c"minimize".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::op_assign_initializer_list_string(
                &raw mut allowed,
                initializer_list::<basic_string<i8>> { __begin_: t_3.live() as *const basic_string<i8>, __size_: 4 },
            );
        }
    } else {
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_5.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_6.p(),
                        c"config: unknown init strategy \"".as_ptr(),
                        strategy,
                    );
                    t_6.live()
                },
                c"\" (known: generate, import)".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_5.live());
        }
        return false;
    }
    if JsonValue::is_object(params) {
        let range_2 = JsonValue::as_object(params);
        let mut begin_2 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_2);
        let end_2 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_2);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_2, end_2) {
            let parts_2 = begin_2.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts_2);
            if __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr_string(
                    vector_string::begin(&raw mut allowed),
                    vector_string::end(&raw mut allowed),
                    key,
                ),
                vector_string::end(&raw mut allowed),
            ) {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    StringPrintf(
                        t_7.p(),
                        c"config: unknown parameter \"%s\" of init strategy \"%s\" (known: %s)".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(key),
                            <basic_string<i8>>::__Cr_c_str_const_e0295(strategy),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                JoinNames(t_8.p(), &raw const allowed);
                                t_8.live()
                            })
                        ),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_7.live());
                }
                return false;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
    }
    if op_eq_i8_char_traits_i8_allocator_i8(strategy, c"generate".as_ptr()) {
        vector_string::__Cr_clear_1091c(&raw mut (*c).imports);
        if JsonValue::is_object(params) {
            (*c).initial_programs = JsonValue::GetInt(
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"programs".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                (*c).initial_programs as isize,
            ) as i32;
        }
        return true;
    }
    if !JsonValue::is_object(params) {
        return true;
    }
    let paths = JsonValue::Get(
        params,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"paths".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(paths) {
        if !JsonValue::is_array(paths) {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"config: init.params.paths must be a list of files or directories".as_ptr(),
            );
            return false;
        }
        vector_string::__Cr_clear_1091c(&raw mut (*c).imports);
        let range_3 = JsonValue::as_array(paths);
        for path in rt::each(vector_JsonValue::begin_const(range_3).__i_, vector_JsonValue::end_const(range_3).__i_) {
            if !JsonValue::is_string(path) {
                <basic_string<i8>>::op_assign_i8_ptr(
                    error,
                    c"config: init.params.paths must be a list of files or directories".as_ptr(),
                );
                return false;
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).imports, JsonValue::as_string(path));
        }
    }
    {
        rt::temp!(t_9, basic_string<i8>);
        JsonValue::GetString(
            t_9.p(),
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"root".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).import_root),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).import_root, t_9.live());
    }
    (*c).minimize_imports = JsonValue::GetBool(
        params,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_imports,
    );
    if JsonValue::Has(
        params,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"keep".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) {
        rt::local!(keep, basic_string<i8>);
        JsonValue::GetString(
            keep,
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"keep".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        let _keep = rt::guard(keep);
        if !op_eq_i8_char_traits_i8_allocator_i8(keep, c"new-coverage".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(keep, c"all".as_ptr())
        {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"config: init.params.keep must be \"new-coverage\" or \"all\"".as_ptr(),
            );
            return false;
        }
        (*c).import_all = op_eq_i8_char_traits_i8_allocator_i8(keep, c"all".as_ptr());
    }
    true
}

/// "accept": {"strategy": "new-edges"} (DESIGN.md 5.5). The criterion that
/// admits a sample into the corpus; its determinism check is configured in
/// stages.check. `new-edges` is the only criterion today: a new one adds a
/// name here and returns its frozen reason to Commit (the minimizer oracle).
pub unsafe fn ReadAcceptConfig(accept: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(accept) {
        return true;
    }
    if !JsonValue::is_object(accept) {
        <basic_string<i8>>::op_assign_i8_ptr(
            error,
            c"config: \"accept\" must be {\"strategy\": \"new-edges\"}".as_ptr(),
        );
        return false;
    }
    let range_1 = JsonValue::as_object(accept);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        if !op_eq_i8_char_traits_i8_allocator_i8(key, c"strategy".as_ptr()) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"config: unknown key \"".as_ptr(), key);
                        t_2.live()
                    },
                    c"\" in \"accept\" (known: strategy)".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    rt::local!(strategy, basic_string<i8>);
    JsonValue::GetString(
        strategy,
        accept,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"strategy".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    );
    let _strategy = rt::guard(strategy);
    if !op_eq_i8_char_traits_i8_allocator_i8(strategy, c"new-edges".as_ptr()) {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_3.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_4.p(),
                        c"config: unknown accept strategy \"".as_ptr(),
                        strategy,
                    );
                    t_4.live()
                },
                c"\" (known: new-edges)".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*c).accept_strategy, strategy);
    true
}

/// "amplify": {"strategy": "flags"|"none", "params": {...}} (DESIGN.md 5.8).
/// The strategy validates its params when it is built.
pub unsafe fn ReadAmplifyConfig(amplify: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(amplify) {
        return true;
    }
    if !JsonValue::is_object(amplify) {
        <basic_string<i8>>::op_assign_i8_ptr(
            error,
            c"config: \"amplify\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr(),
        );
        return false;
    }
    let range_1 = JsonValue::as_object(amplify);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        if !op_eq_i8_char_traits_i8_allocator_i8(key, c"strategy".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"params".as_ptr())
        {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"config: unknown key \"".as_ptr(), key);
                        t_2.live()
                    },
                    c"\" in \"amplify\" (known: strategy, params)".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    rt::local!(strategy, basic_string<i8>);
    JsonValue::GetString(
        strategy,
        amplify,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"strategy".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        <basic_string<i8>>::to_string_view(&raw const (*c).amplify_strategy),
    );
    let _strategy = rt::guard(strategy);
    let params = JsonValue::Get(
        amplify,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"params".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::local!(why, basic_string<i8>);
    <basic_string<i8>>::ctor(why);
    let _why = rt::guard(why);
    if op_eq::<AmplifyStrategy, __Cr_default_delete_b7b17<AmplifyStrategy>>(
        rt::scoped(CreateAmplifyStrategy(<basic_string<i8>>::to_string_view(strategy), params, why)).0,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"config: ".as_ptr(), why);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*c).amplify_strategy, strategy);
    {
        rt::temp!(t_4, basic_string<i8>);
        if JsonValue::is_null(params) {
            <basic_string<i8>>::ctor_0(t_4.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            JsonValue::ToString(t_4.p(), params);
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).amplify_params, t_4.live());
    }
    true
}

/// "coverage": {"targets": FILE, "watch_optimized": BOOL, "focus": BOOL,
/// "focus_optimized": BOOL, "drop_unfocused": BOOL, "target_boost": N,
/// "weights": {"builtins": N,
/// "optimized": N, "bucket": N, "unfocused": N}} (exec/coverage.h,
/// corpus/feature_weights.h).
pub unsafe fn ReadCoverageConfig(coverage: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(coverage) {
        return true;
    }
    if !JsonValue::is_object(coverage) {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"config: \"coverage\" must be an object".as_ptr());
        return false;
    }
    let range_1 = JsonValue::as_object(coverage);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        if !op_eq_i8_char_traits_i8_allocator_i8(key, c"targets".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"watch_optimized".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"focus".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"focus_optimized".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"drop_unfocused".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"target_boost".as_ptr())
            && !op_eq_i8_char_traits_i8_allocator_i8(key, c"weights".as_ptr())
        {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_1.p(), {
                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"config: unknown key \"".as_ptr(), key);
                    t_2.live()
                }, c"\" in \"coverage\" (known: targets, watch_optimized, focus, focus_optimized, drop_unfocused, target_boost, weights)".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    {
        rt::temp!(t_3, basic_string<i8>);
        JsonValue::GetString(
            t_3.p(),
            coverage,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"targets".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).targets_file),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).targets_file, t_3.live());
    }
    (*c).watch_optimized = JsonValue::GetBool(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"watch_optimized".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*c).watch_optimized,
    );
    (*c).focus = JsonValue::GetBool(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"focus".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        (*c).focus,
    );
    let w = &raw mut (*c).feature_weights;
    (*w).optimized_in_focus = JsonValue::GetBool(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"focus_optimized".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*w).optimized_in_focus,
    );
    (*w).drop_unfocused = JsonValue::GetBool(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"drop_unfocused".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        (*w).drop_unfocused,
    );
    (*w).target_boost = JsonValue::GetNumber(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"target_boost".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        (*w).target_boost,
    );
    let weights = JsonValue::Get(
        coverage,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weights".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(weights) {
        if !JsonValue::is_object(weights) {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"config: \"coverage.weights\" must be an object".as_ptr());
            return false;
        }
        let range_2 = JsonValue::as_object(weights);
        let mut begin_2 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_2);
        let end_2 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_2);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_2, end_2) {
            let parts_2 = begin_2.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts_2);
            if !op_eq_i8_char_traits_i8_allocator_i8(key, c"builtins".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(key, c"optimized".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(key, c"bucket".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(key, c"unfocused".as_ptr())
            {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"config: unknown key \"".as_ptr(), key);
                            t_5.live()
                        },
                        c"\" in \"coverage.weights\" (known: builtins, optimized, bucket, unfocused)".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
                }
                return false;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        (*w).builtins = JsonValue::GetNumber(
            weights,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"builtins".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            (*w).builtins,
        );
        (*w).optimized = JsonValue::GetNumber(
            weights,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"optimized".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*w).optimized,
        );
        (*w).bucket = JsonValue::GetNumber(
            weights,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bucket".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*w).bucket,
        );
        (*w).unfocused = JsonValue::GetNumber(
            weights,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"unfocused".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*w).unfocused,
        );
    }
    {
        rt::local!(t_6, [f64; 5]);
        *(t_6 as *mut f64) = (*w).target_boost;
        *(t_6 as *mut f64).add(1) = (*w).builtins;
        *(t_6 as *mut f64).add(2) = (*w).optimized;
        *(t_6 as *mut f64).add(3) = (*w).bucket;
        *(t_6 as *mut f64).add(4) = (*w).unfocused;
        let range_3 = initializer_list::<f64> { __begin_: t_6 as *const f64, __size_: 5 };
        for x in rt::values(range_3.begin(), range_3.end()) {
            if !isfinite_f64(x) || x < 0.0 {
                <basic_string<i8>>::op_assign_i8_ptr(
                    error,
                    c"config: the coverage weights must be finite and >= 0".as_ptr(),
                );
                return false;
            }
        }
    }
    true
}

/// Reads one {"strategy": NAME, "params": {...}} object into `out`. A plain
/// string is accepted as a strategy name without parameters.
pub unsafe fn ReadSelectionConfig(
    object: *const JsonValue,
    point: *const i8,
    out: *mut SelectionConfig,
    error: *mut basic_string<i8>,
) -> bool {
    let value = JsonValue::Get(object, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(point));
    if JsonValue::is_null(value) {
        return true;
    }
    if JsonValue::is_string(value) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*out).strategy, JsonValue::as_string(value));
        return true;
    }
    if !JsonValue::is_object(value) {
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"config: \"selection.%s\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr(),
                rt::va!(point),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    let range_1 = JsonValue::as_object(value);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        let member = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
        if op_eq_i8_char_traits_i8_allocator_i8(key, c"strategy".as_ptr()) {
            if !JsonValue::is_string(member) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    StringPrintf(
                        t_2.p(),
                        c"config: \"selection.%s.strategy\" must be a string".as_ptr(),
                        rt::va!(point),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
                }
                return false;
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*out).strategy, JsonValue::as_string(member));
        } else if op_eq_i8_char_traits_i8_allocator_i8(key, c"params".as_ptr()) {
            if !JsonValue::is_object(member) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    StringPrintf(
                        t_3.p(),
                        c"config: \"selection.%s.params\" must be an object".as_ptr(),
                        rt::va!(point),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
                }
                return false;
            }
            JsonValue::redline_op_assign_JsonValue_ref_4cc56(&raw mut (*out).params, member);
        } else {
            {
                rt::temp!(t_4, basic_string<i8>);
                StringPrintf(
                    t_4.p(),
                    c"config: unknown key \"%s\" in \"selection.%s\"".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(key), point),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
            }
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}

/// Merges name -> weight pairs into cfg->params.weights (later pairs win).
/// JsonValue has no setters, so the object is rebuilt as text and parsed.
pub unsafe fn AddWeightOverrides(
    cfg: *mut SelectionConfig,
    pairs: *const vector_pair_string_f64,
    error: *mut basic_string<i8>,
) -> bool {
    if vector_pair_string_f64::empty(pairs) {
        return true;
    }
    let mut merged = vector_pair_string_f64::new();
    let _merged = rt::guard(&raw mut merged);
    if !ReadWeightOverrides(&raw const (*cfg).params, &raw mut merged, error) {
        return false;
    }
    let mut begin_1 = vector_pair_string_f64::begin_const(pairs);
    let end_1 = vector_pair_string_f64::end_const(pairs);
    while !__Cr_op_eq_T_T_1f82b::<pair_const_string_f64>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
        let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
        let mut replaced = false;
        for existing in rt::each(
            vector_pair_string_f64::begin(&raw mut merged).__i_,
            vector_pair_string_f64::end(&raw mut merged).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*existing).first, name) {
                (*existing).second = *weight;
                replaced = true;
            }
        }
        if !replaced {
            vector_pair_string_f64::emplace_back_string_ref_f64_ref(&raw mut merged, name, weight);
        }
        __wrap_iter::<*const pair_const_string_f64>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    rt::local!(weights, JsonObject);
    JsonObject::ctor(weights);
    let _weights = rt::guard(weights);
    let mut begin_3 = vector_pair_string_f64::begin(&raw mut merged);
    let end_3 = vector_pair_string_f64::end(&raw mut merged);
    while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_3, end_3) {
        let parts_2 = begin_3.op_deref() as *const pair_const_string_f64;
        let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts_2);
        let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts_2);
        JsonObject::Add(weights, <basic_string<i8>>::to_string_view(name), *weight);
        __wrap_iter::<*mut pair_const_string_f64>::__Cr_op_inc_0be8d(&raw mut begin_3);
    }
    rt::local!(params, JsonObject);
    JsonObject::ctor(params);
    let _params = rt::guard(params);
    if JsonValue::is_object(&raw const (*cfg).params) {
        let range_4 = JsonValue::as_object(&raw const (*cfg).params);
        let mut begin_4 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_4);
        let end_4 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_4);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_4, end_4) {
            let parts_3 = begin_4.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts_3);
            let member = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts_3);
            if !op_eq_i8_char_traits_i8_allocator_i8(key, c"weights".as_ptr()) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    JsonObject::AddRaw(
                        params,
                        <basic_string<i8>>::to_string_view(key),
                        <basic_string<i8>>::to_string_view({
                            JsonValue::ToString(t_1.p(), member);
                            t_1.live()
                        }),
                    );
                }
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_4);
        }
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        JsonObject::AddRaw(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"weights".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                JsonObject::ToString(t_2.p(), weights);
                t_2.live()
            }),
        );
    }
    {
        rt::temp!(t_3, basic_string<i8>);
        JsonObject::ToString(t_3.p(), params);
        JsonValue::Parse(<basic_string<i8>>::to_string_view(t_3.live()), &raw mut (*cfg).params, error)
    }
}

/// Reads the legacy {"Name": weight} object under `key` into `pairs`.
pub unsafe fn ReadLegacyWeights(
    object: *const JsonValue,
    key: *const i8,
    pairs: *mut vector_pair_string_f64,
    error: *mut basic_string<i8>,
) -> bool {
    let weights = JsonValue::Get(object, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(key));
    if JsonValue::is_null(weights) {
        return true;
    }
    if !JsonValue::is_object(weights) {
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(t_1.p(), c"config: \"%s\" must be an object of name -> weight".as_ptr(), rt::va!(key));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    let range_1 = JsonValue::as_object(weights);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let name = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        let value = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"config: weight of \"%s\" must be a non-negative number".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name)),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
        vector_pair_string_f64::emplace_back_string_ref_f64(pairs, name, &mut JsonValue::as_number(value));
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}

pub unsafe fn SelectionConfigJson(
    ret: *mut basic_string<i8>,
    cfg: *const SelectionConfig,
    default_name: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(o, JsonObject);
    JsonObject::ctor(o);
    let _o = rt::guard(o);
    {
        rt::temp!(t_1, basic_string<i8>);
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"strategy".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*cfg).strategy) {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), default_name, rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*cfg).strategy);
                }
                t_1.live()
            }),
        );
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        JsonObject::AddRaw(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"params".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                if JsonValue::is_null(&raw const (*cfg).params) {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    JsonValue::ToString(t_2.p(), &raw const (*cfg).params);
                }
                t_2.live()
            }),
        );
    }
    JsonObject::ToString(ret, o);
}

/// Parses "Name=W,Name2=W2" from the command line.
pub unsafe fn ParseWeightList(
    items: *const vector_string,
    out: *mut vector_pair_string_f64,
    error: *mut basic_string<i8>,
) -> bool {
    for item in rt::each(vector_string::begin_const(items).__i_, vector_string::end_const(items).__i_) {
        let eq = <basic_string<i8>>::find(item, b'=' as i8, 0);
        if eq == usize::MAX || eq == 0 || eq.wrapping_add(1) >= <basic_string<i8>>::__Cr_size_const_a6eef(item) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"expected NAME=WEIGHT, got '%s'".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(item)),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        let start = <basic_string<i8>>::__Cr_c_str_const_e0295(item).add(eq).add(1);
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let mut weight = strtod(start, &raw mut end);
        if end as *const i8 == start || *end != 0 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"weight of '%s' must be a non-negative number, got '%s'".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_3.p(), item, 0, eq);
                            t_3.live()
                        }),
                        start
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_4.p(), item, 0, eq);
            vector_pair_string_f64::emplace_back_string_ref_T_1091(out, t_4.live(), &raw mut weight);
        }
    }
    true
}

pub unsafe fn ReadMinimizerOptions(object: *const JsonValue, m: *mut MinimizerOptions) {
    if !JsonValue::is_object(object) {
        return;
    }
    (*m).max_tests = JsonValue::GetInt(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_tests".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        (*m).max_tests as isize,
    ) as i32;
    (*m).max_time_ms = JsonValue::GetInt(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_time_ms".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        (*m).max_time_ms as isize,
    ) as usize;
    (*m).max_rounds = JsonValue::GetInt(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_rounds".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*m).max_rounds as isize,
    ) as i32;
    (*m).target_time_ms = JsonValue::GetInt(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"target_time_ms".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        (*m).target_time_ms as isize,
    ) as usize;
    (*m).min_tests = JsonValue::GetInt(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"min_tests".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        (*m).min_tests as isize,
    ) as i32;
}

pub unsafe fn MinimizerOptionsJson(ret: *mut basic_string<i8>, m: *const MinimizerOptions) {
    rt::local!(o, JsonObject);
    JsonObject::ctor(o);
    let _o = rt::guard(o);
    JsonObject::Add_i32(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_tests".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        (*m).max_tests,
    );
    JsonObject::Add_usize(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_time_ms".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        (*m).max_time_ms,
    );
    JsonObject::Add_i32(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_rounds".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*m).max_rounds,
    );
    JsonObject::Add_usize(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"target_time_ms".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        (*m).target_time_ms,
    );
    JsonObject::Add_i32(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"min_tests".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        (*m).min_tests,
    );
    JsonObject::ToString(ret, o);
}

// --- stages ----------------------------------------------------------------

/// Reads the three common knobs of a stage ("log", "capture", "stats").
pub unsafe fn ReadStageOptions(
    stage: Stage,
    object: *const JsonValue,
    out: *mut StageOptions,
    error: *mut basic_string<i8>,
) -> bool {
    rt::local!(stage_name, basic_string<i8>);
    <basic_string<i8>>::ctor_string_view_0(stage_name, StageName(stage), rt::zeroed!(allocator<i8>));
    let _stage_name = rt::guard(stage_name);
    if JsonValue::Has(
        object,
        basic_string_view::<i8, char_traits_i8> { __data_: c"log".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        let log = JsonValue::Get(
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"log".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        if !JsonValue::is_string(log)
            || (!op_eq_i8_char_traits_i8_allocator_i8(JsonValue::as_string(log), c"events".as_ptr())
                && !op_eq_i8_char_traits_i8_allocator_i8(JsonValue::as_string(log), c"off".as_ptr()))
        {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"config: stages.".as_ptr(), stage_name);
                        t_2.live()
                    },
                    c".log must be \"events\" or \"off\"".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        (*out).events = op_eq_i8_char_traits_i8_allocator_i8(JsonValue::as_string(log), c"events".as_ptr());
    }
    if JsonValue::Has(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"capture".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        rt::local!(detail, basic_string<i8>);
        <basic_string<i8>>::ctor(detail);
        let _detail = rt::guard(detail);
        if !CaptureRule::FromJson(
            stage,
            JsonValue::Get(
                object,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"capture".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ),
            &raw mut (*out).capture,
            detail,
        ) {
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_4.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"config: stages.".as_ptr(), stage_name);
                                t_5.live()
                            },
                            c": ".as_ptr(),
                        );
                        t_4.live()
                    },
                    detail,
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            return false;
        }
    }
    if JsonValue::Has(
        object,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"stats".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        (*out).stats = JsonValue::GetBool(
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stats".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*out).stats,
        );
    }
    true
}

/// The names of a constant list of keys, for an error message.
pub unsafe fn JoinKeys(ret: *mut basic_string<i8>, keys: initializer_list_string_view) {
    {
        rt::temp!(t_1, vector_string);
        vector_string::ctor_const_string_view_ptr_0(t_1.p(), keys.begin(), keys.end());
        JoinNames(ret, t_1.live());
    }
}

/// The "stages" block: every stage with its own parameters (which are the
/// policy fields of FuzzConfig) plus log/capture/stats.
pub unsafe fn ReadStages(json: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    let stages = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"stages".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_null(stages) {
        return true;
    }
    if !JsonValue::is_object(stages) {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"config: \"stages\" must be an object".as_ptr());
        return false;
    }
    // Known parameter keys per stage; "log", "capture" and "stats" are
    // common to all.
    let range_1 = JsonValue::as_object(stages);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let stage_name = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        let object = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
        let mut stage: Stage = 0;
        if !ParseStage(<basic_string<i8>>::to_string_view(stage_name), &raw mut stage) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_2.p(),
                            c"config: unknown stage \"".as_ptr(),
                            stage_name,
                        );
                        t_2.live()
                    },
                    c"\" (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        if !JsonValue::is_object(object) {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"config: stages.".as_ptr(), stage_name);
                        t_4.live()
                    },
                    c" must be an object".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            return false;
        }
        let keys = (ReadStages_kKeys.p() as *const initializer_list_string_view).offset(stage as isize);
        let range_2 = JsonValue::as_object(object);
        let mut begin_2 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_2);
        let end_2 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_2);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_2, end_2) {
            let parts_2 = begin_2.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts_2);
            let known = find_const_string_view_ptr_string(
                (*ReadStages_kCommon.p()).begin(),
                (*ReadStages_kCommon.p()).end(),
                key,
            ) != (*ReadStages_kCommon.p()).end()
                || find_const_string_view_ptr_string((*keys).begin(), (*keys).end(), key) != (*keys).end();
            if !known {
                <basic_string<i8>>::op_assign_i8_ptr(error, c"config: unknown key \"".as_ptr());
                <basic_string<i8>>::op_add_assign_string_ref(error, key);
                <basic_string<i8>>::op_add_assign_i8_ptr(error, c"\" in stages.".as_ptr());
                <basic_string<i8>>::op_add_assign_string_ref(error, stage_name);
                <basic_string<i8>>::op_add_assign_i8_ptr(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t_5, basic_string<i8>);
                    JoinKeys(t_5.p(), *keys);
                    <basic_string<i8>>::op_add_assign_string_ref(error, t_5.live());
                }
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    error,
                    if (*keys).size() == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                );
                {
                    rt::temp!(t_6, basic_string<i8>);
                    JoinKeys(t_6.p(), *ReadStages_kCommon.p());
                    <basic_string<i8>>::op_add_assign_string_ref(error, t_6.live());
                }
                <basic_string<i8>>::op_add_assign(error, b')' as i8);
                return false;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        if !ReadStageOptions(stage, object, FuzzConfig::stage(c, stage), error) {
            return false;
        }
        match stage {
            stage::kPick => {}
            stage::kPrefix => {
                (*c).value_prefix = JsonValue::GetBool(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"enabled".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*c).value_prefix,
                );
                (*c).prefix_min_values = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"min_values".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_min_values as isize,
                ) as i32;
                (*c).prefix_extra_values = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"extra_values".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_extra_values as isize,
                ) as i32;
                (*c).prefix_from_scratch = JsonValue::GetBool(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"from_scratch".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_from_scratch,
                );
            }
            stage::kMutate => {
                (*c).consecutive_mutations = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"consecutive".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).consecutive_mutations as isize,
                ) as i32;
                (*c).mutation_rounds = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"rounds".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*c).mutation_rounds as isize,
                ) as i32;
                (*c).scratch_codegen_links = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"scratch_codegen".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).scratch_codegen_links as isize,
                ) as i32;
            }
            stage::kCheck => {
                (*c).min_reruns = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"min_reruns".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).min_reruns as isize,
                ) as i32;
                (*c).min_stable_reruns = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"min_stable_reruns".as_ptr(),
                        __size_: 17,
                        _of: std::marker::PhantomData,
                    },
                    (*c).min_stable_reruns as isize,
                ) as i32;
                (*c).max_reruns = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"max_reruns".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).max_reruns as isize,
                ) as i32;
                (*c).flaky_threshold = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"flaky_threshold".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).flaky_threshold as isize,
                ) as i32;
            }
            stage::kMinimize => {
                (*c).minimize = JsonValue::GetBool(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"enabled".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*c).minimize,
                );
                ReadMinimizerOptions(object, &raw mut (*c).minimizer);
                (*c).probe_timeout_factor = JsonValue::GetNumber(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"probe_timeout_factor".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_factor,
                );
                (*c).probe_timeout_extra_ms = JsonValue::GetNumber(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"probe_timeout_extra_ms".as_ptr(),
                        __size_: 22,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_extra_ms,
                );
                (*c).probe_timeout_min_ms = JsonValue::GetNumber(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"probe_timeout_min_ms".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_min_ms,
                );
                (*c).verify_attempts = JsonValue::GetInt(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"verify_attempts".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).verify_attempts as isize,
                ) as i32;
                if JsonValue::Has(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reducers".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    let list = JsonValue::Get(
                        object,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"reducers".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if !JsonValue::is_array(list) {
                        <basic_string<i8>>::op_assign_i8_ptr(
                            error,
                            c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                        );
                        return false;
                    }
                    vector_string::__Cr_clear_1091c(&raw mut (*c).minimizer_reducers);
                    let range_3 = JsonValue::as_array(list);
                    for name in
                        rt::each(vector_JsonValue::begin_const(range_3).__i_, vector_JsonValue::end_const(range_3).__i_)
                    {
                        if !JsonValue::is_string(name) {
                            <basic_string<i8>>::op_assign_i8_ptr(
                                error,
                                c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                            );
                            return false;
                        }
                        vector_string::__Cr_push_back_string_ref_ccded(
                            &raw mut (*c).minimizer_reducers,
                            JsonValue::as_string(name),
                        );
                    }
                }
            }
            stage::kPublish => {
                (*c).save_corpus = JsonValue::GetBool(
                    object,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"save_corpus".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).save_corpus,
                );
            }
            _ => {}
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}

/// Known parameter keys per stage; "log", "capture" and "stats" are
/// common to all.
pub static ReadStages_kCommon: rt::Const<initializer_list_string_view> = rt::Const::new(initializer_list_string_view {
    __begin_: ReadStages_kCommon_value.p() as *const basic_string_view<i8, char_traits_i8>,
    __size_: 3,
});

pub static ReadStages_kCommon_value: rt::Const<[basic_string_view<i8, char_traits_i8>; 3]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"log".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"capture".as_ptr(), __size_: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"stats".as_ptr(), __size_: 5, _of: std::marker::PhantomData },
]);

pub static ReadStages_kKeys: rt::Const<[initializer_list_string_view; 6]> = rt::Const::new([
    initializer_list_string_view { __begin_: std::ptr::null::<basic_string_view<i8, char_traits_i8>>(), __size_: 0 },
    initializer_list_string_view {
        __begin_: ReadStages_kKeys_value.p() as *const basic_string_view<i8, char_traits_i8>,
        __size_: 4,
    },
    initializer_list_string_view {
        __begin_: ReadStages_kKeys_value_2.p() as *const basic_string_view<i8, char_traits_i8>,
        __size_: 3,
    },
    initializer_list_string_view {
        __begin_: ReadStages_kKeys_value_3.p() as *const basic_string_view<i8, char_traits_i8>,
        __size_: 4,
    },
    initializer_list_string_view {
        __begin_: ReadStages_kKeys_value_4.p() as *const basic_string_view<i8, char_traits_i8>,
        __size_: 11,
    },
    initializer_list_string_view {
        __begin_: ReadStages_kKeys_value_5.p() as *const basic_string_view<i8, char_traits_i8>,
        __size_: 1,
    },
]);

pub static ReadStages_kKeys_value: rt::Const<[basic_string_view<i8, char_traits_i8>; 4]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"enabled".as_ptr(), __size_: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"min_values".as_ptr(),
        __size_: 10,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"extra_values".as_ptr(),
        __size_: 12,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"from_scratch".as_ptr(),
        __size_: 12,
        _of: std::marker::PhantomData,
    },
]);

pub static ReadStages_kKeys_value_2: rt::Const<[basic_string_view<i8, char_traits_i8>; 3]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"consecutive".as_ptr(),
        __size_: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> { __data_: c"rounds".as_ptr(), __size_: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"scratch_codegen".as_ptr(),
        __size_: 15,
        _of: std::marker::PhantomData,
    },
]);

pub static ReadStages_kKeys_value_3: rt::Const<[basic_string_view<i8, char_traits_i8>; 4]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"min_reruns".as_ptr(),
        __size_: 10,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"min_stable_reruns".as_ptr(),
        __size_: 17,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"max_reruns".as_ptr(),
        __size_: 10,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"flaky_threshold".as_ptr(),
        __size_: 15,
        _of: std::marker::PhantomData,
    },
]);

pub static ReadStages_kKeys_value_4: rt::Const<[basic_string_view<i8, char_traits_i8>; 11]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"enabled".as_ptr(), __size_: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"max_tests".as_ptr(),
        __size_: 9,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"max_time_ms".as_ptr(),
        __size_: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"max_rounds".as_ptr(),
        __size_: 10,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"target_time_ms".as_ptr(),
        __size_: 14,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"min_tests".as_ptr(),
        __size_: 9,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"probe_timeout_factor".as_ptr(),
        __size_: 20,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"probe_timeout_extra_ms".as_ptr(),
        __size_: 22,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"probe_timeout_min_ms".as_ptr(),
        __size_: 20,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"verify_attempts".as_ptr(),
        __size_: 15,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"reducers".as_ptr(),
        __size_: 8,
        _of: std::marker::PhantomData,
    },
]);

pub static ReadStages_kKeys_value_5: rt::Const<[basic_string_view<i8, char_traits_i8>; 1]> =
    rt::Const::new([basic_string_view::<i8, char_traits_i8> {
        __data_: c"save_corpus".as_ptr(),
        __size_: 11,
        _of: std::marker::PhantomData,
    }]);

pub unsafe fn StagesJson(ret: *mut basic_string<i8>, c: *const FuzzConfig) {
    let common = StagesJson_Lambda { c };
    rt::local!(stages, JsonObject);
    JsonObject::ctor(stages);
    let _stages = rt::guard(stages);
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        StagesJson_Lambda::call(&raw const common, stage::kPick, o);
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"pick".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_1.p(), o);
                    t_1.live()
                }),
            );
        }
    }
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o_2 = rt::guard(o);
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"enabled".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            (*c).value_prefix,
        );
        JsonObject::Add_bool(
            JsonObject::Add_i32(
                JsonObject::Add_i32(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"min_values".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_min_values,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"extra_values".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                (*c).prefix_extra_values,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"from_scratch".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_from_scratch,
        );
        StagesJson_Lambda::call(&raw const common, stage::kPrefix, o);
        {
            rt::temp!(t_2, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"prefix".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_2.p(), o);
                    t_2.live()
                }),
            );
        }
    }
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o_3 = rt::guard(o);
        JsonObject::Add_i32(
            JsonObject::Add_i32(
                JsonObject::Add_i32(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"consecutive".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).consecutive_mutations,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rounds".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*c).mutation_rounds,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"scratch_codegen".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).scratch_codegen_links,
        );
        StagesJson_Lambda::call(&raw const common, stage::kMutate, o);
        {
            rt::temp!(t_3, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutate".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_3.p(), o);
                    t_3.live()
                }),
            );
        }
    }
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o_4 = rt::guard(o);
        JsonObject::Add_i32(
            JsonObject::Add_i32(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_reruns".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).min_reruns,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_stable_reruns".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*c).min_stable_reruns,
        );
        JsonObject::Add_i32(
            JsonObject::Add_i32(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"max_reruns".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).max_reruns,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flaky_threshold".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).flaky_threshold,
        );
        StagesJson_Lambda::call(&raw const common, stage::kCheck, o);
        {
            rt::temp!(t_4, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"check".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_4.p(), o);
                    t_4.live()
                }),
            );
        }
    }
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o_5 = rt::guard(o);
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"enabled".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            (*c).minimize,
        );
        JsonObject::Add_usize(
            JsonObject::Add_i32(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"max_tests".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                (*c).minimizer.max_tests,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_time_ms".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_time_ms,
        );
        JsonObject::Add_usize(
            JsonObject::Add_i32(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"max_rounds".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).minimizer.max_rounds,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_time_ms".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.target_time_ms,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_tests".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.min_tests,
        );
        JsonObject::Add(
            JsonObject::Add(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"probe_timeout_factor".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                (*c).probe_timeout_factor,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"probe_timeout_extra_ms".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            (*c).probe_timeout_extra_ms,
        );
        JsonObject::Add_i32(
            JsonObject::Add(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"probe_timeout_min_ms".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                (*c).probe_timeout_min_ms,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"verify_attempts".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).verify_attempts,
        );
        {
            // The effective order: without a configured list, the default one.
            rt::local!(reducers, vector_string);
            vector_string::__Cr_ctor_vector_string_ref_80f08(reducers, &raw const (*c).minimizer_reducers);
            let _reducers = rt::guard(reducers);
            if vector_string::empty(reducers) {
                vector_string::assign_a414(
                    reducers,
                    vector_string_view::begin_const(Minimizer::DefaultOrder()),
                    vector_string_view::end_const(Minimizer::DefaultOrder()),
                );
            }
            JsonObject::AddArray_vector_string_ref(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reducers".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                reducers,
            );
        }
        StagesJson_Lambda::call(&raw const common, stage::kMinimize, o);
        {
            rt::temp!(t_5, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"minimize".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_5.p(), o);
                    t_5.live()
                }),
            );
        }
    }
    {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o_6 = rt::guard(o);
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"save_corpus".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            (*c).save_corpus,
        );
        StagesJson_Lambda::call(&raw const common, stage::kPublish, o);
        {
            rt::temp!(t_6, basic_string<i8>);
            JsonObject::AddRaw(
                stages,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"publish".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_6.p(), o);
                    t_6.live()
                }),
            );
        }
    }
    JsonObject::ToString(ret, stages);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StagesJson_Lambda {
    pub c: *const FuzzConfig,
}

impl StagesJson_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stage: Stage, o: *mut JsonObject) {
        let opt = FuzzConfig::stage_const((*this).c, stage);
        JsonObject::Add_i8_ptr(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"log".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            if (*opt).events { c"events".as_ptr() } else { c"off".as_ptr() },
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"capture".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    CaptureRule::ToJson(t_1.p(), &raw const (*opt).capture);
                    t_1.live()
                }),
            );
        }
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stats".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*opt).stats,
        );
    }
}

/// Applies one layer of JSON configuration to `c`. If `kept_extra_args` is
/// not null, it collects the "d8_extra_args" that are still in the d8 flags
/// after this layer.
pub unsafe fn ApplyJson(
    json: *const JsonValue,
    c: *mut FuzzConfig,
    error: *mut basic_string<i8>,
    kept_extra_args: *mut vector_string,
) -> bool {
    if !JsonValue::is_object(json) {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"config: top level must be an object".as_ptr());
        return false;
    }
    (*c).jobs = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"jobs".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        (*c).jobs as isize,
    ) as i32;
    (*c).seed = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seed".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        (*c).seed as isize,
    ) as usize;
    {
        rt::temp!(t_1, basic_string<i8>);
        JsonValue::GetString(
            t_1.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out_dir".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).out_dir),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).out_dir, t_1.live());
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        JsonValue::GetString(
            t_2.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"import_root".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).import_root),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).import_root, t_2.live());
    }
    (*c).duration_sec = JsonValue::GetNumber(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"duration_sec".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        (*c).duration_sec,
    );
    (*c).max_execs = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_execs".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        (*c).max_execs as isize,
    ) as usize;
    (*c).stats_interval_sec = JsonValue::GetNumber(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"stats_interval_sec".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        (*c).stats_interval_sec,
    );
    (*c).component_stats = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"component_stats".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*c).component_stats,
    );
    (*c).save_corpus = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"save_corpus".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        (*c).save_corpus,
    );
    (*c).introspect = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"introspect".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*c).introspect,
    );
    (*c).introspect_timeout_ms = JsonValue::GetNumber(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"introspect_timeout_ms".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        (*c).introspect_timeout_ms,
    );
    {
        rt::temp!(t_3, basic_string<i8>);
        JsonValue::GetString(
            t_3.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8_flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).v8_flags),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).v8_flags, t_3.live());
    }
    (*c).syntax_check = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"syntax_check".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        (*c).syntax_check,
    );
    (*c).consecutive_mutations = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"consecutive_mutations".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        (*c).consecutive_mutations as isize,
    ) as i32;
    (*c).mutation_rounds = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutation_rounds".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*c).mutation_rounds as isize,
    ) as i32;
    (*c).min_reruns = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"min_reruns".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*c).min_reruns as isize,
    ) as i32;
    (*c).min_stable_reruns = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"min_stable_reruns".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        (*c).min_stable_reruns as isize,
    ) as i32;
    (*c).max_reruns = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_reruns".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*c).max_reruns as isize,
    ) as i32;
    (*c).flaky_threshold = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"flaky_threshold".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*c).flaky_threshold as isize,
    ) as i32;
    (*c).value_prefix = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value_prefix".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        (*c).value_prefix,
    );
    (*c).minimize = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        (*c).minimize,
    );
    (*c).minimize_crashes = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize_crashes".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_crashes,
    );
    (*c).harvest_crashes = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"harvest_crashes".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        (*c).harvest_crashes,
    );
    (*c).randomize_d8_flags = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"randomize_d8_flags".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        (*c).randomize_d8_flags,
    );
    {
        rt::temp!(t_4, basic_string<i8>);
        JsonValue::GetString(
            t_4.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8_flag_profile".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).d8_flag_profile),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).d8_flag_profile, t_4.live());
    }
    (*c).minimize_code_edges = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize_code_edges".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_code_edges,
    );
    (*c).minimize_imports = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize_imports".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_imports,
    );
    (*c).import_all = JsonValue::GetBool(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"import_all".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        (*c).import_all,
    );
    (*c).initial_programs = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"initial_programs".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        (*c).initial_programs as isize,
    ) as i32;
    if JsonValue::Has(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"scheduler".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t_5, SelectionConfig);
            let v_6 = t_5.p();
            JsonValue::GetString(
                &raw mut (*v_6).strategy,
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"scheduler".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
            );
            JsonValue::ctor(&raw mut (*v_6).params);
            SelectionConfig::op_assign(&raw mut (*c).selection.seeds, t_5.live());
        }
    }
    (*c).crash_reruns = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash_reruns".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        (*c).crash_reruns as isize,
    ) as i32;
    (*c).crash_reruns_stop_after = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash_reruns_stop_after".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
        (*c).crash_reruns_stop_after as isize,
    ) as i32;
    (*c).max_crashes_per_signature = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_crashes_per_signature".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
        (*c).max_crashes_per_signature as isize,
    ) as i32;
    (*c).minimize_crashes_per_signature = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimize_crashes_per_signature".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_crashes_per_signature as isize,
    ) as i32;
    (*c).crash_history = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash_history".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        (*c).crash_history as isize,
    ) as i32;
    (*c).crash_history_budget_sec = JsonValue::GetNumber(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash_history_budget_sec".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        (*c).crash_history_budget_sec,
    );
    (*c).crash_bundle_runs = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash_bundle_runs".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        (*c).crash_bundle_runs as isize,
    ) as i32;
    (*c).target.timeout_us = rt::f64_to_usize(
        JsonValue::GetNumber(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"timeout_ms".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*c).target.timeout_us as f64 / 1000.0,
        ) * 1000.0,
    );
    (*c).target.max_execs_before_respawn = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max_execs_before_respawn".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        (*c).target.max_execs_before_respawn as isize,
    ) as i32;
    if JsonValue::Has(
        json,
        basic_string_view::<i8, char_traits_i8> { __data_: c"d8".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) {
        {
            rt::temp!(t_7, basic_string<i8>);
            JsonValue::GetString(
                t_7.p(),
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).target.executable, t_7.live());
        }
    }
    let d8_args = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"d8_args".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(d8_args) {
        // "d8_args" replaces all the d8 flags of the earlier layers.
        vector_string::__Cr_clear_1091c(&raw mut (*c).target.args);
        if !kept_extra_args.is_null() {
            vector_string::__Cr_clear_1091c(kept_extra_args);
        }
        let range_1 = JsonValue::as_array(d8_args);
        for arg in rt::each(vector_JsonValue::begin_const(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
            if JsonValue::is_string(arg) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).target.args, JsonValue::as_string(arg));
            }
        }
    }
    // Appended to the d8 flags, like --d8-extra-args (presets use it).
    let d8_extra_args = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"d8_extra_args".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(d8_extra_args) {
        let range_2 = JsonValue::as_array(d8_extra_args);
        for arg in rt::each(vector_JsonValue::begin_const(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
            if JsonValue::is_string(arg) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).target.args, JsonValue::as_string(arg));
                if !kept_extra_args.is_null() {
                    vector_string::__Cr_push_back_string_ref_ccded(kept_extra_args, JsonValue::as_string(arg));
                }
            }
        }
    }
    ReadMinimizerOptions(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ),
        &raw mut (*c).minimizer,
    );
    ReadMinimizerOptions(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_minimizer".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ),
        &raw mut (*c).crash_minimizer,
    );
    let imports = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"imports".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(imports) {
        vector_string::__Cr_clear_1091c(&raw mut (*c).imports);
        let range_3 = JsonValue::as_array(imports);
        for path in rt::each(vector_JsonValue::begin_const(range_3).__i_, vector_JsonValue::end_const(range_3).__i_) {
            if JsonValue::is_string(path) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).imports, JsonValue::as_string(path));
            }
        }
    }
    if JsonValue::Has(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"prelude".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t_8, basic_string<i8>);
            JsonValue::GetString(
                t_8.p(),
                json,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"prelude".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"default".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).prelude_source, t_8.live());
        }
    }
    // When both "imports" and "init" are present (such as in a full config dump
    // where "imports" is edited in place), keep explicit "imports" if "init"
    // only carries the default "generate" strategy.
    rt::local!(explicit_imports, vector_string);
    vector_string::__Cr_ctor_vector_string_ref_80f08(explicit_imports, &raw const (*c).imports);
    let _explicit_imports = rt::guard(explicit_imports);
    if !ReadInitConfig(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"init".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !ReadAcceptConfig(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"accept".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !ReadAmplifyConfig(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"amplify".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !ReadCoverageConfig(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"coverage".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) {
        return false;
    }
    if {
        rt::temp!(t_9, basic_string<i8>);
        vector_string::empty(&raw const (*c).imports)
            && !vector_string::empty(explicit_imports)
            && op_eq_i8_char_traits_i8_allocator_i8(
                {
                    JsonValue::GetString(
                        t_9.p(),
                        JsonValue::Get(
                            json,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"init".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"strategy".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t_9.live()
                },
                c"generate".as_ptr(),
            )
            && JsonValue::is_array(imports)
            && !vector_JsonValue::empty(JsonValue::as_array(imports))
    } {
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*c).imports, explicit_imports);
    }
    let selection = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"selection".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(selection) && !JsonValue::is_object(selection) {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"config: \"selection\" must be an object".as_ptr());
        return false;
    }
    if !ReadSelectionConfig(selection, c"seeds".as_ptr(), &raw mut (*c).selection.seeds, error)
        || !ReadSelectionConfig(selection, c"partners".as_ptr(), &raw mut (*c).selection.partners, error)
        || !ReadSelectionConfig(selection, c"mutators".as_ptr(), &raw mut (*c).selection.mutators, error)
        || !ReadSelectionConfig(selection, c"generators".as_ptr(), &raw mut (*c).selection.generators, error)
    {
        return false;
    }
    // Legacy shorthands: {"mutators": {"Name": weight}}, same for generators.
    let mut pairs = vector_pair_string_f64::new();
    let _pairs = rt::guard(&raw mut pairs);
    if !ReadLegacyWeights(json, c"mutators".as_ptr(), &raw mut pairs, error)
        || !AddWeightOverrides(&raw mut (*c).selection.mutators, &raw const pairs, error)
    {
        return false;
    }
    vector_pair_string_f64::__Cr_clear_198a7(&raw mut pairs);
    if !ReadLegacyWeights(json, c"generators".as_ptr(), &raw mut pairs, error)
        || !AddWeightOverrides(&raw mut (*c).selection.generators, &raw const pairs, error)
    {
        return false;
    }
    // Tunables: {"name": value}.
    let tunables = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"tunables".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(tunables) {
        if !JsonValue::is_object(tunables) {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"config: \"tunables\" must be an object of {\"name\": number}".as_ptr(),
            );
            return false;
        }
        let range_4 = JsonValue::as_object(tunables);
        let mut begin_4 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_4);
        let end_4 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_4);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_4, end_4) {
            let parts = begin_4.op_deref();
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
            let value = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
            if !JsonValue::is_number(value) {
                {
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_10.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_11.p(), c"config: tunable \"".as_ptr(), name);
                            t_11.live()
                        },
                        c"\" must be a number".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_10.live());
                }
                return false;
            }
            if !TunableRegistry::Set(
                TunableRegistry::Instance(),
                <basic_string<i8>>::to_string_view(name),
                JsonValue::as_number(value),
                error,
            ) {
                {
                    rt::temp!(t_12, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_12.p(), c"config: ".as_ptr(), error);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_12.live());
                }
                return false;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_4);
        }
    }
    // The "stages" block last: it groups the same parameters by stage and
    // wins over the flat keys above.
    ReadStages(json, c, error)
}

impl FuzzConfig {
    /// Applies --config (a file, or inline JSON starting with '{') then the
    /// command line flags. `for_run` is false only for --dump-config: then no
    /// target is needed and no clock seed is drawn.
    pub unsafe fn Load(flags: *const Flags, c: *mut Self, error: *mut basic_string<i8>, for_run: bool) -> bool {
        TunableRegistry::Reset(TunableRegistry::Instance());
        {
            rt::temp!(t_1, vector_string);
            TargetOptions::DefaultArgs(t_1.p());
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*c).target.args, t_1.live());
        }
        // Fuzzing favours a short timeout: a mutant that runs longer than that is
        // almost always an endless loop, and it would eat the time of ten others.
        (*c).target.timeout_us = 500 * 1000;
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*c).prelude_source, c"default".as_ptr());
        // The "d8_extra_args" of the preset and of --config. The flag --d8-args
        // replaces the other d8 flags and keeps these flags.
        let mut kept_extra_args = vector_string::new();
        let _kept_extra_args = rt::guard(&raw mut kept_extra_args);
        // Layer 1b: a preset (DESIGN.md 8), a configuration for one use case:
        // --preset=NAME loads experimental/redline/presets/NAME.json (found next to
        // the binary, like the testdata), --preset=FILE.json any file. --config and
        // the flags override it.
        rt::local!(preset, basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            Flags::GetString(
                preset,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"preset".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
        let _preset = rt::guard(preset);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(preset) {
            rt::local!(path, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(path, preset);
            let _path = rt::guard(path);
            if <basic_string<i8>>::find(path, b'/' as i8, 0) == usize::MAX
                && <basic_string<i8>>::find_i8_ptr_usize_const(path, c".json".as_ptr(), 0) == usize::MAX
            {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_5.p(),
                                        {
                                            RedlineDataDir(t_6.p(), {
                                                <basic_string<i8>>::ctor_0(
                                                    t_7.p(),
                                                    c"presets".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_7.live()
                                            });
                                            t_6.live()
                                        },
                                        c"/".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                preset,
                            );
                            t_4.live()
                        },
                        c".json".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(path, t_3.live());
                }
            }
            rt::local!(text, basic_string<i8>);
            <basic_string<i8>>::ctor(text);
            let _text = rt::guard(text);
            if !ReadFileToString(path, text, error) {
                {
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_9.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c"--preset=".as_ptr(), preset);
                                    t_10.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_9.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_8.live());
                }
                return false;
            }
            rt::local!(json, JsonValue);
            JsonValue::ctor(json);
            let _json = rt::guard(json);
            if !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error)
                || !ApplyJson(json, c, error, &raw mut kept_extra_args)
            {
                {
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_11.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_12.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(t_13.p(), c"--preset=".as_ptr(), preset);
                                    t_13.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_12.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_11.live());
                }
                return false;
            }
        }
        // Layer 2: config file, or inline JSON ('{...}') for a one-off override
        // of any key from the command line.
        rt::local!(config_arg, basic_string<i8>);
        {
            rt::temp!(t_14, basic_string<i8>);
            Flags::GetString(
                config_arg,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"config".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_14.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_14.live()
                },
            );
        }
        let _config_arg = rt::guard(config_arg);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(config_arg) {
            rt::local!(text, basic_string<i8>);
            <basic_string<i8>>::ctor(text);
            let _text_2 = rt::guard(text);
            rt::local!(where_, basic_string<i8>);
            <basic_string<i8>>::ctor_0(where_, c"--config".as_ptr(), rt::zeroed!(allocator<i8>));
            let _where = rt::guard(where_);
            if *<basic_string<i8>>::__Cr_op_index_usize_7901d(config_arg, 0) as u8 == b'{' {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(text, config_arg);
            } else {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(where_, config_arg);
                if !ReadFileToString(config_arg, text, error) {
                    return false;
                }
            }
            rt::local!(json, JsonValue);
            JsonValue::ctor(json);
            let _json_2 = rt::guard(json);
            if !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error) {
                {
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_15.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_16.p(),
                                where_,
                                c":".as_ptr(),
                            );
                            t_16.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_15.live());
                }
                return false;
            }
            if !ApplyJson(json, c, error, &raw mut kept_extra_args) {
                return false;
            }
        }
        // Layer 3: command line. Each target flag overrides the file only when
        // given; the executable falls back to the file, then to $REDLINE_D8.
        {
            rt::local!(d8, basic_string<i8>);
            {
                rt::temp!(t_17, basic_string<i8>);
                Flags::GetString(
                    d8,
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d8".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_17.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_17.live()
                    },
                );
            }
            let _d8 = rt::guard(d8);
            if <basic_string<i8>>::__Cr_empty_const_672c8(d8) {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(d8, &raw const (*c).target.executable);
            }
            if <basic_string<i8>>::__Cr_empty_const_672c8(d8) {
                let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
                if !from_env.is_null() {
                    <basic_string<i8>>::op_assign_i8_ptr(d8, from_env);
                }
            }
            if <basic_string<i8>>::__Cr_empty_const_672c8(d8) && for_run {
                <basic_string<i8>>::op_assign_i8_ptr(
                    error,
                    c"No target given: pass --d8=PATH, set \"d8\" in the config or $REDLINE_D8".as_ptr(),
                );
                return false;
            }
            if for_run
                && !<basic_string<i8>>::__Cr_empty_const_672c8(d8)
                && access(<basic_string<i8>>::__Cr_c_str_const_e0295(d8), 1) != 0
            {
                {
                    rt::temp!(t_18, basic_string<i8>);
                    StringPrintf(
                        t_18.p(),
                        c"--d8=%s is not an executable file: %s".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(d8), strerror(*__errno_location())),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_18.live());
                }
                return false;
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*c).target.executable, d8);
            if Flags::Has(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8-args".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, vector_string);
                    SplitWhitespace(t_19.p(), {
                        Flags::GetString(
                            t_20.p(),
                            flags,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"d8-args".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                            {
                                <basic_string<i8>>::ctor_0(t_21.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                t_21.live()
                            },
                        );
                        t_20.live()
                    });
                    vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*c).target.args, t_19.live());
                }
                vector_string::insert___wrap_iter_string_ptr_0(
                    &raw mut (*c).target.args,
                    __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(&raw mut (*c).target.args)),
                    vector_string::begin(&raw mut kept_extra_args),
                    vector_string::end(&raw mut kept_extra_args),
                );
            }
            {
                rt::local!(range_1, vector_string);
                {
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, basic_string<i8>);
                    Flags::GetString(
                        t_22.p(),
                        flags,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"d8-extra-args".as_ptr(),
                            __size_: 13,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_23.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_23.live()
                        },
                    );
                    SplitWhitespace(range_1, t_22.live());
                }
                let _range_1 = rt::guard(range_1);
                for arg in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).target.args, arg);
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
                            rt::temp!(t_24, basic_string<i8>);
                            StringPrintf(
                                t_24.p(),
                                c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(entry)),
                            );
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_24.live());
                        }
                        return false;
                    }
                    {
                        rt::temp!(t_25, basic_string<i8>);
                        rt::temp!(t_26, basic_string<i8>);
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_25.p(), entry, 0, eq);
                        vector_pair_string_string::emplace_back_string_string(
                            &raw mut (*c).target.extra_env,
                            t_25.live(),
                            {
                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                    t_26.p(),
                                    entry,
                                    eq.wrapping_add(1),
                                    usize::MAX,
                                );
                                t_26.live()
                            },
                        );
                    }
                }
            }
            if Flags::Has(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"timeout-ms".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) {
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
                (*c).target.timeout_us = (timeout_ms as usize).wrapping_mul(1000);
            }
            if Flags::Has(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"max-execs-before-respawn".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
            ) {
                (*c).target.max_execs_before_respawn = Flags::GetInt(
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"max-execs-before-respawn".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    },
                    1000,
                ) as i32;
            }
            (*c).target.capture_output = Flags::GetBool(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"capture-output".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                (*c).target.capture_output,
            );
        }
        (*c).jobs = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"jobs".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*c).jobs as isize,
        ) as i32;
        (*c).seed = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"seed".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*c).seed as isize,
        ) as usize;
        // Coverage counters and change-based fuzzing.
        {
            rt::temp!(t_28, basic_string<i8>);
            rt::temp!(t_27, basic_string<i8>);
            Flags::GetString(
                t_27.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"targets".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_28.p(), &raw const (*c).targets_file);
                    t_28.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).targets_file, t_27.live());
        }
        (*c).watch_optimized = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"watch-optimized".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).watch_optimized,
        );
        (*c).focus = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"focus".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*c).focus,
        );
        let w = &raw mut (*c).feature_weights;
        (*w).target_boost = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target-boost".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*w).target_boost,
        );
        (*w).builtins = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"builtins-weight".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*w).builtins,
        );
        (*w).optimized = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"optimized-weight".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*w).optimized,
        );
        (*w).bucket = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bucket-weight".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*w).bucket,
        );
        (*w).unfocused = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"unfocused-weight".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*w).unfocused,
        );
        (*w).optimized_in_focus = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"focus-optimized".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*w).optimized_in_focus,
        );
        {
            rt::local!(t_29, [f64; 5]);
            *(t_29 as *mut f64) = (*w).target_boost;
            *(t_29 as *mut f64).add(1) = (*w).builtins;
            *(t_29 as *mut f64).add(2) = (*w).optimized;
            *(t_29 as *mut f64).add(3) = (*w).bucket;
            *(t_29 as *mut f64).add(4) = (*w).unfocused;
            let range_3 = initializer_list::<f64> { __begin_: t_29 as *const f64, __size_: 5 };
            for x in rt::values(range_3.begin(), range_3.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"the coverage weights must be finite and >= 0".as_ptr(),
                    );
                    return false;
                }
            }
        }
        {
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            Flags::GetString(
                t_30.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"out".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_31.p(), &raw const (*c).out_dir);
                    t_31.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).out_dir, t_30.live());
        }
        {
            rt::temp!(t_33, basic_string<i8>);
            rt::temp!(t_32, basic_string<i8>);
            Flags::GetString(
                t_32.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"import-root".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_33.p(), &raw const (*c).import_root);
                    t_33.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).import_root, t_32.live());
        }
        (*c).duration_sec = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"duration".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            (*c).duration_sec,
        );
        (*c).max_execs = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max-execs".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*c).max_execs as isize,
        ) as usize;
        (*c).stats_interval_sec = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stats-interval".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            (*c).stats_interval_sec,
        );
        (*c).component_stats = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"component-stats".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).component_stats,
        );
        (*c).save_corpus = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"save-corpus".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            (*c).save_corpus,
        );
        (*c).quiet = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"quiet".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*c).quiet,
        );
        (*c).introspect = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"introspect".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*c).introspect,
        );
        (*c).syntax_check = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"syntax-check".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*c).syntax_check,
        );
        (*c).consecutive_mutations = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"consecutive-mutations".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            (*c).consecutive_mutations as isize,
        ) as i32;
        (*c).mutation_rounds = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rounds".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*c).mutation_rounds as isize,
        ) as i32;
        (*c).min_reruns = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min-reruns".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*c).min_reruns as isize,
        ) as i32;
        (*c).min_stable_reruns = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min-stable-reruns".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*c).min_stable_reruns as isize,
        ) as i32;
        (*c).max_reruns = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max-reruns".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*c).max_reruns as isize,
        ) as i32;
        (*c).flaky_threshold = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flaky-threshold".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).flaky_threshold as isize,
        ) as i32;
        (*c).value_prefix = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"value-prefix".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*c).value_prefix,
        );
        (*c).minimize = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            (*c).minimize,
        );
        (*c).harvest_crashes = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"harvest-crashes".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).harvest_crashes,
        );
        (*c).randomize_d8_flags = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"randomize-d8-flags".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            (*c).randomize_d8_flags,
        );
        {
            rt::temp!(t_35, basic_string<i8>);
            rt::temp!(t_34, basic_string<i8>);
            Flags::GetString(
                t_34.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8-flag-profile".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_35.p(), &raw const (*c).d8_flag_profile);
                    t_35.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).d8_flag_profile, t_34.live());
        }
        (*c).minimize_code_edges = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize-code-edges".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_code_edges,
        );
        (*c).minimize_crashes = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize-crashes".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_crashes,
        );
        (*c).minimize_imports = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize-imports".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_imports,
        );
        (*c).import_all = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"import-all".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*c).import_all,
        );
        (*c).initial_programs = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"initial-programs".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*c).initial_programs as isize,
        ) as i32;
        (*c).minimizer.max_tests = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer-max-tests".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_tests as isize,
        ) as i32;
        (*c).minimizer.max_time_ms = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer-max-time-ms".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_time_ms as isize,
        ) as usize;
        (*c).minimizer.target_time_ms = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer-target-time-ms".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.target_time_ms as isize,
        ) as usize;
        (*c).crash_reruns = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-reruns".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*c).crash_reruns as isize,
        ) as i32;
        (*c).max_crashes_per_signature = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max-crashes-per-signature".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            (*c).max_crashes_per_signature as isize,
        ) as i32;
        (*c).minimize_crashes_per_signature = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize-crashes-per-signature".as_ptr(),
                __size_: 30,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_crashes_per_signature as isize,
        ) as i32;
        (*c).crash_history = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-history".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*c).crash_history as isize,
        ) as i32;
        (*c).crash_history_budget_sec = Flags::GetDouble(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-history-budget".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            (*c).crash_history_budget_sec,
        );
        (*c).crash_bundle_runs = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-bundle-runs".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*c).crash_bundle_runs as isize,
        ) as i32;
        (*c).crash_minimizer.max_tests = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-minimizer-max-tests".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            (*c).crash_minimizer.max_tests as isize,
        ) as i32;
        (*c).crash_minimizer.max_time_ms = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash-minimizer-max-time-ms".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
            (*c).crash_minimizer.max_time_ms as isize,
        ) as usize;
        if Flags::Has(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"scheduler".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            // The flag names a strategy without parameters: it replaces the
            // whole seeds setting, including parameters a config file gave to
            // another strategy.
            {
                rt::temp!(t_38, basic_string<i8>);
                rt::temp!(t_36, SelectionConfig);
                let v_37 = t_36.p();
                Flags::GetString(
                    &raw mut (*v_37).strategy,
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"scheduler".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_38.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_38.live()
                    },
                );
                JsonValue::ctor(&raw mut (*v_37).params);
                SelectionConfig::op_assign(&raw mut (*c).selection.seeds, t_36.live());
            }
        }
        {
            rt::temp!(t_40, basic_string<i8>);
            rt::temp!(t_39, basic_string<i8>);
            Flags::GetString(
                t_39.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v8-flags".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_40.p(), &raw const (*c).v8_flags);
                    t_40.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).v8_flags, t_39.live());
        }
        {
            rt::local!(range_4, vector_string);
            Flags::GetList(
                range_4,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"import".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            let _range_4 = rt::guard(range_4);
            for path in rt::each(vector_string::begin(range_4).__i_, vector_string::end(range_4).__i_) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*c).imports, path);
            }
        }
        let mut pairs = vector_pair_string_f64::new();
        let _pairs = rt::guard(&raw mut pairs);
        if {
            rt::temp!(t_41, vector_string);
            Flags::GetList(
                t_41.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutator-weights".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            !ParseWeightList(t_41.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::local!(range_5, vector_string);
            Flags::GetList(
                range_5,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"disable-mutator".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            let _range_5 = rt::guard(range_5);
            for name in rt::each(vector_string::begin(range_5).__i_, vector_string::end(range_5).__i_) {
                vector_pair_string_f64::emplace_back_string_ref_f64(&raw mut pairs, name, &mut 0.0);
            }
        }
        if !AddWeightOverrides(&raw mut (*c).selection.mutators, &raw const pairs, error) {
            return false;
        }
        vector_pair_string_f64::__Cr_clear_198a7(&raw mut pairs);
        if {
            rt::temp!(t_42, vector_string);
            Flags::GetList(
                t_42.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"generator-weights".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            !ParseWeightList(t_42.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::local!(range_6, vector_string);
            Flags::GetList(
                range_6,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"disable-generator".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            let _range_6 = rt::guard(range_6);
            for name in rt::each(vector_string::begin(range_6).__i_, vector_string::end(range_6).__i_) {
                vector_pair_string_f64::emplace_back_string_ref_f64(&raw mut pairs, name, &mut 0.0);
            }
        }
        if !AddWeightOverrides(&raw mut (*c).selection.generators, &raw const pairs, error) {
            return false;
        }
        (*c).prefix_min_values = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prefix-min-values".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_min_values as isize,
        ) as i32;
        (*c).prefix_extra_values = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prefix-extra-values".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_extra_values as isize,
        ) as i32;
        (*c).prefix_from_scratch = Flags::GetBool(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prefix-from-scratch".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_from_scratch,
        );
        (*c).scratch_codegen_links = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"scratch-codegen".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*c).scratch_codegen_links as isize,
        ) as i32;
        {
            rt::local!(range_7, vector_string);
            Flags::GetList(
                range_7,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"capture".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                b';' as i8,
            );
            let _range_7 = rt::guard(range_7);
            for rule in rt::each(vector_string::begin(range_7).__i_, vector_string::end(range_7).__i_) {
                let mut stage: Stage = 0;
                let mut capture = CaptureRule::new();
                let _capture = rt::guard(&raw mut capture);
                if !CaptureRule::FromFlag(
                    <basic_string<i8>>::to_string_view(rule),
                    &raw mut stage,
                    &raw mut capture,
                    error,
                ) {
                    return false;
                }
                CaptureRule::redline_op_assign_CaptureRule_ref_bc8e1(
                    &raw mut (*Self::stage(c, stage)).capture,
                    &raw const capture,
                );
            }
        }
        if {
            rt::temp!(t_44, basic_string<i8>);
            rt::temp!(t_43, basic_string<i8>);
            Flags::Has(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"tunable".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) && !TunableRegistry::SetFromList(
                TunableRegistry::Instance(),
                <basic_string<i8>>::to_string_view({
                    Flags::GetString(
                        t_43.p(),
                        flags,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"tunable".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_44.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_44.live()
                        },
                    );
                    t_43.live()
                }),
                error,
            )
        } {
            return false;
        }
        {
            rt::local!(range_8, vector_string);
            Flags::GetList(
                range_8,
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stage-log".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            let _range_8 = rt::guard(range_8);
            for name in rt::each(vector_string::begin(range_8).__i_, vector_string::end(range_8).__i_) {
                let mut stage: Stage = 0;
                if !ParseStage(<basic_string<i8>>::to_string_view(name), &raw mut stage) {
                    {
                        rt::temp!(t_46, basic_string<i8>);
                        rt::temp!(t_45, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_45.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_46.p(),
                                    c"--stage-log: unknown stage '".as_ptr(),
                                    name,
                                );
                                t_46.live()
                            },
                            c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_45.live());
                    }
                    return false;
                }
                (*Self::stage(c, stage)).events = true;
            }
        }
        if Flags::Has(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                rt::temp!(t_48, basic_string<i8>);
                rt::temp!(t_47, basic_string<i8>);
                Flags::GetString(
                    t_47.p(),
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"prelude".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(t_48.p(), c"default".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_48.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).prelude_source, t_47.live());
            }
        }
        // Resolve the prelude.
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*c).prelude_source)
            || op_eq_i8_char_traits_i8_allocator_i8(&raw const (*c).prelude_source, c"default".as_ptr())
        {
            {
                rt::temp!(t_49, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(t_49.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*c).prelude, t_49.live());
            }
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*c).prelude_source, c"default".as_ptr());
        } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*c).prelude_source, c"none".as_ptr()) {
            <basic_string<i8>>::clear(&raw mut (*c).prelude);
        } else if !ReadFileToString(&raw const (*c).prelude_source, &raw mut (*c).prelude, error) {
            return false;
        }
        // Validation.
        if (*c).jobs < 1 {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"--jobs must be at least 1".as_ptr());
            return false;
        }
        let mut flag_profile: D8FlagProfile = 0;
        if !ParseD8FlagProfile(&raw const (*c).d8_flag_profile, &raw mut flag_profile) {
            {
                rt::temp!(t_51, basic_string<i8>);
                rt::temp!(t_50, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_50.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_51.p(),
                            c"d8_flag_profile must be \"maglev\" or \"turbolev\", not \"".as_ptr(),
                            &raw const (*c).d8_flag_profile,
                        );
                        t_51.live()
                    },
                    c"\"".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_50.live());
            }
            return false;
        }
        // The run seed is drawn only when there is a run; --dump-config shows 0
        // (= from the clock) like the configuration said.
        if (*c).seed == 0 && for_run {
            (*c).seed = WallClockNowMs() ^ 0x5eed5eed5eed;
        }
        if (*c).consecutive_mutations < 1 {
            (*c).consecutive_mutations = 1;
        }
        if (*c).mutation_rounds < 0 {
            (*c).mutation_rounds = 0;
        }
        if (*c).prefix_min_values < 1 {
            (*c).prefix_min_values = 1;
        }
        if (*c).prefix_extra_values < 0 {
            (*c).prefix_extra_values = 0;
        }
        if (*c).scratch_codegen_links < 1 {
            (*c).scratch_codegen_links = 1;
        }
        if (*c).min_stable_reruns < 1 {
            (*c).min_stable_reruns = 1;
        }
        if (*c).min_reruns < (*c).min_stable_reruns {
            (*c).min_reruns = (*c).min_stable_reruns;
        }
        if (*c).max_reruns < (*c).min_reruns {
            (*c).max_reruns = (*c).min_reruns;
        }
        if (*c).flaky_threshold < 1 {
            (*c).flaky_threshold = 1;
        }
        if (*c).crash_reruns < 1 {
            (*c).crash_reruns = 1;
        }
        if (*c).crash_reruns_stop_after < 1 {
            (*c).crash_reruns_stop_after = 1;
        }
        if (*c).max_crashes_per_signature < 1 {
            (*c).max_crashes_per_signature = 1;
        }
        if (*c).crash_history < 0 {
            (*c).crash_history = 0;
        }
        if (*c).verify_attempts < 1 {
            (*c).verify_attempts = 1;
        }
        (*c).probe_timeout_factor = rt::max(0.0f64, (*c).probe_timeout_factor);
        (*c).probe_timeout_extra_ms = rt::max(0.0f64, (*c).probe_timeout_extra_ms);
        (*c).probe_timeout_min_ms = rt::max(0.0f64, (*c).probe_timeout_min_ms);
        (*c).introspect_timeout_ms = rt::max(1.0f64, (*c).introspect_timeout_ms);
        if !Self::ValidateReducers(&raw const (*c).minimizer_reducers, error) {
            return false;
        }
        Self::ValidateSelection(&raw const (*c).selection, error)
    }

    /// Reports a reducer name in stages.minimize.reducers that does not exist.
    pub unsafe fn ValidateReducers(names: *const vector_string, error: *mut basic_string<i8>) -> bool {
        let mut known = vector_string::new();
        let _known = rt::guard(&raw mut known);
        {
            rt::local!(range_1, vector_unique_ptr_Reducer);
            Minimizer::CreateDefaultReducers(range_1);
            let _range_1 = rt::guard(range_1);
            for reducer in
                rt::each(vector_unique_ptr_Reducer::begin(range_1).__i_, vector_unique_ptr_Reducer::end(range_1).__i_)
            {
                vector_string::__Cr_push_back_string_ref_ccded(
                    &raw mut known,
                    Component::name((*reducer).op_arrow() as *const Component),
                );
            }
        }
        for name in rt::each(vector_string::begin_const(names).__i_, vector_string::end_const(names).__i_) {
            if __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr_string(
                    vector_string::begin(&raw mut known),
                    vector_string::end(&raw mut known),
                    name,
                ),
                vector_string::end(&raw mut known),
            ) {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_4.p(),
                                                c"config: unknown reducer \"".as_ptr(),
                                                name,
                                            );
                                            t_4.live()
                                        },
                                        c"\" in stages.minimize.reducers (known: ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    JoinNames(t_5.p(), &raw const known);
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
        }
        true
    }
}

/// The selectors built from `selection` exactly as the fuzzer builds them:
/// validation and the full configuration dump both go through here, so what
/// is reported is what will run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltSelectors {
    pub seeds: unique_ptr_Selector_const_Program,
    pub partners: unique_ptr_Selector_const_Program,
    /// owns the mutator selector
    pub mutators: unique_ptr_MutatorSet,
    /// owns the generator selector
    pub generators: unique_ptr_GeneratorSet,
}

impl rt::Destroy for BuiltSelectors {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltSelectors) { BuiltSelectors::dtor(this) }
}

impl BuiltSelectors {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            seeds: unique_ptr_Selector_const_Program::new_157(),
            partners: unique_ptr_Selector_const_Program::new_157(),
            mutators: unique_ptr_MutatorSet::new_157(),
            generators: unique_ptr_GeneratorSet::new_157(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_GeneratorSet::__Cr_dtor_eebc6(&raw mut (*this).generators);
        unique_ptr_MutatorSet::__Cr_dtor_68074(&raw mut (*this).mutators);
        unique_ptr_Selector_const_Program::__Cr_dtor_29149::<*const Program>(&raw mut (*this).partners);
        unique_ptr_Selector_const_Program::__Cr_dtor_29149::<*const Program>(&raw mut (*this).seeds);
    }
}

pub unsafe fn BuildSelectors(
    selection: *const FuzzConfig_SelectionSettings,
    out: *mut BuiltSelectors,
    error: *mut basic_string<i8>,
) -> bool {
    unique_ptr_Selector_const_Program::__Cr_op_assign_T_19d95::<*const Program>(
        &raw mut (*out).seeds,
        &mut rt::scoped(SelectorRegistry::<Program>::Create(
            SelectorRegistry::<Program>::redline_Instance_c61e6(),
            &raw const (*selection).seeds,
            error,
        ))
        .0,
    );
    if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
        (*out).seeds,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"selection.seeds: ".as_ptr(), error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    rt::local!(partners, SelectionConfig);
    SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(partners, &raw const (*selection).partners);
    let _partners = rt::guard(partners);
    if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*partners).strategy) {
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*partners).strategy, c"uniform-partner".as_ptr());
    }
    unique_ptr_Selector_const_Program::__Cr_op_assign_T_19d95::<*const Program>(
        &raw mut (*out).partners,
        &mut rt::scoped(SelectorRegistry::<Program>::Create(
            SelectorRegistry::<Program>::redline_Instance_c61e6(),
            partners,
            error,
        ))
        .0,
    );
    if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
        (*out).partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"selection.partners: ".as_ptr(), error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
        }
        return false;
    }
    unique_ptr_MutatorSet::op_assign_unique_ptr_MutatorSet_ref(
        &raw mut (*out).mutators,
        &mut rt::scoped(MutatorSet::CreateDefault()).0,
    );
    unique_ptr_GeneratorSet::op_assign_unique_ptr_GeneratorSet_ref(
        &raw mut (*out).generators,
        &mut rt::scoped(GeneratorSet::CreateDefault()).0,
    );
    let mut mutator_selector = SelectorRegistry::<Mutator>::Create(
        SelectorRegistry::<Mutator>::redline_Instance_e0fbf(),
        &raw const (*selection).mutators,
        error,
    );
    let _mutator_selector = rt::guard(&raw mut mutator_selector);
    if op_eq::<Selector<Mutator>, __Cr_default_delete_b7b17<Selector<Mutator>>>(
        mutator_selector,
        std::ptr::null_mut::<rt::c_void>(),
    ) || !MutatorSet::SetSelector(
        (*out).mutators.op_arrow(),
        unique_ptr_Selector_Mutator::new(&raw mut mutator_selector),
        error,
    ) {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"selection.mutators: ".as_ptr(), error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    let mut generator_selector = SelectorRegistry::<Generator>::Create(
        SelectorRegistry::<Generator>::redline_Instance_e18e8(),
        &raw const (*selection).generators,
        error,
    );
    let _generator_selector = rt::guard(&raw mut generator_selector);
    if op_eq::<Selector<Generator>, __Cr_default_delete_b7b17<Selector<Generator>>>(
        generator_selector,
        std::ptr::null_mut::<rt::c_void>(),
    ) || !GeneratorSet::SetSelector(
        (*out).generators.op_arrow(),
        unique_ptr_Selector_Generator::new(&raw mut generator_selector),
        error,
    ) {
        {
            rt::temp!(t_4, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"selection.generators: ".as_ptr(), error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
        }
        return false;
    }
    true
}

impl FuzzConfig {
    pub unsafe fn ToJson(ret: *mut basic_string<i8>, this: *const Self, detail: FuzzConfig_Detail) {
        let full = detail == fuzz_config_detail::kFull;
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).target.executable),
        );
        JsonObject::AddArray_vector_string_ref(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8_args".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).target.args,
        );
        JsonObject::Add(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"timeout_ms".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).target.timeout_us as f64 / 1000.0,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_execs_before_respawn".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            (*this).target.max_execs_before_respawn,
        );
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).prelude_source),
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"jobs".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*this).jobs,
        );
        JsonObject::Add_usize(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"seed".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            (*this).seed,
        );
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out_dir".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).out_dir),
        );
        JsonObject::AddArray_vector_string_ref(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"imports".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).imports,
        );
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"import_root".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).import_root),
        );
        JsonObject::Add(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"duration_sec".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*this).duration_sec,
        );
        JsonObject::Add_usize(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_execs".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*this).max_execs,
        );
        JsonObject::Add(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stats_interval_sec".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            (*this).stats_interval_sec,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"introspect".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).introspect,
        );
        JsonObject::Add(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"introspect_timeout_ms".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            (*this).introspect_timeout_ms,
        );
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8_flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).v8_flags),
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"syntax_check".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*this).syntax_check,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"component_stats".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*this).component_stats,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize_crashes".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_crashes,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"harvest_crashes".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*this).harvest_crashes,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"randomize_d8_flags".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            (*this).randomize_d8_flags,
        );
        JsonObject::Add_string_view(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8_flag_profile".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).d8_flag_profile),
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize_code_edges".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_code_edges,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize_imports".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_imports,
        );
        JsonObject::Add_bool(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"import_all".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).import_all,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"initial_programs".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).initial_programs,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_reruns".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*this).crash_reruns,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_reruns_stop_after".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            (*this).crash_reruns_stop_after,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_crashes_per_signature".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            (*this).max_crashes_per_signature,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimize_crashes_per_signature".as_ptr(),
                __size_: 30,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_crashes_per_signature,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_history".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*this).crash_history,
        );
        JsonObject::Add(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_history_budget_sec".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            (*this).crash_history_budget_sec,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_bundle_runs".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*this).crash_bundle_runs,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"crash_minimizer".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    MinimizerOptionsJson(t_1.p(), &raw const (*this).crash_minimizer);
                    t_1.live()
                }),
            );
        }
        {
            // The Init strategy as the fields describe it, so that loading the
            // output back gives the same configuration.
            rt::local!(init, JsonObject);
            JsonObject::ctor(init);
            let _init = rt::guard(init);
            rt::local!(params, JsonObject);
            JsonObject::ctor(params);
            let _params = rt::guard(params);
            if vector_string::empty(&raw const (*this).imports) {
                JsonObject::Add_i8_ptr(
                    init,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"strategy".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    c"generate".as_ptr(),
                );
                JsonObject::Add_i32(
                    params,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"programs".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).initial_programs,
                );
            } else {
                JsonObject::Add_i8_ptr(
                    init,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"strategy".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    c"import".as_ptr(),
                );
                JsonObject::AddArray_vector_string_ref(
                    params,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"paths".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    &raw const (*this).imports,
                );
                JsonObject::Add_string_view(
                    params,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"root".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*this).import_root),
                );
                JsonObject::Add_i8_ptr(
                    params,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"keep".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    if (*this).import_all { c"all".as_ptr() } else { c"new-coverage".as_ptr() },
                );
                JsonObject::Add_bool(
                    params,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"minimize".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).minimize_imports,
                );
            }
            {
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::AddRaw(
                    init,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"params".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_2.p(), params);
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                JsonObject::AddRaw(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"init".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_3.p(), init);
                        t_3.live()
                    }),
                );
            }
            rt::local!(accept, JsonObject);
            JsonObject::ctor(accept);
            let _accept = rt::guard(accept);
            JsonObject::Add_string_view(
                accept,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"strategy".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).accept_strategy),
            );
            {
                rt::temp!(t_4, basic_string<i8>);
                JsonObject::AddRaw(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"accept".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_4.p(), accept);
                        t_4.live()
                    }),
                );
            }
            rt::local!(amplify, JsonObject);
            JsonObject::ctor(amplify);
            let _amplify = rt::guard(amplify);
            JsonObject::Add_string_view(
                amplify,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"strategy".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).amplify_strategy),
            );
            JsonObject::AddRaw(
                amplify,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"params".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).amplify_params),
            );
            {
                rt::temp!(t_5, basic_string<i8>);
                JsonObject::AddRaw(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"amplify".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_5.p(), amplify);
                        t_5.live()
                    }),
                );
            }
            rt::local!(coverage, JsonObject);
            JsonObject::ctor(coverage);
            let _coverage = rt::guard(coverage);
            JsonObject::Add_bool(
                JsonObject::Add_string_view(
                    coverage,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"targets".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*this).targets_file),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"watch_optimized".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                (*this).watch_optimized,
            );
            JsonObject::Add(
                JsonObject::Add_bool(
                    JsonObject::Add_bool(
                        JsonObject::Add_bool(
                            coverage,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"focus".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            (*this).focus,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"focus_optimized".as_ptr(),
                            __size_: 15,
                            _of: std::marker::PhantomData,
                        },
                        (*this).feature_weights.optimized_in_focus,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"drop_unfocused".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.drop_unfocused,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"target_boost".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.target_boost,
            );
            rt::local!(weights, JsonObject);
            JsonObject::ctor(weights);
            let _weights = rt::guard(weights);
            JsonObject::Add(
                JsonObject::Add(
                    weights,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"builtins".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.builtins,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"optimized".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.optimized,
            );
            JsonObject::Add(
                JsonObject::Add(
                    weights,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"bucket".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.bucket,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unfocused".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.unfocused,
            );
            {
                rt::temp!(t_6, basic_string<i8>);
                JsonObject::AddRaw(
                    coverage,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"weights".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_6.p(), weights);
                        t_6.live()
                    }),
                );
            }
            {
                rt::temp!(t_7, basic_string<i8>);
                JsonObject::AddRaw(
                    o,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"coverage".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_7.p(), coverage);
                        t_7.live()
                    }),
                );
            }
        }
        rt::local!(sel, JsonObject);
        JsonObject::ctor(sel);
        let _sel = rt::guard(sel);
        let mut built = BuiltSelectors::new();
        let _built = rt::guard(&raw mut built);
        rt::local!(ignored, basic_string<i8>);
        <basic_string<i8>>::ctor(ignored);
        let _ignored = rt::guard(ignored);
        if full && BuildSelectors(&raw const (*this).selection, &raw mut built, ignored) {
            // Every parameter of the chosen strategies, as the strategies see
            // them (all weights, including the ones left at their default).
            let point = FuzzConfig_ToJson_Lambda { _empty: 0 };
            {
                rt::temp!(t_10, JsonObject);
                rt::temp!(t_8, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"seeds".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig_ToJson_Lambda::call(
                            t_8.p(),
                            &raw const point,
                            {
                                let this_9 = built.seeds.op_arrow() as *const Selector<Program>;
                                ((**(this_9 as *const *const Selector_vtable<Program, *const Program>)).name)(this_9)
                            },
                            {
                                let this_11 = built.seeds.op_arrow() as *const Selector<Program>;
                                ((**(this_11 as *const *const Selector_vtable<Program, *const Program>)).Params)(
                                    t_10.p(),
                                    this_11,
                                );
                                t_10.live()
                            },
                        );
                        t_8.live()
                    }),
                );
            }
            {
                rt::temp!(t_14, JsonObject);
                rt::temp!(t_12, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"partners".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig_ToJson_Lambda::call(
                            t_12.p(),
                            &raw const point,
                            {
                                let this_13 = built.partners.op_arrow() as *const Selector<Program>;
                                ((**(this_13 as *const *const Selector_vtable<Program, *const Program>)).name)(this_13)
                            },
                            {
                                let this_15 = built.partners.op_arrow() as *const Selector<Program>;
                                ((**(this_15 as *const *const Selector_vtable<Program, *const Program>)).Params)(
                                    t_14.p(),
                                    this_15,
                                );
                                t_14.live()
                            },
                        );
                        t_12.live()
                    }),
                );
            }
            {
                rt::temp!(t_18, JsonObject);
                rt::temp!(t_16, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutators".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig_ToJson_Lambda::call(
                            t_16.p(),
                            &raw const point,
                            {
                                let this_17 =
                                    MutatorSet::selector(built.mutators.op_arrow()) as *const Selector<Mutator>;
                                ((**(this_17 as *const *const Selector_vtable<Mutator>)).name)(this_17)
                            },
                            {
                                let this_19 =
                                    MutatorSet::selector(built.mutators.op_arrow()) as *const Selector<Mutator>;
                                ((**(this_19 as *const *const Selector_vtable<Mutator>)).Params)(t_18.p(), this_19);
                                t_18.live()
                            },
                        );
                        t_16.live()
                    }),
                );
            }
            {
                rt::temp!(t_22, JsonObject);
                rt::temp!(t_20, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig_ToJson_Lambda::call(
                            t_20.p(),
                            &raw const point,
                            {
                                let this_21 =
                                    GeneratorSet::selector(built.generators.op_arrow()) as *const Selector<Generator>;
                                ((**(this_21 as *const *const Selector_vtable<Generator>)).name)(this_21)
                            },
                            {
                                let this_23 =
                                    GeneratorSet::selector(built.generators.op_arrow()) as *const Selector<Generator>;
                                ((**(this_23 as *const *const Selector_vtable<Generator>)).Params)(t_22.p(), this_23);
                                t_22.live()
                            },
                        );
                        t_20.live()
                    }),
                );
            }
        } else {
            {
                rt::temp!(t_24, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"seeds".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        SelectionConfigJson(
                            t_24.p(),
                            &raw const (*this).selection.seeds,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Program>::default_name(
                                SelectorRegistry::<Program>::redline_Instance_c61e6(),
                            )),
                        );
                        t_24.live()
                    }),
                );
            }
            {
                rt::temp!(t_25, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"partners".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        SelectionConfigJson(
                            t_25.p(),
                            &raw const (*this).selection.partners,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"uniform-partner".as_ptr(),
                                __size_: 15,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_25.live()
                    }),
                );
            }
            {
                rt::temp!(t_26, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutators".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        SelectionConfigJson(
                            t_26.p(),
                            &raw const (*this).selection.mutators,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Mutator>::default_name(
                                SelectorRegistry::<Mutator>::redline_Instance_e0fbf(),
                            )),
                        );
                        t_26.live()
                    }),
                );
            }
            {
                rt::temp!(t_27, basic_string<i8>);
                JsonObject::AddRaw(
                    sel,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        SelectionConfigJson(
                            t_27.p(),
                            &raw const (*this).selection.generators,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Generator>::default_name(
                                SelectorRegistry::<Generator>::redline_Instance_e18e8(),
                            )),
                        );
                        t_27.live()
                    }),
                );
            }
        }
        {
            rt::temp!(t_28, basic_string<i8>);
            JsonObject::AddRaw(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"selection".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_28.p(), sel);
                    t_28.live()
                }),
            );
        }
        {
            rt::temp!(t_29, basic_string<i8>);
            JsonObject::AddRaw(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stages".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    StagesJson(t_29.p(), this);
                    t_29.live()
                }),
            );
        }
        // Compact: only the tunables that were changed (--help-tunables lists
        // them all). Full: every one of them with its current value.
        {
            rt::temp!(t_30, basic_string<i8>);
            JsonObject::AddRaw(
                o,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"tunables".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    if full {
                        TunableRegistry::AllJson(t_30.p(), TunableRegistry::Instance());
                    } else {
                        TunableRegistry::NonDefaultsJson(t_30.p(), TunableRegistry::Instance());
                    }
                    t_30.live()
                }),
            );
        }
        JsonObject::ToString(ret, o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzConfig_ToJson_Lambda {
    pub _empty: u8,
}

impl FuzzConfig_ToJson_Lambda {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        strategy: basic_string_view<i8, char_traits_i8>,
        params: *const JsonObject,
    ) {
        rt::local!(p, JsonObject);
        JsonObject::ctor(p);
        let _p = rt::guard(p);
        JsonObject::Add_string_view(
            p,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"strategy".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            strategy,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                p,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"params".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_1.p(), params);
                    t_1.live()
                }),
            );
        }
        JsonObject::ToString(ret, p);
    }
}

impl FuzzConfig {
    /// The JSON part of Load() alone (no flags, no prelude, no validation),
    /// for the selftest.
    pub unsafe fn LoadJsonForTest(json: *const JsonValue, config: *mut Self, error: *mut basic_string<i8>) -> bool {
        ApplyJson(json, config, error, std::ptr::null_mut::<vector_string>())
    }

    /// Builds the configured selectors once to report an unknown strategy,
    /// parameter or weight name (called by Load).
    pub unsafe fn ValidateSelection(
        selection: *const FuzzConfig_SelectionSettings,
        error: *mut basic_string<i8>,
    ) -> bool {
        // Build every selector once, exactly as the fuzzer will, so that an
        // unknown strategy, parameter or weight name is reported before any
        // target is started.
        let mut built = BuiltSelectors::new();
        let _built = rt::guard(&raw mut built);
        BuildSelectors(selection, &raw mut built, error)
    }

    /// Documentation of the config file, for `redline help fuzz`.
    pub unsafe fn JsonHelp(ret: *mut basic_string<i8>) {
        <basic_string<i8>>::ctor_0(ret, c"config file (--config=FILE or --config='{...}', JSON; flags override it, and it\noverrides --preset=NAME|FILE, a configuration per area in experimental/redline/presets;\n`redline fuzz --dump-config` prints the complete effective configuration with\nevery default, ready to be edited and passed back):\n  {\n    \"d8\": \"out/fuzzbuild/d8\", \"d8_args\": [\"--expose-gc\", ...],\n    \"d8_extra_args\": [\"--maglev\"],  // appended to d8_args (like --d8-extra-args)\n    \"randomize_d8_flags\": false,     // random extra d8 flags for each new d8 (flags.* tunables)\n    \"d8_flag_profile\": \"maglev\",    // the random flags: \"maglev\" or \"turbolev\"\n    \"timeout_ms\": 1000, \"jobs\": 8, \"seed\": 1, \"out_dir\": \"redline-out\",\n    \"imports\": [\"test/mjsunit\"], \"import_root\": \".\", \"prelude\": \"default\",\n    \"duration_sec\": 0, \"max_execs\": 0, \"stats_interval_sec\": 30,\n    \"introspect\": true, \"introspect_timeout_ms\": 20000,\n    \"syntax_check\": false,           // parse mutants in-process before executing them\n    \"stages\": {                       // the worker loop, stage by stage\n      \"pick\":     {\"stats\": true},\n      \"prefix\":   {\"enabled\": true, \"min_values\": 10, \"extra_values\": 5,\n                   \"from_scratch\": true},  // also prefix the empty program\n      \"mutate\":   {\"consecutive\": 5, \"rounds\": 0, \"log\": \"off\",\n                   \"scratch_codegen\": 3,  // CodeGen-only links from scratch\n                   \"capture\": {\"on\": [\"timeout\"], \"mutators\": [\"Splice\"], \"max\": 50}},\n      \"check\":    {\"min_reruns\": 5, \"min_stable_reruns\": 1, \"max_reruns\": 50,\n                   \"flaky_threshold\": 50, \"capture\": {\"on\": [\"flaky\"], \"max\": 20}},\n      \"minimize\": {\"enabled\": true, \"max_tests\": 300, \"max_time_ms\": 30000,\n                   \"max_rounds\": 3, \"target_time_ms\": 6000, \"min_tests\": 40,\n                   \"probe_timeout_factor\": 5, \"probe_timeout_extra_ms\": 20,\n                   \"probe_timeout_min_ms\": 50, \"verify_attempts\": 3,\n                   \"reducers\": [\"statements\", \"unwrap\", \"lists\", \"expressions\"]},\n      \"publish\":  {\"save_corpus\": true}\n    },\n    \"minimize_crashes\": true, \"minimize_imports\": false,\n    \"crash_reruns\": 3, \"crash_reruns_stop_after\": 2, \"max_crashes_per_signature\": 5,\n    \"minimize_crashes_per_signature\": 2, \"crash_history\": 100,\n    \"crash_history_budget_sec\": 90, \"crash_bundle_runs\": 3,\n    \"crash_minimizer\": {\"max_tests\": 1000, \"max_time_ms\": 120000, \"max_rounds\": 4,\n                        \"target_time_ms\": 30000, \"min_tests\": 200},\n    \"import_all\": false, \"initial_programs\": 32, \"save_corpus\": true,\n    \"init\": {\"strategy\": \"import\",      // or \"generate\" with {\"programs\": N}\n             \"params\": {\"paths\": [\"test/mjsunit\"], \"root\": \".\",\n                        \"keep\": \"new-coverage\", \"minimize\": false}},  // keep: or \"all\"\n    \"accept\": {\"strategy\": \"new-edges\"},\n    \"selection\": {\n      \"seeds\":      {\"strategy\": \"uniform\"},\n      \"partners\":   {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 4}},\n      \"mutators\":   {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n      \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}\n    }\n  }\n\n  Every stage takes \"log\": \"events\"|\"off\" (one JSONL event per occurrence),\n  \"capture\": {\"on\": [trigger, ...], \"mutators\": [...], \"max\": N} (save the\n  programs of the stage to OUT/captures/<stage>/ when a trigger fires; triggers:\n  mutate: timeout crash failed invalid noop interesting; check: flaky timeout;\n  minimize: rejected timeout; prefix: noop) and \"stats\": true|false (row in the\n  stages table). Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (';' between\n  rules), --stage-log=STAGE[,..]. The flat keys consecutive_mutations, mutation_rounds,\n  min_reruns, min_stable_reruns, max_reruns, flaky_threshold, value_prefix, minimize,\n  minimizer, save_corpus are still accepted as shorthands for the stage parameters.\n\n  \"tunables\": {\"name\": value} sets the numbers inside generators, mutators and\n  reducers (also --tunable=name=value,...); redline fuzz --help-tunables lists\n  them with defaults, ranges and documentation. Unknown names and values outside\n  the range are errors.\n\n  \"init\" sets imports, import_root, import_all and minimize_imports (generate\n  clears the imports); the flags --import, --import-all, --initial-programs set the\n  same values. \"accept\" names the corpus admission criterion (new-edges only).\n  stages.minimize.reducers lists the reducers in order (also truncate, dataflow);\n  without it the four above run. Unknown names are errors.\n\n  Shorthands: \"scheduler\": NAME (= selection.seeds.strategy), \"mutators\" and\n  \"generators\": {\"Name\": weight} (= params.weights of the weighted strategy;\n  weight 0 disables). Unknown strategies, parameters and names are errors.\n\n  Selection strategies and their parameters (name = default  description):\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _help = rt::guard(ret);
        {
            rt::temp!(t_1, basic_string<i8>);
            SelectorRegistry::<Program>::Help(
                t_1.p(),
                SelectorRegistry::<Program>::redline_Instance_c61e6(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"seeds / partners".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            SelectorRegistry::<Mutator>::Help(
                t_2.p(),
                SelectorRegistry::<Mutator>::redline_Instance_e0fbf(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutators".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            SelectorRegistry::<Generator>::Help(
                t_3.p(),
                SelectorRegistry::<Generator>::redline_Instance_e18e8(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"generators".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
        }
        // The amplify step of crash triage (DESIGN.md 5.8), from its registry.
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\n  \"amplify\": {\"strategy\": NAME, \"params\": {...}} searches d8 flags that reproduce a crash\n  that does not reproduce alone (default strategy: flags):\n".as_ptr());
        {
            rt::local!(range_1, vector_AmplifyStrategyInfo);
            AmplifyStrategies(range_1);
            let _range_1 = rt::guard(range_1);
            for info in
                rt::each(vector_AmplifyStrategyInfo::begin(range_1).__i_, vector_AmplifyStrategyInfo::end(range_1).__i_)
            {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    StringPrintf(
                        t_4.p(),
                        c"    %.*s: %.*s\n".as_ptr(),
                        rt::va!(
                            (*info).name.size() as i32,
                            (*info).name.data(),
                            (*info).doc.size() as i32,
                            (*info).doc.data()
                        ),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
                }
                for p in rt::each(
                    vector_ParamSpec::begin_const(&raw const (*info).params).__i_,
                    vector_ParamSpec::end_const(&raw const (*info).params).__i_,
                ) {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        StringPrintf(
                            t_5.p(),
                            c"      %.*s = %.*s  %.*s\n".as_ptr(),
                            rt::va!(
                                (*p).name.size() as i32,
                                (*p).name.data(),
                                (*p).default_value.size() as i32,
                                (*p).default_value.data(),
                                (*p).doc.size() as i32,
                                (*p).doc.data()
                            ),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
                    }
                }
            }
        }
        core::mem::forget(_help);
    }
}

/// Everything a fuzzing session is parameterized by. Four layers, later
/// ones win: built-in defaults, the preset (--preset), the JSON given with
/// --config, and the command line. The effective configuration is written
/// to the event log so that a run can be reproduced.
///
/// JSON keys mirror the field names below (snake_case). The selection
/// strategies are configured under "selection" (see SelectionSettings); the
/// older top-level keys "scheduler", "mutators" and "generators" are still
/// accepted as shorthands for them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzConfig {
    /// --- target -------------------------------------------------------------
    pub target: TargetOptions,
    /// JS prepended to every execution (not mutated)
    pub prelude: basic_string<i8>,
    /// "default", "none" or the file it came from
    pub prelude_source: basic_string<i8>,
    /// Flags for the in-process V8 (syntax oracle). Must accept everything the
    /// target accepts: natives syntax and staged language features.
    pub v8_flags: basic_string<i8>,
    /// Parse every mutant and every minimizer probe with the in-process V8
    /// before executing it, so that syntactically invalid programs never
    /// reach the target and are counted as `invalid` per mutator. Off by
    /// default: the mutators produce 0.02% invalid programs and the minimizer
    /// 0.04% invalid probes, while the parse costs as much worker CPU as the
    /// mutation itself. Without it, an invalid program fails in the target
    /// (a SyntaxError at parse time, as cheap as the check) and is counted
    /// as `invalid` from the target's error message.
    pub syntax_check: bool,
    /// --- session ------------------------------------------------------------
    pub jobs: i32,
    /// 0: derived from the clock
    pub seed: usize,
    pub out_dir: basic_string<i8>,
    /// .js files or directories
    pub imports: vector_string,
    /// base for load("...") paths (default: cwd)
    pub import_root: basic_string<i8>,
    /// 0: until interrupted
    pub duration_sec: f64,
    /// 0: unlimited
    pub max_execs: usize,
    pub stats_interval_sec: f64,
    /// per-mutator/generator tables with the stats
    pub component_stats: bool,
    pub save_corpus: bool,
    /// no periodic stats on stderr
    pub quiet: bool,
    /// Enumerate the target's globals at startup
    /// (Environment::IntrospectionScript)
    /// ...
    pub introspect: bool,
    /// ... giving the script this long; it walks every builtin.
    pub introspect_timeout_ms: f64,
    /// --- policy -------------------------------------------------------------
    /// Mutations applied in a row to one parent, each executed (Fuzzilli's
    /// numConsecutiveMutations); the chain continues from the child only if
    /// it ran successfully.
    pub consecutive_mutations: i32,
    /// Sub-mutations per mutator application. 0: drawn uniformly from
    /// 1..Mutator::max_simultaneous() (7 for in-place and splice mutators, 3
    /// for code generation, 1 for runtime-assisted and whole-program ones),
    /// like Fuzzilli's BaseInstructionMutator. N > 0: exactly N.
    pub mutation_rounds: i32,
    /// Determinism check (Fuzzilli's processMaybeInteresting): a candidate is
    /// re-executed at least min_reruns times and until the set of its new
    /// edges that survived every re-execution did not change for
    /// min_stable_reruns re-executions in a row; edges that disappear are
    /// dropped. A candidate that has not converged after max_reruns is
    /// discarded.
    pub min_reruns: i32,
    pub min_stable_reruns: i32,
    pub max_reruns: i32,
    /// Edges that failed the determinism check this many times are treated as
    /// seen forever (they only cost re-runs). They are not counted as found.
    pub flaky_threshold: i32,
    /// Prepend fresh value declarations to the parent of every mutation chain
    /// (prefix stage): between prefix_min_values and
    /// prefix_min_values + prefix_extra_values of them (Fuzzilli: 10-15).
    pub value_prefix: bool,
    pub prefix_min_values: i32,
    pub prefix_extra_values: i32,
    /// Also prefix the empty program when a chain starts from scratch, like
    /// Fuzzilli's GenerativeEngine (buildPrefix() before build()). Then the
    /// first generators of a new program have values to use.
    pub prefix_from_scratch: bool,
    /// A chain from the empty program uses only the CodeGen mutator until
    /// this many of its links ran without an error (min 1). Then a new
    /// program gets several rounds of generated code, like the 10
    /// instructions of Fuzzilli's GenerativeEngine.
    pub scratch_codegen_links: i32,
    pub minimize: bool,
    /// Minimizer probes run with a timeout derived from the execution time of
    /// the program being reduced:
    ///   clamp(probe_timeout_factor * exec_time + probe_timeout_extra_ms,
    ///         probe_timeout_min_ms, timeout_ms)
    /// Generous enough for JIT-tier variance, short enough that a probe which
    /// turned a terminating loop into an endless one is cheap.
    pub probe_timeout_factor: f64,
    pub probe_timeout_extra_ms: f64,
    pub probe_timeout_min_ms: f64,
    /// A minimized program must still qualify (reach its edges, or crash the
    /// same way) in one of this many re-executions; otherwise the unminimized
    /// program is kept. More than one because the target's own
    /// non-determinism (concurrent GC, compilation) occasionally hides an edge.
    pub verify_attempts: i32,
    pub minimize_crashes: bool,
    pub minimize_imports: bool,
    /// Keep imported programs that run successfully even without new edges.
    pub import_all: bool,
    /// Programs generated from scratch when there is nothing to import.
    pub initial_programs: i32,
    /// The "init" block of the configuration (DESIGN.md 5.1) sets the import
    /// fields above. The "accept" block names the Accept criterion (5.5);
    /// `new-edges` is the only one today.
    pub accept_strategy: basic_string<i8>,
    /// The "amplify" block (DESIGN.md 5.8): the strategy that searches extra
    /// d8 flags for a crash that does not reproduce in a fresh target, and its
    /// params as JSON text (engine/amplifier.h). "none" turns the step off.
    pub amplify_strategy: basic_string<i8>,
    pub amplify_params: basic_string<i8>,
    /// The "coverage" block: coverage counters and change-based fuzzing
    /// (exec/coverage.h, corpus/feature_weights.h). They need a d8 built with
    /// sanitizer_coverage_flags="inline-8bit-counters,pc-table". `targets_file`
    /// is a file of tools/change_targets.py (empty: no targets).
    pub targets_file: basic_string<i8>,
    pub watch_optimized: bool,
    /// Change-based fuzzing: use the focus of the targets file
    /// (corpus/feature_weights.h).
    pub focus: bool,
    /// Report the crashes of minimizer probes and determinism reruns too.
    pub harvest_crashes: bool,
    /// Give each new target process a random set of extra d8 flags
    /// (engine/d8_flags.h). The reruns, the minimization and the crash triage
    /// of a program keep the flags of the process that ran it.
    pub randomize_d8_flags: bool,
    /// The flag profile of randomize_d8_flags: "maglev" or "turbolev"
    /// (engine/d8_flags.h).
    pub d8_flag_profile: basic_string<i8>,
    /// Coverage counters: the minimizer keeps only the new code edges and the
    /// target features of a program (Worker::MinimizationProperty).
    pub minimize_code_edges: bool,
    pub feature_weights: FeatureWeights_Params,
    pub minimizer: MinimizerOptions,
    /// The minimizer's reducers, in the order they run (stages.minimize.reducers).
    /// Empty: the default order (Minimizer::DefaultOrder).
    pub minimizer_reducers: vector_string,
    pub selection: FuzzConfig_SelectionSettings,
    /// --- stages -------------------------------------------------------------
    /// The log/capture/stats switches of every stage (engine/stages.h). The
    /// stage parameters are the policy fields above; the "stages" block of
    /// the configuration groups them by stage:
    ///   "stages": {
    ///     "prefix":   {"enabled": true, "min_values": 10, "extra_values": 5,
    ///                  "from_scratch": true},
    ///     "mutate":   {"consecutive": 5, "rounds": 0, "scratch_codegen": 3,
    ///                  "log": "events",
    ///                  "capture": {"on": ["timeout"], "mutators": ["Splice"],
    ///                  "max": 50}},
    ///     "check":    {"min_reruns": 5, "min_stable_reruns": 1, "max_reruns": 50,
    ///     "flaky_threshold": 50}, "minimize": {"enabled": true, "max_tests": 300,
    ///     ..., "probe_timeout_factor": 5,
    ///                  "verify_attempts": 3, "capture": {"on": ["rejected"]}},
    ///     "publish":  {"save_corpus": true}
    ///   }
    /// Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (several,
    /// separated by ';'), --stage-log=STAGE[,STAGE..].
    pub stages: [StageOptions; kNumStages as usize],
    /// --- crashes ------------------------------------------------------------
    /// Re-executions of a crashing program in a fresh target. The crash counts
    /// as reproducible if any of them crashes again (with any signature) ...
    pub crash_reruns: i32,
    /// ... and the re-executions stop early once this many crashed again:
    /// that is deterministic enough.
    pub crash_reruns_stop_after: i32,
    /// Crash files saved per signature; later crashes with the same signature
    /// are only counted. The first `minimize_crashes_per_signature` of them
    /// are minimized (if they reproduce).
    pub max_crashes_per_signature: i32,
    pub minimize_crashes_per_signature: i32,
    /// For crashes that do not reproduce in a fresh target: up to this many of
    /// the programs the same target executed before the crash are replayed in
    /// front of it, to find out whether the crash depends on state left behind
    /// by earlier programs (0 disables the replay) ...
    pub crash_history: i32,
    /// ... spending at most this long per crash.
    pub crash_history_budget_sec: f64,
    /// A state-dependent crash also gets NAME.bundle.js, a d8 bundle of the
    /// needed history and the crash program for `d8 --bundle-reprl`. Redline
    /// runs it in up to this many plain d8 processes, within
    /// crash_history_budget_sec, and writes how many crashed (0: no runs).
    pub crash_bundle_runs: i32,
    /// Budget for minimizing crashes (they are rare and worth more tests than
    /// corpus programs).
    pub crash_minimizer: MinimizerOptions,
}

impl rt::Destroy for FuzzConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzConfig) { FuzzConfig::dtor(this) }
}

impl FuzzConfig {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TargetOptions::ctor(&raw mut (*this).target);
        <basic_string<i8>>::ctor(&raw mut (*this).prelude);
        <basic_string<i8>>::ctor(&raw mut (*this).prelude_source);
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).v8_flags,
            c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*this).syntax_check = false;
        (*this).jobs = 1;
        (*this).seed = 0;
        <basic_string<i8>>::ctor_0(&raw mut (*this).out_dir, c"redline-out".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).imports = vector_string::new();
        <basic_string<i8>>::ctor(&raw mut (*this).import_root);
        (*this).duration_sec = 0.0;
        (*this).max_execs = 0;
        (*this).stats_interval_sec = 3e01;
        (*this).component_stats = true;
        (*this).save_corpus = true;
        (*this).quiet = false;
        (*this).introspect = true;
        (*this).introspect_timeout_ms = 2e04;
        (*this).consecutive_mutations = 5;
        (*this).mutation_rounds = 0;
        (*this).min_reruns = 5;
        (*this).min_stable_reruns = 1;
        (*this).max_reruns = 50;
        (*this).flaky_threshold = 50;
        (*this).value_prefix = true;
        (*this).prefix_min_values = 10;
        (*this).prefix_extra_values = 5;
        (*this).prefix_from_scratch = true;
        (*this).scratch_codegen_links = 3;
        (*this).minimize = true;
        (*this).probe_timeout_factor = 5.0;
        (*this).probe_timeout_extra_ms = 2e01;
        (*this).probe_timeout_min_ms = 5e01;
        (*this).verify_attempts = 3;
        (*this).minimize_crashes = true;
        (*this).minimize_imports = false;
        (*this).import_all = false;
        (*this).initial_programs = 32;
        <basic_string<i8>>::ctor_0(&raw mut (*this).accept_strategy, c"new-edges".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).amplify_strategy, c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).amplify_params, c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor(&raw mut (*this).targets_file);
        (*this).watch_optimized = true;
        (*this).focus = true;
        (*this).harvest_crashes = true;
        (*this).randomize_d8_flags = false;
        <basic_string<i8>>::ctor_0(&raw mut (*this).d8_flag_profile, c"maglev".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).minimize_code_edges = true;
        (*this).feature_weights = FeatureWeights_Params::new();
        (*this).minimizer = MinimizerOptions::new();
        (*this).minimizer_reducers = vector_string::new();
        FuzzConfig_SelectionSettings::ctor(&raw mut (*this).selection);
        rt::construct_array(&raw mut (*this).stages as *mut StageOptions, rt::len(&raw const (*this).stages), |e_1| {
            *e_1 = StageOptions::new()
        });
        (*this).crash_reruns = 3;
        (*this).crash_reruns_stop_after = 2;
        (*this).max_crashes_per_signature = 5;
        (*this).minimize_crashes_per_signature = 2;
        (*this).crash_history = 100;
        (*this).crash_history_budget_sec = 9e01;
        (*this).crash_bundle_runs = 3;
        (*this).crash_minimizer = MinimizerOptions {
            max_tests: 1000,
            max_time_ms: 120000,
            max_rounds: 4,
            target_time_ms: 30000,
            min_tests: 200,
        };
    }

    #[inline]
    pub unsafe fn redline_ctor_FuzzConfig_ref_25e1d(this: *mut Self, p1: *const Self) {
        TargetOptions::redline_ctor_TargetOptions_ref_5ac21(&raw mut (*this).target, &raw const (*p1).target);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).prelude, &raw const (*p1).prelude);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).prelude_source,
            &raw const (*p1).prelude_source,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).v8_flags, &raw const (*p1).v8_flags);
        (*this).syntax_check = (*p1).syntax_check;
        (*this).jobs = (*p1).jobs;
        (*this).seed = (*p1).seed;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).out_dir, &raw const (*p1).out_dir);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).imports, &raw const (*p1).imports);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).import_root, &raw const (*p1).import_root);
        (*this).duration_sec = (*p1).duration_sec;
        (*this).max_execs = (*p1).max_execs;
        (*this).stats_interval_sec = (*p1).stats_interval_sec;
        (*this).component_stats = (*p1).component_stats;
        (*this).save_corpus = (*p1).save_corpus;
        (*this).quiet = (*p1).quiet;
        (*this).introspect = (*p1).introspect;
        (*this).introspect_timeout_ms = (*p1).introspect_timeout_ms;
        (*this).consecutive_mutations = (*p1).consecutive_mutations;
        (*this).mutation_rounds = (*p1).mutation_rounds;
        (*this).min_reruns = (*p1).min_reruns;
        (*this).min_stable_reruns = (*p1).min_stable_reruns;
        (*this).max_reruns = (*p1).max_reruns;
        (*this).flaky_threshold = (*p1).flaky_threshold;
        (*this).value_prefix = (*p1).value_prefix;
        (*this).prefix_min_values = (*p1).prefix_min_values;
        (*this).prefix_extra_values = (*p1).prefix_extra_values;
        (*this).prefix_from_scratch = (*p1).prefix_from_scratch;
        (*this).scratch_codegen_links = (*p1).scratch_codegen_links;
        (*this).minimize = (*p1).minimize;
        (*this).probe_timeout_factor = (*p1).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*p1).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*p1).probe_timeout_min_ms;
        (*this).verify_attempts = (*p1).verify_attempts;
        (*this).minimize_crashes = (*p1).minimize_crashes;
        (*this).minimize_imports = (*p1).minimize_imports;
        (*this).import_all = (*p1).import_all;
        (*this).initial_programs = (*p1).initial_programs;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).accept_strategy,
            &raw const (*p1).accept_strategy,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).amplify_strategy,
            &raw const (*p1).amplify_strategy,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).amplify_params,
            &raw const (*p1).amplify_params,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).targets_file, &raw const (*p1).targets_file);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).focus = (*p1).focus;
        (*this).harvest_crashes = (*p1).harvest_crashes;
        (*this).randomize_d8_flags = (*p1).randomize_d8_flags;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).d8_flag_profile,
            &raw const (*p1).d8_flag_profile,
        );
        (*this).minimize_code_edges = (*p1).minimize_code_edges;
        (*this).feature_weights = (*p1).feature_weights;
        (*this).minimizer = (*p1).minimizer;
        vector_string::__Cr_ctor_vector_string_ref_80f08(
            &raw mut (*this).minimizer_reducers,
            &raw const (*p1).minimizer_reducers,
        );
        FuzzConfig_SelectionSettings::redline_ctor_SelectionSettings_ref_b7183(
            &raw mut (*this).selection,
            &raw const (*p1).selection,
        );
        let mut i_1: usize = 0;
        while i_1 < rt::len(&raw const (*this).stages) {
            StageOptions::ctor(
                (&raw mut (*this).stages as *mut StageOptions).add(i_1),
                (&raw const (*p1).stages as *const StageOptions).add(i_1),
            );
            i_1 = i_1.wrapping_add(1);
        }
        (*this).crash_reruns = (*p1).crash_reruns;
        (*this).crash_reruns_stop_after = (*p1).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*p1).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*p1).minimize_crashes_per_signature;
        (*this).crash_history = (*p1).crash_history;
        (*this).crash_history_budget_sec = (*p1).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*p1).crash_bundle_runs;
        (*this).crash_minimizer = (*p1).crash_minimizer;
    }

    #[inline]
    pub unsafe fn redline_ctor_FuzzConfig_ref_3972c(this: *mut Self, p1: *mut Self) {
        TargetOptions::redline_ctor_TargetOptions_ref_c0f63(&raw mut (*this).target, &raw mut (*p1).target);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).prelude, &raw mut (*p1).prelude);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).prelude_source, &raw mut (*p1).prelude_source);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).v8_flags, &raw mut (*p1).v8_flags);
        (*this).syntax_check = (*p1).syntax_check;
        (*this).jobs = (*p1).jobs;
        (*this).seed = (*p1).seed;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).out_dir, &raw mut (*p1).out_dir);
        (*this).imports = vector_string::__Cr_new_T_8c437(&raw mut (*p1).imports);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).import_root, &raw mut (*p1).import_root);
        (*this).duration_sec = (*p1).duration_sec;
        (*this).max_execs = (*p1).max_execs;
        (*this).stats_interval_sec = (*p1).stats_interval_sec;
        (*this).component_stats = (*p1).component_stats;
        (*this).save_corpus = (*p1).save_corpus;
        (*this).quiet = (*p1).quiet;
        (*this).introspect = (*p1).introspect;
        (*this).introspect_timeout_ms = (*p1).introspect_timeout_ms;
        (*this).consecutive_mutations = (*p1).consecutive_mutations;
        (*this).mutation_rounds = (*p1).mutation_rounds;
        (*this).min_reruns = (*p1).min_reruns;
        (*this).min_stable_reruns = (*p1).min_stable_reruns;
        (*this).max_reruns = (*p1).max_reruns;
        (*this).flaky_threshold = (*p1).flaky_threshold;
        (*this).value_prefix = (*p1).value_prefix;
        (*this).prefix_min_values = (*p1).prefix_min_values;
        (*this).prefix_extra_values = (*p1).prefix_extra_values;
        (*this).prefix_from_scratch = (*p1).prefix_from_scratch;
        (*this).scratch_codegen_links = (*p1).scratch_codegen_links;
        (*this).minimize = (*p1).minimize;
        (*this).probe_timeout_factor = (*p1).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*p1).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*p1).probe_timeout_min_ms;
        (*this).verify_attempts = (*p1).verify_attempts;
        (*this).minimize_crashes = (*p1).minimize_crashes;
        (*this).minimize_imports = (*p1).minimize_imports;
        (*this).import_all = (*p1).import_all;
        (*this).initial_programs = (*p1).initial_programs;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).accept_strategy,
            &raw mut (*p1).accept_strategy,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).amplify_strategy,
            &raw mut (*p1).amplify_strategy,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).amplify_params, &raw mut (*p1).amplify_params);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).targets_file, &raw mut (*p1).targets_file);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).focus = (*p1).focus;
        (*this).harvest_crashes = (*p1).harvest_crashes;
        (*this).randomize_d8_flags = (*p1).randomize_d8_flags;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).d8_flag_profile,
            &raw mut (*p1).d8_flag_profile,
        );
        (*this).minimize_code_edges = (*p1).minimize_code_edges;
        (*this).feature_weights = (*p1).feature_weights;
        (*this).minimizer = (*p1).minimizer;
        (*this).minimizer_reducers = vector_string::__Cr_new_T_8c437(&raw mut (*p1).minimizer_reducers);
        FuzzConfig_SelectionSettings::redline_ctor_SelectionSettings_ref_db10a(
            &raw mut (*this).selection,
            &raw mut (*p1).selection,
        );
        let mut i_1: usize = 0;
        while i_1 < rt::len(&raw const (*this).stages) {
            *(&raw mut (*this).stages as *mut StageOptions).add(i_1) =
                StageOptions::new_StageOptions_ref((&raw mut (*p1).stages as *mut StageOptions).add(i_1));
            i_1 = i_1.wrapping_add(1);
        }
        (*this).crash_reruns = (*p1).crash_reruns;
        (*this).crash_reruns_stop_after = (*p1).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*p1).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*p1).minimize_crashes_per_signature;
        (*this).crash_history = (*p1).crash_history;
        (*this).crash_history_budget_sec = (*p1).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*p1).crash_bundle_runs;
        (*this).crash_minimizer = (*p1).crash_minimizer;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).stages as *mut StageOptions, rt::len(&raw const (*this).stages));
        FuzzConfig_SelectionSettings::dtor(&raw mut (*this).selection);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).minimizer_reducers);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).d8_flag_profile);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).targets_file);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).amplify_params);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).amplify_strategy);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).accept_strategy);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).import_root);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).imports);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).out_dir);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).v8_flags);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).prelude_source);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).prelude);
        TargetOptions::dtor(&raw mut (*this).target);
    }
}

/// Which strategy picks seeds, partners, mutators and generators, and
/// with which parameters (core/selection.h). JSON:
///   "selection": {"mutators": {"strategy": "weighted",
///                              "params": {"weights": {"Splice": 4, "Reorder":
///                              0}}}}
/// Shorthands: "scheduler": NAME (seeds), "mutators"/"generators":
/// {"Name": weight} and the --scheduler/--mutator-weights/
/// --generator-weights/--disable-* flags. Validated when loaded: an
/// unknown strategy, parameter or weight name is an error.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzConfig_SelectionSettings {
    pub seeds: SelectionConfig,
    pub partners: SelectionConfig,
    pub mutators: SelectionConfig,
    pub generators: SelectionConfig,
}

impl FuzzConfig_SelectionSettings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SelectionConfig::ctor(&raw mut (*this).seeds);
        SelectionConfig::ctor(&raw mut (*this).partners);
        SelectionConfig::ctor(&raw mut (*this).mutators);
        SelectionConfig::ctor(&raw mut (*this).generators);
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionSettings_ref_b7183(this: *mut Self, p1: *const Self) {
        SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(&raw mut (*this).seeds, &raw const (*p1).seeds);
        SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(&raw mut (*this).partners, &raw const (*p1).partners);
        SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(&raw mut (*this).mutators, &raw const (*p1).mutators);
        SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(
            &raw mut (*this).generators,
            &raw const (*p1).generators,
        );
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionSettings_ref_db10a(this: *mut Self, p1: *mut Self) {
        SelectionConfig::redline_ctor_SelectionConfig_ref_eab18(&raw mut (*this).seeds, &raw mut (*p1).seeds);
        SelectionConfig::redline_ctor_SelectionConfig_ref_eab18(&raw mut (*this).partners, &raw mut (*p1).partners);
        SelectionConfig::redline_ctor_SelectionConfig_ref_eab18(&raw mut (*this).mutators, &raw mut (*p1).mutators);
        SelectionConfig::redline_ctor_SelectionConfig_ref_eab18(&raw mut (*this).generators, &raw mut (*p1).generators);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SelectionConfig::dtor(&raw mut (*this).generators);
        SelectionConfig::dtor(&raw mut (*this).mutators);
        SelectionConfig::dtor(&raw mut (*this).partners);
        SelectionConfig::dtor(&raw mut (*this).seeds);
    }
}

impl FuzzConfig {
    #[inline]
    pub unsafe fn stage(this: *mut Self, s: Stage) -> *mut StageOptions {
        (&raw mut (*this).stages as *mut StageOptions).offset(s as isize)
    }

    #[inline]
    pub unsafe fn stage_const(this: *const Self, s: Stage) -> *const StageOptions {
        (&raw const (*this).stages as *const StageOptions).offset(s as isize)
    }
}

/// The effective configuration as JSON (one object). The compact form
/// (the `start` event) lists only the tunables that were changed and the
/// selection parameters that were given; the full form (--dump-config)
/// lists every tunable and every parameter of the chosen strategies, so
/// it documents all the defaults and can be edited and passed back with
/// --config.
pub type FuzzConfig_Detail = i32;
pub mod fuzz_config_detail {
    pub const kCompact: i32 = 0;
    pub const kFull: i32 = 1;
}
