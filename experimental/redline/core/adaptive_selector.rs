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
use crate::lib::atomic::{AtomicBaseUsize, MEMORY_ORDER_RELAXED};
use crate::lib::functional::{function_2, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::mutex::mutex;
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringConstF64;
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorF64Allocator, VectorFakeComponent, VectorGeneratorPtrAllocator,
    VectorMutatorPtrAllocator, VectorParamSpec, VectorStringPairAllocatorF64, VectorU32Allocator, vector,
};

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
pub struct AdaptiveSelectorVtable<T> {
    pub base_: Selector<T>,
    pub kind: basic_string<i8>,
    pub overrides: VectorStringPairAllocatorF64,
    pub params: AdaptiveSelectorSettings<T>,
    pub mutex: mutex,
    pub candidates: vector<*mut T, allocator<*mut T>>,
    pub base: VectorF64Allocator,
    pub factor: VectorF64Allocator,
    pub rate: VectorF64Allocator,
    pub last_cost: VectorElementOfImplCorpusTypeAllocator,
    pub last_gain: VectorElementOfImplCorpusTypeAllocator,
    pub picks_since_update: usize,
    /// empty: monotonic_now_us
    pub clock: function_2<usize>,
    pub last_update_us: usize,
}

impl AdaptiveSelectorVtable<FakeComponent> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<usize>::destroy(&raw mut (*this).clock);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_gain);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_cost);
        VectorF64Allocator::destroy(&raw mut (*this).rate);
        VectorF64Allocator::destroy(&raw mut (*this).factor);
        VectorF64Allocator::destroy(&raw mut (*this).base);
        VectorFakeComponent::destroy(&raw mut (*this).candidates);
        VectorStringPairAllocatorF64::destroy_6(&raw mut (*this).overrides);
        <basic_string<i8>>::destroy(&raw mut (*this).kind);
        Selector::<FakeComponent>::destroy(this as *mut Selector<FakeComponent>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<FakeComponent>,
    ) {
        *(this as *mut Selector<FakeComponent>) = Selector::<FakeComponent>::new();
        (*this).base_.vptr = &raw const ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, kind);
        (*this).overrides = VectorStringPairAllocatorF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = VectorFakeComponent::new();
        (*this).base = VectorF64Allocator::new();
        (*this).factor = VectorF64Allocator::new();
        (*this).rate = VectorF64Allocator::new();
        (*this).last_cost = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).last_gain = VectorElementOfImplCorpusTypeAllocator::new();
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
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { *ADAPTIVE_SELECTOR_NAME.p() }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorFakeComponent,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        VectorFakeComponent::assign_x(&raw mut (*this).candidates, candidates);
        VectorF64Allocator::clear(&raw mut (*this).base);
        let mut begin = VectorFakeComponent::begin_const(candidates);
        let end = VectorFakeComponent::end_const(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut FakeComponent>(begin, end) {
            let c = *begin.deref() as *const FakeComponent;
            VectorF64Allocator::push_back_move_move(&raw mut (*this).base, FakeComponent::weight(c));
            __wrap_iter::<*const *mut FakeComponent>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut (*this).overrides);
        let end_2 = VectorStringPairAllocatorF64::end(&raw mut (*this).overrides);
        while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
            let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_base_locked_fake_component(this, <basic_string<i8>>::to_string_view(name), *weight) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"unknown ".as_ptr(), &raw const (*this).kind);
                                    t.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            __wrap_iter::<*mut PairStringBasicStringConstF64>::inc_2(&raw mut begin_2);
        }
        VectorF64Allocator::assign_usize(&raw mut (*this).factor, VectorFakeComponent::size(candidates), &1.0);
        VectorF64Allocator::assign_usize(&raw mut (*this).rate, VectorFakeComponent::size(candidates), &-1.0); // no estimate yet
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_cost,
            VectorFakeComponent::size(candidates),
            &0,
        );
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_gain,
            VectorFakeComponent::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorFakeComponent,
        rng: *mut Random,
        eligible: *const function_3<*const FakeComponent>,
    ) -> usize {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        (*this).picks_since_update = (*this).picks_since_update.wrapping_add(1);
        let picks_due =
            (*this).params.window > 0.0 && (*this).picks_since_update >= rt::f64_to_usize((*this).params.window);
        let time_due = (*this).params.window_sec > 0.0
            && Self::now_us(this).wrapping_sub((*this).last_update_us)
                >= rt::f64_to_usize((*this).params.window_sec * 1e6);
        if picks_due || time_due {
            Self::update_locked_fake_component(this);
        }
        rt::object!(weights = VectorF64Allocator::construct_with_x(VectorFakeComponent::size(candidates), &0.0));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < VectorFakeComponent::size(candidates) && i < VectorF64Allocator::size(&raw const (*this).base) {
            'next: {
                if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0
                    || !<function_3<*const FakeComponent>>::call(
                        eligible,
                        *VectorFakeComponent::index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *VectorF64Allocator::index(weights, i) = *VectorF64Allocator::index(&raw mut (*this).base, i)
                    * *VectorF64Allocator::index(&raw mut (*this).factor, i);
                total += *VectorF64Allocator::index(weights, i);
            }
            i += 1;
        }
        if total <= 0.0 {
            return NO_CHOICE;
        }
        Random::weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const FakeComponent) -> f64 {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        for i in 0..VectorFakeComponent::size(&raw const (*this).candidates) {
            if *VectorFakeComponent::index_const(&raw const (*this).candidates, i) as *const FakeComponent == candidate
            {
                return *VectorF64Allocator::index_const(&raw const (*this).base, i)
                    * *VectorF64Allocator::index_const(&raw const (*this).factor, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked_fake_component(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        rt::object!(weights = JsonObject::construct());
        let mut i: usize = 0;
        while i < VectorFakeComponent::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                weights,
                <basic_string<i8>>::to_string_view(FakeComponent::name(*VectorFakeComponent::index_const(
                    &raw const (*this).candidates,
                    i,
                ))),
                *VectorF64Allocator::index_const(&raw const (*this).base, i),
            );
            i += 1;
        }
        JsonObject::construct(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"weights".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), weights);
                    t.live()
                }),
            );
        }
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"window".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params.window,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window_sec".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.window_sec,
        );
        JsonObject::add_f64(
            JsonObject::add_str(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reward".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, CharTraitsI8> { __data: c"ema".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            (*this).params.ema,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prior_executions".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params.prior_executions,
        );
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_factor".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params.min_factor,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_factor".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.max_factor,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_reward".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params.target_reward,
        );
        core::mem::forget(_params);
    }

    #[inline]
    pub unsafe fn set_base_locked_fake_component(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < VectorFakeComponent::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                <basic_string<i8>>::to_string_view(FakeComponent::name(*VectorFakeComponent::index(
                    &raw mut (*this).candidates,
                    i,
                ))),
            ) {
                *VectorF64Allocator::index(&raw mut (*this).base, i) = weight;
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
    pub unsafe fn update_locked_fake_component(this: *mut Self) {
        (*this).picks_since_update = 0;
        (*this).last_update_us = Self::now_us(this);
        let n = VectorFakeComponent::size(&raw const (*this).candidates);
        rt::object!(cost = VectorElementOfImplCorpusTypeAllocator::construct(n));
        rt::object!(gain = VectorElementOfImplCorpusTypeAllocator::construct(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = FakeComponent::stats(*VectorFakeComponent::index(&raw mut (*this).candidates, i))
                as *const ComponentStats;
            let executed = AtomicBaseUsize::load(&raw const (*stats).executed.base.base, MEMORY_ORDER_RELAXED);
            let spent = AtomicBaseUsize::load(&raw const (*stats).spent.base.base, MEMORY_ORDER_RELAXED);
            let mut c = executed;
            let mut g = AtomicBaseUsize::load(&raw const (*stats).interesting.base.base, MEMORY_ORDER_RELAXED);
            if (*this).params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = AtomicBaseUsize::load(&raw const (*stats).new_edges.base.base, MEMORY_ORDER_RELAXED).wrapping_add(
                    rt::math::llround(
                        (*this).params.target_reward
                            * AtomicBaseUsize::load(&raw const (*stats).new_targets.base.base, MEMORY_ORDER_RELAXED)
                                as f64,
                    ) as usize,
                );
            }
            *VectorElementOfImplCorpusTypeAllocator::index(cost, i) =
                c.wrapping_sub(c.min(*VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_cost, i)));
            *VectorElementOfImplCorpusTypeAllocator::index(gain, i) =
                g.wrapping_sub(g.min(*VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_gain, i)));
            *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_cost, i) = c;
            *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_gain, i) = g;
            if *VectorF64Allocator::index(&raw mut (*this).base, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*VectorElementOfImplCorpusTypeAllocator::index(cost, i));
                total_gain = total_gain.wrapping_add(*VectorElementOfImplCorpusTypeAllocator::index(gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0 {
                continue;
            }
            let window_rate = (*VectorElementOfImplCorpusTypeAllocator::index(gain, i) as f64
                + (*this).params.prior_executions * overall)
                / (*VectorElementOfImplCorpusTypeAllocator::index(cost, i) as f64 + (*this).params.prior_executions);
            *VectorF64Allocator::index(&raw mut (*this).rate, i) =
                if *VectorF64Allocator::index(&raw mut (*this).rate, i) < 0.0 {
                    window_rate
                } else {
                    (1.0 - (*this).params.ema) * *VectorF64Allocator::index(&raw mut (*this).rate, i)
                        + (*this).params.ema * window_rate
                };
            sum += *VectorF64Allocator::index(&raw mut (*this).rate, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *VectorF64Allocator::index(&raw mut (*this).factor, i) =
                if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    *clamp::<f64>(
                        &(*VectorF64Allocator::index(&raw mut (*this).rate, i) / mean),
                        &raw const (*this).params.min_factor,
                        &raw const (*this).params.max_factor,
                    )
                };
        }
    }
}

impl AdaptiveSelectorVtable<Generator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<usize>::destroy(&raw mut (*this).clock);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_gain);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_cost);
        VectorF64Allocator::destroy(&raw mut (*this).rate);
        VectorF64Allocator::destroy(&raw mut (*this).factor);
        VectorF64Allocator::destroy(&raw mut (*this).base);
        VectorGeneratorPtrAllocator::destroy(&raw mut (*this).candidates);
        VectorStringPairAllocatorF64::destroy_6(&raw mut (*this).overrides);
        <basic_string<i8>>::destroy(&raw mut (*this).kind);
        Selector::<Generator>::destroy(this as *mut Selector<Generator>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<Generator>,
    ) {
        *(this as *mut Selector<Generator>) = Selector::<Generator>::new();
        (*this).base_.vptr = &raw const ADAPTIVE_SELECTOR_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, kind);
        (*this).overrides = VectorStringPairAllocatorF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = VectorGeneratorPtrAllocator::new();
        (*this).base = VectorF64Allocator::new();
        (*this).factor = VectorF64Allocator::new();
        (*this).rate = VectorF64Allocator::new();
        (*this).last_cost = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).last_gain = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).picks_since_update = 0;
        (*this).clock = function_2::<usize>::new();
        (*this).last_update_us = Self::now_us(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { *ADAPTIVE_SELECTOR_NAME.p() }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        VectorGeneratorPtrAllocator::assign_x(&raw mut (*this).candidates, candidates);
        VectorF64Allocator::clear(&raw mut (*this).base);
        let mut begin = VectorGeneratorPtrAllocator::begin_const(candidates);
        let end = VectorGeneratorPtrAllocator::end_const(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut Generator>(begin, end) {
            let c = *begin.deref() as *const Generator;
            VectorF64Allocator::push_back_move_move(&raw mut (*this).base, Generator::weight(c));
            __wrap_iter::<*const *mut Generator>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut (*this).overrides);
        let end_2 = VectorStringPairAllocatorF64::end(&raw mut (*this).overrides);
        while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
            let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_base_locked(this, <basic_string<i8>>::to_string_view(name), *weight) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"unknown ".as_ptr(), &raw const (*this).kind);
                                    t.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            __wrap_iter::<*mut PairStringBasicStringConstF64>::inc_2(&raw mut begin_2);
        }
        VectorF64Allocator::assign_usize(&raw mut (*this).factor, VectorGeneratorPtrAllocator::size(candidates), &1.0);
        VectorF64Allocator::assign_usize(&raw mut (*this).rate, VectorGeneratorPtrAllocator::size(candidates), &-1.0); // no estimate yet
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_cost,
            VectorGeneratorPtrAllocator::size(candidates),
            &0,
        );
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_gain,
            VectorGeneratorPtrAllocator::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        (*this).picks_since_update = (*this).picks_since_update.wrapping_add(1);
        let picks_due =
            (*this).params.window > 0.0 && (*this).picks_since_update >= rt::f64_to_usize((*this).params.window);
        let time_due = (*this).params.window_sec > 0.0
            && Self::now_us(this).wrapping_sub((*this).last_update_us)
                >= rt::f64_to_usize((*this).params.window_sec * 1e6);
        if picks_due || time_due {
            Self::update_locked(this);
        }
        rt::object!(
            weights = VectorF64Allocator::construct_with_x(VectorGeneratorPtrAllocator::size(candidates), &0.0)
        );
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < VectorGeneratorPtrAllocator::size(candidates) && i < VectorF64Allocator::size(&raw const (*this).base)
        {
            'next: {
                if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0
                    || !<function_3<*const Generator>>::call(
                        eligible,
                        *VectorGeneratorPtrAllocator::index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *VectorF64Allocator::index(weights, i) = *VectorF64Allocator::index(&raw mut (*this).base, i)
                    * *VectorF64Allocator::index(&raw mut (*this).factor, i);
                total += *VectorF64Allocator::index(weights, i);
            }
            i += 1;
        }
        if total <= 0.0 {
            return NO_CHOICE;
        }
        Random::weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Generator) -> f64 {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        for i in 0..VectorGeneratorPtrAllocator::size(&raw const (*this).candidates) {
            if *VectorGeneratorPtrAllocator::index_const(&raw const (*this).candidates, i) as *const Generator
                == candidate
            {
                return *VectorF64Allocator::index_const(&raw const (*this).base, i)
                    * *VectorF64Allocator::index_const(&raw const (*this).factor, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        rt::object!(weights = JsonObject::construct());
        let mut i: usize = 0;
        while i < VectorGeneratorPtrAllocator::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*VectorGeneratorPtrAllocator::index_const(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *VectorF64Allocator::index_const(&raw const (*this).base, i),
            );
            i += 1;
        }
        JsonObject::construct(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"weights".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), weights);
                    t.live()
                }),
            );
        }
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"window".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params.window,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window_sec".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.window_sec,
        );
        JsonObject::add_f64(
            JsonObject::add_str(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reward".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, CharTraitsI8> { __data: c"ema".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            (*this).params.ema,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prior_executions".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params.prior_executions,
        );
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_factor".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params.min_factor,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_factor".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.max_factor,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_reward".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params.target_reward,
        );
        core::mem::forget(_params);
    }
}

impl AdaptiveSelectorVtable<Mutator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<usize>::destroy(&raw mut (*this).clock);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_gain);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).last_cost);
        VectorF64Allocator::destroy(&raw mut (*this).rate);
        VectorF64Allocator::destroy(&raw mut (*this).factor);
        VectorF64Allocator::destroy(&raw mut (*this).base);
        VectorMutatorPtrAllocator::destroy(&raw mut (*this).candidates);
        VectorStringPairAllocatorF64::destroy_6(&raw mut (*this).overrides);
        <basic_string<i8>>::destroy(&raw mut (*this).kind);
        Selector::<Mutator>::destroy(this as *mut Selector<Mutator>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<Mutator>,
    ) {
        *(this as *mut Selector<Mutator>) = Selector::<Mutator>::new();
        (*this).base_.vptr = &raw const ADAPTIVE_SELECTOR_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, kind);
        (*this).overrides = VectorStringPairAllocatorF64::new_move(overrides);
        (*this).params = *params;
        (*this).mutex = mutex::new();
        (*this).candidates = VectorMutatorPtrAllocator::new();
        (*this).base = VectorF64Allocator::new();
        (*this).factor = VectorF64Allocator::new();
        (*this).rate = VectorF64Allocator::new();
        (*this).last_cost = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).last_gain = VectorElementOfImplCorpusTypeAllocator::new();
        (*this).picks_since_update = 0;
        (*this).clock = function_2::<usize>::new();
        (*this).last_update_us = Self::now_us(this);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { *ADAPTIVE_SELECTOR_NAME.p() }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        VectorMutatorPtrAllocator::assign_x(&raw mut (*this).candidates, candidates);
        VectorF64Allocator::clear(&raw mut (*this).base);
        let mut begin = VectorMutatorPtrAllocator::begin_const(candidates);
        let end = VectorMutatorPtrAllocator::end_const(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut Mutator>(begin, end) {
            let c = *begin.deref() as *const Mutator;
            VectorF64Allocator::push_back_move_move(&raw mut (*this).base, Mutator::weight(c));
            __wrap_iter::<*const *mut Mutator>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut (*this).overrides);
        let end_2 = VectorStringPairAllocatorF64::end(&raw mut (*this).overrides);
        while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
            let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_base_locked(this, <basic_string<i8>>::to_string_view(name), *weight) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"unknown ".as_ptr(), &raw const (*this).kind);
                                    t.live()
                                },
                                c" in weights: ".as_ptr(),
                            );
                            t_2.live()
                        },
                        name,
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            __wrap_iter::<*mut PairStringBasicStringConstF64>::inc_2(&raw mut begin_2);
        }
        VectorF64Allocator::assign_usize(&raw mut (*this).factor, VectorMutatorPtrAllocator::size(candidates), &1.0);
        VectorF64Allocator::assign_usize(&raw mut (*this).rate, VectorMutatorPtrAllocator::size(candidates), &-1.0); // no estimate yet
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_cost,
            VectorMutatorPtrAllocator::size(candidates),
            &0,
        );
        VectorElementOfImplCorpusTypeAllocator::assign_usize(
            &raw mut (*this).last_gain,
            VectorMutatorPtrAllocator::size(candidates),
            &0,
        );
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        rng: *mut Random,
        eligible: *const function_3<*const Mutator>,
    ) -> usize {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        (*this).picks_since_update = (*this).picks_since_update.wrapping_add(1);
        let picks_due =
            (*this).params.window > 0.0 && (*this).picks_since_update >= rt::f64_to_usize((*this).params.window);
        let time_due = (*this).params.window_sec > 0.0
            && Self::now_us(this).wrapping_sub((*this).last_update_us)
                >= rt::f64_to_usize((*this).params.window_sec * 1e6);
        if picks_due || time_due {
            Self::update_locked(this);
        }
        rt::object!(weights = VectorF64Allocator::construct_with_x(VectorMutatorPtrAllocator::size(candidates), &0.0));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < VectorMutatorPtrAllocator::size(candidates) && i < VectorF64Allocator::size(&raw const (*this).base) {
            'next: {
                if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0
                    || !<function_3<*const Mutator>>::call(
                        eligible,
                        *VectorMutatorPtrAllocator::index_const(candidates, i),
                    )
                {
                    break 'next;
                }
                *VectorF64Allocator::index(weights, i) = *VectorF64Allocator::index(&raw mut (*this).base, i)
                    * *VectorF64Allocator::index(&raw mut (*this).factor, i);
                total += *VectorF64Allocator::index(weights, i);
            }
            i += 1;
        }
        if total <= 0.0 {
            return NO_CHOICE;
        }
        Random::weighted(rng, weights)
    }

    #[inline]
    pub unsafe fn weight_of(this: *const Self, candidate: *const Mutator) -> f64 {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        for i in 0..VectorMutatorPtrAllocator::size(&raw const (*this).candidates) {
            if *VectorMutatorPtrAllocator::index_const(&raw const (*this).candidates, i) as *const Mutator == candidate
            {
                return *VectorF64Allocator::index_const(&raw const (*this).base, i)
                    * *VectorF64Allocator::index_const(&raw const (*this).factor, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
        Self::set_base_locked(this, candidate_name, weight)
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*(this as *mut Self)).mutex));
        rt::object!(weights = JsonObject::construct());
        let mut i: usize = 0;
        while i < VectorMutatorPtrAllocator::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*VectorMutatorPtrAllocator::index_const(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *VectorF64Allocator::index_const(&raw const (*this).base, i),
            );
            i += 1;
        }
        JsonObject::construct(ret);
        let _params = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"weights".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), weights);
                    t.live()
                }),
            );
        }
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"window".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).params.window,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window_sec".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.window_sec,
        );
        JsonObject::add_f64(
            JsonObject::add_str(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reward".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                if (*this).params.reward_edges { c"edges".as_ptr() } else { c"adds".as_ptr() },
            ),
            basic_string_view::<i8, CharTraitsI8> { __data: c"ema".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            (*this).params.ema,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prior_executions".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).params.prior_executions,
        );
        JsonObject::add_f64(
            JsonObject::add_f64(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_factor".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*this).params.min_factor,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_factor".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).params.max_factor,
        );
        JsonObject::add_f64(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_reward".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).params.target_reward,
        );
        core::mem::forget(_params);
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
    pub _of: std::marker::PhantomData<T>,
}

pub static ADAPTIVE_SELECTOR_NAME: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"adaptive".as_ptr(),
        __size: 8,
        _of: std::marker::PhantomData,
    });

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

impl<T: Copy> AdaptiveSelectorVtable<T> {
    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(ret, initializer_list::<ParamSpec> { __begin: &[ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"weights".as_ptr(), __size: 7, _of: std::marker::PhantomData }, type_: ParamSpecType::Object, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"{}".as_ptr(), __size: 2, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"{\"Name\": number, ...}: overrides the built-in base weights, 0 disables".as_ptr(), __size: 70, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"window".as_ptr(), __size: 6, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"picks between two weight updates (0: off)".as_ptr(), __size: 41, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"window_sec".as_ptr(), __size: 10, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"600".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"seconds between two weight updates (0: off)".as_ptr(), __size: 43, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"reward".as_ptr(), __size: 6, _of: std::marker::PhantomData }, type_: ParamSpecType::String, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"\"edges\"".as_ptr(), __size: 7, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"\"edges\": new edges per execution spent; \"adds\": corpus adds per execution".as_ptr(), __size: 73, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"ema".as_ptr(), __size: 3, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.3".as_ptr(), __size: 3, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"weight of the newest window in the moving average".as_ptr(), __size: 49, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"prior_executions".as_ptr(), __size: 16, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"30000".as_ptr(), __size: 5, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"pseudo-executions at the overall rate added to every candidate's window".as_ptr(), __size: 71, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"min_factor".as_ptr(), __size: 10, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0.25".as_ptr(), __size: 4, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"lowest multiple of the base weight".as_ptr(), __size: 34, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"max_factor".as_ptr(), __size: 10, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"4".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"highest multiple of the base weight".as_ptr(), __size: 35, _of: std::marker::PhantomData } }, ParamSpec { name: basic_string_view::<i8, CharTraitsI8> { __data: c"target_reward".as_ptr(), __size: 13, _of: std::marker::PhantomData }, type_: ParamSpecType::Number, default_value: basic_string_view::<i8, CharTraitsI8> { __data: c"0".as_ptr(), __size: 1, _of: std::marker::PhantomData }, doc: basic_string_view::<i8, CharTraitsI8> { __data: c"change-based fuzzing, reward \"edges\": extra gain of one new target feature, in edges (0: target features count like other edges)".as_ptr(), __size: 128, _of: std::marker::PhantomData } }] as *const [ParamSpec; 9] as *const ParamSpec, __size: 9 });
    }

    #[inline]
    pub unsafe fn read_params(params: *const JsonValue) -> AdaptiveSelectorSettings<T> {
        let mut p = AdaptiveSelectorSettings::<T>::new();
        p.window = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            p.window,
        );
        p.window_sec = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"window_sec".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            p.window_sec,
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonValue::get_string(
                t.p(),
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reward".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"edges".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
            p.reward_edges = !eq_str(t.live(), c"adds".as_ptr());
        }
        p.ema = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ema".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            p.ema,
        );
        p.prior_executions = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prior_executions".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            p.prior_executions,
        );
        p.min_factor = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_factor".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            p.min_factor,
        );
        p.max_factor = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_factor".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            p.max_factor,
        );
        p.target_reward = JsonValue::get_number(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_reward".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            p.target_reward,
        );
        p
    }

    #[inline]
    pub unsafe fn validate(p: *const AdaptiveSelectorSettings<T>, error: *mut basic_string<i8>) -> bool {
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
            <basic_string<i8>>::assign_str_2(error, c"need window >= 0, window_sec >= 0 (not both 0), 0 < ema <= 1, prior_executions >= 0, 0 < min_factor <= max_factor, target_reward >= 0".as_ptr());
            return false;
        }
        true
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
    pub unsafe fn set_base_locked(
        this: *mut Self,
        candidate_name: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(*vector::<*mut T, allocator<*mut T>>::index(
                    &raw mut (*this).candidates,
                    i,
                ) as *const Component)),
            ) {
                *VectorF64Allocator::index(&raw mut (*this).base, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn update_locked(this: *mut Self) {
        (*this).picks_since_update = 0;
        (*this).last_update_us = Self::now_us(this);
        let n = vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates);
        rt::object!(cost = VectorElementOfImplCorpusTypeAllocator::construct(n));
        rt::object!(gain = VectorElementOfImplCorpusTypeAllocator::construct(n));
        let mut total_cost: usize = 0;
        let mut total_gain: usize = 0;
        for i in 0..n {
            let stats = Component::stats(
                *vector::<*mut T, allocator<*mut T>>::index(&raw mut (*this).candidates, i) as *mut Component
            ) as *const ComponentStats;
            let executed = AtomicBaseUsize::load(&raw const (*stats).executed.base.base, MEMORY_ORDER_RELAXED);
            let spent = AtomicBaseUsize::load(&raw const (*stats).spent.base.base, MEMORY_ORDER_RELAXED);
            let mut c = executed;
            let mut g = AtomicBaseUsize::load(&raw const (*stats).interesting.base.base, MEMORY_ORDER_RELAXED);
            if (*this).params.reward_edges {
                c = if spent > 0 { spent } else { executed };
                g = AtomicBaseUsize::load(&raw const (*stats).new_edges.base.base, MEMORY_ORDER_RELAXED).wrapping_add(
                    rt::math::llround(
                        (*this).params.target_reward
                            * AtomicBaseUsize::load(&raw const (*stats).new_targets.base.base, MEMORY_ORDER_RELAXED)
                                as f64,
                    ) as usize,
                );
            }
            *VectorElementOfImplCorpusTypeAllocator::index(cost, i) =
                c.wrapping_sub(c.min(*VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_cost, i)));
            *VectorElementOfImplCorpusTypeAllocator::index(gain, i) =
                g.wrapping_sub(g.min(*VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_gain, i)));
            *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_cost, i) = c;
            *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).last_gain, i) = g;
            if *VectorF64Allocator::index(&raw mut (*this).base, i) > 0.0 {
                total_cost = total_cost.wrapping_add(*VectorElementOfImplCorpusTypeAllocator::index(cost, i));
                total_gain = total_gain.wrapping_add(*VectorElementOfImplCorpusTypeAllocator::index(gain, i));
            }
        }
        if total_cost == 0 {
            return;
        }
        let overall = total_gain as f64 / total_cost as f64;
        let mut sum: f64 = 0.0;
        let mut active: i32 = 0;
        for i in 0..n {
            if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0 {
                continue;
            }
            let window_rate = (*VectorElementOfImplCorpusTypeAllocator::index(gain, i) as f64
                + (*this).params.prior_executions * overall)
                / (*VectorElementOfImplCorpusTypeAllocator::index(cost, i) as f64 + (*this).params.prior_executions);
            *VectorF64Allocator::index(&raw mut (*this).rate, i) =
                if *VectorF64Allocator::index(&raw mut (*this).rate, i) < 0.0 {
                    window_rate
                } else {
                    (1.0 - (*this).params.ema) * *VectorF64Allocator::index(&raw mut (*this).rate, i)
                        + (*this).params.ema * window_rate
                };
            sum += *VectorF64Allocator::index(&raw mut (*this).rate, i);
            active = active.wrapping_add(1);
        }
        let mean: f64 = if active > 0 { sum / active as f64 } else { 0.0 };
        for i in 0..n {
            *VectorF64Allocator::index(&raw mut (*this).factor, i) =
                if *VectorF64Allocator::index(&raw mut (*this).base, i) <= 0.0 || mean <= 0.0 {
                    1.0
                } else {
                    *clamp::<f64>(
                        &(*VectorF64Allocator::index(&raw mut (*this).rate, i) / mean),
                        &raw const (*this).params.min_factor,
                        &raw const (*this).params.max_factor,
                    )
                };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveSelectorVtable_2<T> {
    pub destroy: unsafe fn(*mut AdaptiveSelectorVtable<T>),
    pub delete: unsafe fn(*mut AdaptiveSelectorVtable<T>),
    pub name: unsafe fn(*const AdaptiveSelectorVtable<T>) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(
        *mut AdaptiveSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut basic_string<i8>,
    ) -> bool,
    pub on_added: unsafe fn(*mut AdaptiveSelectorVtable<T>, *const vector<*mut T, allocator<*mut T>>, usize),
    pub pick: unsafe fn(
        *mut AdaptiveSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut AdaptiveSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut AdaptiveSelectorVtable<T>, *mut T, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const AdaptiveSelectorVtable<T>) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut AdaptiveSelectorVtable<T>, *mut Selector<T>),
    pub on_crash_edges: unsafe fn(*mut AdaptiveSelectorVtable<T>, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const AdaptiveSelectorVtable<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut AdaptiveSelectorVtable<T>, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const AdaptiveSelectorVtable<T>),
}

impl rt::Destroy for AdaptiveSelectorVtable<FakeComponent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptiveSelectorVtable<FakeComponent>) {
        AdaptiveSelectorVtable::<FakeComponent>::destroy(this)
    }
}

pub static ADAPTIVE_SELECTOR_FAKE_COMPONENT_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable_2<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable_2::<FakeComponent> {
            destroy: AdaptiveSelectorVtable::<FakeComponent>::destroy,
            delete: |p0| unsafe {
                AdaptiveSelectorVtable::<FakeComponent>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelectorVtable::<FakeComponent>::name,
            initialize: AdaptiveSelectorVtable::<FakeComponent>::initialize,
            on_added: |p0, p1, p2| unsafe {
                Selector::<FakeComponent>::on_added(p0 as *mut Selector<FakeComponent>, p1, p2)
            },
            pick: AdaptiveSelectorVtable::<FakeComponent>::pick,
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
            weight_of: AdaptiveSelectorVtable::<FakeComponent>::weight_of,
            set_weight: AdaptiveSelectorVtable::<FakeComponent>::set_weight,
            params: AdaptiveSelectorVtable::<FakeComponent>::params,
        },
    },));

pub static ADAPTIVE_SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable_2<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable_2::<Generator> {
            destroy: AdaptiveSelectorVtable::<Generator>::destroy,
            delete: |p0| unsafe {
                AdaptiveSelectorVtable::<Generator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelectorVtable::<Generator>::name,
            initialize: AdaptiveSelectorVtable::<Generator>::initialize,
            on_added: |p0, p1, p2| unsafe { Selector::<Generator>::on_added(p0 as *mut Selector<Generator>, p1, p2) },
            pick: AdaptiveSelectorVtable::<Generator>::pick,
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
            weight_of: AdaptiveSelectorVtable::<Generator>::weight_of,
            set_weight: AdaptiveSelectorVtable::<Generator>::set_weight,
            params: AdaptiveSelectorVtable::<Generator>::params,
        },
    },));

pub static ADAPTIVE_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<AdaptiveSelectorVtable_2<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdaptiveSelectorVtable_2::<Mutator> {
            destroy: AdaptiveSelectorVtable::<Mutator>::destroy,
            delete: |p0| unsafe {
                AdaptiveSelectorVtable::<Mutator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: AdaptiveSelectorVtable::<Mutator>::name,
            initialize: AdaptiveSelectorVtable::<Mutator>::initialize,
            on_added: |p0, p1, p2| unsafe { Selector::<Mutator>::on_added(p0 as *mut Selector<Mutator>, p1, p2) },
            pick: AdaptiveSelectorVtable::<Mutator>::pick,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Mutator>::pick_related(p0 as *mut Selector<Mutator>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe { Selector::<Mutator>::on_outcome(p0 as *mut Selector<Mutator>, p1, p2) },
            wants_hit_edges: |p0| unsafe { Selector::<Mutator>::wants_hit_edges(p0 as *const Selector<Mutator>) },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<Mutator>::attach_seed_strategy(p0 as *mut Selector<Mutator>, p1)
            },
            on_crash_edges: |p0, p1| unsafe { Selector::<Mutator>::on_crash_edges(p0 as *mut Selector<Mutator>, p1) },
            weight_of: AdaptiveSelectorVtable::<Mutator>::weight_of,
            set_weight: AdaptiveSelectorVtable::<Mutator>::set_weight,
            params: AdaptiveSelectorVtable::<Mutator>::params,
        },
    },));

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<T>,
    );
}

impl Construct<Generator> for AdaptiveSelectorVtable<Generator> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<Generator>,
    ) {
        AdaptiveSelectorVtable::<Generator>::construct(this, kind, overrides, params)
    }
}

impl Construct<Mutator> for AdaptiveSelectorVtable<Mutator> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
        params: *const AdaptiveSelectorSettings<Mutator>,
    ) {
        AdaptiveSelectorVtable::<Mutator>::construct(this, kind, overrides, params)
    }
}
