// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/weighted_selector.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::copies::lib::__functional::function::{__Cr_function_fn_46bab, __Cr_function_fn_fcf10};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Generator_ptr_ptr, __wrap_iter_const_Mutator_ptr_ptr,
    op_eq___wrap_iter_const_Generator_ptr_ptr_ref, op_eq___wrap_iter_const_Mutator_ptr_ptr_ref,
    op_eq___wrap_iter_pair_string_f64_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::{get_0_string_f64, get_1_string_f64};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Generator_ptr, vector_Mutator_ptr, vector_ParamSpec,
};
use crate::experimental::redline::copies::lib::initializer_list::initializer_list_ParamSpec;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    ParamSpec, SelectionOutcome, Selector_Generator, Selector_Mutator, param_spec_type,
};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_string_f64_ptr;
use crate::src::copies::lib::__utility::pair::pair_string_f64;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_pair_string_f64, vector_u32};

// The default strategy for mutators and generators: one weighted random draw
// among the eligible candidates ("flat but configurable"). Every candidate
// starts with its built-in weight (T::weight()); the `weights` parameter
// overrides them by name, 0 disables a candidate. Feedback is ignored.
//
// This is Redline's historical pick, kept draw-for-draw identical: the
// weights are laid out in candidate order, non-eligible candidates get 0,
// and one Random::Weighted() call chooses.
//
// T must provide `const std::string& name() const` and `double weight() const`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector_Generator {
    pub base: Selector_Generator,
    pub kind_: string,
    pub overrides_: vector_pair_string_f64,
    pub candidates_: vector_Generator_ptr,
    pub weights_: vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector_Generator_vtable {
    pub destroy: unsafe fn(*mut WeightedSelector_Generator),
    pub delete: unsafe fn(*mut WeightedSelector_Generator),
    pub name: unsafe fn(*const WeightedSelector_Generator) -> string_view,
    pub Initialize: unsafe fn(*mut WeightedSelector_Generator, *const vector_Generator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut WeightedSelector_Generator, *const vector_Generator_ptr, usize),
    pub Pick: unsafe fn(
        *mut WeightedSelector_Generator,
        *const vector_Generator_ptr,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut WeightedSelector_Generator,
        *const vector_Generator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut WeightedSelector_Generator, *mut Generator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const WeightedSelector_Generator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut WeightedSelector_Generator, *mut Selector_Generator),
    pub OnCrashEdges: unsafe fn(*mut WeightedSelector_Generator, *const vector_u32),
    pub WeightOf: unsafe fn(*const WeightedSelector_Generator, *const Generator) -> f64,
    pub SetWeight: unsafe fn(*mut WeightedSelector_Generator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const WeightedSelector_Generator),
}

pub static WeightedSelector_Generator_VTABLE: rt::Const<(rt::VTable<WeightedSelector_Generator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelector_Generator_vtable {
            destroy: WeightedSelector_Generator::dtor,
            delete: |p0| unsafe {
                WeightedSelector_Generator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector_Generator::name,
            Initialize: WeightedSelector_Generator::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector_Generator::OnAdded(p0 as *mut Selector_Generator, p1, p2) },
            Pick: WeightedSelector_Generator::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector_Generator::PickRelated(p0 as *mut Selector_Generator, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe { Selector_Generator::OnOutcome(p0 as *mut Selector_Generator, p1, p2) },
            WantsHitEdges: |p0| unsafe { Selector_Generator::WantsHitEdges(p0 as *const Selector_Generator) },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector_Generator::AttachSeedStrategy(p0 as *mut Selector_Generator, p1)
            },
            OnCrashEdges: |p0, p1| unsafe { Selector_Generator::OnCrashEdges(p0 as *mut Selector_Generator, p1) },
            WeightOf: WeightedSelector_Generator::WeightOf,
            SetWeight: WeightedSelector_Generator::SetWeight,
            Params: WeightedSelector_Generator::Params,
        },
    },));

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_f64::dtor(&raw mut (*this).weights_);
        vector_Generator_ptr::dtor(&raw mut (*this).candidates_);
        vector_pair_string_f64::dtor(&raw mut (*this).overrides_);
        string::dtor(&raw mut (*this).kind_);
        Selector_Generator::dtor(this as *mut Selector_Generator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector_Mutator {
    pub base: Selector_Mutator,
    pub kind_: string,
    pub overrides_: vector_pair_string_f64,
    pub candidates_: vector_Mutator_ptr,
    pub weights_: vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeightedSelector_Mutator_vtable {
    pub destroy: unsafe fn(*mut WeightedSelector_Mutator),
    pub delete: unsafe fn(*mut WeightedSelector_Mutator),
    pub name: unsafe fn(*const WeightedSelector_Mutator) -> string_view,
    pub Initialize: unsafe fn(*mut WeightedSelector_Mutator, *const vector_Mutator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut WeightedSelector_Mutator, *const vector_Mutator_ptr, usize),
    pub Pick: unsafe fn(
        *mut WeightedSelector_Mutator,
        *const vector_Mutator_ptr,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut WeightedSelector_Mutator,
        *const vector_Mutator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut WeightedSelector_Mutator, *mut Mutator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const WeightedSelector_Mutator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut WeightedSelector_Mutator, *mut Selector_Mutator),
    pub OnCrashEdges: unsafe fn(*mut WeightedSelector_Mutator, *const vector_u32),
    pub WeightOf: unsafe fn(*const WeightedSelector_Mutator, *const Mutator) -> f64,
    pub SetWeight: unsafe fn(*mut WeightedSelector_Mutator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const WeightedSelector_Mutator),
}

pub static WeightedSelector_Mutator_VTABLE: rt::Const<(rt::VTable<WeightedSelector_Mutator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeightedSelector_Mutator_vtable {
            destroy: WeightedSelector_Mutator::dtor,
            delete: |p0| unsafe {
                WeightedSelector_Mutator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: WeightedSelector_Mutator::name,
            Initialize: WeightedSelector_Mutator::Initialize,
            OnAdded: |p0, p1, p2| unsafe { Selector_Mutator::OnAdded(p0 as *mut Selector_Mutator, p1, p2) },
            Pick: WeightedSelector_Mutator::Pick,
            PickRelated: |p0, p1, p2, p3, p4| unsafe {
                Selector_Mutator::PickRelated(p0 as *mut Selector_Mutator, p1, p2, p3, p4)
            },
            OnOutcome: |p0, p1, p2| unsafe { Selector_Mutator::OnOutcome(p0 as *mut Selector_Mutator, p1, p2) },
            WantsHitEdges: |p0| unsafe { Selector_Mutator::WantsHitEdges(p0 as *const Selector_Mutator) },
            AttachSeedStrategy: |p0, p1| unsafe {
                Selector_Mutator::AttachSeedStrategy(p0 as *mut Selector_Mutator, p1)
            },
            OnCrashEdges: |p0, p1| unsafe { Selector_Mutator::OnCrashEdges(p0 as *mut Selector_Mutator, p1) },
            WeightOf: WeightedSelector_Mutator::WeightOf,
            SetWeight: WeightedSelector_Mutator::SetWeight,
            Params: WeightedSelector_Mutator::Params,
        },
    },));

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_f64::dtor(&raw mut (*this).weights_);
        vector_Mutator_ptr::dtor(&raw mut (*this).candidates_);
        vector_pair_string_f64::dtor(&raw mut (*this).overrides_);
        string::dtor(&raw mut (*this).kind_);
        Selector_Mutator::dtor(this as *mut Selector_Mutator);
    }
}

pub static WeightedSelector_Generator_kName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"weighted".as_ptr(), __size_: 8 });

pub static WeightedSelector_Mutator_kName: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"weighted".as_ptr(), __size_: 8 });

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::ctor_initializer_list_ParamSpec(
            ret,
            initializer_list_ParamSpec {
                __begin_: &[ParamSpec {
                    name: string_view { __data_: c"weights".as_ptr(), __size_: 7 },
                    type_: param_spec_type::kObject,
                    default_value: string_view { __data_: c"{}".as_ptr(), __size_: 2 },
                    doc: string_view {
                        __data_: c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables".as_ptr(),
                        __size_: 65,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn Specs(ret: *mut vector_ParamSpec) {
        vector_ParamSpec::ctor_initializer_list_ParamSpec(
            ret,
            initializer_list_ParamSpec {
                __begin_: &[ParamSpec {
                    name: string_view { __data_: c"weights".as_ptr(), __size_: 7 },
                    type_: param_spec_type::kObject,
                    default_value: string_view { __data_: c"{}".as_ptr(), __size_: 2 },
                    doc: string_view {
                        __data_: c"{\"Name\": number, ...}: overrides the built-in weights, 0 disables".as_ptr(),
                        __size_: 65,
                    },
                }] as *const [ParamSpec; 1] as *const ParamSpec,
                __size_: 1,
            },
        );
    }
}

impl WeightedSelector_Generator {
    // `kind` names the candidates in error messages ("mutator", "generator").
    #[inline]
    pub unsafe fn ctor(this: *mut Self, kind: *mut string, overrides: *mut vector_pair_string_f64) {
        *(this as *mut Selector_Generator) = Selector_Generator::new();
        (*this).base.vptr = &raw const WeightedSelector_Generator_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::new_vector_pair_string_f64_ref(overrides);
        (*this).candidates_ = vector_Generator_ptr::new();
        (*this).weights_ = vector_f64::new();
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, kind: *mut string, overrides: *mut vector_pair_string_f64) {
        *(this as *mut Selector_Mutator) = Selector_Mutator::new();
        (*this).base.vptr = &raw const WeightedSelector_Mutator_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).kind_, kind);
        (*this).overrides_ = vector_pair_string_f64::new_vector_pair_string_f64_ref(overrides);
        (*this).candidates_ = vector_Mutator_ptr::new();
        (*this).weights_ = vector_f64::new();
    }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *WeightedSelector_Generator_kName.p() }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { *WeightedSelector_Mutator_kName.p() }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Generator_ptr, error: *mut string) -> bool {
        vector_Generator_ptr::op_assign(&raw mut (*this).candidates_, candidates);
        vector_f64::clear(&raw mut (*this).weights_);
        vector_f64::reserve(&raw mut (*this).weights_, vector_Generator_ptr::size(candidates));
        let mut begin_1 = vector_Generator_ptr::begin_const(candidates);
        let end_1 = vector_Generator_ptr::end_const(candidates);
        while !op_eq___wrap_iter_const_Generator_ptr_ptr_ref(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Generator;
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).weights_, &mut Generator::weight(c));
            __wrap_iter_const_Generator_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !op_eq___wrap_iter_pair_string_f64_ptr_ref(begin_2, end_2) {
            let parts: *const pair_string_f64 = begin_2.op_deref();
            let name: *const string = get_0_string_f64(parts);
            let weight: *const f64 = get_1_string_f64(parts);
            if !Self::SetWeight(this, string::to_string_view(name), *weight) {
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
        true
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Mutator_ptr, error: *mut string) -> bool {
        vector_Mutator_ptr::op_assign(&raw mut (*this).candidates_, candidates);
        vector_f64::clear(&raw mut (*this).weights_);
        vector_f64::reserve(&raw mut (*this).weights_, vector_Mutator_ptr::size(candidates));
        let mut begin_1 = vector_Mutator_ptr::begin_const(candidates);
        let end_1 = vector_Mutator_ptr::end_const(candidates);
        while !op_eq___wrap_iter_const_Mutator_ptr_ptr_ref(begin_1, end_1) {
            let c = *begin_1.op_deref() as *const Mutator;
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).weights_, &mut Mutator::weight(c));
            __wrap_iter_const_Mutator_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = vector_pair_string_f64::begin(&raw mut (*this).overrides_);
        let end_2 = vector_pair_string_f64::end(&raw mut (*this).overrides_);
        while !op_eq___wrap_iter_pair_string_f64_ptr_ref(begin_2, end_2) {
            let parts: *const pair_string_f64 = begin_2.op_deref();
            let name: *const string = get_0_string_f64(parts);
            let weight: *const f64 = get_1_string_f64(parts);
            if !Self::SetWeight(this, string::to_string_view(name), *weight) {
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
        true
    }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_fcf10,
    ) -> usize {
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_f64_ref(&raw mut weights, vector_Generator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(&raw mut weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(candidates) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).weights_, i) <= 0.0 {
                    break 'next;
                }
                if !__Cr_function_fn_fcf10::call(eligible, *vector_Generator_ptr::op_index_const(candidates, i)) {
                    break 'next;
                }
                *vector_f64::op_index(&raw mut weights, i) = *vector_f64::op_index(&raw mut (*this).weights_, i);
                total += *vector_f64::op_index(&raw mut (*this).weights_, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return Selector_Generator::kNoChoice;
        }
        Random::Weighted(rng, &raw const weights)
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn Pick(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_46bab,
    ) -> usize {
        let mut weights = rt::room!(vector_f64);
        vector_f64::ctor_f64_ref(&raw mut weights, vector_Mutator_ptr::size(candidates), &0.0);
        let _weights = rt::guard(&raw mut weights);
        let mut total: f64 = 0.0;
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(candidates) {
            'next: {
                if *vector_f64::op_index(&raw mut (*this).weights_, i) <= 0.0 {
                    break 'next;
                }
                if !__Cr_function_fn_46bab::call(eligible, *vector_Mutator_ptr::op_index_const(candidates, i)) {
                    break 'next;
                }
                *vector_f64::op_index(&raw mut weights, i) = *vector_f64::op_index(&raw mut (*this).weights_, i);
                total += *vector_f64::op_index(&raw mut (*this).weights_, i);
            }
            i = i.wrapping_add(1);
        }
        if total <= 0.0 {
            return Selector_Mutator::kNoChoice;
        }
        Random::Weighted(rng, &raw const weights)
    }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Generator) -> f64 {
        for i in 0..vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Generator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Generator == candidate
            {
                return *vector_f64::op_index_const(&raw const (*this).weights_, i);
            }
        }
        0.0
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Mutator) -> f64 {
        for i in 0..vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if *vector_Mutator_ptr::op_index_const(&raw const (*this).candidates_, i) as *const Mutator == candidate {
                return *vector_f64::op_index_const(&raw const (*this).weights_, i);
            }
        }
        0.0
    }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector_Generator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                string::to_string_view(Component::name(
                    *vector_Generator_ptr::op_index(&raw mut (*this).candidates_, i) as *const Component,
                )),
            ) {
                *vector_f64::op_index(&raw mut (*this).weights_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool {
        let mut i: usize = 0;
        while i < vector_Mutator_ptr::size(&raw const (*this).candidates_) {
            if op_eq_i8_char_traits_i8_1(
                candidate_name,
                string::to_string_view(Component::name(
                    *vector_Mutator_ptr::op_index(&raw mut (*this).candidates_, i) as *const Component
                )),
            ) {
                *vector_f64::op_index(&raw mut (*this).weights_, i) = weight;
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl WeightedSelector_Generator {
    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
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
                *vector_f64::op_index_const(&raw const (*this).weights_, i),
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
        _params.forget();
    }
}

impl WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn Params(ret: *mut JsonObject, this: *const Self) {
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
                *vector_f64::op_index_const(&raw const (*this).weights_, i),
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
        _params.forget();
    }
}
