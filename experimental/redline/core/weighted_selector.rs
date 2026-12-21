// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/weighted_selector.h

use std::ptr;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, Selector};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{NewWithKind, allocator};
use crate::lib::string::{add_str_copy, add_string, add_string_string_copy, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringPairF64, vector};
use rt::{Place as _, Ptr, Text as _};

/// The default strategy for mutators and generators: one weighted random draw
/// among the eligible candidates ("flat but configurable"). Every candidate
/// starts with its built-in weight (T::weight()); the `weights` parameter
/// overrides them by name, 0 disables a candidate. Feedback is ignored.
///
/// This is Redline's historical pick, kept draw-for-draw identical: the
/// weights are laid out in candidate order, non-eligible candidates get 0,
/// and one Random::weighted() call chooses.
///
/// T must provide `const std::string& name() const` and `double weight() const`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector<T> {
    pub base: Selector<T>,
    pub kind: string,
    pub overrides: VectorStringPairF64,
    pub candidates: vector<Ptr<T>, allocator<Ptr<T>>>,
    /// effective, by candidate index
    pub weights: vector<f64, allocator<f64>>,
}

rt::derives!([T: Copy] WeightedSelector<T>, base: Selector<T>);

impl<T: Copy> WeightedSelector<T> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WeightedSelectorVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.weights.destroy();
        self.candidates.destroy();
        self.overrides.destroy_2();
        self.kind.destroy();
        Selector::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn specs(ret: Ptr<vector<ParamSpec, allocator<ParamSpec>>>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[ParamSpec {
            name: string_view::of(c"weights"),
            type_: ParamSpecType::Object,
            default_value: string_view::of(c"{}"),
            doc: string_view::of(c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables"),
        }]));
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
    ) -> usize {
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_n_and_value_2(candidates.size(), Ptr::to(&mut 0.0)));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < candidates.size() {
            'next: {
                if *self.weights.index_mut(i) <= 0.0 {
                    break 'next;
                }
                if !eligible.call_2::<_, bool>(*candidates.index(i)) {
                    break 'next;
                }
                *weights.index_mut(i).m() = *self.weights.index_mut(i);
                total += *self.weights.index_mut(i);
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
        for i in 0..self.candidates.size() {
            if *self.candidates.index(i) == candidate {
                return *self.weights.index(i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(&self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < self.candidates.size() {
            if eq(candidate_name, (*self.candidates.index_mut(i)).cast::<Component>().name().to_basic_string_view()) {
                *self.weights.index_mut(i).m() = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<JsonObject>) {
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < self.candidates.size() {
            weights.add_f64(
                (*self.candidates.index(i)).cast::<Component>().name().to_basic_string_view(),
                *self.weights.index(i),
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
        core::mem::forget(_params);
    }
}

pub static WEIGHTED_SELECTOR_NAME: rt::Const<string_view> = rt::Const::new(string_view::of(c"weighted"));

impl WeightedSelector<Generator> {
    /// `kind` names the candidates in error messages ("mutator", "generator").
    #[inline]
    pub unsafe fn new(kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>) -> Self {
        let mut this = Self {
            base: Selector::<Generator>::new(),
            kind: string::new_move(kind),
            overrides: VectorStringPairF64::new_move(overrides),
            candidates: vector::new(),
            weights: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(WEIGHTED_SELECTOR_GENERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        candidates: Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>,
        error: Ptr<string>,
    ) -> bool {
        self.candidates.assign_value(candidates);
        self.weights.clear();
        self.weights.reserve(candidates.size());
        let begin = candidates.begin();
        let end = candidates.end();
        while !eq_wrap_iter(begin, end) {
            let c = *begin.deref();
            self.weights.push_back_move(c.weight());
            begin.inc();
        }
        let begin_2 = self.overrides.begin_mut();
        let end_2 = self.overrides.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let name = parts.first.p();
            let weight = parts.second.p();
            if !self.set_weight(name.to_basic_string_view(), *weight) {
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
        true
    }
}

impl WeightedSelector<Mutator> {
    #[inline]
    pub unsafe fn new(kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>) -> Self {
        let mut this = Self {
            base: Selector::<Mutator>::new(),
            kind: string::new_move(kind),
            overrides: VectorStringPairF64::new_move(overrides),
            candidates: vector::new(),
            weights: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(WEIGHTED_SELECTOR_MUTATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        candidates: Ptr<vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>>,
        error: Ptr<string>,
    ) -> bool {
        self.candidates.assign_value(candidates);
        self.weights.clear();
        self.weights.reserve(candidates.size());
        let begin = candidates.begin();
        let end = candidates.end();
        while !eq_wrap_iter(begin, end) {
            let c = *begin.deref();
            self.weights.push_back_move(c.weight());
            begin.inc();
        }
        let begin_2 = self.overrides.begin_mut();
        let end_2 = self.overrides.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let name = parts.first.p();
            let weight = parts.second.p();
            if !self.set_weight(name.to_basic_string_view(), *weight) {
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
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelectorVtable<T> {
    pub destroy: unsafe fn(*mut WeightedSelector<T>),
    pub delete: unsafe fn(*mut WeightedSelector<T>),
    pub name: unsafe fn(*const WeightedSelector<T>) -> string_view,
    pub initialize: unsafe fn(*mut WeightedSelector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut WeightedSelector<T>, *const vector<Ptr<T>, allocator<Ptr<T>>>, usize),
    pub pick: unsafe fn(
        *mut WeightedSelector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        *mut Random,
        *const function_2<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut WeightedSelector<T>,
        *const vector<Ptr<T>, allocator<Ptr<T>>>,
        usize,
        *mut Random,
        *const function_2<*const T>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut WeightedSelector<T>, *mut T, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const WeightedSelector<T>) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut WeightedSelector<T>, *mut Selector<T>),
    pub on_crash_edges: unsafe fn(*mut WeightedSelector<T>, *const vector<u32, allocator<u32>>),
    pub weight_of: unsafe fn(*const WeightedSelector<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut WeightedSelector<T>, string_view, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const WeightedSelector<T>),
}

pub static WEIGHTED_SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<WeightedSelectorVtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeightedSelectorVtable::<Generator> {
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

pub static WEIGHTED_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<WeightedSelectorVtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeightedSelectorVtable::<Mutator> {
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

rt::forward!(WeightedSelector<Generator> as Name: value() -> &'static rt::Const<string_view> = &WEIGHTED_SELECTOR_NAME);
rt::forward!(WeightedSelector<Mutator> as Name: value() -> &'static rt::Const<string_view> = &WEIGHTED_SELECTOR_NAME);
rt::forward!(WeightedSelector<Generator> as NewWithKind: new(kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>) -> Self = Self::new);
rt::forward!(WeightedSelector<Mutator> as NewWithKind: new(kind: Ptr<string>, overrides: Ptr<VectorStringPairF64>) -> Self = Self::new);

pub trait Name: Sized {
    unsafe fn value() -> &'static rt::Const<string_view>;
}
