// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/adaptive_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::MonotonicNowUs;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__functional::function::{
    __Cr_function_fn_46bab, __Cr_function_fn_76416, __Cr_function_fn_fcf10,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_FakeComponent_ptr_ptr, __wrap_iter_const_Generator_ptr_ptr, __wrap_iter_const_Mutator_ptr_ptr,
    op_eq___wrap_iter_const_FakeComponent_ptr_ptr_ref, op_eq___wrap_iter_const_Generator_ptr_ptr_ref,
    op_eq___wrap_iter_const_Mutator_ptr_ptr_ref, op_eq___wrap_iter_pair_string_f64_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::{get_0_string_f64, get_1_string_f64};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_FakeComponent_ptr, vector_Generator_ptr, vector_Mutator_ptr, vector_ParamSpec,
};
use crate::experimental::redline::copies::lib::initializer_list::initializer_list_ParamSpec;
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    ParamSpec, SelectionOutcome, Selector_FakeComponent, Selector_Generator, Selector_Mutator, param_spec_type,
};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__atomic::atomic::__atomic_base_usize_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_44e11;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_string_f64_ptr;
use crate::src::copies::lib::__utility::pair::pair_string_f64;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_pair_string_f64, vector_u32};

// A weighted draw whose weights follow the candidates' recent yield. Every
// `window_sec` seconds (or every `window` picks, if set), the strategy reads
// each candidate's ComponentStats, turns the increments since the previous
// update into a yield (with `reward: edges`, the default: new edges per target
// execution spent; with `reward: adds`: corpus adds per executed result),
// smooths it with `prior_executions` pseudo-executions at the overall rate,
// folds it into an exponential moving average (`ema`), and sets
//
//   weight = base * clamp(rate / mean rate, min_factor, max_factor)
//
// so productive candidates are drawn more often while every enabled one keeps
// at least `min_factor` of its base weight (the yield of a candidate changes as
// the corpus grows, so none is ever starved). The base weights are the
// built-in ones, overridden by `weights` like the "weighted" strategy.
//
// Thread safety: shared by all workers; the state is guarded by a mutex (one
// pick per mutation, negligible next to an execution).
//
// T must provide name(), weight() and stats() (a ComponentStats).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_FakeComponent {
    pub base: Selector_FakeComponent,
    pub kind_: string,
    pub overrides_: vector_pair_string_f64,
    pub params_: AdaptiveSelector_FakeComponent_Settings,
    pub mutex_: mutex,
    pub candidates_: vector_FakeComponent_ptr,
    pub base_: vector_f64,
    pub factor_: vector_f64,
    pub rate_: vector_f64,
    pub last_cost_: vector_usize,
    pub last_gain_: vector_usize,
    pub picks_since_update_: usize,
    pub clock_: __Cr_function_fn_44e11,
    pub last_update_us_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_FakeComponent_vtable {
    pub destroy: unsafe fn(*mut AdaptiveSelector_FakeComponent),
    pub delete: unsafe fn(*mut AdaptiveSelector_FakeComponent),
    pub name: unsafe fn(*const AdaptiveSelector_FakeComponent) -> string_view,
    pub Initialize:
        unsafe fn(*mut AdaptiveSelector_FakeComponent, *const vector_FakeComponent_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut AdaptiveSelector_FakeComponent, *const vector_FakeComponent_ptr, usize),
    pub Pick: unsafe fn(
        *mut AdaptiveSelector_FakeComponent,
        *const vector_FakeComponent_ptr,
        *mut Random,
        *const __Cr_function_fn_76416,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut AdaptiveSelector_FakeComponent,
        *const vector_FakeComponent_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_76416,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut AdaptiveSelector_FakeComponent, *mut FakeComponent, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const AdaptiveSelector_FakeComponent) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut AdaptiveSelector_FakeComponent, *mut Selector_FakeComponent),
    pub OnCrashEdges: unsafe fn(*mut AdaptiveSelector_FakeComponent, *const vector_u32),
    pub WeightOf: unsafe fn(*const AdaptiveSelector_FakeComponent, *const FakeComponent) -> f64,
    pub SetWeight: unsafe fn(*mut AdaptiveSelector_FakeComponent, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const AdaptiveSelector_FakeComponent),
}

impl rt::Destroy for AdaptiveSelector_FakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptiveSelector_FakeComponent) { AdaptiveSelector_FakeComponent::dtor(this) }
}

pub static AdaptiveSelector_FakeComponent_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_FakeComponent_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_FakeComponent_vtable {
            destroy: AdaptiveSelector_FakeComponent::dtor,
            delete: |p0| unsafe {
                AdaptiveSelector_FakeComponent::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector_FakeComponent::name,
            Initialize: AdaptiveSelector_FakeComponent::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector_FakeComponent::OnAdded(p0 as *mut Selector_FakeComponent, p1, p2) },
            Pick: AdaptiveSelector_FakeComponent::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector_FakeComponent::PickRelated(p0 as *mut Selector_FakeComponent, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe {
                Selector_FakeComponent::OnOutcome(p0 as *mut Selector_FakeComponent, p1, p2)
            },
            WantsHitEdges: |p0| unsafe { Selector_FakeComponent::WantsHitEdges(p0 as *const Selector_FakeComponent) },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector_FakeComponent::AttachSeedStrategy(p0 as *mut Selector_FakeComponent, p1)
            },
            OnCrashEdges: |p0, p1| unsafe {
                Selector_FakeComponent::OnCrashEdges(p0 as *mut Selector_FakeComponent, p1)
            },
            WeightOf: AdaptiveSelector_FakeComponent::WeightOf,
            SetWeight: AdaptiveSelector_FakeComponent::SetWeight,
            Params: AdaptiveSelector_FakeComponent::Params,
        },
    },));

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_44e11::dtor(&raw mut (*this).clock_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_gain_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_cost_);
        vector_f64::dtor(&raw mut (*this).rate_);
        vector_f64::dtor(&raw mut (*this).factor_);
        vector_f64::dtor(&raw mut (*this).base_);
        vector_FakeComponent_ptr::dtor(&raw mut (*this).candidates_);
        vector_pair_string_f64::dtor(&raw mut (*this).overrides_);
        string::dtor(&raw mut (*this).kind_);
        Selector_FakeComponent::dtor(this as *mut Selector_FakeComponent);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Generator {
    pub base: Selector_Generator,
    pub kind_: string,
    pub overrides_: vector_pair_string_f64,
    pub params_: AdaptiveSelector_Generator_Settings,
    pub mutex_: mutex,
    pub candidates_: vector_Generator_ptr,
    pub base_: vector_f64,
    pub factor_: vector_f64,
    pub rate_: vector_f64,
    pub last_cost_: vector_usize,
    pub last_gain_: vector_usize,
    pub picks_since_update_: usize,
    pub clock_: __Cr_function_fn_44e11,
    pub last_update_us_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Generator_vtable {
    pub destroy: unsafe fn(*mut AdaptiveSelector_Generator),
    pub delete: unsafe fn(*mut AdaptiveSelector_Generator),
    pub name: unsafe fn(*const AdaptiveSelector_Generator) -> string_view,
    pub Initialize: unsafe fn(*mut AdaptiveSelector_Generator, *const vector_Generator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut AdaptiveSelector_Generator, *const vector_Generator_ptr, usize),
    pub Pick: unsafe fn(
        *mut AdaptiveSelector_Generator,
        *const vector_Generator_ptr,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut AdaptiveSelector_Generator,
        *const vector_Generator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut AdaptiveSelector_Generator, *mut Generator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const AdaptiveSelector_Generator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut AdaptiveSelector_Generator, *mut Selector_Generator),
    pub OnCrashEdges: unsafe fn(*mut AdaptiveSelector_Generator, *const vector_u32),
    pub WeightOf: unsafe fn(*const AdaptiveSelector_Generator, *const Generator) -> f64,
    pub SetWeight: unsafe fn(*mut AdaptiveSelector_Generator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const AdaptiveSelector_Generator),
}

pub static AdaptiveSelector_Generator_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_Generator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_Generator_vtable {
            destroy: AdaptiveSelector_Generator::dtor,
            delete: |p0| unsafe {
                AdaptiveSelector_Generator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector_Generator::name,
            Initialize: AdaptiveSelector_Generator::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector_Generator::OnAdded(p0 as *mut Selector_Generator, p1, p2) },
            Pick: AdaptiveSelector_Generator::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector_Generator::PickRelated(p0 as *mut Selector_Generator, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe { Selector_Generator::OnOutcome(p0 as *mut Selector_Generator, p1, p2) },
            WantsHitEdges: |p0| unsafe { Selector_Generator::WantsHitEdges(p0 as *const Selector_Generator) },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector_Generator::AttachSeedStrategy(p0 as *mut Selector_Generator, p1)
            },
            OnCrashEdges: |p0, p1| unsafe { Selector_Generator::OnCrashEdges(p0 as *mut Selector_Generator, p1) },
            WeightOf: AdaptiveSelector_Generator::WeightOf,
            SetWeight: AdaptiveSelector_Generator::SetWeight,
            Params: AdaptiveSelector_Generator::Params,
        },
    },));

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_44e11::dtor(&raw mut (*this).clock_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_gain_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_cost_);
        vector_f64::dtor(&raw mut (*this).rate_);
        vector_f64::dtor(&raw mut (*this).factor_);
        vector_f64::dtor(&raw mut (*this).base_);
        vector_Generator_ptr::dtor(&raw mut (*this).candidates_);
        vector_pair_string_f64::dtor(&raw mut (*this).overrides_);
        string::dtor(&raw mut (*this).kind_);
        Selector_Generator::dtor(this as *mut Selector_Generator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Mutator {
    pub base: Selector_Mutator,
    pub kind_: string,
    pub overrides_: vector_pair_string_f64,
    pub params_: AdaptiveSelector_Mutator_Settings,
    pub mutex_: mutex,
    pub candidates_: vector_Mutator_ptr,
    pub base_: vector_f64,
    pub factor_: vector_f64,
    pub rate_: vector_f64,
    pub last_cost_: vector_usize,
    pub last_gain_: vector_usize,
    pub picks_since_update_: usize,
    pub clock_: __Cr_function_fn_44e11,
    pub last_update_us_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Mutator_vtable {
    pub destroy: unsafe fn(*mut AdaptiveSelector_Mutator),
    pub delete: unsafe fn(*mut AdaptiveSelector_Mutator),
    pub name: unsafe fn(*const AdaptiveSelector_Mutator) -> string_view,
    pub Initialize: unsafe fn(*mut AdaptiveSelector_Mutator, *const vector_Mutator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut AdaptiveSelector_Mutator, *const vector_Mutator_ptr, usize),
    pub Pick: unsafe fn(
        *mut AdaptiveSelector_Mutator,
        *const vector_Mutator_ptr,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut AdaptiveSelector_Mutator,
        *const vector_Mutator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut AdaptiveSelector_Mutator, *mut Mutator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const AdaptiveSelector_Mutator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut AdaptiveSelector_Mutator, *mut Selector_Mutator),
    pub OnCrashEdges: unsafe fn(*mut AdaptiveSelector_Mutator, *const vector_u32),
    pub WeightOf: unsafe fn(*const AdaptiveSelector_Mutator, *const Mutator) -> f64,
    pub SetWeight: unsafe fn(*mut AdaptiveSelector_Mutator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const AdaptiveSelector_Mutator),
}

pub static AdaptiveSelector_Mutator_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_Mutator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_Mutator_vtable {
            destroy: AdaptiveSelector_Mutator::dtor,
            delete: |p0| unsafe {
                AdaptiveSelector_Mutator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector_Mutator::name,
            Initialize: AdaptiveSelector_Mutator::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector_Mutator::OnAdded(p0 as *mut Selector_Mutator, p1, p2) },
            Pick: AdaptiveSelector_Mutator::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector_Mutator::PickRelated(p0 as *mut Selector_Mutator, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe { Selector_Mutator::OnOutcome(p0 as *mut Selector_Mutator, p1, p2) },
            WantsHitEdges: |p0| unsafe { Selector_Mutator::WantsHitEdges(p0 as *const Selector_Mutator) },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector_Mutator::AttachSeedStrategy(p0 as *mut Selector_Mutator, p1)
            },
            OnCrashEdges: |p0, p1| unsafe { Selector_Mutator::OnCrashEdges(p0 as *mut Selector_Mutator, p1) },
            WeightOf: AdaptiveSelector_Mutator::WeightOf,
            SetWeight: AdaptiveSelector_Mutator::SetWeight,
            Params: AdaptiveSelector_Mutator::Params,
        },
    },));

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_44e11::dtor(&raw mut (*this).clock_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_gain_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).last_cost_);
        vector_f64::dtor(&raw mut (*this).rate_);
        vector_f64::dtor(&raw mut (*this).factor_);
        vector_f64::dtor(&raw mut (*this).base_);
        vector_Mutator_ptr::dtor(&raw mut (*this).candidates_);
        vector_pair_string_f64::dtor(&raw mut (*this).overrides_);
        string::dtor(&raw mut (*this).kind_);
        Selector_Mutator::dtor(this as *mut Selector_Mutator);
    }
}

pub static AdaptiveSelector_FakeComponent_kName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"adaptive".as_ptr(), __size_: 8 });

pub static AdaptiveSelector_Generator_kName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"adaptive".as_ptr(), __size_: 8 });

pub static AdaptiveSelector_Mutator_kName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"adaptive".as_ptr(), __size_: 8 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_FakeComponent_Settings {
    pub window: f64,
    pub window_sec: f64,
    pub reward_edges: bool,
    pub ema: f64,
    pub prior_executions: f64,
    pub min_factor: f64,
    pub max_factor: f64,
    // Change-based fuzzing: the extra gain of one new target feature, in edges.
    pub target_reward: f64,
}

impl AdaptiveSelector_FakeComponent_Settings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            window: 0.0,
            window_sec: 6e02,
            reward_edges: true,
            ema: 0.3,
            prior_executions: 3e04,
            min_factor: 0.25,
            max_factor: 4.0,
            target_reward: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Generator_Settings {
    pub window: f64,
    pub window_sec: f64,
    pub reward_edges: bool,
    pub ema: f64,
    pub prior_executions: f64,
    pub min_factor: f64,
    pub max_factor: f64,
    // Change-based fuzzing: the extra gain of one new target feature, in edges.
    pub target_reward: f64,
}

impl AdaptiveSelector_Generator_Settings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            window: 0.0,
            window_sec: 6e02,
            reward_edges: true,
            ema: 0.3,
            prior_executions: 3e04,
            min_factor: 0.25,
            max_factor: 4.0,
            target_reward: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Mutator_Settings {
    pub window: f64,
    pub window_sec: f64,
    pub reward_edges: bool,
    pub ema: f64,
    pub prior_executions: f64,
    pub min_factor: f64,
    pub max_factor: f64,
    // Change-based fuzzing: the extra gain of one new target feature, in edges.
    pub target_reward: f64,
}

impl AdaptiveSelector_Mutator_Settings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            window: 0.0,
            window_sec: 6e02,
            reward_edges: true,
            ema: 0.3,
            prior_executions: 3e04,
            min_factor: 0.25,
            max_factor: 4.0,
            target_reward: 0.0,
        }
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::ctor_initializer_list_ParamSpec(ret, initializer_list_ParamSpec { __begin_: &[ParamSpec { name: string_view { __data_: c"weights".as_ptr(), __size_: 7 }, type_: param_spec_type::kObject, default_value: string_view { __data_: c"{}".as_ptr(), __size_: 2 }, doc: string_view { __data_: c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables".as_ptr(), __size_: 70 } }, ParamSpec { name: string_view { __data_: c"window".as_ptr(), __size_: 6 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"picks between two weight updates (0: off)".as_ptr(), __size_: 41 } }, ParamSpec { name: string_view { __data_: c"window_sec".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"600".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"seconds between two weight updates (0: off)".as_ptr(), __size_: 43 } }, ParamSpec { name: string_view { __data_: c"reward".as_ptr(), __size_: 6 }, type_: param_spec_type::kString, default_value: string_view { __data_: c"\"edges\"".as_ptr(), __size_: 7 }, doc: string_view { __data_: c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution".as_ptr(), __size_: 73 } }, ParamSpec { name: string_view { __data_: c"ema".as_ptr(), __size_: 3 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0.3".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"weight of the newest window in the moving average".as_ptr(), __size_: 49 } }, ParamSpec { name: string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"30000".as_ptr(), __size_: 5 }, doc: string_view { __data_: c"pseudo-executions at the overall rate added to every candidate's window".as_ptr(), __size_: 71 } }, ParamSpec { name: string_view { __data_: c"min_factor".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0.25".as_ptr(), __size_: 4 }, doc: string_view { __data_: c"lowest multiple of the base weight".as_ptr(), __size_: 34 } }, ParamSpec { name: string_view { __data_: c"max_factor".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"4".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"highest multiple of the base weight".as_ptr(), __size_: 35 } }, ParamSpec { name: string_view { __data_: c"target_reward".as_ptr(), __size_: 13 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)".as_ptr(), __size_: 128 } }] as *const [ParamSpec; 9] as *const ParamSpec, __size_: 9 });
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::ctor_initializer_list_ParamSpec(ret, initializer_list_ParamSpec { __begin_: &[ParamSpec { name: string_view { __data_: c"weights".as_ptr(), __size_: 7 }, type_: param_spec_type::kObject, default_value: string_view { __data_: c"{}".as_ptr(), __size_: 2 }, doc: string_view { __data_: c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables".as_ptr(), __size_: 70 } }, ParamSpec { name: string_view { __data_: c"window".as_ptr(), __size_: 6 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"picks between two weight updates (0: off)".as_ptr(), __size_: 41 } }, ParamSpec { name: string_view { __data_: c"window_sec".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"600".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"seconds between two weight updates (0: off)".as_ptr(), __size_: 43 } }, ParamSpec { name: string_view { __data_: c"reward".as_ptr(), __size_: 6 }, type_: param_spec_type::kString, default_value: string_view { __data_: c"\"edges\"".as_ptr(), __size_: 7 }, doc: string_view { __data_: c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution".as_ptr(), __size_: 73 } }, ParamSpec { name: string_view { __data_: c"ema".as_ptr(), __size_: 3 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0.3".as_ptr(), __size_: 3 }, doc: string_view { __data_: c"weight of the newest window in the moving average".as_ptr(), __size_: 49 } }, ParamSpec { name: string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"30000".as_ptr(), __size_: 5 }, doc: string_view { __data_: c"pseudo-executions at the overall rate added to every candidate's window".as_ptr(), __size_: 71 } }, ParamSpec { name: string_view { __data_: c"min_factor".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0.25".as_ptr(), __size_: 4 }, doc: string_view { __data_: c"lowest multiple of the base weight".as_ptr(), __size_: 34 } }, ParamSpec { name: string_view { __data_: c"max_factor".as_ptr(), __size_: 10 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"4".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"highest multiple of the base weight".as_ptr(), __size_: 35 } }, ParamSpec { name: string_view { __data_: c"target_reward".as_ptr(), __size_: 13 }, type_: param_spec_type::kNumber, default_value: string_view { __data_: c"0".as_ptr(), __size_: 1 }, doc: string_view { __data_: c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)".as_ptr(), __size_: 128 } }] as *const [ParamSpec; 9] as *const ParamSpec, __size_: 9 });
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn ReadParams(params: *const JsonValue) -> AdaptiveSelector_Generator_Settings {
        let mut p = AdaptiveSelector_Generator_Settings::new();
        p.window = JsonValue::GetNumber(params, string_view { __data_: c"window".as_ptr(), __size_: 6 }, p.window);
        p.window_sec =
            JsonValue::GetNumber(params, string_view { __data_: c"window_sec".as_ptr(), __size_: 10 }, p.window_sec);
        {
            rt::temp!(t_1, string);
            JsonValue::GetString(
                t_1.p(),
                params,
                string_view { __data_: c"reward".as_ptr(), __size_: 6 },
                string_view { __data_: c"edges".as_ptr(), __size_: 5 },
            );
            p.reward_edges = !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), c"adds".as_ptr());
        }
        p.ema = JsonValue::GetNumber(params, string_view { __data_: c"ema".as_ptr(), __size_: 3 }, p.ema);
        p.prior_executions = JsonValue::GetNumber(
            params,
            string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 },
            p.prior_executions,
        );
        p.min_factor =
            JsonValue::GetNumber(params, string_view { __data_: c"min_factor".as_ptr(), __size_: 10 }, p.min_factor);
        p.max_factor =
            JsonValue::GetNumber(params, string_view { __data_: c"max_factor".as_ptr(), __size_: 10 }, p.max_factor);
        p.target_reward = JsonValue::GetNumber(
            params,
            string_view { __data_: c"target_reward".as_ptr(), __size_: 13 },
            p.target_reward,
        );
        p
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn ReadParams(params: *const JsonValue) -> AdaptiveSelector_Mutator_Settings {
        let mut p = AdaptiveSelector_Mutator_Settings::new();
        p.window = JsonValue::GetNumber(params, string_view { __data_: c"window".as_ptr(), __size_: 6 }, p.window);
        p.window_sec =
            JsonValue::GetNumber(params, string_view { __data_: c"window_sec".as_ptr(), __size_: 10 }, p.window_sec);
        {
            rt::temp!(t_1, string);
            JsonValue::GetString(
                t_1.p(),
                params,
                string_view { __data_: c"reward".as_ptr(), __size_: 6 },
                string_view { __data_: c"edges".as_ptr(), __size_: 5 },
            );
            p.reward_edges = !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), c"adds".as_ptr());
        }
        p.ema = JsonValue::GetNumber(params, string_view { __data_: c"ema".as_ptr(), __size_: 3 }, p.ema);
        p.prior_executions = JsonValue::GetNumber(
            params,
            string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 },
            p.prior_executions,
        );
        p.min_factor =
            JsonValue::GetNumber(params, string_view { __data_: c"min_factor".as_ptr(), __size_: 10 }, p.min_factor);
        p.max_factor =
            JsonValue::GetNumber(params, string_view { __data_: c"max_factor".as_ptr(), __size_: 10 }, p.max_factor);
        p.target_reward = JsonValue::GetNumber(
            params,
            string_view { __data_: c"target_reward".as_ptr(), __size_: 13 },
            p.target_reward,
        );
        p
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn Validate(p: *const AdaptiveSelector_Generator_Settings, error: *mut string) -> bool {
        if (*p).window < 0.0
            || (*p).window_sec < 0.0
            || ((*p).window == 0.0 && (*p).window_sec == 0.0)
            || (*p).ema <= 0.0
            || (*p).ema > 1.0
            || (*p).prior_executions < 0.0
            || (*p).min_factor <= 0.0
            || (*p).max_factor < (*p).min_factor
            || (*p).target_reward < 0.0
        {
            string::op_assign_i8_ptr(error, c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".as_ptr());
            return false;
        }
        true
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn Validate(p: *const AdaptiveSelector_Mutator_Settings, error: *mut string) -> bool {
        if (*p).window < 0.0
            || (*p).window_sec < 0.0
            || ((*p).window == 0.0 && (*p).window_sec == 0.0)
            || (*p).ema <= 0.0
            || (*p).ema > 1.0
            || (*p).prior_executions < 0.0
            || (*p).min_factor <= 0.0
            || (*p).max_factor < (*p).min_factor
            || (*p).target_reward < 0.0
        {
            string::op_assign_i8_ptr(error, c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".as_ptr());
            return false;
        }
        true
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_FakeComponent_Settings,
    ) {
        *(this as *mut Selector_FakeComponent) = Selector_FakeComponent::new();
        (*this).base.vptr = &raw const AdaptiveSelector_FakeComponent_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::new_vector_pair_string_f64_ref(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_FakeComponent_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_usize::__Cr_new_ed013();
        (*this).last_gain_ = vector_usize::__Cr_new_ed013();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_fn_44e11::new();
        (*this).last_update_us_ = Self::NowUs(this);
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_Generator_Settings,
    ) {
        *(this as *mut Selector_Generator) = Selector_Generator::new();
        (*this).base.vptr = &raw const AdaptiveSelector_Generator_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::new_vector_pair_string_f64_ref(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_Generator_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_usize::__Cr_new_ed013();
        (*this).last_gain_ = vector_usize::__Cr_new_ed013();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_fn_44e11::new();
        (*this).last_update_us_ = Self::NowUs(this);
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_Mutator_Settings,
    ) {
        *(this as *mut Selector_Mutator) = Selector_Mutator::new();
        (*this).base.vptr = &raw const AdaptiveSelector_Mutator_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::new_vector_pair_string_f64_ref(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_Mutator_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_usize::__Cr_new_ed013();
        (*this).last_gain_ = vector_usize::__Cr_new_ed013();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_fn_44e11::new();
        (*this).last_update_us_ = Self::NowUs(this);
    }
}

impl AdaptiveSelector_FakeComponent {
    // Test hook: replaces the monotonic clock (microseconds).
    #[inline]
    pub unsafe fn SetClockForTesting(this: *mut Self, clock: *mut __Cr_function_fn_44e11) {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        __Cr_function_fn_44e11::__Cr_op_assign_function_fn_ref_d2b97(&raw mut (*this).clock_, clock);
        (*this).last_update_us_ = Self::NowUs(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *AdaptiveSelector_FakeComponent_kName.p() }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *AdaptiveSelector_Generator_kName.p() }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *AdaptiveSelector_Mutator_kName.p() }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_FakeComponent_ptr, error: *mut string) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        vector_FakeComponent_ptr::op_assign(&raw mut (*this).candidates_, candidates);
        vector_f64::clear(&raw mut (*this).base_);
        let mut begin_1 = vector_FakeComponent_ptr::begin(candidates);
        let end_1 = vector_FakeComponent_ptr::end(candidates);
        while !op_eq___wrap_iter_const_FakeComponent_ptr_ptr_ref(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const FakeComponent;
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).base_, &mut FakeComponent::weight(c));
            __wrap_iter_const_FakeComponent_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !op_eq___wrap_iter_pair_string_f64_ptr_ref(begin_2, end_2) {
            let parts: *const pair_string_f64 = begin_2.op_deref();
            let name: *const string = get_0_string_f64(parts);
            let weight: *const f64 = get_1_string_f64(parts);
            if !Self::SetBaseLocked(this, string::to_string_view(name), *weight) {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_3.p(),
                                        c"unknown ".as_ptr(),
                                        &raw const (*this).kind_,
                                    );
                                    t_3.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            __wrap_iter_pair_string_f64_ptr::op_inc(&raw mut begin_2);
        }
        vector_f64::assign(&raw mut (*this).factor_, vector_FakeComponent_ptr::size(candidates), &1.0);
        vector_f64::assign(&raw mut (*this).rate_, vector_FakeComponent_ptr::size(candidates), &-1.0);
        vector_usize::assign(&raw mut (*this).last_cost_, vector_FakeComponent_ptr::size(candidates), &0);
        vector_usize::assign(&raw mut (*this).last_gain_, vector_FakeComponent_ptr::size(candidates), &0);
        true
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Generator_ptr, error: *mut string) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        vector_Generator_ptr::op_assign(&raw mut (*this).candidates_, candidates);
        vector_f64::clear(&raw mut (*this).base_);
        let mut begin_1 = vector_Generator_ptr::begin_const(candidates);
        let end_1 = vector_Generator_ptr::end_const(candidates);
        while !op_eq___wrap_iter_const_Generator_ptr_ptr_ref(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Generator;
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).base_, &mut Generator::weight(c));
            __wrap_iter_const_Generator_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !op_eq___wrap_iter_pair_string_f64_ptr_ref(begin_2, end_2) {
            let parts: *const pair_string_f64 = begin_2.op_deref();
            let name: *const string = get_0_string_f64(parts);
            let weight: *const f64 = get_1_string_f64(parts);
            if !Self::SetBaseLocked(this, string::to_string_view(name), *weight) {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_3.p(),
                                        c"unknown ".as_ptr(),
                                        &raw const (*this).kind_,
                                    );
                                    t_3.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            __wrap_iter_pair_string_f64_ptr::op_inc(&raw mut begin_2);
        }
        vector_f64::assign(&raw mut (*this).factor_, vector_Generator_ptr::size(candidates), &1.0);
        vector_f64::assign(&raw mut (*this).rate_, vector_Generator_ptr::size(candidates), &-1.0);
        vector_usize::assign(&raw mut (*this).last_cost_, vector_Generator_ptr::size(candidates), &0);
        vector_usize::assign(&raw mut (*this).last_gain_, vector_Generator_ptr::size(candidates), &0);
        true
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Mutator_ptr, error: *mut string) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        vector_Mutator_ptr::op_assign(&raw mut (*this).candidates_, candidates);
        vector_f64::clear(&raw mut (*this).base_);
        let mut begin_1 = vector_Mutator_ptr::begin_const(candidates);
        let end_1 = vector_Mutator_ptr::end_const(candidates);
        while !op_eq___wrap_iter_const_Mutator_ptr_ptr_ref(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Mutator;
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).base_, &mut Mutator::weight(c));
            __wrap_iter_const_Mutator_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !op_eq___wrap_iter_pair_string_f64_ptr_ref(begin_2, end_2) {
            let parts: *const pair_string_f64 = begin_2.op_deref();
            let name: *const string = get_0_string_f64(parts);
            let weight: *const f64 = get_1_string_f64(parts);
            if !Self::SetBaseLocked(this, string::to_string_view(name), *weight) {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_3.p(),
                                        c"unknown ".as_ptr(),
                                        &raw const (*this).kind_,
                                    );
                                    t_3.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            __wrap_iter_pair_string_f64_ptr::op_inc(&raw mut begin_2);
        }
        vector_f64::assign(&raw mut (*this).factor_, vector_Mutator_ptr::size(candidates), &1.0);
        vector_f64::assign(&raw mut (*this).rate_, vector_Mutator_ptr::size(candidates), &-1.0);
        vector_usize::assign(&raw mut (*this).last_cost_, vector_Mutator_ptr::size(candidates), &0);
        vector_usize::assign(&raw mut (*this).last_gain_, vector_Mutator_ptr::size(candidates), &0);
        true
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_76416,
    ) -> usize {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due: bool =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due: bool = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::UpdateLocked(this);
        }
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_f64_ref(&raw mut weights, vector_FakeComponent_ptr::size(candidates), &0.0);
        let _weights = rt::guard(&raw mut weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !__Cr_function_fn_76416::call(eligible, *vector_FakeComponent_ptr::op_index_const(candidates, i))
                {
                    break 'next;
                }
                *vector_f64::op_index(&raw mut weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(&raw mut weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return Selector_FakeComponent::kNoChoice;
        }
        Random::Weighted(rng, &raw const weights)
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_fcf10,
    ) -> usize {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due: bool =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due: bool = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::UpdateLocked(this);
        }
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_f64_ref(&raw mut weights, vector_Generator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(&raw mut weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !__Cr_function_fn_fcf10::call(eligible, *vector_Generator_ptr::op_index_const(candidates, i))
                {
                    break 'next;
                }
                *vector_f64::op_index(&raw mut weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(&raw mut weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return Selector_Generator::kNoChoice;
        }
        Random::Weighted(rng, &raw const weights)
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_46bab,
    ) -> usize {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due: bool =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due: bool = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::UpdateLocked(this);
        }
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_f64_ref(&raw mut weights, vector_Mutator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(&raw mut weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !__Cr_function_fn_46bab::call(eligible, *vector_Mutator_ptr::op_index_const(candidates, i))
                {
                    break 'next;
                }
                *vector_f64::op_index(&raw mut weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(&raw mut weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return Selector_Mutator::kNoChoice;
        }
        Random::Weighted(rng, &raw const weights)
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const FakeComponent) -> f64 {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        for i in 0..vector_FakeComponent_ptr::size(&raw const (*this).candidates_) {
            if *vector_FakeComponent_ptr::op_index_const(&raw const (*this).candidates_, i) as *const FakeComponent
                == candidate
            {
                return *vector_f64::op_index_const(&raw const (*this).base_, i)
                    * *vector_f64::op_index_const(&raw const (*this).factor_, i);
            }
        }
        0.0
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Generator) -> f64 {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        for i in 0..vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Generator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Generator == candidate
            {
                return *vector_f64::op_index_const(&raw const (*this).base_, i)
                    * *vector_f64::op_index_const(&raw const (*this).factor_, i);
            }
        }
        0.0
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Mutator) -> f64 {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        for i in 0..vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Mutator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Mutator == candidate {
                return *vector_f64::op_index_const(&raw const (*this).base_, i)
                    * *vector_f64::op_index_const(&raw const (*this).factor_, i);
            }
        }
        0.0
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        Self::SetBaseLocked(this, candidate_name, weight)
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        Self::SetBaseLocked(this, candidate_name, weight)
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        Self::SetBaseLocked(this, candidate_name, weight)
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        let mut weights = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut weights);
        let _weights = rt::guard(&raw mut weights);
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                &raw mut weights,
                string::to_string_view(FakeComponent::name(*vector_FakeComponent_ptr::op_index_const(
                    &raw const (*this).candidates_,
                    i,
                ))),
                *vector_f64::op_index_const(&raw const (*this).base_, i),
            );
            i = i.wrapping_add(1);
        }
        JsonObject::ctor(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            JsonObject::AddRaw(
                ret,
                string_view { __data_: c"weights".as_ptr(), __size_: 7 },
                string::to_string_view({
                    JsonObject::ToString(t_1.p(), &raw const weights);
                    t_1.live()
                }),
            )
        };
        JsonObject::Add(
            JsonObject::Add(ret, string_view { __data_: c"window".as_ptr(), __size_: 6 }, (*this).params_.window),
            string_view { __data_: c"window_sec".as_ptr(), __size_: 10 },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                string_view { __data_: c"reward".as_ptr(), __size_: 6 },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            string_view { __data_: c"ema".as_ptr(), __size_: 3 },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                string_view { __data_: c"min_factor".as_ptr(), __size_: 10 },
                (*this).params_.min_factor,
            ),
            string_view { __data_: c"max_factor".as_ptr(), __size_: 10 },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"target_reward".as_ptr(), __size_: 13 },
            (*this).params_.target_reward,
        );
        _params.forget();
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        let mut weights = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut weights);
        let _weights = rt::guard(&raw mut weights);
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                &raw mut weights,
                string::to_string_view(Component::name(*vector_Generator_ptr::op_index_const(
                    &raw const (*this).candidates_,
                    i,
                ) as *const Component)),
                *vector_f64::op_index_const(&raw const (*this).base_, i),
            );
            i = i.wrapping_add(1);
        }
        JsonObject::ctor(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            JsonObject::AddRaw(
                ret,
                string_view { __data_: c"weights".as_ptr(), __size_: 7 },
                string::to_string_view({
                    JsonObject::ToString(t_1.p(), &raw const weights);
                    t_1.live()
                }),
            )
        };
        JsonObject::Add(
            JsonObject::Add(ret, string_view { __data_: c"window".as_ptr(), __size_: 6 }, (*this).params_.window),
            string_view { __data_: c"window_sec".as_ptr(), __size_: 10 },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                string_view { __data_: c"reward".as_ptr(), __size_: 6 },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            string_view { __data_: c"ema".as_ptr(), __size_: 3 },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                string_view { __data_: c"min_factor".as_ptr(), __size_: 10 },
                (*this).params_.min_factor,
            ),
            string_view { __data_: c"max_factor".as_ptr(), __size_: 10 },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"target_reward".as_ptr(), __size_: 13 },
            (*this).params_.target_reward,
        );
        _params.forget();
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(&raw mut lock);
        let mut weights = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut weights);
        let _weights = rt::guard(&raw mut weights);
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                &raw mut weights,
                string::to_string_view(Component::name(*vector_Mutator_ptr::op_index_const(
                    &raw const (*this).candidates_,
                    i,
                ) as *const Component)),
                *vector_f64::op_index_const(&raw const (*this).base_, i),
            );
            i = i.wrapping_add(1);
        }
        JsonObject::ctor(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            JsonObject::AddRaw(
                ret,
                string_view { __data_: c"weights".as_ptr(), __size_: 7 },
                string::to_string_view({
                    JsonObject::ToString(t_1.p(), &raw const weights);
                    t_1.live()
                }),
            )
        };
        JsonObject::Add(
            JsonObject::Add(ret, string_view { __data_: c"window".as_ptr(), __size_: 6 }, (*this).params_.window),
            string_view { __data_: c"window_sec".as_ptr(), __size_: 10 },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                string_view { __data_: c"reward".as_ptr(), __size_: 6 },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            string_view { __data_: c"ema".as_ptr(), __size_: 3 },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"prior_executions".as_ptr(), __size_: 16 },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                string_view { __data_: c"min_factor".as_ptr(), __size_: 10 },
                (*this).params_.min_factor,
            ),
            string_view { __data_: c"max_factor".as_ptr(), __size_: 10 },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            string_view { __data_: c"target_reward".as_ptr(), __size_: 13 },
            (*this).params_.target_reward,
        );
        _params.forget();
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn NowUs(this: *const Self) -> usize {
        if __Cr_function_fn_44e11::to_bool(&raw const (*this).clock_) {
            __Cr_function_fn_44e11::call(&raw const (*this).clock_)
        } else {
            MonotonicNowUs()
        }
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn NowUs(this: *const Self) -> usize {
        if __Cr_function_fn_44e11::to_bool(&raw const (*this).clock_) {
            __Cr_function_fn_44e11::call(&raw const (*this).clock_)
        } else {
            MonotonicNowUs()
        }
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn NowUs(this: *const Self) -> usize {
        if __Cr_function_fn_44e11::to_bool(&raw const (*this).clock_) {
            __Cr_function_fn_44e11::call(&raw const (*this).clock_)
        } else {
            MonotonicNowUs()
        }
    }
}

impl AdaptiveSelector_FakeComponent {
    #[inline]
    pub unsafe fn SetBaseLocked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                string::to_string_view(FakeComponent::name(*vector_FakeComponent_ptr::op_index(
                    &raw mut (*this).candidates_,
                    i,
                ))),
            ) {
                *vector_f64::op_index(&raw mut (*this).base_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn SetBaseLocked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                string::to_string_view(Component::name(
                    *vector_Generator_ptr::op_index(&raw mut (*this).candidates_, i) as *const Component,
                )),
            ) {
                *vector_f64::op_index(&raw mut (*this).base_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn SetBaseLocked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                string::to_string_view(Component::name(
                    *vector_Mutator_ptr::op_index(&raw mut (*this).candidates_, i) as *const Component
                )),
            ) {
                *vector_f64::op_index(&raw mut (*this).base_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl AdaptiveSelector_FakeComponent {
    // The yield of a candidate over a window is gain / cost. With
    // reward_edges, gain = the new edges of its corpus programs, plus
    // target_reward for each new target feature. Then cost = every target
    // execution it caused (`spent`, or `executed` if nothing was spent).
    // Otherwise: gain = corpus adds, cost = executed results.
    #[inline]
    pub unsafe fn UpdateLocked(this: *mut Self) {
        (*this).picks_since_update_ = 0;
        (*this).last_update_us_ = Self::NowUs(this);
        let n = vector_FakeComponent_ptr::size(&raw const (*this).candidates_);
        let mut cost = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut cost, n);
        let _cost = rt::guard(&raw mut cost);
        let mut gain = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut gain, n);
        let _gain = rt::guard(&raw mut gain);
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats: *const ComponentStats =
                FakeComponent::stats(*vector_FakeComponent_ptr::op_index(&raw mut (*this).candidates_, i));
            let executed = __atomic_base_usize_0::load(&raw const (*stats).executed.base.base, memory_order_relaxed);
            let spent = __atomic_base_usize_0::load(&raw const (*stats).spent.base.base, memory_order_relaxed);
            let mut c = executed;
            let mut g = __atomic_base_usize_0::load(&raw const (*stats).interesting.base.base, memory_order_relaxed);
            if (*this).params_.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = __atomic_base_usize_0::load(&raw const (*stats).new_edges.base.base, memory_order_relaxed)
                    .wrapping_add(rt::math::llround(
                        (*this).params_.target_reward
                            * __atomic_base_usize_0::load(
                                &raw const (*stats).new_targets.base.base,
                                memory_order_relaxed,
                            ) as f64,
                    ) as usize);
            }
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) =
                c.wrapping_sub(c.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) =
                g.wrapping_sub(g.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i) = c;
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i) = g;
            if *vector_f64::op_index(&raw mut (*this).base_, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i));
                total_gain = total_gain.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall: f64 = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 {
                continue;
            }
            let window_rate: f64 = (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) as f64
                + (*this).params_.prior_executions * overall)
                / (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) as f64
                    + (*this).params_.prior_executions);
            *vector_f64::op_index(&raw mut (*this).rate_, i) = if *vector_f64::op_index(&raw mut (*this).rate_, i) < 0.0
            {
                window_rate
            } else {
                (1.0 - (*this).params_.ema) * *vector_f64::op_index(&raw mut (*this).rate_, i)
                    + (*this).params_.ema * window_rate
            };
            sum += *vector_f64::op_index(&raw mut (*this).rate_, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *vector_f64::op_index(&raw mut (*this).factor_, i) =
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    rt::clamp(
                        *vector_f64::op_index(&raw mut (*this).rate_, i) / mean,
                        (*this).params_.min_factor,
                        (*this).params_.max_factor,
                    )
                };
        }
    }
}

impl AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn UpdateLocked(this: *mut Self) {
        (*this).picks_since_update_ = 0;
        (*this).last_update_us_ = Self::NowUs(this);
        let n = vector_Generator_ptr::size(&raw const (*this).candidates_);
        let mut cost = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut cost, n);
        let _cost = rt::guard(&raw mut cost);
        let mut gain = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut gain, n);
        let _gain = rt::guard(&raw mut gain);
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats: *const ComponentStats =
                Component::stats(*vector_Generator_ptr::op_index(&raw mut (*this).candidates_, i) as *mut Component);
            let executed = __atomic_base_usize_0::load(&raw const (*stats).executed.base.base, memory_order_relaxed);
            let spent = __atomic_base_usize_0::load(&raw const (*stats).spent.base.base, memory_order_relaxed);
            let mut c = executed;
            let mut g = __atomic_base_usize_0::load(&raw const (*stats).interesting.base.base, memory_order_relaxed);
            if (*this).params_.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = __atomic_base_usize_0::load(&raw const (*stats).new_edges.base.base, memory_order_relaxed)
                    .wrapping_add(rt::math::llround(
                        (*this).params_.target_reward
                            * __atomic_base_usize_0::load(
                                &raw const (*stats).new_targets.base.base,
                                memory_order_relaxed,
                            ) as f64,
                    ) as usize);
            }
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) =
                c.wrapping_sub(c.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) =
                g.wrapping_sub(g.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i) = c;
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i) = g;
            if *vector_f64::op_index(&raw mut (*this).base_, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i));
                total_gain = total_gain.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall: f64 = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 {
                continue;
            }
            let window_rate: f64 = (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) as f64
                + (*this).params_.prior_executions * overall)
                / (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) as f64
                    + (*this).params_.prior_executions);
            *vector_f64::op_index(&raw mut (*this).rate_, i) = if *vector_f64::op_index(&raw mut (*this).rate_, i) < 0.0
            {
                window_rate
            } else {
                (1.0 - (*this).params_.ema) * *vector_f64::op_index(&raw mut (*this).rate_, i)
                    + (*this).params_.ema * window_rate
            };
            sum += *vector_f64::op_index(&raw mut (*this).rate_, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *vector_f64::op_index(&raw mut (*this).factor_, i) =
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    rt::clamp(
                        *vector_f64::op_index(&raw mut (*this).rate_, i) / mean,
                        (*this).params_.min_factor,
                        (*this).params_.max_factor,
                    )
                };
        }
    }
}

impl AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn UpdateLocked(this: *mut Self) {
        (*this).picks_since_update_ = 0;
        (*this).last_update_us_ = Self::NowUs(this);
        let n = vector_Mutator_ptr::size(&raw const (*this).candidates_);
        let mut cost = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut cost, n);
        let _cost = rt::guard(&raw mut cost);
        let mut gain = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut gain, n);
        let _gain = rt::guard(&raw mut gain);
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats: *const ComponentStats =
                Component::stats(*vector_Mutator_ptr::op_index(&raw mut (*this).candidates_, i) as *mut Component);
            let executed = __atomic_base_usize_0::load(&raw const (*stats).executed.base.base, memory_order_relaxed);
            let spent = __atomic_base_usize_0::load(&raw const (*stats).spent.base.base, memory_order_relaxed);
            let mut c = executed;
            let mut g = __atomic_base_usize_0::load(&raw const (*stats).interesting.base.base, memory_order_relaxed);
            if (*this).params_.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = __atomic_base_usize_0::load(&raw const (*stats).new_edges.base.base, memory_order_relaxed)
                    .wrapping_add(rt::math::llround(
                        (*this).params_.target_reward
                            * __atomic_base_usize_0::load(
                                &raw const (*stats).new_targets.base.base,
                                memory_order_relaxed,
                            ) as f64,
                    ) as usize);
            }
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) =
                c.wrapping_sub(c.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) =
                g.wrapping_sub(g.min(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i)));
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_cost_, i) = c;
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).last_gain_, i) = g;
            if *vector_f64::op_index(&raw mut (*this).base_, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i));
                total_gain = total_gain.wrapping_add(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall: f64 = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 {
                continue;
            }
            let window_rate: f64 = (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut gain, i) as f64
                + (*this).params_.prior_executions * overall)
                / (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut cost, i) as f64
                    + (*this).params_.prior_executions);
            *vector_f64::op_index(&raw mut (*this).rate_, i) = if *vector_f64::op_index(&raw mut (*this).rate_, i) < 0.0
            {
                window_rate
            } else {
                (1.0 - (*this).params_.ema) * *vector_f64::op_index(&raw mut (*this).rate_, i)
                    + (*this).params_.ema * window_rate
            };
            sum += *vector_f64::op_index(&raw mut (*this).rate_, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *vector_f64::op_index(&raw mut (*this).factor_, i) =
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    rt::clamp(
                        *vector_f64::op_index(&raw mut (*this).rate_, i) / mean,
                        (*this).params_.min_factor,
                        (*this).params_.max_factor,
                    )
                };
        }
    }
}
