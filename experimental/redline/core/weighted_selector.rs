// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/weighted_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::core_::adaptive_selector::{Destroy, Weight};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, Selector};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{Delete, NewWithKind, allocator};
use crate::lib::string::{add_copy, add_str_copy, add_str_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorConstructTransaction, VectorStringPairF64, vector};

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
    pub candidates: vector<*mut T, allocator<*mut T>>,
    /// effective, by candidate index
    pub weights: vector<f64, allocator<f64>>,
}

impl<T: Copy> WeightedSelector<T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WeightedSelectorVtable<T>)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Selector<T>: Destroy,
    {
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).weights);
        vector::<*mut T, allocator<*mut T>>::destroy(&raw mut (*this).candidates);
        VectorStringPairF64::destroy_5(&raw mut (*this).overrides);
        string::destroy(&raw mut (*this).kind);
        <Selector<T> as Destroy>::destroy(this as *mut Selector<T>);
    }

    #[inline]
    pub unsafe fn specs(ret: *mut vector<ParamSpec, allocator<ParamSpec>>) {
        *ret = vector::<ParamSpec, allocator<ParamSpec>>::from_initializer_list(initializer_list::of(&[ParamSpec {
            name: string_view::of(c"weights"),
            type_: ParamSpecType::Object,
            default_value: string_view::of(c"{}"),
            doc: string_view::of(c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables"),
        }]));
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
    {
        vector::<*mut T, allocator<*mut T>>::assign_x(&raw mut (*this).candidates, candidates);
        vector::<f64, allocator<f64>>::clear(&raw mut (*this).weights);
        vector::<f64, allocator<f64>>::reserve(
            &raw mut (*this).weights,
            vector::<*mut T, allocator<*mut T>>::size(candidates),
        );
        let mut begin = vector::<*mut T, allocator<*mut T>>::begin(candidates);
        let end = vector::<*mut T, allocator<*mut T>>::end(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut T>(begin, end) {
            let c = *begin.deref() as *const T;
            vector::<f64, allocator<f64>>::push_back_move(&raw mut (*this).weights, <T as Weight>::weight(c));
            __wrap_iter::<*const *mut T>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairF64::begin_mut(&raw mut (*this).overrides);
        let end_2 = VectorStringPairF64::end_mut(&raw mut (*this).overrides);
        while !eq_wrap_iter::<pair<string, f64>>(begin_2, end_2) {
            let parts = begin_2.deref() as *const pair<string, f64>;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_weight(this, string::to_string_view(name), *weight) {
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
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const vector<*mut T, allocator<*mut T>>,
        rng: *mut Random,
        eligible: *const function_3<*const T>,
    ) -> usize {
        rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_n_and_x(vector::<*mut T, allocator<*mut T>>::size(candidates), &0.0));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(candidates) {
            'next: {
                if *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).weights, i) <= 0.0 {
                    break 'next;
                }
                if !<function_3<*const T>>::call(eligible, *vector::<*mut T, allocator<*mut T>>::index(candidates, i)) {
                    break 'next;
                }
                *vector::<f64, allocator<f64>>::index_mut(&raw mut weights, i) =
                    *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).weights, i);
                total += *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).weights, i);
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
        for i in 0..vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            if *vector::<*mut T, allocator<*mut T>>::index(&raw const (*this).candidates, i) as *const T == candidate {
                return *vector::<f64, allocator<f64>>::index(&raw const (*this).weights, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn set_weight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                string::to_string_view(Component::name(*vector::<*mut T, allocator<*mut T>>::index_mut(
                    &raw mut (*this).candidates,
                    i,
                ) as *const Component)),
            ) {
                *vector::<f64, allocator<f64>>::index_mut(&raw mut (*this).weights, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::scoped!(JsonObject, weights = JsonObject::new());
        let mut i: usize = 0;
        while i < vector::<*mut T, allocator<*mut T>>::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                &raw mut weights,
                string::to_string_view(Component::name(*vector::<*mut T, allocator<*mut T>>::index(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *vector::<f64, allocator<f64>>::index(&raw const (*this).weights, i),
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
        core::mem::forget(_params);
    }
}

impl WeightedSelector<Generator> {
    pub unsafe fn destroy_by_pointer(this: *mut Self) { Self::destroy(this) }

    /// `kind` names the candidates in error messages ("mutator", "generator").
    #[inline]
    pub unsafe fn new(kind: *mut string, overrides: *mut VectorStringPairF64) -> Self {
        let mut this = Self {
            base: Selector::<Generator>::new(),
            kind: string::new_move(kind),
            overrides: VectorStringPairF64::new_move(overrides),
            candidates: vector::<*mut Generator, allocator<*mut Generator>>::new(),
            weights: vector::<f64, allocator<f64>>::new(),
        };
        this.base.vptr = rt::table!(WEIGHTED_SELECTOR_GENERATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *WEIGHTED_SELECTOR_NAME.p() }

    pub unsafe fn initialize_by_pointer(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        error: *mut string,
    ) -> bool {
        Self::initialize(this, candidates, error)
    }

    pub unsafe fn pick_by_pointer(
        this: *mut Self,
        candidates: *const vector<*mut Generator, allocator<*mut Generator>>,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        Self::pick(this, candidates, rng, eligible)
    }

    pub unsafe fn weight_of_by_pointer(this: *const Self, candidate: *const Generator) -> f64 {
        Self::weight_of(this, candidate)
    }

    pub unsafe fn set_weight_by_pointer(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        Self::set_weight(this, candidate_name, weight)
    }

    pub unsafe fn params_by_pointer(ret: *mut JsonObject, this: *const Self) { Self::params(ret, this) }
}

impl WeightedSelector<Mutator> {
    pub unsafe fn dispose(this: *mut Self) { Self::destroy(this) }

    #[inline]
    pub unsafe fn new(kind: *mut string, overrides: *mut VectorStringPairF64) -> Self {
        let mut this = Self {
            base: Selector::<Mutator>::new(),
            kind: string::new_move(kind),
            overrides: VectorStringPairF64::new_move(overrides),
            candidates: vector::<*mut Mutator, allocator<*mut Mutator>>::new(),
            weights: vector::<f64, allocator<f64>>::new(),
        };
        this.base.vptr = rt::table!(WEIGHTED_SELECTOR_MUTATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *WEIGHTED_SELECTOR_NAME.p() }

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

    pub unsafe fn set_weight_by_pointer(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        Self::set_weight(this, candidate_name, weight)
    }

    pub unsafe fn params_by_pointer(ret: *mut JsonObject, this: *const Self) { Self::params(ret, this) }
}

impl<T: Copy> Delete<(), (), ()> for WeightedSelector<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { WeightedSelector::<T>::delete(this) }
}

pub static WEIGHTED_SELECTOR_NAME: rt::Const<string_view> = rt::Const::new(string_view::of(c"weighted"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelectorVtable<T> {
    pub destroy: unsafe fn(*mut WeightedSelector<T>),
    pub delete: unsafe fn(*mut WeightedSelector<T>),
    pub name: unsafe fn(*const WeightedSelector<T>) -> string_view,
    pub initialize: unsafe fn(*mut WeightedSelector<T>, *const vector<*mut T, allocator<*mut T>>, *mut string) -> bool,
    pub on_added: unsafe fn(*mut WeightedSelector<T>, *const vector<*mut T, allocator<*mut T>>, usize),
    pub pick: unsafe fn(
        *mut WeightedSelector<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut WeightedSelector<T>,
        *const vector<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const function_3<*const T>,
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
        type_info: std::ptr::null(),
        slots: WeightedSelectorVtable::<Generator> {
            destroy: WeightedSelector::<Generator>::destroy_by_pointer,
            delete: |p0| unsafe {
                WeightedSelector::<Generator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector::<Generator>::name,
            initialize: WeightedSelector::<Generator>::initialize_by_pointer,
            on_added: |p0, p1, p2| unsafe { Selector::<Generator>::on_added(p0 as *mut Selector<Generator>, p1, p2) },
            pick: WeightedSelector::<Generator>::pick_by_pointer,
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
            weight_of: WeightedSelector::<Generator>::weight_of_by_pointer,
            set_weight: WeightedSelector::<Generator>::set_weight_by_pointer,
            params: WeightedSelector::<Generator>::params_by_pointer,
        },
    },));

pub static WEIGHTED_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<WeightedSelectorVtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelectorVtable::<Mutator> {
            destroy: WeightedSelector::<Mutator>::dispose,
            delete: |p0| unsafe {
                WeightedSelector::<Mutator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector::<Mutator>::name,
            initialize: WeightedSelector::<Mutator>::initialize_by_pointer_mutator,
            on_added: |p0, p1, p2| unsafe { Selector::<Mutator>::on_added(p0 as *mut Selector<Mutator>, p1, p2) },
            pick: WeightedSelector::<Mutator>::pick_by_pointer_mutator,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Mutator>::pick_related(p0 as *mut Selector<Mutator>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe { Selector::<Mutator>::on_outcome(p0 as *mut Selector<Mutator>, p1, p2) },
            wants_hit_edges: |p0| unsafe { Selector::<Mutator>::wants_hit_edges(p0 as *const Selector<Mutator>) },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<Mutator>::attach_seed_strategy(p0 as *mut Selector<Mutator>, p1)
            },
            on_crash_edges: |p0, p1| unsafe { Selector::<Mutator>::on_crash_edges(p0 as *mut Selector<Mutator>, p1) },
            weight_of: WeightedSelector::<Mutator>::weight_of_by_pointer_mutator,
            set_weight: WeightedSelector::<Mutator>::set_weight_by_pointer,
            params: WeightedSelector::<Mutator>::params_by_pointer,
        },
    },));

rt::forward!(WeightedSelector<Generator> as NewWithKind: new(kind: *mut string, overrides: *mut VectorStringPairF64) -> Self = WeightedSelector::<Generator>::new);
rt::forward!(WeightedSelector<Mutator> as NewWithKind: new(kind: *mut string, overrides: *mut VectorStringPairF64) -> Self = WeightedSelector::<Mutator>::new);
