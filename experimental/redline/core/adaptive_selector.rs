// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/adaptive_selector.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::time_util::monotonic_now_us;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, Selector};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::algorithm::clamp;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{ConstructWithKind, allocator};
use crate::lib::mutex::mutex;
use crate::lib::string::{add_str_copy, add_string, add_string_string_copy, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringPairF64, vector};
use rt::{Place as _, Ptr, Text as _};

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
    pub candidates: vector<Ptr<T>, allocator<Ptr<T>>>,
    pub base: vector<f64, allocator<f64>>,
    pub factor: vector<f64, allocator<f64>>,
    pub rate: vector<f64, allocator<f64>>,
    pub last_cost: vector<usize, allocator<usize>>,
    pub last_gain: vector<usize, allocator<usize>>,
    pub picks_since_update: usize,
    /// empty: monotonic_now_us
    pub clock: function_3<usize>,
    pub last_update_us: usize,
}

rt::derives!([T: Copy] AdaptiveSelector<T>, base_: Selector<T>);

impl<T: Copy> AdaptiveSelector<T> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.clock.destroy();
        self.last_gain.destroy();
        self.last_cost.destroy();
        self.rate.destroy();
        self.factor.destroy();
        self.base.destroy();
        self.candidates.destroy();
        self.overrides.destroy_2();
        self.kind.destroy();
        Selector::<T>::destroy(self);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AdaptiveSelectorVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec { name: string_view::of(c"weights"), type_: ParamSpecType::Object, default_value: string_view::of(c"{}"), doc: string_view::of(c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables") }, ParamSpec { name: string_view::of(c"window"), type_: ParamSpecType::Number, default_value: string_view::of(c"0"), doc: string_view::of(c"picks between two weight updates (0: off)") }, ParamSpec { name: string_view::of(c"window_sec"), type_: ParamSpecType::Number, default_value: string_view::of(c"600"), doc: string_view::of(c"seconds between two weight updates (0: off)") }, ParamSpec { name: string_view::of(c"reward"), type_: ParamSpecType::String, default_value: string_view::of(c"\"edges\""), doc: string_view::of(c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution") }, ParamSpec { name: string_view::of(c"ema"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.3"), doc: string_view::of(c"weight of the newest window in the moving average") }, ParamSpec { name: string_view::of(c"prior_executions"), type_: ParamSpecType::Number, default_value: string_view::of(c"30000"), doc: string_view::of(c"pseudo-executions at the overall rate added to every candidate's window") }, ParamSpec { name: string_view::of(c"min_factor"), type_: ParamSpecType::Number, default_value: string_view::of(c"0.25"), doc: string_view::of(c"lowest multiple of the base weight") }, ParamSpec { name: string_view::of(c"max_factor"), type_: ParamSpecType::Number, default_value: string_view::of(c"4"), doc: string_view::of(c"highest multiple of the base weight") }, ParamSpec { name: string_view::of(c"target_reward"), type_: ParamSpecType::Number, default_value: string_view::of(c"0"), doc: string_view::of(c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)") }]));
    }

    #[inline]
    pub unsafe fn read_params(params: Ptr<JsonValue>) -> AdaptiveSelectorSettings<T> {
        let mut p = AdaptiveSelectorSettings::<T>::new();
        p.window = params.get_number(string_view::of(c"window"), p.window);
        p.window_sec = params.get_number(string_view::of(c"window_sec"), p.window_sec);
        {
            rt::object!(string, t = params.get_string(string_view::of(c"reward"), string_view::of(c"edges")));
            p.reward_edges = !eq_str(t, c"adds".p());
        }
        p.ema = params.get_number(string_view::of(c"ema"), p.ema);
        p.prior_executions = params.get_number(string_view::of(c"prior_executions"), p.prior_executions);
        p.min_factor = params.get_number(string_view::of(c"min_factor"), p.min_factor);
        p.max_factor = params.get_number(string_view::of(c"max_factor"), p.max_factor);
        p.target_reward = params.get_number(string_view::of(c"target_reward"), p.target_reward);
        p
    }

    #[inline]
    pub unsafe fn validate(p: Ptr<AdaptiveSelectorSettings<T>>, error: Ptr<string>) -> bool {
        if p.window < 0.0
            || p.window_sec < 0.0
            || (p.window == 0.0 && p.window_sec == 0.0)
            || p.ema <= 0.0
            || p.ema > 1.0
            || p.prior_executions < 0.0
            || p.min_factor <= 0.0
            || p.max_factor < p.min_factor
            || p.target_reward < 0.0
        {
            error.assign_str_2(c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".p());
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn name(&self) -> string_view
    where
        Self: Name,
    {
        *<Self as Name>::value().p()
    }

    #[inline]
    pub unsafe fn pick(
        &self,
        candidates: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
        rng: Ptr<Random>,
        eligible: Ptr<function_2<*const T>>,
    ) -> usize
    where
        Self: UpdateLocked,
    {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.m().picks_since_update = self.picks_since_update.wrapping_add(1);
        let picks_due = self.params.window > 0.0 && self.picks_since_update >= rt::f64_to_usize(self.params.window);
        let time_due = self.params.window_sec > 0.0
            && self.now_us().wrapping_sub(self.last_update_us) >= rt::f64_to_usize(self.params.window_sec * 1e6);
        if picks_due || time_due {
            <Self as UpdateLocked>::update_locked(self);
        }
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_n_and_value_2(candidates.size(), Ptr::to(&mut 0.0)));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < candidates.size() && i < self.base.size() {
            'next: {
                if *self.base.index_mut(i) <= 0.0 || !eligible.call_2::<_, bool>(*candidates.index(i)) {
                    break 'next;
                }
                *weights.index_mut(i).m() = *self.base.index_mut(i) * *self.factor.index_mut(i);
                total += *weights.index_mut(i);
            }
            i += 1;
        }
        if total <= 0.0 {
            return NO_CHOICE;
        }
        rng.weighted(weights.p())
    }

    #[inline]
    pub unsafe fn weight_of(&self, candidate: Ptr<T>) -> f64 {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        for i in 0..self.candidates.size() {
            if *self.candidates.index(i) == candidate {
                return *self.base.index(i) * *self.factor.index(i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(&self, candidate_name: string_view, weight: f64) -> bool
    where
        Self: SetBaseLocked,
    {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        <Self as SetBaseLocked>::set_base_locked(self, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < self.candidates.size() {
            weights.add_f64(
                (*self.candidates.index(i)).cast::<Component>().name().to_basic_string_view(),
                *self.base.index(i),
            );
            i += 1;
        }
        *ret.m() = JsonObject::new();
        let _params = rt::guard(ret);
        {
            let a = string_view::of(c"weights");
            rt::object!(string, t = weights.to_string());
            ret.add_raw(a, t.to_basic_string_view());
        }
        (*(*ret).add_f64(string_view::of(c"window"), self.params.window))
            .add_f64(string_view::of(c"window_sec"), self.params.window_sec);
        (*(*ret)
            .add_str(string_view::of(c"reward"), if self.params.reward_edges { c"edges".p() } else { c"adds".p() }))
        .add_f64(string_view::of(c"ema"), self.params.ema);
        (*ret).add_f64(string_view::of(c"prior_executions"), self.params.prior_executions);
        (*(*ret).add_f64(string_view::of(c"min_factor"), self.params.min_factor))
            .add_f64(string_view::of(c"max_factor"), self.params.max_factor);
        (*ret).add_f64(string_view::of(c"target_reward"), self.params.target_reward);
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn now_us(&self) -> usize { if self.clock.to_bool() { self.clock.call() } else { monotonic_now_us() } }

    #[inline]
    pub unsafe fn set_base_locked(&self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < self.candidates.size() {
            if eq(candidate_name, (*self.candidates.index_mut(i)).cast::<Component>().name().to_basic_string_view()) {
                *self.base.index_mut(i).m() = weight;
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
    pub unsafe fn update_locked(&self) {
        self.m().picks_since_update = 0;
        self.m().last_update_us = self.now_us();
        let n = self.candidates.size();
        rt::scoped!(vector<usize, allocator<usize>>, cost = vector::<usize, allocator<usize>>::with_n(n));
        rt::scoped!(vector<usize, allocator<usize>>, gain = vector::<usize, allocator<usize>>::with_n(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = (*self.candidates.index_mut(i)).cast::<Component>().stats_mut();
            let executed = stats.executed.load(MEMORY_ORDER_RELAXED);
            let spent = stats.spent.load(MEMORY_ORDER_RELAXED);
            let mut c = executed;
            let mut g = stats.interesting.load(MEMORY_ORDER_RELAXED);
            if self.params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = stats.new_edges.load(MEMORY_ORDER_RELAXED).wrapping_add(rt::math::llround(
                    self.params.target_reward * stats.new_targets.load(MEMORY_ORDER_RELAXED) as f64,
                ) as usize);
            }
            *cost.index_mut(i).m() = c.wrapping_sub(c.min(*self.last_cost.index_mut(i)));
            *gain.index_mut(i).m() = g.wrapping_sub(g.min(*self.last_gain.index_mut(i)));
            *self.last_cost.index_mut(i).m() = c;
            *self.last_gain.index_mut(i).m() = g;
            if *self.base.index_mut(i) > 0.0 {
                total_cost = total_cost.wrapping_add(*cost.index_mut(i));
                total_gain = total_gain.wrapping_add(*gain.index_mut(i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *self.base.index_mut(i) <= 0.0 {
                continue;
            }
            let window_rate = (*gain.index_mut(i) as f64 + self.params.prior_executions * overall)
                / (*cost.index_mut(i) as f64 + self.params.prior_executions);
            *self.rate.index_mut(i).m() = if *self.rate.index_mut(i) < 0.0 {
                window_rate
            } else {
                (1.0 - self.params.ema) * *self.rate.index_mut(i) + self.params.ema * window_rate
            };
            sum += *self.rate.index_mut(i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *self.factor.index_mut(i).m() = if *self.base.index_mut(i) <= 0.0 || mean <= 0.0 {
                1.0
            } else {
                *clamp(
                    Ptr::to(&mut (*self.rate.index_mut(i) / mean)),
                    self.params.min_factor.p(),
                    self.params.max_factor.p(),
                )
            };
        }
    }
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
    pub _of: PhantomData<T>,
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
            _of: PhantomData,
        }
    }
}

impl AdaptiveSelector<FakeComponent> {
    #[inline]
    pub unsafe fn construct(
        &self,
        kind: Ptr<string>,
        overrides: Ptr<VectorStringPairF64>,
        params: Ptr<AdaptiveSelectorSettings<FakeComponent>>,
    ) {
        *self.p().cast::<Selector<FakeComponent>>().m() = Selector::<FakeComponent>::new();
        self.m().vptr = Ptr::new(rt::table!(ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE));
        self.m().kind = string::new_move(kind);
        self.m().overrides = VectorStringPairF64::new_move(overrides);
        self.m().params = *params;
        self.m().mutex = mutex::new();
        self.m().candidates = vector::<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>>::new();
        self.m().base = vector::<f64, allocator<f64>>::new();
        self.m().factor = vector::<f64, allocator<f64>>::new();
        self.m().rate = vector::<f64, allocator<f64>>::new();
        self.m().last_cost = vector::<usize, allocator<usize>>::new();
        self.m().last_gain = vector::<usize, allocator<usize>>::new();
        self.m().picks_since_update = 0;
        self.m().clock = function_3::<usize>::new();
        self.m().last_update_us = self.now_us();
    }

    /// Test hook: replaces the monotonic clock (microseconds).
    #[inline]
    pub unsafe fn set_clock_for_testing(&self, clock: Ptr<function_3<usize>>) {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.clock.assign_move(clock);
        self.m().last_update_us = self.now_us();
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        candidates: Ptr<vector<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>>>,
        error: Ptr<string>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.candidates.assign_value(candidates);
        self.base.clear();
        let begin = candidates.begin();
        let end = candidates.end();
        while !eq_wrap_iter(begin, end) {
            let c = *begin.deref();
            self.base.push_back_move(c.weight());
            begin.inc();
        }
        let begin_2 = self.overrides.begin_mut();
        let end_2 = self.overrides.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let name = parts.first.p();
            let weight = parts.second.p();
            if !self.set_base_locked_fake_component(name.to_basic_string_view(), *weight) {
                {
                    rt::object!(string, t = add_str_copy(c"unknown ".p(), self.kind.p()));
                    rt::object!(string, t_2 = add_string(t, c" in weights: ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, name));
                    error.assign_move(t_3);
                }
                return false;
            }
            begin_2.inc();
        }
        self.factor.assign_usize(candidates.size(), Ptr::to(&mut 1.0));
        self.rate.assign_usize(candidates.size(), Ptr::to(&mut -1.0)); // no estimate yet
        self.last_cost.assign_usize(candidates.size(), Ptr::to(&mut 0));
        self.last_gain.assign_usize(candidates.size(), Ptr::to(&mut 0));
        true
    }

    #[inline]
    pub unsafe fn params_fake_component(&self, ret: Ptr<JsonObject>) {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < self.candidates.size() {
            weights.add_f64((*self.candidates.index(i)).name().to_basic_string_view(), *self.base.index(i));
            i += 1;
        }
        *ret.m() = JsonObject::new();
        let _params = rt::guard(ret);
        {
            let a = string_view::of(c"weights");
            rt::object!(string, t = weights.to_string());
            ret.add_raw(a, t.to_basic_string_view());
        }
        (*(*ret).add_f64(string_view::of(c"window"), self.params.window))
            .add_f64(string_view::of(c"window_sec"), self.params.window_sec);
        (*(*ret)
            .add_str(string_view::of(c"reward"), if self.params.reward_edges { c"edges".p() } else { c"adds".p() }))
        .add_f64(string_view::of(c"ema"), self.params.ema);
        (*ret).add_f64(string_view::of(c"prior_executions"), self.params.prior_executions);
        (*(*ret).add_f64(string_view::of(c"min_factor"), self.params.min_factor))
            .add_f64(string_view::of(c"max_factor"), self.params.max_factor);
        (*ret).add_f64(string_view::of(c"target_reward"), self.params.target_reward);
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn set_base_locked_fake_component(&self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < self.candidates.size() {
            if eq(candidate_name, (*self.candidates.index_mut(i)).name().to_basic_string_view()) {
                *self.base.index_mut(i).m() = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn update_locked_fake_component(&self) {
        self.m().picks_since_update = 0;
        self.m().last_update_us = self.now_us();
        let n = self.candidates.size();
        rt::scoped!(vector<usize, allocator<usize>>, cost = vector::<usize, allocator<usize>>::with_n(n));
        rt::scoped!(vector<usize, allocator<usize>>, gain = vector::<usize, allocator<usize>>::with_n(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = (*self.candidates.index_mut(i)).stats();
            let executed = stats.executed.load(MEMORY_ORDER_RELAXED);
            let spent = stats.spent.load(MEMORY_ORDER_RELAXED);
            let mut c = executed;
            let mut g = stats.interesting.load(MEMORY_ORDER_RELAXED);
            if self.params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = stats.new_edges.load(MEMORY_ORDER_RELAXED).wrapping_add(rt::math::llround(
                    self.params.target_reward * stats.new_targets.load(MEMORY_ORDER_RELAXED) as f64,
                ) as usize);
            }
            *cost.index_mut(i).m() = c.wrapping_sub(c.min(*self.last_cost.index_mut(i)));
            *gain.index_mut(i).m() = g.wrapping_sub(g.min(*self.last_gain.index_mut(i)));
            *self.last_cost.index_mut(i).m() = c;
            *self.last_gain.index_mut(i).m() = g;
            if *self.base.index_mut(i) > 0.0 {
                total_cost = total_cost.wrapping_add(*cost.index_mut(i));
                total_gain = total_gain.wrapping_add(*gain.index_mut(i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *self.base.index_mut(i) <= 0.0 {
                continue;
            }
            let window_rate = (*gain.index_mut(i) as f64 + self.params.prior_executions * overall)
                / (*cost.index_mut(i) as f64 + self.params.prior_executions);
            *self.rate.index_mut(i).m() = if *self.rate.index_mut(i) < 0.0 {
                window_rate
            } else {
                (1.0 - self.params.ema) * *self.rate.index_mut(i) + self.params.ema * window_rate
            };
            sum += *self.rate.index_mut(i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *self.factor.index_mut(i).m() = if *self.base.index_mut(i) <= 0.0 || mean <= 0.0 {
                1.0
            } else {
                *clamp(
                    Ptr::to(&mut (*self.rate.index_mut(i) / mean)),
                    self.params.min_factor.p(),
                    self.params.max_factor.p(),
                )
            };
        }
    }
}

impl AdaptiveSelector<Generator> {
    #[inline]
    pub unsafe fn construct(
        &self,
        kind: Ptr<string>,
        overrides: Ptr<VectorStringPairF64>,
        params: Ptr<AdaptiveSelectorSettings<Generator>>,
    ) {
        *self.p().cast::<Selector<Generator>>().m() = Selector::<Generator>::new();
        self.m().vptr = Ptr::new(rt::table!(ADAPTIVE_SELECTOR_GENERATOR_VTABLE));
        self.m().kind = string::new_move(kind);
        self.m().overrides = VectorStringPairF64::new_move(overrides);
        self.m().params = *params;
        self.m().mutex = mutex::new();
        self.m().candidates = vector::<Ptr<Generator>, allocator<Ptr<Generator>>>::new();
        self.m().base = vector::<f64, allocator<f64>>::new();
        self.m().factor = vector::<f64, allocator<f64>>::new();
        self.m().rate = vector::<f64, allocator<f64>>::new();
        self.m().last_cost = vector::<usize, allocator<usize>>::new();
        self.m().last_gain = vector::<usize, allocator<usize>>::new();
        self.m().picks_since_update = 0;
        self.m().clock = function_3::<usize>::new();
        self.m().last_update_us = self.now_us();
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        candidates: Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>,
        error: Ptr<string>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.candidates.assign_value(candidates);
        self.base.clear();
        let begin = candidates.begin();
        let end = candidates.end();
        while !eq_wrap_iter(begin, end) {
            let c = *begin.deref();
            self.base.push_back_move(c.weight());
            begin.inc();
        }
        let begin_2 = self.overrides.begin_mut();
        let end_2 = self.overrides.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let name = parts.first.p();
            let weight = parts.second.p();
            if !self.set_base_locked(name.to_basic_string_view(), *weight) {
                {
                    rt::object!(string, t = add_str_copy(c"unknown ".p(), self.kind.p()));
                    rt::object!(string, t_2 = add_string(t, c" in weights: ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, name));
                    error.assign_move(t_3);
                }
                return false;
            }
            begin_2.inc();
        }
        self.factor.assign_usize(candidates.size(), Ptr::to(&mut 1.0));
        self.rate.assign_usize(candidates.size(), Ptr::to(&mut -1.0)); // no estimate yet
        self.last_cost.assign_usize(candidates.size(), Ptr::to(&mut 0));
        self.last_gain.assign_usize(candidates.size(), Ptr::to(&mut 0));
        true
    }
}

impl AdaptiveSelector<Mutator> {
    #[inline]
    pub unsafe fn construct(
        &self,
        kind: Ptr<string>,
        overrides: Ptr<VectorStringPairF64>,
        params: Ptr<AdaptiveSelectorSettings<Mutator>>,
    ) {
        *self.p().cast::<Selector<Mutator>>().m() = Selector::<Mutator>::new();
        self.m().vptr = Ptr::new(rt::table!(ADAPTIVE_SELECTOR_MUTATOR_VTABLE));
        self.m().kind = string::new_move(kind);
        self.m().overrides = VectorStringPairF64::new_move(overrides);
        self.m().params = *params;
        self.m().mutex = mutex::new();
        self.m().candidates = vector::<Ptr<Mutator>, allocator<Ptr<Mutator>>>::new();
        self.m().base = vector::<f64, allocator<f64>>::new();
        self.m().factor = vector::<f64, allocator<f64>>::new();
        self.m().rate = vector::<f64, allocator<f64>>::new();
        self.m().last_cost = vector::<usize, allocator<usize>>::new();
        self.m().last_gain = vector::<usize, allocator<usize>>::new();
        self.m().picks_since_update = 0;
        self.m().clock = function_3::<usize>::new();
        self.m().last_update_us = self.now_us();
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        candidates: Ptr<vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>>,
        error: Ptr<string>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(self.mutex.p()));
        self.candidates.assign_value(candidates);
        self.base.clear();
        let begin = candidates.begin();
        let end = candidates.end();
        while !eq_wrap_iter(begin, end) {
            let c = *begin.deref();
            self.base.push_back_move(c.weight());
            begin.inc();
        }
        let begin_2 = self.overrides.begin_mut();
        let end_2 = self.overrides.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let name = parts.first.p();
            let weight = parts.second.p();
            if !self.set_base_locked(name.to_basic_string_view(), *weight) {
                {
                    rt::object!(string, t = add_str_copy(c"unknown ".p(), self.kind.p()));
                    rt::object!(string, t_2 = add_string(t, c" in weights: ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, name));
                    error.assign_move(t_3);
                }
                return false;
            }
            begin_2.inc();
        }
        self.factor.assign_usize(candidates.size(), Ptr::to(&mut 1.0));
        self.rate.assign_usize(candidates.size(), Ptr::to(&mut -1.0)); // no estimate yet
        self.last_cost.assign_usize(candidates.size(), Ptr::to(&mut 0));
        self.last_gain.assign_usize(candidates.size(), Ptr::to(&mut 0));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelectorVtable<T> {
    pub destroy: unsafe fn(*mut AdaptiveSelector<T>),
    pub delete: unsafe fn(*mut AdaptiveSelector<T>),
    pub name: unsafe fn(*const AdaptiveSelector<T>) -> string_view,
    pub initialize: unsafe fn(*mut AdaptiveSelector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut AdaptiveSelector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, usize),
    pub pick: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        *mut Random,
        *const function_2<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut AdaptiveSelector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        usize,
        *mut Random,
        *const function_2<*const T>,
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
    unsafe fn destroy(this: *mut AdaptiveSelector<FakeComponent>) { AdaptiveSelector::<FakeComponent>::destroy(&*this) }
}

pub static ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdaptiveSelectorVtable::<FakeComponent> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { (*p0).name() },
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<FakeComponent>).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Selector<FakeComponent>).pick_related_fake_component(
                    Ptr::new(p1),
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
            },
            on_outcome: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Selector<FakeComponent>).on_outcome(Ptr::new(p1), Ptr::new(p2))
            },
            wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<FakeComponent>).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Selector<FakeComponent>).attach_seed_strategy(Ptr::new(p1))
            },
            on_crash_edges: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Selector<FakeComponent>).on_crash_edges(Ptr::new(p1))
            },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| unsafe { (*p1).params_fake_component(Ptr::new(p0)) },
        },
    },));

pub static ADAPTIVE_SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdaptiveSelectorVtable::<Generator> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { (*p0).name() },
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Generator>).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Selector<Generator>).pick_related::<*mut Generator>(
                    Ptr::new(p1),
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
            },
            on_outcome: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Selector<Generator>).on_outcome(Ptr::new(p1), Ptr::new(p2))
            },
            wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Generator>).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Selector<Generator>).attach_seed_strategy(Ptr::new(p1))
            },
            on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Generator>).on_crash_edges(Ptr::new(p1)) },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
        },
    },));

pub static ADAPTIVE_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdaptiveSelectorVtable::<Mutator> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { (*p0).name() },
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            on_added: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Selector<Mutator>).on_added(Ptr::new(p1), p2) },
            pick: |p0, p1, p2, p3| unsafe { (*p0).pick(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Selector<Mutator>).pick_related::<*mut Mutator>(
                    Ptr::new(p1),
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
            },
            on_outcome: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Selector<Mutator>).on_outcome(Ptr::new(p1), Ptr::new(p2))
            },
            wants_hit_edges: |p0| unsafe { Ptr::new(p0 as *mut Selector<Mutator>).wants_hit_edges() },
            attach_seed_strategy: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Selector<Mutator>).attach_seed_strategy(Ptr::new(p1))
            },
            on_crash_edges: |p0, p1| unsafe { Ptr::new(p0 as *mut Selector<Mutator>).on_crash_edges(Ptr::new(p1)) },
            weight_of: |p0, p1| unsafe { (*p0).weight_of(Ptr::new(p1)) },
            set_weight: |p0, p1, p2| unsafe { (*p0).set_weight(p1, p2) },
            params: |p0, p1| unsafe { (*p1).params(Ptr::new(p0)) },
        },
    },));

rt::forward!(AdaptiveSelector<FakeComponent> as Name: value() -> &'static rt::Const<string_view> = &ADAPTIVE_SELECTOR_NAME);
rt::forward!(AdaptiveSelector<Generator> as Name: value() -> &'static rt::Const<string_view> = &ADAPTIVE_SELECTOR_NAME);
rt::forward!(AdaptiveSelector<Mutator> as Name: value() -> &'static rt::Const<string_view> = &ADAPTIVE_SELECTOR_NAME);
rt::forward!(AdaptiveSelector<Generator> as ConstructWithKind<Generator>: construct(&self, kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>, params: Ptr<AdaptiveSelectorSettings<Generator>>) = Self::construct);
rt::forward!(AdaptiveSelector<Mutator> as ConstructWithKind<Mutator>: construct(&self, kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>, params: Ptr<AdaptiveSelectorSettings<Mutator>>) = Self::construct);

pub trait Name: Sized {
    unsafe fn value() -> &'static rt::Const<string_view>;
}

pub trait UpdateLocked: Sized {
    unsafe fn update_locked(&self);
}

pub trait SetBaseLocked: Sized {
    unsafe fn set_base_locked(&self, candidate_name: string_view, weight: f64) -> bool;
}

rt::forward!(AdaptiveSelector<FakeComponent> as SetBaseLocked: set_base_locked(&self, candidate_name: string_view, weight: f64) -> bool = Self::set_base_locked_fake_component);
rt::forward!(AdaptiveSelector<Generator> as SetBaseLocked: set_base_locked(&self, candidate_name: string_view, weight: f64) -> bool = Self::set_base_locked);
rt::forward!(AdaptiveSelector<Mutator> as SetBaseLocked: set_base_locked(&self, candidate_name: string_view, weight: f64) -> bool = Self::set_base_locked);
rt::forward!(AdaptiveSelector<FakeComponent> as UpdateLocked: update_locked(&self) = Self::update_locked_fake_component);
rt::forward!(AdaptiveSelector<Generator> as UpdateLocked: update_locked(&self) = Self::update_locked);
rt::forward!(AdaptiveSelector<Mutator> as UpdateLocked: update_locked(&self) = Self::update_locked);
