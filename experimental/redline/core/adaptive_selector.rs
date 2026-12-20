// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/adaptive_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::MonotonicNowUs;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{ParamSpec, SelectionOutcome, Selector, kNoChoice, param_spec_type};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__algorithm::clamp::clamp_f64;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_8eaa9};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_f64};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_ElementOfImplCorpusType, vector_FakeComponent_ptr, vector_Generator_ptr,
    vector_Mutator_ptr, vector_ParamSpec, vector_f64, vector_pair_string_f64,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

/// A weighted draw whose weights follow the candidates' recent yield. Every
/// `window_sec` seconds (or every `window` picks, if set), the strategy reads
/// each candidate's ComponentStats, turns the increments since the previous
/// update into a yield (with `reward: edges`, the default: new edges per target
/// execution spent; with `reward: adds`: corpus adds per executed result),
/// smooths it with `prior_executions` pseudo-executions at the overall rate,
/// folds it into an exponential moving average (`ema`), and sets
///
///   weight = base * clamp(rate / mean rate, min_factor, max_factor)
///
/// so productive candidates are drawn more often while every enabled one keeps
/// at least `min_factor` of its base weight (the yield of a candidate changes as
/// the corpus grows, so none is ever starved). The base weights are the
/// built-in ones, overridden by `weights` like the "weighted" strategy.
///
/// Thread safety: shared by all workers; the state is guarded by a mutex (one
/// pick per mutation, negligible next to an execution).
///
/// T must provide name(), weight() and stats() (a ComponentStats).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector<T> {
    pub base: Selector<T>,
    pub kind_: basic_string<i8>,
    pub overrides_: vector_pair_string_f64,
    pub params_: AdaptiveSelector_Settings<T>,
    pub mutex_: mutex,
    pub candidates_: __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    pub base_: vector_f64,
    pub factor_: vector_f64,
    pub rate_: vector_f64,
    pub last_cost_: vector_ElementOfImplCorpusType,
    pub last_gain_: vector_ElementOfImplCorpusType,
    pub picks_since_update_: usize,
    /// empty: MonotonicNowUs
    pub clock_: __Cr_function_7c2b3<usize>,
    pub last_update_us_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_vtable<T> {
    pub destroy: unsafe fn(*mut AdaptiveSelector<T>),
    pub delete: unsafe fn(*mut AdaptiveSelector<T>),
    pub name: unsafe fn(*const AdaptiveSelector<T>) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        *mut basic_string<i8>,
    ) -> bool,
    pub OnAdded: unsafe fn(*mut AdaptiveSelector<T>, *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>, usize),
    pub Pick: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut AdaptiveSelector<T>, *mut T, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const AdaptiveSelector<T>) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut AdaptiveSelector<T>, *mut Selector<T>),
    pub OnCrashEdges: unsafe fn(*mut AdaptiveSelector<T>, *const vector_BigO),
    pub WeightOf: unsafe fn(*const AdaptiveSelector<T>, *const T) -> f64,
    pub SetWeight: unsafe fn(*mut AdaptiveSelector<T>, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const AdaptiveSelector<T>),
}

impl rt::Destroy for AdaptiveSelector<FakeComponent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptiveSelector<FakeComponent>) {
        AdaptiveSelector::<FakeComponent>::redline_dtor_3e98b(this)
    }
}

pub static AdaptiveSelector_FakeComponent_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_vtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_vtable::<FakeComponent> {
            destroy: AdaptiveSelector::<FakeComponent>::redline_dtor_3e98b,
            delete: |p0| unsafe {
                AdaptiveSelector::<FakeComponent>::redline_dtor_3e98b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<FakeComponent>::redline_name_const_bdc9c,
            Initialize: AdaptiveSelector::<FakeComponent>::Initialize_vector_FakeComponent_ptr_ref,
            OnAdded: |p0, p1, p2| unsafe {
                Selector::<FakeComponent>::OnAdded_vector_FakeComponent_ptr_ref(
                    p0 as *mut Selector<FakeComponent>,
                    p1,
                    p2,
                )
            },
            Pick: AdaptiveSelector::<FakeComponent>::Pick_vector_FakeComponent_ptr_ref,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector::<FakeComponent>::PickRelated_vector_FakeComponent_ptr_ref(
                    p0 as *mut Selector<FakeComponent>,
                    p1,
                    p2,
                    p3,
                    p4,
                )
            },
            OnOutcome: |p0, p1, p2| unsafe {
                Selector::<FakeComponent>::OnOutcome_FakeComponent_ref(p0 as *mut Selector<FakeComponent>, p1, p2)
            },
            WantsHitEdges: |p0| unsafe {
                Selector::<FakeComponent>::redline_WantsHitEdges_const_e26d2(p0 as *const Selector<FakeComponent>)
            },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector::<FakeComponent>::AttachSeedStrategy_Selector_FakeComponent_ptr(
                    p0 as *mut Selector<FakeComponent>,
                    p1,
                )
            },
            OnCrashEdges: |p0, p1| unsafe {
                Selector::<FakeComponent>::redline_OnCrashEdges_vector_u32_ref_b12d4(
                    p0 as *mut Selector<FakeComponent>,
                    p1,
                )
            },
            WeightOf: AdaptiveSelector::<FakeComponent>::WeightOf_FakeComponent_ref,
            SetWeight: AdaptiveSelector::<FakeComponent>::redline_SetWeight_string_view_f64_03dd2,
            Params: AdaptiveSelector::<FakeComponent>::redline_Params_const_8feb4,
        },
    },));

impl AdaptiveSelector<FakeComponent> {
    #[inline]
    pub unsafe fn redline_dtor_3e98b(this: *mut Self) {
        __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(&raw mut (*this).clock_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_gain_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_cost_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).rate_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).factor_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).base_);
        vector_FakeComponent_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_pair_string_f64::__Cr_dtor_b8547(&raw mut (*this).overrides_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind_);
        Selector::<FakeComponent>::redline_dtor_627c3(this as *mut Selector<FakeComponent>);
    }

    #[inline]
    pub unsafe fn redline_ctor_string_vector_pair_string_f64_Settings_ref_418af(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_Settings<FakeComponent>,
    ) {
        *(this as *mut Selector<FakeComponent>) = Selector::<FakeComponent>::redline_new_d3a0a();
        (*this).base.vptr = &raw const AdaptiveSelector_FakeComponent_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::__Cr_new_T_8c437(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_FakeComponent_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_ElementOfImplCorpusType::new();
        (*this).last_gain_ = vector_ElementOfImplCorpusType::new();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_7c2b3::<usize>::__Cr_new_61a81();
        (*this).last_update_us_ = Self::NowUs(this);
    }

    /// Test hook: replaces the monotonic clock (microseconds).
    #[inline]
    pub unsafe fn SetClockForTesting(this: *mut Self, clock: *mut __Cr_function_7c2b3<usize>) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        __Cr_function_7c2b3::<usize>::__Cr_op_assign_function_fn_ref_d2b97(&raw mut (*this).clock_, clock);
        (*this).last_update_us_ = Self::NowUs(this);
    }

    #[inline]
    pub unsafe fn redline_name_const_bdc9c(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        *AdaptiveSelector_kName.p()
    }

    #[inline]
    pub unsafe fn Initialize_vector_FakeComponent_ptr_ref(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        vector_FakeComponent_ptr::__Cr_op_assign_T_d372b(&raw mut (*this).candidates_, candidates);
        vector_f64::__Cr_clear_b473f(&raw mut (*this).base_);
        let mut begin_1 = vector_FakeComponent_ptr::begin_const(candidates);
        let end_1 = vector_FakeComponent_ptr::end_const(candidates);
        while !__Cr_op_eq_T_T_1f82b::<*mut FakeComponent>(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const FakeComponent;
            vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).base_, FakeComponent::weight(c));
            __wrap_iter::<*const *mut FakeComponent>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_2, end_2) {
            let parts = begin_2.op_deref() as *const pair_const_string_f64;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
            let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
            if !Self::redline_SetBaseLocked_string_view_f64_92c3f(
                this,
                <basic_string<i8>>::to_string_view(name),
                *weight,
            ) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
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
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            __wrap_iter::<*mut pair_const_string_f64>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        vector_f64::assign_usize_T(&raw mut (*this).factor_, vector_FakeComponent_ptr::size(candidates), &1.0);
        vector_f64::assign_usize_T(&raw mut (*this).rate_, vector_FakeComponent_ptr::size(candidates), &-1.0); // no estimate yet
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_cost_,
            vector_FakeComponent_ptr::size(candidates),
            &0,
        );
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_gain_,
            vector_FakeComponent_ptr::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn Pick_vector_FakeComponent_ptr_ref(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const FakeComponent>,
    ) -> usize {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::redline_UpdateLocked_5d09e(this);
        }
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(weights, vector_FakeComponent_ptr::size(candidates), &0.0);
        let _weights = rt::guard(weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !<__Cr_function_8eaa9<*const FakeComponent>>::__Cr_call_T_const_a7ced(
                        eligible,
                        *vector_FakeComponent_ptr::op_index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *vector_f64::op_index(weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return kNoChoice;
        }
        Random::Weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn WeightOf_FakeComponent_ref(this: *const Self, candidate: *const FakeComponent) -> f64 {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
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

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_03dd2(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        Self::redline_SetBaseLocked_string_view_f64_92c3f(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn redline_Params_const_8feb4(ret: *mut JsonObject, this: *const Self) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        rt::local!(weights, JsonObject);
        JsonObject::ctor(weights);
        let _weights = rt::guard(weights);
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                weights,
                <basic_string<i8>>::to_string_view(FakeComponent::name(*vector_FakeComponent_ptr::op_index_const(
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
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"weights".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_1.p(), weights);
                    t_1.live()
                }),
            );
        }
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"window".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.window,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window_sec".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reward".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ema".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prior_executions".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_factor".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.min_factor,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_factor".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_reward".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params_.target_reward,
        );
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn redline_SetBaseLocked_string_view_f64_92c3f(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < vector_FakeComponent_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                <basic_string<i8>>::to_string_view(FakeComponent::name(*vector_FakeComponent_ptr::op_index(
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

    /// The yield of a candidate over a window is gain / cost. With
    /// reward_edges, gain = the new edges of its corpus programs, plus
    /// target_reward for each new target feature. Then cost = every target
    /// execution it caused (`spent`, or `executed` if nothing was spent).
    /// Otherwise: gain = corpus adds, cost = executed results.
    #[inline]
    pub unsafe fn redline_UpdateLocked_5d09e(this: *mut Self) {
        (*this).picks_since_update_ = 0;
        (*this).last_update_us_ = Self::NowUs(this);
        let n = vector_FakeComponent_ptr::size(&raw const (*this).candidates_);
        rt::local!(cost, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(cost, n);
        let _cost = rt::guard(cost);
        rt::local!(gain, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(gain, n);
        let _gain = rt::guard(gain);
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = FakeComponent::stats(*vector_FakeComponent_ptr::op_index(&raw mut (*this).candidates_, i))
                as *const ComponentStats;
            let executed = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).executed.base.base,
                memory_order_relaxed,
            );
            let spent = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).spent.base.base,
                memory_order_relaxed,
            );
            let mut c = executed;
            let mut g = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).interesting.base.base,
                memory_order_relaxed,
            );
            if (*this).params_.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*stats).new_edges.base.base,
                    memory_order_relaxed,
                )
                .wrapping_add(rt::math::llround(
                    (*this).params_.target_reward
                        * <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*stats).new_targets.base.base,
                            memory_order_relaxed,
                        ) as f64,
                ) as usize);
            }
            *vector_ElementOfImplCorpusType::op_index(cost, i) =
                c.wrapping_sub(c.min(*vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_cost_, i)));
            *vector_ElementOfImplCorpusType::op_index(gain, i) =
                g.wrapping_sub(g.min(*vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_gain_, i)));
            *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_cost_, i) = c;
            *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_gain_, i) = g;
            if *vector_f64::op_index(&raw mut (*this).base_, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector_ElementOfImplCorpusType::op_index(cost, i));
                total_gain = total_gain.wrapping_add(*vector_ElementOfImplCorpusType::op_index(gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 {
                continue;
            }
            let window_rate = (*vector_ElementOfImplCorpusType::op_index(gain, i) as f64
                + (*this).params_.prior_executions * overall)
                / (*vector_ElementOfImplCorpusType::op_index(cost, i) as f64 + (*this).params_.prior_executions);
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
                    *clamp_f64(
                        &(*vector_f64::op_index(&raw mut (*this).rate_, i) / mean),
                        &raw const (*this).params_.min_factor,
                        &raw const (*this).params_.max_factor,
                    )
                };
        }
    }
}

pub static AdaptiveSelector_Generator_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_vtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_vtable::<Generator> {
            destroy: AdaptiveSelector::<Generator>::redline_dtor_b95e7,
            delete: |p0| unsafe {
                AdaptiveSelector::<Generator>::redline_dtor_b95e7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<Generator>::redline_name_const_9986b,
            Initialize: AdaptiveSelector::<Generator>::Initialize_vector_Generator_ptr_ref,
            OnAdded: |p0, p1, p2| unsafe {
                Selector::<Generator>::OnAdded_vector_Generator_ptr_ref(p0 as *mut Selector<Generator>, p1, p2)
            },
            Pick: AdaptiveSelector::<Generator>::Pick_vector_Generator_ptr_ref,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Generator>::PickRelated_vector_Generator_ptr_ref(
                    p0 as *mut Selector<Generator>,
                    p1,
                    p2,
                    p3,
                    p4,
                )
            },
            OnOutcome: |p0, p1, p2| unsafe {
                Selector::<Generator>::OnOutcome_Generator_ref(p0 as *mut Selector<Generator>, p1, p2)
            },
            WantsHitEdges: |p0| unsafe {
                Selector::<Generator>::redline_WantsHitEdges_const_3cb7e(p0 as *const Selector<Generator>)
            },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector::<Generator>::AttachSeedStrategy_Selector_Generator_ptr(p0 as *mut Selector<Generator>, p1)
            },
            OnCrashEdges: |p0, p1| unsafe {
                Selector::<Generator>::redline_OnCrashEdges_vector_u32_ref_273a4(p0 as *mut Selector<Generator>, p1)
            },
            WeightOf: AdaptiveSelector::<Generator>::WeightOf_Generator_ref,
            SetWeight: AdaptiveSelector::<Generator>::redline_SetWeight_string_view_f64_4b5d9,
            Params: AdaptiveSelector::<Generator>::redline_Params_const_424c8,
        },
    },));

impl AdaptiveSelector<Generator> {
    #[inline]
    pub unsafe fn redline_dtor_b95e7(this: *mut Self) {
        __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(&raw mut (*this).clock_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_gain_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_cost_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).rate_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).factor_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).base_);
        vector_Generator_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_pair_string_f64::__Cr_dtor_b8547(&raw mut (*this).overrides_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind_);
        Selector::<Generator>::redline_dtor_c5176(this as *mut Selector<Generator>);
    }

    #[inline]
    pub unsafe fn redline_ctor_string_vector_pair_string_f64_Settings_ref_2fd05(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_Settings<Generator>,
    ) {
        *(this as *mut Selector<Generator>) = Selector::<Generator>::redline_new_facb4();
        (*this).base.vptr = &raw const AdaptiveSelector_Generator_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::__Cr_new_T_8c437(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_Generator_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_ElementOfImplCorpusType::new();
        (*this).last_gain_ = vector_ElementOfImplCorpusType::new();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_7c2b3::<usize>::__Cr_new_61a81();
        (*this).last_update_us_ = Self::NowUs(this);
    }

    #[inline]
    pub unsafe fn redline_name_const_9986b(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        *AdaptiveSelector_kName.p()
    }

    #[inline]
    pub unsafe fn Initialize_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        vector_Generator_ptr::__Cr_op_assign_T_d372b(&raw mut (*this).candidates_, candidates);
        vector_f64::__Cr_clear_b473f(&raw mut (*this).base_);
        let mut begin_1 = vector_Generator_ptr::begin_const(candidates);
        let end_1 = vector_Generator_ptr::end_const(candidates);
        while !__Cr_op_eq_T_T_1f82b::<*mut Generator>(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Generator;
            vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).base_, Generator::weight(c));
            __wrap_iter::<*const *mut Generator>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_2, end_2) {
            let parts = begin_2.op_deref() as *const pair_const_string_f64;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
            let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
            if !Self::redline_SetBaseLocked_string_view_f64_f8f87(
                this,
                <basic_string<i8>>::to_string_view(name),
                *weight,
            ) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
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
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            __wrap_iter::<*mut pair_const_string_f64>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        vector_f64::assign_usize_T(&raw mut (*this).factor_, vector_Generator_ptr::size(candidates), &1.0);
        vector_f64::assign_usize_T(&raw mut (*this).rate_, vector_Generator_ptr::size(candidates), &-1.0); // no estimate yet
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_cost_,
            vector_Generator_ptr::size(candidates),
            &0,
        );
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_gain_,
            vector_Generator_ptr::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn Pick_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Generator>,
    ) -> usize {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::redline_UpdateLocked_dc485(this);
        }
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(weights, vector_Generator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !<__Cr_function_8eaa9<*const Generator>>::__Cr_call_T_const_a7ced(
                        eligible,
                        *vector_Generator_ptr::op_index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *vector_f64::op_index(weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return kNoChoice;
        }
        Random::Weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn WeightOf_Generator_ref(this: *const Self, candidate: *const Generator) -> f64 {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        for i in 0..vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Generator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Generator == candidate
            {
                return *vector_f64::op_index_const(&raw const (*this).base_, i)
                    * *vector_f64::op_index_const(&raw const (*this).factor_, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_4b5d9(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        Self::redline_SetBaseLocked_string_view_f64_f8f87(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn redline_Params_const_424c8(ret: *mut JsonObject, this: *const Self) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        rt::local!(weights, JsonObject);
        JsonObject::ctor(weights);
        let _weights = rt::guard(weights);
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*vector_Generator_ptr::op_index_const(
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
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"weights".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_1.p(), weights);
                    t_1.live()
                }),
            );
        }
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"window".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.window,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window_sec".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reward".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ema".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prior_executions".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_factor".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.min_factor,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_factor".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_reward".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params_.target_reward,
        );
        core::mem::forget(_params);
    }
}

pub static AdaptiveSelector_Mutator_VTABLE: rt::Const<(rt::VTable<AdaptiveSelector_vtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelector_vtable::<Mutator> {
            destroy: AdaptiveSelector::<Mutator>::redline_dtor_d9b09,
            delete: |p0| unsafe {
                AdaptiveSelector::<Mutator>::redline_dtor_d9b09(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<Mutator>::redline_name_const_4226a,
            Initialize: AdaptiveSelector::<Mutator>::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector::<Mutator>::OnAdded(p0 as *mut Selector<Mutator>, p1, p2) },
            Pick: AdaptiveSelector::<Mutator>::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Mutator>::PickRelated(p0 as *mut Selector<Mutator>, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe { Selector::<Mutator>::OnOutcome(p0 as *mut Selector<Mutator>, p1, p2) },
            WantsHitEdges: |p0| unsafe {
                Selector::<Mutator>::redline_WantsHitEdges_const_e91c5(p0 as *const Selector<Mutator>)
            },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector::<Mutator>::AttachSeedStrategy(p0 as *mut Selector<Mutator>, p1)
            },
            OnCrashEdges: |p0, p1| unsafe {
                Selector::<Mutator>::redline_OnCrashEdges_vector_u32_ref_038bd(p0 as *mut Selector<Mutator>, p1)
            },
            WeightOf: AdaptiveSelector::<Mutator>::WeightOf,
            SetWeight: AdaptiveSelector::<Mutator>::redline_SetWeight_string_view_f64_b098e,
            Params: AdaptiveSelector::<Mutator>::redline_Params_const_7e948,
        },
    },));

impl AdaptiveSelector<Mutator> {
    #[inline]
    pub unsafe fn redline_dtor_d9b09(this: *mut Self) {
        __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(&raw mut (*this).clock_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_gain_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).last_cost_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).rate_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).factor_);
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).base_);
        vector_Mutator_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_pair_string_f64::__Cr_dtor_b8547(&raw mut (*this).overrides_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind_);
        Selector::<Mutator>::redline_dtor_f0fc3(this as *mut Selector<Mutator>);
    }

    #[inline]
    pub unsafe fn redline_ctor_string_vector_pair_string_f64_Settings_ref_38971(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut vector_pair_string_f64,
        params: *const AdaptiveSelector_Settings<Mutator>,
    ) {
        *(this as *mut Selector<Mutator>) = Selector::<Mutator>::redline_new_b504b();
        (*this).base.vptr = &raw const AdaptiveSelector_Mutator_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::__Cr_new_T_8c437(overrides);
        (*this).params_ = *params;
        (*this).mutex_ = mutex::new();
        (*this).candidates_ = vector_Mutator_ptr::new();
        (*this).base_ = vector_f64::new();
        (*this).factor_ = vector_f64::new();
        (*this).rate_ = vector_f64::new();
        (*this).last_cost_ = vector_ElementOfImplCorpusType::new();
        (*this).last_gain_ = vector_ElementOfImplCorpusType::new();
        (*this).picks_since_update_ = 0;
        (*this).clock_ = __Cr_function_7c2b3::<usize>::__Cr_new_61a81();
        (*this).last_update_us_ = Self::NowUs(this);
    }

    #[inline]
    pub unsafe fn redline_name_const_4226a(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        *AdaptiveSelector_kName.p()
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        vector_Mutator_ptr::__Cr_op_assign_T_d372b(&raw mut (*this).candidates_, candidates);
        vector_f64::__Cr_clear_b473f(&raw mut (*this).base_);
        let mut begin_1 = vector_Mutator_ptr::begin_const(candidates);
        let end_1 = vector_Mutator_ptr::end_const(candidates);
        while !__Cr_op_eq_T_T_1f82b::<*mut Mutator>(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Mutator;
            vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).base_, Mutator::weight(c));
            __wrap_iter::<*const *mut Mutator>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_2, end_2) {
            let parts = begin_2.op_deref() as *const pair_const_string_f64;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
            let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
            if !Self::redline_SetBaseLocked_string_view_f64_f8f87(
                this,
                <basic_string<i8>>::to_string_view(name),
                *weight,
            ) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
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
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            __wrap_iter::<*mut pair_const_string_f64>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        vector_f64::assign_usize_T(&raw mut (*this).factor_, vector_Mutator_ptr::size(candidates), &1.0);
        vector_f64::assign_usize_T(&raw mut (*this).rate_, vector_Mutator_ptr::size(candidates), &-1.0); // no estimate yet
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_cost_,
            vector_Mutator_ptr::size(candidates),
            &0,
        );
        vector_ElementOfImplCorpusType::assign_usize_T(
            &raw mut (*this).last_gain_,
            vector_Mutator_ptr::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Mutator>,
    ) -> usize {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        (*this).picks_since_update_ = (*this).picks_since_update_.wrapping_add(1);
        let picks_due =
            (*this).params_.window > 0.0 && (*this).picks_since_update_ >= rt::f64_to_usize((*this).params_.window);
        let time_due = (*this).params_.window_sec > 0.0
            && Self::NowUs(this).wrapping_sub((*this).last_update_us_)
                >= rt::f64_to_usize((*this).params_.window_sec * 1e6);
        if picks_due || time_due {
            Self::redline_UpdateLocked_dc485(this);
        }
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(weights, vector_Mutator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(candidates) && i < vector_f64::size(&raw const (*this).base_) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0
                    || !<__Cr_function_8eaa9<*const Mutator>>::__Cr_call_T_const_a7ced(
                        eligible,
                        *vector_Mutator_ptr::op_index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *vector_f64::op_index(weights, i) = *vector_f64::op_index(&raw mut (*this).base_, i)
                    * *vector_f64::op_index(&raw mut (*this).factor_, i);
                total += *vector_f64::op_index(weights, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return kNoChoice;
        }
        Random::Weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Mutator) -> f64 {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        for i in 0..vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Mutator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Mutator == candidate {
                return *vector_f64::op_index_const(&raw const (*this).base_, i)
                    * *vector_f64::op_index_const(&raw const (*this).factor_, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_b098e(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        Self::redline_SetBaseLocked_string_view_f64_f8f87(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn redline_Params_const_7e948(ret: *mut JsonObject, this: *const Self) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*(this as *mut Self)).mutex_);
        let _lock = rt::guard(lock);
        rt::local!(weights, JsonObject);
        JsonObject::ctor(weights);
        let _weights = rt::guard(weights);
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            JsonObject::Add(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*vector_Mutator_ptr::op_index_const(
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
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"weights".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_1.p(), weights);
                    t_1.live()
                }),
            );
        }
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"window".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.window,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window_sec".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.window_sec,
        );
        JsonObject::Add(
            JsonObject::Add_i8_ptr(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reward".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params_.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ema".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            (*this).params_.ema,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prior_executions".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params_.prior_executions,
        );
        JsonObject::Add(
            JsonObject::Add(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_factor".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params_.min_factor,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_factor".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params_.max_factor,
        );
        JsonObject::Add(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_reward".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params_.target_reward,
        );
        core::mem::forget(_params);
    }
}

pub static AdaptiveSelector_kName: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"adaptive".as_ptr(),
        __size_: 8,
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelector_Settings<T> {
    /// picks between updates; 0: off
    pub window: f64,
    /// seconds between updates; 0: off
    pub window_sec: f64,
    /// edges per spent execution (else adds per execution)
    pub reward_edges: bool,
    pub ema: f64,
    pub prior_executions: f64,
    pub min_factor: f64,
    pub max_factor: f64,
    /// Change-based fuzzing: the extra gain of one new target feature, in edges.
    pub target_reward: f64,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> AdaptiveSelector_Settings<T> {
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
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> AdaptiveSelector<T> {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(ret, initializer_list::<ParamSpec> { __begin_: &[ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"weights".as_ptr(), __size_: 7, _of: std::marker::PhantomData }, type_: param_spec_type::kObject, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"{}".as_ptr(), __size_: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables".as_ptr(), __size_: 70, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"window".as_ptr(), __size_: 6, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"picks between two weight updates (0: off)".as_ptr(), __size_: 41, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"window_sec".as_ptr(), __size_: 10, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"600".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"seconds between two weight updates (0: off)".as_ptr(), __size_: 43, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"reward".as_ptr(), __size_: 6, _of: std::marker::PhantomData }, type_: param_spec_type::kString, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"\"edges\"".as_ptr(), __size_: 7, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution".as_ptr(), __size_: 73, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"ema".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.3".as_ptr(), __size_: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"weight of the newest window in the moving average".as_ptr(), __size_: 49, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"prior_executions".as_ptr(), __size_: 16, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"30000".as_ptr(), __size_: 5, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"pseudo-executions at the overall rate added to every candidate's window".as_ptr(), __size_: 71, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"min_factor".as_ptr(), __size_: 10, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0.25".as_ptr(), __size_: 4, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"lowest multiple of the base weight".as_ptr(), __size_: 34, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"max_factor".as_ptr(), __size_: 10, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"4".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"highest multiple of the base weight".as_ptr(), __size_: 35, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, char_traits_i8> { __data_: c"target_reward".as_ptr(), __size_: 13, _of: std::marker::PhantomData }, type_: param_spec_type::kNumber, default_value: basic_string_view::<i8, char_traits_i8> { __data_: c"0".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, char_traits_i8> { __data_: c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)".as_ptr(), __size_: 128, _of: std::marker::PhantomData } }] as *const [ParamSpec; 9] as *const ParamSpec, __size_: 9 });
    }

    #[inline]
    pub unsafe fn ReadParams(params: *const JsonValue) -> AdaptiveSelector_Settings<T> {
        let mut p = AdaptiveSelector_Settings::<T>::new();
        p.window = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            p.window,
        );
        p.window_sec = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"window_sec".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            p.window_sec,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonValue::GetString(
                t_1.p(),
                params,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reward".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"edges".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            );
            p.reward_edges = !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), c"adds".as_ptr());
        }
        p.ema = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ema".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            p.ema,
        );
        p.prior_executions = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prior_executions".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            p.prior_executions,
        );
        p.min_factor = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_factor".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            p.min_factor,
        );
        p.max_factor = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max_factor".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            p.max_factor,
        );
        p.target_reward = JsonValue::GetNumber(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"target_reward".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            p.target_reward,
        );
        p
    }

    #[inline]
    pub unsafe fn Validate(p: *const AdaptiveSelector_Settings<T>, error: *mut basic_string<i8>) -> bool {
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
            <basic_string<i8>>::op_assign_i8_ptr(error, c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".as_ptr());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn NowUs(this: *const Self) -> usize {
        if __Cr_function_7c2b3::<usize>::to_bool(&raw const (*this).clock_) {
            __Cr_function_7c2b3::<usize>::call(&raw const (*this).clock_)
        } else {
            MonotonicNowUs()
        }
    }

    #[inline]
    pub unsafe fn redline_SetBaseLocked_string_view_f64_f8f87(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(
                    *__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::op_index(&raw mut (*this).candidates_, i)
                        as *const Component,
                )),
            ) {
                *vector_f64::op_index(&raw mut (*this).base_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    #[inline]
    pub unsafe fn redline_UpdateLocked_dc485(this: *mut Self) {
        (*this).picks_since_update_ = 0;
        (*this).last_update_us_ = Self::NowUs(this);
        let n = __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates_);
        rt::local!(cost, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(cost, n);
        let _cost = rt::guard(cost);
        rt::local!(gain, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(gain, n);
        let _gain = rt::guard(gain);
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = Component::stats(*__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::op_index(
                &raw mut (*this).candidates_,
                i,
            ) as *mut Component) as *const ComponentStats;
            let executed = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).executed.base.base,
                memory_order_relaxed,
            );
            let spent = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).spent.base.base,
                memory_order_relaxed,
            );
            let mut c = executed;
            let mut g = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).interesting.base.base,
                memory_order_relaxed,
            );
            if (*this).params_.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*stats).new_edges.base.base,
                    memory_order_relaxed,
                )
                .wrapping_add(rt::math::llround(
                    (*this).params_.target_reward
                        * <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*stats).new_targets.base.base,
                            memory_order_relaxed,
                        ) as f64,
                ) as usize);
            }
            *vector_ElementOfImplCorpusType::op_index(cost, i) =
                c.wrapping_sub(c.min(*vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_cost_, i)));
            *vector_ElementOfImplCorpusType::op_index(gain, i) =
                g.wrapping_sub(g.min(*vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_gain_, i)));
            *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_cost_, i) = c;
            *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).last_gain_, i) = g;
            if *vector_f64::op_index(&raw mut (*this).base_, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector_ElementOfImplCorpusType::op_index(cost, i));
                total_gain = total_gain.wrapping_add(*vector_ElementOfImplCorpusType::op_index(gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector_f64::op_index(&raw mut (*this).base_, i) <= 0.0 {
                continue;
            }
            let window_rate = (*vector_ElementOfImplCorpusType::op_index(gain, i) as f64
                + (*this).params_.prior_executions * overall)
                / (*vector_ElementOfImplCorpusType::op_index(cost, i) as f64 + (*this).params_.prior_executions);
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
                    *clamp_f64(
                        &(*vector_f64::op_index(&raw mut (*this).rate_, i) / mean),
                        &raw const (*this).params_.min_factor,
                        &raw const (*this).params_.max_factor,
                    )
                };
        }
    }
}
