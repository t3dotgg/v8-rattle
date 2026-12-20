// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/weighted_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{NO_CHOICE, ParamSpec, ParamSpecType, SelectionOutcome, Selector};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringConstF64;
use crate::lib::vector::{
    VectorF64Allocator, VectorGeneratorPtrAllocator, VectorMutatorPtrAllocator, VectorParamSpec,
    VectorStringPairAllocatorF64, VectorU32Allocator, vector,
};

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
pub struct WeightedSelectorVtable<T> {
    pub base: Selector<T>,
    pub kind: basic_string<i8>,
    pub overrides: VectorStringPairAllocatorF64,
    pub candidates: vector<*mut T, allocator<*mut T>>,
    /// effective, by candidate index
    pub weights: VectorF64Allocator,
}

impl WeightedSelectorVtable<Generator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorF64Allocator::destroy(&raw mut (*this).weights);
        VectorGeneratorPtrAllocator::destroy(&raw mut (*this).candidates);
        VectorStringPairAllocatorF64::destroy_6(&raw mut (*this).overrides);
        <basic_string<i8>>::destroy(&raw mut (*this).kind);
        Selector::<Generator>::destroy(this as *mut Selector<Generator>);
    }

    /// `kind` names the candidates in error messages ("mutator", "generator").
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut VectorStringPairAllocatorF64,
    ) {
        *(this as *mut Selector<Generator>) = Selector::<Generator>::new();
        (*this).base.vptr = &raw const WEIGHTED_SELECTOR_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, kind);
        (*this).overrides = VectorStringPairAllocatorF64::new_move(overrides);
        (*this).candidates = VectorGeneratorPtrAllocator::new();
        (*this).weights = VectorF64Allocator::new();
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { *WEIGHTED_SELECTOR_NAME.p() }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        VectorGeneratorPtrAllocator::assign_x(&raw mut (*this).candidates, candidates);
        VectorF64Allocator::clear(&raw mut (*this).weights);
        VectorF64Allocator::reserve(&raw mut (*this).weights, VectorGeneratorPtrAllocator::size(candidates));
        let mut begin = VectorGeneratorPtrAllocator::begin_const(candidates);
        let end = VectorGeneratorPtrAllocator::end_const(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut Generator>(begin, end) {
            let c = *begin.deref() as *const Generator;
            VectorF64Allocator::push_back_move_move(&raw mut (*this).weights, Generator::weight(c));
            __wrap_iter::<*const *mut Generator>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut (*this).overrides);
        let end_2 = VectorStringPairAllocatorF64::end(&raw mut (*this).overrides);
        while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
            let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_weight(this, <basic_string<i8>>::to_string_view(name), *weight) {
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
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorGeneratorPtrAllocator,
        rng: *mut Random,
        eligible: *const function_3<*const Generator>,
    ) -> usize {
        rt::object!(
            weights = VectorF64Allocator::construct_with_x(VectorGeneratorPtrAllocator::size(candidates), &0.0)
        );
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < VectorGeneratorPtrAllocator::size(candidates) {
            'next: {
                if *VectorF64Allocator::index(&raw mut (*this).weights, i) <= 0.0 {
                    break 'next;
                }
                if !<function_3<*const Generator>>::call(
                    eligible,
                    *VectorGeneratorPtrAllocator::index_const(candidates, i),
                ) {
                    break 'next;
                }
                *VectorF64Allocator::index(weights, i) = *VectorF64Allocator::index(&raw mut (*this).weights, i);
                total += *VectorF64Allocator::index(&raw mut (*this).weights, i);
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
        for i in 0..VectorGeneratorPtrAllocator::size(&raw const (*this).candidates) {
            if *VectorGeneratorPtrAllocator::index_const(&raw const (*this).candidates, i) as *const Generator
                == candidate
            {
                return *VectorF64Allocator::index_const(&raw const (*this).weights, i);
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
        let mut i: usize = 0;
        while i < VectorGeneratorPtrAllocator::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(*VectorGeneratorPtrAllocator::index(
                    &raw mut (*this).candidates,
                    i,
                ) as *const Component)),
            ) {
                *VectorF64Allocator::index(&raw mut (*this).weights, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(weights = JsonObject::construct());
        let mut i: usize = 0;
        while i < VectorGeneratorPtrAllocator::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*VectorGeneratorPtrAllocator::index_const(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *VectorF64Allocator::index_const(&raw const (*this).weights, i),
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
        core::mem::forget(_params);
    }
}

impl WeightedSelectorVtable<Mutator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorF64Allocator::destroy(&raw mut (*this).weights);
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
    ) {
        *(this as *mut Selector<Mutator>) = Selector::<Mutator>::new();
        (*this).base.vptr = &raw const WEIGHTED_SELECTOR_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).kind, kind);
        (*this).overrides = VectorStringPairAllocatorF64::new_move(overrides);
        (*this).candidates = VectorMutatorPtrAllocator::new();
        (*this).weights = VectorF64Allocator::new();
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { *WEIGHTED_SELECTOR_NAME.p() }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        error: *mut basic_string<i8>,
    ) -> bool {
        VectorMutatorPtrAllocator::assign_x(&raw mut (*this).candidates, candidates);
        VectorF64Allocator::clear(&raw mut (*this).weights);
        VectorF64Allocator::reserve(&raw mut (*this).weights, VectorMutatorPtrAllocator::size(candidates));
        let mut begin = VectorMutatorPtrAllocator::begin_const(candidates);
        let end = VectorMutatorPtrAllocator::end_const(candidates);
        while !eq_wrap_iter_wrap_iter::<*mut Mutator>(begin, end) {
            let c = *begin.deref() as *const Mutator;
            VectorF64Allocator::push_back_move_move(&raw mut (*this).weights, Mutator::weight(c));
            __wrap_iter::<*const *mut Mutator>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut (*this).overrides);
        let end_2 = VectorStringPairAllocatorF64::end(&raw mut (*this).overrides);
        while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
            let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
            let name = &raw const (*parts).first;
            let weight = &raw const (*parts).second;
            if !Self::set_weight(this, <basic_string<i8>>::to_string_view(name), *weight) {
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
        true
    }

    #[inline]
    pub unsafe fn pick(
        this: *mut Self,
        candidates: *const VectorMutatorPtrAllocator,
        rng: *mut Random,
        eligible: *const function_3<*const Mutator>,
    ) -> usize {
        rt::object!(weights = VectorF64Allocator::construct_with_x(VectorMutatorPtrAllocator::size(candidates), &0.0));
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < VectorMutatorPtrAllocator::size(candidates) {
            'next: {
                if *VectorF64Allocator::index(&raw mut (*this).weights, i) <= 0.0 {
                    break 'next;
                }
                if !<function_3<*const Mutator>>::call(eligible, *VectorMutatorPtrAllocator::index_const(candidates, i))
                {
                    break 'next;
                }
                *VectorF64Allocator::index(weights, i) = *VectorF64Allocator::index(&raw mut (*this).weights, i);
                total += *VectorF64Allocator::index(&raw mut (*this).weights, i);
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
        for i in 0..VectorMutatorPtrAllocator::size(&raw const (*this).candidates) {
            if *VectorMutatorPtrAllocator::index_const(&raw const (*this).candidates, i) as *const Mutator == candidate
            {
                return *VectorF64Allocator::index_const(&raw const (*this).weights, i);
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
        let mut i: usize = 0;
        while i < VectorMutatorPtrAllocator::size(&raw const (*this).candidates) {
            if eq(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(*VectorMutatorPtrAllocator::index(
                    &raw mut (*this).candidates,
                    i,
                ) as *const Component)),
            ) {
                *VectorF64Allocator::index(&raw mut (*this).weights, i) = weight;
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn params(ret: *mut JsonObject, this: *const Self) {
        rt::object!(weights = JsonObject::construct());
        let mut i: usize = 0;
        while i < VectorMutatorPtrAllocator::size(&raw const (*this).candidates) {
            JsonObject::add_f64(
                weights,
                <basic_string<i8>>::to_string_view(Component::name(*VectorMutatorPtrAllocator::index_const(
                    &raw const (*this).candidates,
                    i,
                ) as *const Component)),
                *VectorF64Allocator::index_const(&raw const (*this).weights, i),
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
        core::mem::forget(_params);
    }
}

pub static WEIGHTED_SELECTOR_NAME: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"weighted".as_ptr(),
        __size: 8,
        _of: std::marker::PhantomData,
    });

impl<T: Copy> WeightedSelectorVtable<T> {
    #[inline]
    pub unsafe fn specs(ret: *mut VectorParamSpec) {
        VectorParamSpec::construct_from_initializer_list(
            ret,
            initializer_list::<ParamSpec> {
                __begin: &[ParamSpec {
                    name: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"weights".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    type_: ParamSpecType::Object,
                    default_value: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"{}".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables".as_ptr(),
                        __size: 65,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size: 1,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelectorVtable_2<T> {
    pub destroy: unsafe fn(*mut WeightedSelectorVtable<T>),
    pub delete: unsafe fn(*mut WeightedSelectorVtable<T>),
    pub name: unsafe fn(*const WeightedSelectorVtable<T>) -> basic_string_view<i8, CharTraitsI8>,
    pub initialize: unsafe fn(
        *mut WeightedSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut basic_string<i8>,
    ) -> bool,
    pub on_added: unsafe fn(*mut WeightedSelectorVtable<T>, *const vector<*mut T, allocator<*mut T>>, usize),
    pub pick: unsafe fn(
        *mut WeightedSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub pick_related: unsafe fn(
        *mut WeightedSelectorVtable<T>,
        *const vector<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const function_3<*const T>,
    ) -> usize,
    pub on_outcome: unsafe fn(*mut WeightedSelectorVtable<T>, *mut T, *const SelectionOutcome),
    pub wants_hit_edges: unsafe fn(*const WeightedSelectorVtable<T>) -> bool,
    pub attach_seed_strategy: unsafe fn(*mut WeightedSelectorVtable<T>, *mut Selector<T>),
    pub on_crash_edges: unsafe fn(*mut WeightedSelectorVtable<T>, *const VectorU32Allocator),
    pub weight_of: unsafe fn(*const WeightedSelectorVtable<T>, *const T) -> f64,
    pub set_weight: unsafe fn(*mut WeightedSelectorVtable<T>, basic_string_view<i8, CharTraitsI8>, f64) -> bool,
    pub params: unsafe fn(*mut JsonObject, *const WeightedSelectorVtable<T>),
}

pub static WEIGHTED_SELECTOR_GENERATOR_VTABLE: rt::Const<(rt::VTable<WeightedSelectorVtable_2<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelectorVtable_2::<Generator> {
            destroy: WeightedSelectorVtable::<Generator>::destroy,
            delete: |p0| unsafe {
                WeightedSelectorVtable::<Generator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelectorVtable::<Generator>::name,
            initialize: WeightedSelectorVtable::<Generator>::initialize,
            on_added: |p0, p1, p2| unsafe { Selector::<Generator>::on_added(p0 as *mut Selector<Generator>, p1, p2) },
            pick: WeightedSelectorVtable::<Generator>::pick,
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
            weight_of: WeightedSelectorVtable::<Generator>::weight_of,
            set_weight: WeightedSelectorVtable::<Generator>::set_weight,
            params: WeightedSelectorVtable::<Generator>::params,
        },
    },));

pub static WEIGHTED_SELECTOR_MUTATOR_VTABLE: rt::Const<(rt::VTable<WeightedSelectorVtable_2<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelectorVtable_2::<Mutator> {
            destroy: WeightedSelectorVtable::<Mutator>::destroy,
            delete: |p0| unsafe {
                WeightedSelectorVtable::<Mutator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelectorVtable::<Mutator>::name,
            initialize: WeightedSelectorVtable::<Mutator>::initialize,
            on_added: |p0, p1, p2| unsafe { Selector::<Mutator>::on_added(p0 as *mut Selector<Mutator>, p1, p2) },
            pick: WeightedSelectorVtable::<Mutator>::pick,
            pick_related: |p0, p1, p2, p3, p4| unsafe {
                Selector::<Mutator>::pick_related(p0 as *mut Selector<Mutator>, p1, p2, p3, p4)
            },
            on_outcome: |p0, p1, p2| unsafe { Selector::<Mutator>::on_outcome(p0 as *mut Selector<Mutator>, p1, p2) },
            wants_hit_edges: |p0| unsafe { Selector::<Mutator>::wants_hit_edges(p0 as *const Selector<Mutator>) },
            attach_seed_strategy: |p0, p1| unsafe {
                Selector::<Mutator>::attach_seed_strategy(p0 as *mut Selector<Mutator>, p1)
            },
            on_crash_edges: |p0, p1| unsafe { Selector::<Mutator>::on_crash_edges(p0 as *mut Selector<Mutator>, p1) },
            weight_of: WeightedSelectorVtable::<Mutator>::weight_of,
            set_weight: WeightedSelectorVtable::<Mutator>::set_weight,
            params: WeightedSelectorVtable::<Mutator>::params,
        },
    },));

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, kind: *mut basic_string<i8>, overrides: *mut VectorStringPairAllocatorF64);
}

impl Construct for WeightedSelectorVtable<Generator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, kind: *mut basic_string<i8>, overrides: *mut VectorStringPairAllocatorF64) {
        WeightedSelectorVtable::<Generator>::construct(this, kind, overrides)
    }
}

impl Construct for WeightedSelectorVtable<Mutator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, kind: *mut basic_string<i8>, overrides: *mut VectorStringPairAllocatorF64) {
        WeightedSelectorVtable::<Mutator>::construct(this, kind, overrides)
    }
}
