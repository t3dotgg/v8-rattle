// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/adaptive_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::monotonic_now_us;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, Selector};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::algorithm::clamp;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{ConstructWithKind, Delete, allocator};
use crate::lib::mutex::mutex;
use crate::lib::string::{add_copy, add_str_copy, add_str_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorConstructTransaction, VectorStringPairF64, vector};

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
    pub base_: Selector<T>,
    pub kind: string,
    pub overrides: VectorStringPairF64,
    pub params: AdaptiveSelectorSettings<T>,
    pub mutex: mutex,
    pub candidates: vector<*mut T, allocator<*mut T>>,
    pub base: vector<f64, allocator<f64>>,
    pub factor: vector<f64, allocator<f64>>,
    pub rate: vector<f64, allocator<f64>>,
    pub last_cost: vector<usize, allocator<usize>>,
    pub last_gain: vector<usize, allocator<usize>>,
    pub picks_since_update: usize,
    /// empty: monotonic_now_us
    pub clock: function_2<usize>,
    pub last_update_us: usize,
}

impl<T: Copy> AdaptiveSelector<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Selector<T>: Destroy,
    {
        function_2::<usize>::destroy(&raw mut (*this).clock);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).last_gain);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).last_cost);
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).rate);
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).factor);
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).base);
        vector::<*mut T, allocator<*mut T>>::destroy(&raw mut (*this).candidates);
        VectorStringPairF64::destroy_5(&raw mut (*this).overrides);
        string::destroy(&raw mut (*this).kind);
        <Selector<T> as Destroy>::destroy(this as *mut Selector<T>);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AdaptiveSelectorVtable<T>)).delete)(this) }

    #[inline]
    pub unsafe fn specs(ret: *mut vector<ParamSpec, allocator<ParamSpec>>) {
        *ret = vector::<ParamSpec, allocator<ParamSpec>>::from_initializer_list(initializer_list::of(&[ParamSpec { name: string_view::of(c"weights"), type_: ParamSpecType::Object, default_value: string_view::of(c"{}"), doc: string_view::of(c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables") }, ParamSpec { name: string_view::of(c"window"), type_: ParamSpecType::Number, default_value: string_view::of(c"0"), doc: string_view::of(c"picks between two weight updates (0: off)") }, ParamSpec { name: string_view::of(c"window_sec"), type_: ParamSpecType::Number, default_value: string_view::of(c"600"), doc: string_view::of(c"seconds between two weight updates (0: off)") }, ParamSpec { name: string_view::of(c"reward"), type_: ParamSpecType::String, default_value: string_view::of(c"\"edges\""), doc: string_view::of(c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution") }, ParamSpec { name: string_view::of(c"ema"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.3"), doc: string_view::of(c"weight of the newest window in the moving average") }, ParamSpec { name: string_view::of(c"prior_executions"), type_: ParamSpecType::Number, default_value: string_view::of(c"30000"), doc: string_view::of(c"pseudo-executions at the overall rate added to every candidate's window") }, ParamSpec { name: string_view::of(c"min_factor"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.25"), doc: string_view::of(c"lowest multiple of the base weight") }, ParamSpec { name: string_view::of(c"max_factor"), type_: ParamSpecType::Number, default_value: string_view::of(c"4"), doc: string_view::of(c"highest multiple of the base weight") }, ParamSpec { name: string_view::of(c"target_reward"), type_: ParamSpecType::Number, default_value: string_view::of(c"0"), doc: string_view::of(c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)") }]));
    }

    #[inline]
    pub unsafe fn read_params(params: *const JsonValue) -> AdaptiveSelectorSettings<T> {
        let mut p = AdaptiveSelectorSettings::<T>::new();
        p.window = JsonValue::get_number(params, string_view::of(c"window"), p.window);
        p.window_sec = JsonValue::get_number(params, string_view::of(c"window_sec"), p.window_sec);
        {
            rt::temp!(t, string);
            JsonValue::get_string(t.p(), params, string_view::of(c"reward"), string_view::of(c"edges"));
            p.reward_edges = !eq_str(t.live(), c"adds".as_ptr());
        }
        p.ema = JsonValue::get_number(params, string_view::of(c"ema"), p.ema);
        p.prior_executions = JsonValue::get_number(params, string_view::of(c"prior_executions"), p.prior_executions);
        p.min_factor = JsonValue::get_number(params, string_view::of(c"min_factor"), p.min_factor);
        p.max_factor = JsonValue::get_number(params, string_view::of(c"max_factor"), p.max_factor);
        p.target_reward = JsonValue::get_number(params, string_view::of(c"target_reward"), p.target_reward);
        p
    }

    #[inline]
    pub unsafe fn validate(p: *const AdaptiveSelectorSettings<T>, error: *mut string) -> bool {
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
            string::assign_str_2(error, c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".as_ptr());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const vector<*mut T, allocator<*mut T>>,
        error: *mut string,
    ) -> bool
    where
        VectorConstructTransaction<*mut T, allocator<*mut T>, vector<*mut T, allocator<*mut T>>>: rt::Destroy,
        T: Weight,
        Self: SetBaseLocked,
    {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        vector::<*mut T, allocator<*mut T>>::assign_x(&raw mut (*this).candidates, candidates);
        vector::<f64, allocator<f64>>::clear(&raw mut (*this).base);
        let mut begin = vector::<*mut T, allocator<*mut T>>::begin(candidates);
        let end = vector::<*mut T, allocator<*mut T>>::end(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut T>(begin, end) {
            let c = *begin.deref() as *const T;
            vector::<f64, allocator<f64>>::push_back_move(&raw mut (*this).base, <T as Weight>::weight(c));
            __wrap_iter::<*const *mut T>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairF64::begin_mut(&raw mut (*this).overrides);
        let end_2 = VectorStringPairF64::end_mut(&raw mut (*this).overrides);
        while !eq_wrap_iter::<pair<string, f64>>(begin_2, end_2) {
            let parts = begin_2.deref() as *const pair<string, f64>;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !<Self as SetBaseLocked>::set_base_locked(this, string::to_string_view(name), *weight) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_copy(
                        t_3.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"unknown ".as_ptr(), &raw const (*this).kind);
                                    t.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
            __wrap_iter::<*mut pair<string, f64>>::inc(&raw mut begin_2);
        }
        vector::<f64, allocator<f64>>::assign_usize_usize(
            &raw mut (*this).factor,
            vector::<*mut T, allocator<*mut T>>::size(candidates),
            &1.0,
        );
        vector::<f64, allocator<f64>>::assign_usize_usize(
            &raw mut (*this).rate,
            vector::<*mut T, allocator<*mut T>>::size(candidates),
            &-1.0,
        ); // no estimate yet
        vector::<usize, allocator<usize>>::assign_usize_usize(
            &raw mut (*this).last_cost,
            vector::<*mut T, allocator<*mut T>>::size(candidates),
            &0,
        );
        vector::<usize, allocator<usize>>::assign_usize_usize(
            &raw mut (*this).last_gain,
            vector::<*mut T, allocator<*mut T>>::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const vector<*mut T, allocator<*mut T>>,
        rng: *mut Random,
        eligible: *const function_3<*const T>,
    ) -> usize
    where
        Self: UpdateLocked,
    {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        (*this).picks_since_update = (*this).picks_since_update.wrapping_add(1);
        let picks_due =
            (*this).params.window > 0.0 && (*this).picks_since_update >= rt::f64_to_usize((*this).params.window);
        let time_due = (*this).params.window_sec > 0.0
            && Self::now_us(this).wrapping_sub((*this).last_update_us)
                >= rt::f64_to_usize((*this).params.window_sec * 1e6);
        if picks_due || time_due {
            <Self as UpdateLocked>::update_locked(this);
        }
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_n_and_x(vector::<*mut T, allocator<*mut T>>::size(candidates), &0.0));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(candidates)
            && i < vector::<f64, allocator<f64>>::size(&raw const (*this).base)
        {
            'next: {
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) <= 0.0
                    || !<function_3<*const T>>::call(
                        eligible,
                        *vector::<*mut T, allocator<*mut T>>::index(candidates, i),
                    )
                {
                    break 'next;
                }
                *vector::<f64, allocator<f64>>::index_mut(&raw mut weights, i) =
                    *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i)
                        * *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).factor, i);
                total += *vector::<f64, allocator<f64>>::index_mut(&raw mut weights, i);
            }
            i += 1;
        }
        if total <= 0.0 {
            return NO_CHOICE;
        }
        Random::weighted(rng, &raw const weights)
    }

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const T) -> f64 {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        for i in 0..vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            if *vector::<*mut T, allocator<*mut T>>::index(&raw const (*this).candidates, i) as *const T == candidate {
                return *vector::<f64, allocator<f64>>::index(&raw const (*this).base, i)
                    * *vector::<f64, allocator<f64>>::index(&raw const (*this).factor, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                &raw mut weights,
                string::to_string_view(Component::name(*vector::<*mut T, allocator<*mut T>>::index(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *vector::<f64, allocator<f64>>::index(&raw const (*this).base, i),
            );
            i += 1;
        }
        *ret = JsonObject::new();
        let _params = rt::guard(ret);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                ret,
                string_view::of(c"weights"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const weights);
                    t.live()
                }),
            );
        }
        JsonObject::add_f64(
            JsonObject::add_f64(ret, string_view::of(c"window"), (*this).params.window),
            string_view::of(c"window_sec"),
            (*this).params.window_sec,
        );
        JsonObject::add_f64(
            JsonObject::add_str(
                ret,
                string_view::of(c"reward"),
                if (*this).params.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            string_view::of(c"ema"),
            (*this).params.ema,
        );
        JsonObject::add_f64(ret, string_view::of(c"prior_executions"), (*this).params.prior_executions);
        JsonObject::add_f64(
            JsonObject::add_f64(ret, string_view::of(c"min_factor"), (*this).params.min_factor),
            string_view::of(c"max_factor"),
            (*this).params.max_factor,
        );
        JsonObject::add_f64(ret, string_view::of(c"target_reward"), (*this).params.target_reward);
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn now_us(this: *const Self) -> usize {
        if function_2::<usize>::to_bool(&raw const (*this).clock) {
            function_2::<usize>::call(&raw const (*this).clock)
        } else {
            monotonic_now_us()
        }
    }

    #[inline]
    pub unsafe fn set_base_locked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                string::to_string_view(Component::name(*vector::<*mut T, allocator<*mut T>>::index_mut(
                    &raw mut (*this).candidates,
                    i,
                ) as *const Component)),
            ) {
                *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    /// The yield of a candidate over a window is gain / cost. With
    /// reward_edges, gain = the new edges of its corpus programs, plus
    /// target_reward for each new target feature. Then cost = every target
    /// execution it caused (`spent`, or `executed` if nothing was spent).
    /// Otherwise: gain = corpus adds, cost = executed results.
    #[inline]
    pub unsafe fn update_locked(this: *mut Self) {
        (*this).picks_since_update = 0;
        (*this).last_update_us = Self::now_us(this);
        let n = vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates);
        rt::scoped!(vector<usize, allocator<usize>>, cost = vector::<usize, allocator<usize>>::with_n(n));
        rt::scoped!(vector<usize, allocator<usize>>, gain = vector::<usize, allocator<usize>>::with_n(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = Component::stats_mut(*vector::<*mut T, allocator<*mut T>>::index_mut(
                &raw mut (*this).candidates,
                i,
            ) as *mut Component) as *const ComponentStats;
            let executed = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).executed.base.base,
                MEMORY_ORDER_RELAXED,
            );
            let spent = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).spent.base.base,
                MEMORY_ORDER_RELAXED,
            );
            let mut c = executed;
            let mut g = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).interesting.base.base,
                MEMORY_ORDER_RELAXED,
            );
            if (*this).params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                    &raw const (*stats).new_edges.base.base,
                    MEMORY_ORDER_RELAXED,
                )
                .wrapping_add(rt::math::llround(
                    (*this).params.target_reward
                        * __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                            &raw const (*stats).new_targets.base.base,
                            MEMORY_ORDER_RELAXED,
                        ) as f64,
                ) as usize);
            }
            *vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i) =
                c.wrapping_sub(c.min(*vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_cost, i)));
            *vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i) =
                g.wrapping_sub(g.min(*vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_gain, i)));
            *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_cost, i) = c;
            *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_gain, i) = g;
            if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i));
                total_gain = total_gain.wrapping_add(*vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) <= 0.0 {
                continue;
            }
            let window_rate = (*vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i) as f64
                + (*this).params.prior_executions * overall)
                / (*vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i) as f64
                    + (*this).params.prior_executions);
            *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) =
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) < 0.0 {
                    window_rate
                } else {
                    (1.0 - (*this).params.ema) * *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i)
                        + (*this).params.ema * window_rate
                };
            sum += *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).factor, i) =
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    *clamp::<f64>(
                        &(*vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) / mean),
                        &raw const (*this).params.min_factor,
                        &raw const (*this).params.max_factor,
                    )
                };
        }
    }
}

impl AdaptiveSelector<FakeComponent> {
    pub unsafe fn destroy_by_pointer(this: *mut Self) { Self::destroy(this) }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut VectorStringPairF64,
        params: *const AdaptiveSelectorSettings<FakeComponent>,
    ) {
        *(this as *mut Selector<FakeComponent>) = Selector::<FakeComponent>::new();
        (*this).base_.vptr = rt::table!(ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE);
        (*this).kind = string::new_move(kind);
        (*this).overrides = VectorStringPairF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::new();
        (*this).base = vector::<f64, allocator<f64>>::new();
        (*this).factor = vector::<f64, allocator<f64>>::new();
        (*this).rate = vector::<f64, allocator<f64>>::new();
        (*this).last_cost = vector::<usize, allocator<usize>>::new();
        (*this).last_gain = vector::<usize, allocator<usize>>::new();
        (*this).picks_since_update = 0;
        (*this).clock = function_2::<usize>::new();
        (*this).last_update_us = Self::now_us(this);
    }

    /// Test hook: replaces the monotonic clock (microseconds).
    #[inline]
    pub unsafe fn set_clock_for_testing(this: *mut Self, clock: *mut function_2<usize>) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        function_2::<usize>::assign_move(&raw mut (*this).clock, clock);
        (*this).last_update_us = Self::now_us(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *ADAPTIVE_SELECTOR_NAME.p() }

    pub unsafe fn initialize_by_pointer(
        this: *mut Self,
        candidates: *const vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
        error: *mut string,
    ) -> bool {
        Self::initialize(this, candidates, error)
    }

    pub unsafe fn pick_by_pointer(
        this: *mut Self,
        candidates: *const vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
        rng: *mut Random,
        eligible: *const function_3<*const FakeComponent>,
    ) -> usize {
        Self::pick(this, candidates, rng, eligible)
    }

    pub unsafe fn weight_of_by_pointer(this: *const Self, candidate: *const FakeComponent) -> f64 {
        Self::weight_of(this, candidate)
    }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked_fake_component(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn params_fake_component(ret: *mut JsonObject, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                &raw mut weights,
                string::to_string_view(FakeComponent::name(
                    *vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::index(
                        &raw const (*this).candidates,
                        i,
                    ),
                )),
                *vector::<f64, allocator<f64>>::index(&raw const (*this).base, i),
            );
            i += 1;
        }
        *ret = JsonObject::new();
        let _params = rt::guard(ret);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                ret,
                string_view::of(c"weights"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const weights);
                    t.live()
                }),
            );
        }
        JsonObject::add_f64(
            JsonObject::add_f64(ret, string_view::of(c"window"), (*this).params.window),
            string_view::of(c"window_sec"),
            (*this).params.window_sec,
        );
        JsonObject::add_f64(
            JsonObject::add_str(
                ret,
                string_view::of(c"reward"),
                if (*this).params.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            string_view::of(c"ema"),
            (*this).params.ema,
        );
        JsonObject::add_f64(ret, string_view::of(c"prior_executions"), (*this).params.prior_executions);
        JsonObject::add_f64(
            JsonObject::add_f64(ret, string_view::of(c"min_factor"), (*this).params.min_factor),
            string_view::of(c"max_factor"),
            (*this).params.max_factor,
        );
        JsonObject::add_f64(ret, string_view::of(c"target_reward"), (*this).params.target_reward);
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn set_base_locked_fake_component(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                string::to_string_view(FakeComponent::name(
                    *vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::index_mut(
                        &raw mut (*this).candidates,
                        i,
                    ),
                )),
            ) {
                *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn update_locked_fake_component(this: *mut Self) {
        (*this).picks_since_update = 0;
        (*this).last_update_us = Self::now_us(this);
        let n = vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::size(&raw const (*this).candidates);
        rt::scoped!(vector<usize, allocator<usize>>, cost = vector::<usize, allocator<usize>>::with_n(n));
        rt::scoped!(vector<usize, allocator<usize>>, gain = vector::<usize, allocator<usize>>::with_n(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = FakeComponent::stats(*vector::<*mut FakeComponent, allocator<*mut FakeComponent>>::index_mut(
                &raw mut (*this).candidates,
                i,
            )) as *const ComponentStats;
            let executed = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).executed.base.base,
                MEMORY_ORDER_RELAXED,
            );
            let spent = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).spent.base.base,
                MEMORY_ORDER_RELAXED,
            );
            let mut c = executed;
            let mut g = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*stats).interesting.base.base,
                MEMORY_ORDER_RELAXED,
            );
            if (*this).params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                    &raw const (*stats).new_edges.base.base,
                    MEMORY_ORDER_RELAXED,
                )
                .wrapping_add(rt::math::llround(
                    (*this).params.target_reward
                        * __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                            &raw const (*stats).new_targets.base.base,
                            MEMORY_ORDER_RELAXED,
                        ) as f64,
                ) as usize);
            }
            *vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i) =
                c.wrapping_sub(c.min(*vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_cost, i)));
            *vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i) =
                g.wrapping_sub(g.min(*vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_gain, i)));
            *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_cost, i) = c;
            *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).last_gain, i) = g;
            if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i));
                total_gain = total_gain.wrapping_add(*vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) <= 0.0 {
                continue;
            }
            let window_rate = (*vector::<usize, allocator<usize>>::index_mut(&raw mut gain, i) as f64
                + (*this).params.prior_executions * overall)
                / (*vector::<usize, allocator<usize>>::index_mut(&raw mut cost, i) as f64
                    + (*this).params.prior_executions);
            *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) =
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) < 0.0 {
                    window_rate
                } else {
                    (1.0 - (*this).params.ema) * *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i)
                        + (*this).params.ema * window_rate
                };
            sum += *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).factor, i) =
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).base, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    *clamp::<f64>(
                        &(*vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).rate, i) / mean),
                        &raw const (*this).params.min_factor,
                        &raw const (*this).params.max_factor,
                    )
                };
        }
    }
}

impl AdaptiveSelector<Generator> {
    pub unsafe fn dispose(this: *mut Self) { Self::destroy(this) }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut VectorStringPairF64,
        params: *const AdaptiveSelectorSettings<Generator>,
    ) {
        *(this as *mut Selector<Generator>) = Selector::<Generator>::new();
        (*this).base_.vptr = rt::table!(ADAPTIVE_SELECTOR_GENERATOR_VTABLE);
        (*this).kind = string::new_move(kind);
        (*this).overrides = VectorStringPairF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = vector::<*mut Generator, allocator<*mut Generator>>::new();
        (*this).base = vector::<f64, allocator<f64>>::new();
        (*this).factor = vector::<f64, allocator<f64>>::new();
        (*this).rate = vector::<f64, allocator<f64>>::new();
        (*this).last_cost = vector::<usize, allocator<usize>>::new();
        (*this).last_gain = vector::<usize, allocator<usize>>::new();
        (*this).picks_since_update = 0;
        (*this).clock = function_2::<usize>::new();
        (*this).last_update_us = Self::now_us(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *ADAPTIVE_SELECTOR_NAME.p() }

    pub unsafe fn initialize_by_pointer_generator(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        error: *mut string,
    ) -> bool {
        Self::initialize(this, candidates, error)
    }

    pub unsafe fn pick_by_pointer_generator(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        Self::pick(this, candidates, rng, eligible)
    }

    pub unsafe fn weight_of_by_pointer_generator(this: *const Self, candidate: *const Generator) -> f64 {
        Self::weight_of(this, candidate)
    }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked(this, candidate_name, weight)
    }

    pub unsafe fn params_by_pointer(ret: *mut JsonObject, this: *const Self) { Self::params(ret, this) }
}

impl AdaptiveSelector<Mutator> {
    pub unsafe fn dispose(this: *mut Self) { Self::destroy(this) }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut string,
        overrides: *mut VectorStringPairF64,
        params: *const AdaptiveSelectorSettings<Mutator>,
    ) {
        *(this as *mut Selector<Mutator>) = Selector::<Mutator>::new();
        (*this).base_.vptr = rt::table!(ADAPTIVE_SELECTOR_MUTATOR_VTABLE);
        (*this).kind = string::new_move(kind);
        (*this).overrides = VectorStringPairF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = vector::<*mut Mutator, allocator<*mut Mutator>>::new();
        (*this).base = vector::<f64, allocator<f64>>::new();
        (*this).factor = vector::<f64, allocator<f64>>::new();
        (*this).rate = vector::<f64, allocator<f64>>::new();
        (*this).last_cost = vector::<usize, allocator<usize>>::new();
        (*this).last_gain = vector::<usize, allocator<usize>>::new();
        (*this).picks_since_update = 0;
        (*this).clock = function_2::<usize>::new();
        (*this).last_update_us = Self::now_us(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *ADAPTIVE_SELECTOR_NAME.p() }

    pub unsafe fn initialize_by_pointer_mutator(
        this: *mut Self,
        candidates: *const vector<*mut Mutator, allocator<*mut Mutator>>,
        error: *mut string,
    ) -> bool {
        Self::initialize(this, candidates, error)
    }

    pub unsafe fn pick_by_pointer_mutator(
        this: *mut Self,
        candidates: *const vector<*mut Mutator, allocator<*mut Mutator>>,
        rng: *mut Random,
        eligible: *const function_3<*const Mutator>,
    ) -> usize {
        Self::pick(this, candidates, rng, eligible)
    }

    pub unsafe fn weight_of_by_pointer_mutator(this: *const Self, candidate: *const Mutator) -> f64 {
        Self::weight_of(this, candidate)
    }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked(this, candidate_name, weight)
    }

    pub unsafe fn params_by_pointer(ret: *mut JsonObject, this: *const Self) { Self::params(ret, this) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<T: Copy> Delete<(), (), ()> for AdaptiveSelector<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { AdaptiveSelector::<T>::delete(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelectorSettings<T> {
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

pub static ADAPTIVE_SELECTOR_NAME: rt::Const<string_view> = rt::Const::new(string_view::of(c"adaptive"));

impl<T: Copy> AdaptiveSelectorSettings<T> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelectorVtable<T> {
    pub destroy: unsafe fn(*mut AdaptiveSelector<T>),
    pub delete: unsafe fn(*mut AdaptiveSelector<T>),
    pub name: unsafe fn(*const AdaptiveSelector<T>) -> string_view,
    pub initialize: unsafe fn(*mut AdaptiveSelector<T>, *const vector<*mut T, allocator<*mut T>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut AdaptiveSelector<T>, *const vector<*mut T, allocator<*mut T>>, usize),
    pub pick: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const vector<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut AdaptiveSelector<T>, *mut T, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const AdaptiveSelector<T>) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut AdaptiveSelector<T>, *mut Selector<T>),
    pub on_crash_edges: unsafe fn(*mut AdaptiveSelector<T>, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const AdaptiveSelector<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut AdaptiveSelector<T>, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const AdaptiveSelector<T>),
}

impl rt::Destroy for AdaptiveSelector<FakeComponent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptiveSelector<FakeComponent>) { AdaptiveSelector::<FakeComponent>::destroy(this) }
}

pub static ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable::<FakeComponent> {
            destroy: AdaptiveSelector::<FakeComponent>::destroy_by_pointer,
            delete: |p0| unsafe {
                AdaptiveSelector::<FakeComponent>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<FakeComponent>::name,
            initialize: AdaptiveSelector::<FakeComponent>::initialize_by_pointer,
            on_added: |p0, p1, p2| unsafe {
                Selector::<FakeComponent>::on_added(p0 as *mut Selector<FakeComponent>, p1, p2)
            },
            pick: AdaptiveSelector::<FakeComponent>::pick_by_pointer,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<FakeComponent>::pick_related(p0 as *mut Selector<FakeComponent>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe {
                Selector::<FakeComponent>::on_outcome(p0 as *mut Selector<FakeComponent>, p1, p2)
            },
            wants_hit_edges: |p0| unsafe {
                Selector::<FakeComponent>::wants_hit_edges(p0 as *const Selector<FakeComponent>)
            },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<FakeComponent>::attach_seed_strategy(p0 as *mut Selector<FakeComponent>, p1)
            },
            on_crash_edges: |p0, p1| unsafe {
                Selector::<FakeComponent>::on_crash_edges(p0 as *mut Selector<FakeComponent>, p1)
            },
            weight_of: AdaptiveSelector::<FakeComponent>::weight_of_by_pointer,
            set_weight: AdaptiveSelector::<FakeComponent>::set_weight,
            params: AdaptiveSelector::<FakeComponent>::params_fake_component,
        },
    },));

pub static ADAPTIVE_SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable::<Generator> {
            destroy: AdaptiveSelector::<Generator>::dispose,
            delete: |p0| unsafe {
                AdaptiveSelector::<Generator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<Generator>::name,
            initialize: AdaptiveSelector::<Generator>::initialize_by_pointer_generator,
            on_added: |p0, p1, p2| unsafe { Selector::<Generator>::on_added(p0 as *mut Selector<Generator>, p1, p2) },
            pick: AdaptiveSelector::<Generator>::pick_by_pointer_generator,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Generator>::pick_related(p0 as *mut Selector<Generator>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe {
                Selector::<Generator>::on_outcome(p0 as *mut Selector<Generator>, p1, p2)
            },
            wants_hit_edges: |p0| unsafe { Selector::<Generator>::wants_hit_edges(p0 as *const Selector<Generator>) },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<Generator>::attach_seed_strategy(p0 as *mut Selector<Generator>, p1)
            },
            on_crash_edges: |p0, p1| unsafe {
                Selector::<Generator>::on_crash_edges(p0 as *mut Selector<Generator>, p1)
            },
            weight_of: AdaptiveSelector::<Generator>::weight_of_by_pointer_generator,
            set_weight: AdaptiveSelector::<Generator>::set_weight,
            params: AdaptiveSelector::<Generator>::params_by_pointer,
        },
    },));

pub static ADAPTIVE_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable::<Mutator> {
            destroy: AdaptiveSelector::<Mutator>::dispose,
            delete: |p0| unsafe {
                AdaptiveSelector::<Mutator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelector::<Mutator>::name,
            initialize: AdaptiveSelector::<Mutator>::initialize_by_pointer_mutator,
            on_added: |p0, p1, p2| unsafe { Selector::<Mutator>::on_added(p0 as *mut Selector<Mutator>, p1, p2) },
            pick: AdaptiveSelector::<Mutator>::pick_by_pointer_mutator,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Mutator>::pick_related(p0 as *mut Selector<Mutator>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe { Selector::<Mutator>::on_outcome(p0 as *mut Selector<Mutator>, p1, p2) },
            wants_hit_edges: |p0| unsafe { Selector::<Mutator>::wants_hit_edges(p0 as *const Selector<Mutator>) },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<Mutator>::attach_seed_strategy(p0 as *mut Selector<Mutator>, p1)
            },
            on_crash_edges: |p0, p1| unsafe { Selector::<Mutator>::on_crash_edges(p0 as *mut Selector<Mutator>, p1) },
            weight_of: AdaptiveSelector::<Mutator>::weight_of_by_pointer_mutator,
            set_weight: AdaptiveSelector::<Mutator>::set_weight,
            params: AdaptiveSelector::<Mutator>::params_by_pointer,
        },
    },));

rt::forward!(AdaptiveSelector<Generator> as ConstructWithKind<Generator>: construct(this: *mut Self, kind: *mut string, overrides: *mut VectorStringPairF64, params: *const AdaptiveSelectorSettings<Generator>) = AdaptiveSelector::<Generator>::construct);
rt::forward!(AdaptiveSelector<Mutator> as ConstructWithKind<Mutator>: construct(this: *mut Self, kind: *mut string, overrides: *mut VectorStringPairF64, params: *const AdaptiveSelectorSettings<Mutator>) = AdaptiveSelector::<Mutator>::construct);

pub trait Weight: Sized {
    unsafe fn weight(this: *const Self) -> f64;
}

pub trait SetBaseLocked: Sized {
    unsafe fn set_base_locked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool;
}

pub trait UpdateLocked: Sized {
    unsafe fn update_locked(this: *mut Self);
}

rt::forward!(AdaptiveSelector<FakeComponent> as SetBaseLocked: set_base_locked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool = AdaptiveSelector::<FakeComponent>::set_base_locked_fake_component);
rt::forward!(AdaptiveSelector<Generator> as SetBaseLocked: set_base_locked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool = Self::set_base_locked);
rt::forward!(AdaptiveSelector<Mutator> as SetBaseLocked: set_base_locked(this: *mut Self, candidate_name: string_view, weight: f64) -> bool = Self::set_base_locked);
rt::forward!(AdaptiveSelector<FakeComponent> as UpdateLocked: update_locked(this: *mut Self) = AdaptiveSelector::<FakeComponent>::update_locked_fake_component);
rt::forward!(AdaptiveSelector<Generator> as UpdateLocked: update_locked(this: *mut Self) = Self::update_locked);
rt::forward!(AdaptiveSelector<Mutator> as UpdateLocked: update_locked(this: *mut Self) = Self::update_locked);
