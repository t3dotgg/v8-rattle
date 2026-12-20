// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/weighted_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{ParamSpec, SelectionOutcome, Selector, kNoChoice, param_spec_type};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_f64};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_Generator_ptr, vector_Mutator_ptr, vector_ParamSpec, vector_f64,
    vector_pair_string_f64,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

/// The default strategy for mutators and generators: one weighted random draw
/// among the eligible candidates ("flat but configurable"). Every candidate
/// starts with its built-in weight (T::weight()); the `weights` parameter
/// overrides them by name, 0 disables a candidate. Feedback is ignored.
///
/// This is Redline's historical pick, kept draw-for-draw identical: the
/// weights are laid out in candidate order, non-eligible candidates get 0,
/// and one Random::Weighted() call chooses.
///
/// T must provide `const std::string& name() const` and `double weight() const`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector<T> {
    pub base: Selector<T>,
    pub kind_: basic_string<i8>,
    pub overrides_: vector_pair_string_f64,
    pub candidates_: __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    /// effective, by candidate index
    pub weights_: vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector_vtable<T> {
    pub destroy: unsafe fn(*mut WeightedSelector<T>),
    pub delete: unsafe fn(*mut WeightedSelector<T>),
    pub name: unsafe fn(*const WeightedSelector<T>) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize: unsafe fn(
        *mut WeightedSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        *mut basic_string<i8>,
    ) -> bool,
    pub OnAdded: unsafe fn(*mut WeightedSelector<T>, *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>, usize),
    pub Pick: unsafe fn(
        *mut WeightedSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut WeightedSelector<T>,
        *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut WeightedSelector<T>, *mut T, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const WeightedSelector<T>) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut WeightedSelector<T>, *mut Selector<T>),
    pub OnCrashEdges: unsafe fn(*mut WeightedSelector<T>, *const vector_BigO),
    pub WeightOf: unsafe fn(*const WeightedSelector<T>, *const T) -> f64,
    pub SetWeight: unsafe fn(*mut WeightedSelector<T>, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const WeightedSelector<T>),
}

pub static WeightedSelector_Generator_VTABLE: rt::Const<(rt::VTable<WeightedSelector_vtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelector_vtable::<Generator> {
            destroy: WeightedSelector::<Generator>::redline_dtor_5afe6,
            delete: |p0| unsafe {
                WeightedSelector::<Generator>::redline_dtor_5afe6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector::<Generator>::redline_name_const_99026,
            Initialize: WeightedSelector::<Generator>::Initialize_vector_Generator_ptr_ref,
            OnAdded: |p0, p1, p2| unsafe {
                Selector::<Generator>::OnAdded_vector_Generator_ptr_ref(p0 as *mut Selector<Generator>, p1, p2)
            },
            Pick: WeightedSelector::<Generator>::Pick_vector_Generator_ptr_ref,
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
            WeightOf: WeightedSelector::<Generator>::WeightOf_Generator_ref,
            SetWeight: WeightedSelector::<Generator>::redline_SetWeight_string_view_f64_a7b1a,
            Params: WeightedSelector::<Generator>::redline_Params_const_15922,
        },
    },));

impl WeightedSelector<Generator> {
    #[inline]
    pub unsafe fn redline_dtor_5afe6(this: *mut Self) {
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).weights_);
        vector_Generator_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_pair_string_f64::__Cr_dtor_b8547(&raw mut (*this).overrides_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind_);
        Selector::<Generator>::redline_dtor_c5176(this as *mut Selector<Generator>);
    }

    /// `kind` names the candidates in error messages ("mutator", "generator").
    #[inline]
    pub unsafe fn redline_ctor_string_vector_pair_string_f64_c6741(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut vector_pair_string_f64,
    ) {
        *(this as *mut Selector<Generator>) = Selector::<Generator>::redline_new_facb4();
        (*this).base.vptr = &raw const WeightedSelector_Generator_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::__Cr_new_T_8c437(overrides);
        (*this).candidates_ = vector_Generator_ptr::new();
        (*this).weights_ = vector_f64::new();
    }

    #[inline]
    pub unsafe fn redline_name_const_99026(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        *WeightedSelector_kName.p()
    }

    #[inline]
    pub unsafe fn Initialize_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        vector_Generator_ptr::__Cr_op_assign_T_d372b(&raw mut (*this).candidates_, candidates);
        vector_f64::__Cr_clear_b473f(&raw mut (*this).weights_);
        vector_f64::__Cr_reserve_usize_4df19(&raw mut (*this).weights_, vector_Generator_ptr::size(candidates));
        let mut begin_1 = vector_Generator_ptr::begin_const(candidates);
        let end_1 = vector_Generator_ptr::end_const(candidates);
        while !__Cr_op_eq_T_T_1f82b::<*mut Generator>(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Generator;
            vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).weights_, Generator::weight(c));
            __wrap_iter::<*const *mut Generator>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_2, end_2) {
            let parts = begin_2.op_deref() as *const pair_const_string_f64;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
            let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
            if !Self::redline_SetWeight_string_view_f64_a7b1a(this, <basic_string<i8>>::to_string_view(name), *weight) {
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
        true
    }

    #[inline]
    pub unsafe fn Pick_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Generator>,
    ) -> usize {
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(weights, vector_Generator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(candidates) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).weights_, i) <= 0.0 {
                    break 'next;
                }
                if !<__Cr_function_8eaa9<*const Generator>>::__Cr_call_T_const_a7ced(
                    eligible,
                    *vector_Generator_ptr::op_index_const(candidates, i),
                ) {
                    break 'next;
                }
                *vector_f64::op_index(weights, i) = *vector_f64::op_index(&raw mut (*this).weights_, i);
                total += *vector_f64::op_index(&raw mut (*this).weights_, i);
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
        for i in 0..vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Generator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Generator == candidate
            {
                return *vector_f64::op_index_const(&raw const (*this).weights_, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_a7b1a(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(*vector_Generator_ptr::op_index(
                    &raw mut (*this).candidates_,
                    i,
                ) as *const Component)),
            ) {
                *vector_f64::op_index(&raw mut (*this).weights_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    #[inline]
    pub unsafe fn redline_Params_const_15922(ret: *mut JsonObject, this: *const Self) {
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
                *vector_f64::op_index_const(&raw const (*this).weights_, i),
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
        core::mem::forget(_params);
    }
}

pub static WeightedSelector_Mutator_VTABLE: rt::Const<(rt::VTable<WeightedSelector_vtable<Mutator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelector_vtable::<Mutator> {
            destroy: WeightedSelector::<Mutator>::redline_dtor_96247,
            delete: |p0| unsafe {
                WeightedSelector::<Mutator>::redline_dtor_96247(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector::<Mutator>::redline_name_const_7b7f2,
            Initialize: WeightedSelector::<Mutator>::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector::<Mutator>::OnAdded(p0 as *mut Selector<Mutator>, p1, p2) },
            Pick: WeightedSelector::<Mutator>::Pick,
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
            WeightOf: WeightedSelector::<Mutator>::WeightOf,
            SetWeight: WeightedSelector::<Mutator>::redline_SetWeight_string_view_f64_96756,
            Params: WeightedSelector::<Mutator>::redline_Params_const_70c56,
        },
    },));

impl WeightedSelector<Mutator> {
    #[inline]
    pub unsafe fn redline_dtor_96247(this: *mut Self) {
        vector_f64::__Cr_dtor_6810b(&raw mut (*this).weights_);
        vector_Mutator_ptr::__Cr_dtor_6810b(&raw mut (*this).candidates_);
        vector_pair_string_f64::__Cr_dtor_b8547(&raw mut (*this).overrides_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kind_);
        Selector::<Mutator>::redline_dtor_f0fc3(this as *mut Selector<Mutator>);
    }

    #[inline]
    pub unsafe fn redline_ctor_string_vector_pair_string_f64_dd828(
        this: *mut Self,
        kind: *mut basic_string<i8>,
        overrides: *mut vector_pair_string_f64,
    ) {
        *(this as *mut Selector<Mutator>) = Selector::<Mutator>::redline_new_b504b();
        (*this).base.vptr = &raw const WeightedSelector_Mutator_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::__Cr_new_T_8c437(overrides);
        (*this).candidates_ = vector_Mutator_ptr::new();
        (*this).weights_ = vector_f64::new();
    }

    #[inline]
    pub unsafe fn redline_name_const_7b7f2(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        *WeightedSelector_kName.p()
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        vector_Mutator_ptr::__Cr_op_assign_T_d372b(&raw mut (*this).candidates_, candidates);
        vector_f64::__Cr_clear_b473f(&raw mut (*this).weights_);
        vector_f64::__Cr_reserve_usize_4df19(&raw mut (*this).weights_, vector_Mutator_ptr::size(candidates));
        let mut begin_1 = vector_Mutator_ptr::begin_const(candidates);
        let end_1 = vector_Mutator_ptr::end_const(candidates);
        while !__Cr_op_eq_T_T_1f82b::<*mut Mutator>(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Mutator;
            vector_f64::__Cr_push_back_T_780bf(&raw mut (*this).weights_, Mutator::weight(c));
            __wrap_iter::<*const *mut Mutator>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_f64>(begin_2, end_2) {
            let parts = begin_2.op_deref() as *const pair_const_string_f64;
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, f64>(parts);
            let weight = __Cr_get_T_604_94f2d::<basic_string<i8>, f64>(parts);
            if !Self::redline_SetWeight_string_view_f64_96756(this, <basic_string<i8>>::to_string_view(name), *weight) {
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
        true
    }

    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Mutator>,
    ) -> usize {
        rt::local!(weights, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(weights, vector_Mutator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(candidates) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).weights_, i) <= 0.0 {
                    break 'next;
                }
                if !<__Cr_function_8eaa9<*const Mutator>>::__Cr_call_T_const_a7ced(
                    eligible,
                    *vector_Mutator_ptr::op_index_const(candidates, i),
                ) {
                    break 'next;
                }
                *vector_f64::op_index(weights, i) = *vector_f64::op_index(&raw mut (*this).weights_, i);
                total += *vector_f64::op_index(&raw mut (*this).weights_, i);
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
        for i in 0..vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Mutator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Mutator == candidate {
                return *vector_f64::op_index_const(&raw const (*this).weights_, i);
            }
        }
        0.0
    }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_96756(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                <basic_string<i8>>::to_string_view(Component::name(*vector_Mutator_ptr::op_index(
                    &raw mut (*this).candidates_,
                    i,
                ) as *const Component)),
            ) {
                *vector_f64::op_index(&raw mut (*this).weights_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    #[inline]
    pub unsafe fn redline_Params_const_70c56(ret: *mut JsonObject, this: *const Self) {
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
                *vector_f64::op_index_const(&raw const (*this).weights_, i),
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
        core::mem::forget(_params);
    }
}

pub static WeightedSelector_kName: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"weighted".as_ptr(),
        __size_: 8,
        _of: std::marker::PhantomData,
    });

impl<T: Copy> WeightedSelector<T> {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<ParamSpec> {
                __begin_: &[ParamSpec {
                    name: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"weights".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    type_: param_spec_type::kObject,
                    default_value: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"{}".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                    doc: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables".as_ptr(),
                        __size_: 65,
                        _of: std::marker::PhantomData,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }
}
