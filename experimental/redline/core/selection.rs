// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/selection.cc, experimental/redline/core/selection.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::core_::adaptive_selector::AdaptiveSelector;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::corpus::corpus::RegisterBuiltinSelectors_const_Program;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::generators::RegisterBuiltinSelectors_Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::RegisterBuiltinSelectors_Mutator;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b539b, op_eq};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator, __tree_node_destructor};
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair, pair_string_JsonValue};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, __Cr_vector_pair_string_JsonValue_da383, vector_BigO, vector_FakeComponent_ptr,
    vector_Generator_ptr, vector_Mutator_ptr, vector_ParamSpec, vector_const_Program_ptr, vector_pair_string_f64,
    vector_string,
};
use crate::lib::map::{__Cr_map_a2b55, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::opaque::__value_type;

pub unsafe fn TypeName(type_: ParamSpec_Type) -> *const i8 {
    match type_ {
        param_spec_type::kNumber => return c"number".as_ptr(),
        param_spec_type::kBool => return c"bool".as_ptr(),
        param_spec_type::kString => return c"string".as_ptr(),
        param_spec_type::kObject => return c"object".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn HasType(value: *const JsonValue, type_: ParamSpec_Type) -> bool {
    match type_ {
        param_spec_type::kNumber => return JsonValue::is_number(value),
        param_spec_type::kBool => return JsonValue::is_bool(value),
        param_spec_type::kString => return JsonValue::is_string(value),
        param_spec_type::kObject => return JsonValue::is_object(value),
        _ => {}
    }
    false
}

// --- shared helpers for strategies and registries (selection.cc) --------

/// Checks that `params` is an object whose keys are all declared in `specs`
/// with the declared types. Returns false with a message naming the offender.
pub unsafe fn ValidateParams(
    strategy: basic_string_view<i8, char_traits_i8>,
    params: *const JsonValue,
    specs: *const vector_ParamSpec,
    error: *mut basic_string<i8>,
) -> bool {
    if JsonValue::is_null(params) {
        return true;
    }
    let mut prefix = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"selection strategy '".as_ptr(), {
            <basic_string<i8>>::ctor_string_view_0(t_2.p(), strategy, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut prefix, t_1.live(), c"': ".as_ptr());
    }
    let _prefix = rt::guard(&raw mut prefix);
    if !JsonValue::is_object(params) {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_3.p(),
                &raw const prefix,
                c"\"params\" must be an object".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    let range_1 = JsonValue::as_object(params);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        let value = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
        let mut spec_: *const ParamSpec = std::ptr::null::<ParamSpec>();
        for s in rt::each(vector_ParamSpec::begin_const(specs).__i_, vector_ParamSpec::end_const(specs).__i_) {
            if op_eq_i8_char_traits_i8_1((*s).name, <basic_string<i8>>::to_string_view(key)) {
                spec_ = s;
                break;
            }
        }
        if spec_.is_null() {
            let mut known = vector_string::new();
            let _known = rt::guard(&raw mut known);
            vector_string::__Cr_reserve_usize_4df19(&raw mut known, vector_ParamSpec::size(specs));
            for s in rt::each(vector_ParamSpec::begin_const(specs).__i_, vector_ParamSpec::end_const(specs).__i_) {
                vector_string::emplace_back_string_view_ref_string_view_ref_1091(&raw mut known, &raw const (*s).name);
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, &raw const prefix);
            <basic_string<i8>>::op_add_assign_i8_ptr(error, c"unknown parameter '".as_ptr());
            <basic_string<i8>>::op_add_assign_string_ref(error, key);
            <basic_string<i8>>::op_add_assign(error, 39);
            if vector_string::empty(&raw const known) {
                <basic_string<i8>>::op_add_assign_i8_ptr(error, c" (it takes no parameters)".as_ptr());
            } else {
                <basic_string<i8>>::op_add_assign_i8_ptr(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t_4, basic_string<i8>);
                    JoinNames(t_4.p(), &raw const known);
                    <basic_string<i8>>::op_add_assign_string_ref(error, t_4.live());
                }
                <basic_string<i8>>::op_add_assign(error, b')' as i8);
            }
            return false;
        }
        if !HasType(value, (*spec_).type_) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, &raw const prefix);
            <basic_string<i8>>::op_add_assign_i8_ptr(error, c"parameter '".as_ptr());
            <basic_string<i8>>::op_add_assign_string_ref(error, key);
            <basic_string<i8>>::op_add_assign_i8_ptr(error, c"' must be a ".as_ptr());
            <basic_string<i8>>::op_add_assign_i8_ptr(error, TypeName((*spec_).type_));
            return false;
        }
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}

/// Reads params.weights ({"Name": number, ...}) into `out`. Returns false with
/// a message for a non-object or a non-numeric weight. Names are checked
/// later against the candidates (Initialize).
pub unsafe fn ReadWeightOverrides(
    params: *const JsonValue,
    out: *mut vector_pair_string_f64,
    error: *mut basic_string<i8>,
) -> bool {
    vector_pair_string_f64::__Cr_clear_198a7(out);
    if JsonValue::is_null(params)
        || !JsonValue::Has(
            params,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"weights".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        )
    {
        return true;
    }
    let weights = JsonValue::Get(
        params,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weights".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_object(weights) {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"\"weights\" must be an object of {\"Name\": number}".as_ptr());
        return false;
    }
    let range_1 = JsonValue::as_object(weights);
    let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
    let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let name = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
        let value = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"weight of '".as_ptr(), name);
                        t_2.live()
                    },
                    c"' must be a non-negative number".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        vector_pair_string_f64::emplace_back_string_ref_f64(out, name, &mut JsonValue::as_number(value));
        __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}

pub unsafe fn JoinNames(ret: *mut basic_string<i8>, names: *const vector_string) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    for n in rt::each(vector_string::begin_const(names).__i_, vector_string::end_const(names).__i_) {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c", ".as_ptr());
        }
        <basic_string<i8>>::op_add_assign_string_ref(ret, n);
    }
    core::mem::forget(_out);
}

/// What happened with the last pick, reported back to the strategy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionOutcome {
    pub kind: SelectionOutcome_Kind,
    /// new deterministic edges
    pub interesting: bool,
    pub time_us: usize,
}

impl SelectionOutcome {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: selection_outcome_kind::kNoop, interesting: false, time_us: 0 } }
}

pub type SelectionOutcome_Kind = i32;
pub mod selection_outcome_kind {
    /// the candidate had nothing to do
    pub const kNoop: i32 = 0;
    /// its result was rejected before execution
    pub const kInvalid: i32 = 1;
    pub const kSucceeded: i32 = 2;
    pub const kFailed: i32 = 3;
    pub const kTimedOut: i32 = 4;
    pub const kCrashed: i32 = 5;
}

/// The configured strategy of one selection point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionConfig {
    /// empty: the registry's default
    pub strategy: basic_string<i8>,
    /// object; null when not given
    pub params: JsonValue,
}

impl rt::Destroy for SelectionConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectionConfig) { SelectionConfig::dtor(this) }
}

impl SelectionConfig {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).strategy);
        JsonValue::ctor(&raw mut (*this).params);
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionConfig_ref_e256e(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).strategy, &raw const (*p1).strategy);
        JsonValue::redline_ctor_JsonValue_ref_034e9(&raw mut (*this).params, &raw const (*p1).params);
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionConfig_ref_eab18(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).params, &raw mut (*p1).params);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::redline_op_assign_JsonValue_ref_7f82a(&raw mut (*this).params, &raw mut (*p1).params);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).params);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).strategy);
    }
}

/// A parameter a strategy accepts. Used to validate the configuration and to
/// print the documentation (`redline fuzz --help-config`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamSpec {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub type_: ParamSpec_Type,
    /// as JSON text, for the documentation
    pub default_value: basic_string_view<i8, char_traits_i8>,
    pub doc: basic_string_view<i8, char_traits_i8>,
}

pub type ParamSpec_Type = i32;
pub mod param_spec_type {
    pub const kNumber: i32 = 0;
    pub const kBool: i32 = 1;
    pub const kString: i32 = 2;
    /// free-form object, validated by the strategy itself
    pub const kObject: i32 = 3;
}

/// One strategy instance per selection point. T is Mutator, Generator or
/// Program. Candidates are passed as a vector of pointers whose order is
/// stable (registration order for mutators and generators, insertion order
/// for the corpus); picks are indices into that vector.
///
/// Threading: mutator and generator selectors are shared by all workers and
/// must be stateless between calls or synchronize their own state. Corpus
/// selectors are called with the corpus lock held.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_vtable<T, U = *mut T> {
    pub destroy: unsafe fn(*mut Selector<T>),
    pub delete: unsafe fn(*mut Selector<T>),
    pub name: unsafe fn(*const Selector<T>) -> basic_string_view<i8, char_traits_i8>,
    pub Initialize:
        unsafe fn(*mut Selector<T>, *const __Cr_vector_a38e9<U, allocator<U>>, *mut basic_string<i8>) -> bool,
    pub OnAdded: unsafe fn(*mut Selector<T>, *const __Cr_vector_a38e9<U, allocator<U>>, usize),
    pub Pick: unsafe fn(
        *mut Selector<T>,
        *const __Cr_vector_a38e9<U, allocator<U>>,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut Selector<T>,
        *const __Cr_vector_a38e9<U, allocator<U>>,
        usize,
        *mut Random,
        *const __Cr_function_8eaa9<*const T>,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut Selector<T>, U, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const Selector<T>) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut Selector<T>, *mut Selector<T>),
    pub OnCrashEdges: unsafe fn(*mut Selector<T>, *const vector_BigO),
    pub WeightOf: unsafe fn(*const Selector<T>, *const T) -> f64,
    pub SetWeight: unsafe fn(*mut Selector<T>, basic_string_view<i8, char_traits_i8>, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const Selector<T>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub static Selector_const_Program_VTABLE: rt::Const<(rt::VTable<Selector_vtable<Program, *const Program>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_vtable::<Program, *const Program> {
            destroy: Selector::<Program>::redline_dtor_11644,
            delete: |p0| unsafe {
                Selector::<Program>::redline_dtor_11644(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector::<Program>::Initialize_vector_const_Program_ptr_ref,
            OnAdded: Selector::<Program>::OnAdded_vector_const_Program_ptr_ref,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector::<Program>::PickRelated_vector_const_Program_ptr_ref,
            OnOutcome: Selector::<Program>::OnOutcome_Program_ref,
            WantsHitEdges: Selector::<Program>::redline_WantsHitEdges_const_d26d6,
            AttachSeedStrategy: Selector::<Program>::AttachSeedStrategy_Selector_const_Program_ptr,
            OnCrashEdges: Selector::<Program>::redline_OnCrashEdges_vector_u32_ref_e358b,
            WeightOf: Selector::<Program>::WeightOf_Program_ref,
            SetWeight: Selector::<Program>::redline_SetWeight_string_view_f64_9022e,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector<Program> {
    #[inline]
    pub unsafe fn redline_new_2a1af() -> Self {
        Self {
            vptr: &raw const Selector_const_Program_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn redline_dtor_11644(this: *mut Self) {}

    /// Called once before the first pick with the candidates known at that
    /// time (the corpus may still be empty); strategies validate the
    /// parameters that refer to candidates here (e.g. weight names).
    #[inline]
    pub unsafe fn Initialize_vector_const_Program_ptr_ref(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    /// A candidate was appended (corpus growth).
    #[inline]
    pub unsafe fn OnAdded_vector_const_Program_ptr_ref(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        index: usize,
    ) {
    }

    /// Picks a candidate to go with `anchor` (the splice partner); an anchor
    /// past the end means "exclude nothing". The default picks like Pick()
    /// but never `anchor`.
    #[inline]
    pub unsafe fn PickRelated_vector_const_Program_ptr_ref(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Program>,
    ) -> usize {
        rt::temp!(t_1, __Cr_function_8eaa9<*const Program>);
        ((**(this as *const *const Selector_vtable<Program, *const Program>)).Pick)(this, candidates, rng, {
            <__Cr_function_8eaa9<*const Program>>::__Cr_ctor_Lambda_void_Lambda_647_10501(
                t_1.p(),
                Selector_PickRelated_Lambda::<Program, *const Program> {
                    anchor: &raw mut anchor,
                    candidates,
                    eligible,
                },
            );
            t_1.live()
        })
    }

    /// Feedback for the strategy; the default strategies ignore it.
    #[inline]
    pub unsafe fn OnOutcome_Program_ref(this: *mut Self, picked: *const Program, outcome: *const SelectionOutcome) {}

    /// Corpus strategies only: true if the strategy needs every edge a new
    /// program reaches deterministically (Program::hit_edges), which costs one
    /// extra execution per corpus addition.
    #[inline]
    pub unsafe fn redline_WantsHitEdges_const_d26d6(this: *const Self) -> bool { false }

    /// Corpus strategies only: called on the partner strategy with the seed
    /// strategy, so that the two can share state (e.g. seed ages).
    #[inline]
    pub unsafe fn AttachSeedStrategy_Selector_const_Program_ptr(this: *mut Self, seeds: *mut Self) {}

    /// Corpus strategies only: the edges of a crash that reproduces. Treating
    /// them as already covered steers seeds away from the same crash.
    #[inline]
    pub unsafe fn redline_OnCrashEdges_vector_u32_ref_e358b(this: *mut Self, edges: *const vector_BigO) {}

    /// Static weights, for strategies that have them (the stats tables and
    /// the --mutator-weights/--generator-weights shorthands use these).
    #[inline]
    pub unsafe fn WeightOf_Program_ref(this: *const Self, candidate: *const Program) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_9022e(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        false
    }
}

pub static Selector_FakeComponent_VTABLE: rt::Const<(rt::VTable<Selector_vtable<FakeComponent>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_vtable::<FakeComponent, *mut FakeComponent> {
            destroy: Selector::<FakeComponent>::redline_dtor_627c3,
            delete: |p0| unsafe {
                Selector::<FakeComponent>::redline_dtor_627c3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector::<FakeComponent>::Initialize_vector_FakeComponent_ptr_ref,
            OnAdded: Selector::<FakeComponent>::OnAdded_vector_FakeComponent_ptr_ref,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector::<FakeComponent>::PickRelated_vector_FakeComponent_ptr_ref,
            OnOutcome: Selector::<FakeComponent>::OnOutcome_FakeComponent_ref,
            WantsHitEdges: Selector::<FakeComponent>::redline_WantsHitEdges_const_e26d2,
            AttachSeedStrategy: Selector::<FakeComponent>::AttachSeedStrategy_Selector_FakeComponent_ptr,
            OnCrashEdges: Selector::<FakeComponent>::redline_OnCrashEdges_vector_u32_ref_b12d4,
            WeightOf: Selector::<FakeComponent>::WeightOf_FakeComponent_ref,
            SetWeight: Selector::<FakeComponent>::redline_SetWeight_string_view_f64_8d0cf,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector<FakeComponent> {
    #[inline]
    pub unsafe fn redline_new_d3a0a() -> Self {
        Self {
            vptr: &raw const Selector_FakeComponent_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn redline_dtor_627c3(this: *mut Self) {}

    #[inline]
    pub unsafe fn Initialize_vector_FakeComponent_ptr_ref(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn OnAdded_vector_FakeComponent_ptr_ref(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        index: usize,
    ) {
    }

    #[inline]
    pub unsafe fn PickRelated_vector_FakeComponent_ptr_ref(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const FakeComponent>,
    ) -> usize {
        rt::temp!(t_1, __Cr_function_8eaa9<*const FakeComponent>);
        AdaptiveSelector::<FakeComponent>::Pick_vector_FakeComponent_ptr_ref(
            this as *mut AdaptiveSelector<FakeComponent>,
            candidates,
            rng,
            {
                <__Cr_function_8eaa9<*const FakeComponent>>::__Cr_ctor_Lambda_void_Lambda_647_d503e(
                    t_1.p(),
                    Selector_PickRelated_Lambda::<FakeComponent, *mut FakeComponent> {
                        anchor: &raw mut anchor,
                        candidates,
                        eligible,
                    },
                );
                t_1.live()
            },
        )
    }

    #[inline]
    pub unsafe fn OnOutcome_FakeComponent_ref(
        this: *mut Self,
        picked: *mut FakeComponent,
        outcome: *const SelectionOutcome,
    ) {
    }

    #[inline]
    pub unsafe fn redline_WantsHitEdges_const_e26d2(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn AttachSeedStrategy_Selector_FakeComponent_ptr(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn redline_OnCrashEdges_vector_u32_ref_b12d4(this: *mut Self, edges: *const vector_BigO) {}

    #[inline]
    pub unsafe fn WeightOf_FakeComponent_ref(this: *const Self, candidate: *const FakeComponent) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_8d0cf(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        false
    }
}

pub static Selector_Generator_VTABLE: rt::Const<(rt::VTable<Selector_vtable<Generator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_vtable::<Generator, *mut Generator> {
            destroy: Selector::<Generator>::redline_dtor_c5176,
            delete: |p0| unsafe {
                Selector::<Generator>::redline_dtor_c5176(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector::<Generator>::Initialize_vector_Generator_ptr_ref,
            OnAdded: Selector::<Generator>::OnAdded_vector_Generator_ptr_ref,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector::<Generator>::PickRelated_vector_Generator_ptr_ref,
            OnOutcome: Selector::<Generator>::OnOutcome_Generator_ref,
            WantsHitEdges: Selector::<Generator>::redline_WantsHitEdges_const_3cb7e,
            AttachSeedStrategy: Selector::<Generator>::AttachSeedStrategy_Selector_Generator_ptr,
            OnCrashEdges: Selector::<Generator>::redline_OnCrashEdges_vector_u32_ref_273a4,
            WeightOf: Selector::<Generator>::WeightOf_Generator_ref,
            SetWeight: Selector::<Generator>::redline_SetWeight_string_view_f64_60d47,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector<Generator> {
    #[inline]
    pub unsafe fn redline_new_facb4() -> Self {
        Self { vptr: &raw const Selector_Generator_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn redline_dtor_c5176(this: *mut Self) {}

    #[inline]
    pub unsafe fn Initialize_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn OnAdded_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        index: usize,
    ) {
    }

    #[inline]
    pub unsafe fn PickRelated_vector_Generator_ptr_ref(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Generator>,
    ) -> usize {
        rt::temp!(t_1, __Cr_function_8eaa9<*const Generator>);
        ((**(this as *const *const Selector_vtable<Generator>)).Pick)(this, candidates, rng, {
            <__Cr_function_8eaa9<*const Generator>>::__Cr_ctor_Lambda_void_Lambda_647_d69d4(
                t_1.p(),
                Selector_PickRelated_Lambda::<Generator, *mut Generator> {
                    anchor: &raw mut anchor,
                    candidates,
                    eligible,
                },
            );
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn OnOutcome_Generator_ref(this: *mut Self, picked: *mut Generator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn redline_WantsHitEdges_const_3cb7e(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn AttachSeedStrategy_Selector_Generator_ptr(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn redline_OnCrashEdges_vector_u32_ref_273a4(this: *mut Self, edges: *const vector_BigO) {}

    #[inline]
    pub unsafe fn WeightOf_Generator_ref(this: *const Self, candidate: *const Generator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_60d47(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        false
    }
}

pub static Selector_Mutator_VTABLE: rt::Const<(rt::VTable<Selector_vtable<Mutator>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Selector_vtable::<Mutator, *mut Mutator> {
        destroy: Selector::<Mutator>::redline_dtor_f0fc3,
        delete: |p0| unsafe {
            Selector::<Mutator>::redline_dtor_f0fc3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| rt::pure_virtual(),
        Initialize: Selector::<Mutator>::Initialize,
        OnAdded: Selector::<Mutator>::OnAdded,
        Pick: |p0, p1, p2, p3| rt::pure_virtual(),
        PickRelated: Selector::<Mutator>::PickRelated,
        OnOutcome: Selector::<Mutator>::OnOutcome,
        WantsHitEdges: Selector::<Mutator>::redline_WantsHitEdges_const_e91c5,
        AttachSeedStrategy: Selector::<Mutator>::AttachSeedStrategy,
        OnCrashEdges: Selector::<Mutator>::redline_OnCrashEdges_vector_u32_ref_038bd,
        WeightOf: Selector::<Mutator>::WeightOf,
        SetWeight: Selector::<Mutator>::redline_SetWeight_string_view_f64_7ccef,
        Params: |p0, p1| rt::pure_virtual(),
    },
},));

impl Selector<Mutator> {
    #[inline]
    pub unsafe fn redline_new_b504b() -> Self {
        Self { vptr: &raw const Selector_Mutator_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn redline_dtor_f0fc3(this: *mut Self) {}

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        error: *mut basic_string<i8>,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_Mutator_ptr, index: usize) {}

    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_8eaa9<*const Mutator>,
    ) -> usize {
        rt::temp!(t_1, __Cr_function_8eaa9<*const Mutator>);
        ((**(this as *const *const Selector_vtable<Mutator>)).Pick)(this, candidates, rng, {
            <__Cr_function_8eaa9<*const Mutator>>::__Cr_ctor_Lambda_void_Lambda_647_2f857(
                t_1.p(),
                Selector_PickRelated_Lambda::<Mutator, *mut Mutator> { anchor: &raw mut anchor, candidates, eligible },
            );
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn OnOutcome(this: *mut Self, picked: *mut Mutator, outcome: *const SelectionOutcome) {}

    #[inline]
    pub unsafe fn redline_WantsHitEdges_const_e91c5(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Self) {}

    #[inline]
    pub unsafe fn redline_OnCrashEdges_vector_u32_ref_038bd(this: *mut Self, edges: *const vector_BigO) {}

    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Mutator) -> f64 { 1.0 }

    #[inline]
    pub unsafe fn redline_SetWeight_string_view_f64_7ccef(
        this: *mut Self,
        candidate_name: basic_string_view<i8, char_traits_i8>,
        weight: f64,
    ) -> bool {
        false
    }
}

pub const kNoChoice: usize = usize::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_PickRelated_Lambda<T, U = *mut T> {
    pub anchor: *mut usize,
    pub candidates: *const __Cr_vector_a38e9<U, allocator<U>>,
    pub eligible: *const __Cr_function_8eaa9<*const T>,
}

impl Selector_PickRelated_Lambda<Program, *const Program> {
    #[inline]
    pub unsafe fn call_Program_ref(this: *const Self, c: *const Program) -> bool {
        (*(*this).anchor >= vector_const_Program_ptr::size((*this).candidates)
            || c != *vector_const_Program_ptr::op_index_const((*this).candidates, *(*this).anchor))
            && <__Cr_function_8eaa9<*const Program>>::__Cr_call_T_const_a7ced((*this).eligible, c)
    }
}

impl<T: Copy> Selector_PickRelated_Lambda<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const T) -> bool {
        (*(*this).anchor >= __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size((*this).candidates)
            || c != *__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::op_index_const((*this).candidates, *(*this).anchor)
                as *const T)
            && <__Cr_function_8eaa9<*const T>>::__Cr_call_T_const_a7ced((*this).eligible, c)
    }
}

/// Name -> factory. One registry per candidate type; the built-in strategies
/// are registered by RegisterBuiltinSelectors<T>() (defined next to the
/// strategies: corpus.cc, mutators.cc, generators.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry<T> {
    pub entries_: __Cr_map_a2b55<
        basic_string<i8>,
        SelectorRegistry_Entry<T>,
        __Cr_less_755af<basic_string<i8>>,
        allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
    >,
    pub default_: basic_string<i8>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SelectorRegistry<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::ctor(&raw mut (*this).entries_);
        <basic_string<i8>>::ctor(&raw mut (*this).default_);
    }

    #[inline]
    pub unsafe fn Register(this: *mut Self, entry: *mut SelectorRegistry_Entry<T>)
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::emplace_string_ref_Entry_ref_1185(&raw mut (*this).entries_, &raw mut (*entry).name, entry);
    }

    /// The strategy used when the configuration names none.
    #[inline]
    pub unsafe fn SetDefault(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).default_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).default_ }

    /// Validates `config` (strategy name, parameter names and types) and
    /// builds the selector. On error returns nullptr and sets *error.
    pub unsafe fn Create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut basic_string<i8>,
    ) -> __Cr_unique_ptr_3dab3<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>
    where
        __Cr_unique_ptr_3dab3<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>: rt::Destroy,
    {
        let name: *const basic_string<i8> = if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*config).strategy)
        {
            &raw const (*this).default_
        } else {
            &raw const (*config).strategy
        };
        let found = __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::__Cr_find_string_ref_const_053df(&raw const (*this).entries_, name);
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(
            found,
            __Cr_map_a2b55::<
                basic_string<i8>,
                SelectorRegistry_Entry<T>,
                __Cr_less_755af<basic_string<i8>>,
                allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
            >::end_const::<
                __Cr___tree_node_c55ed<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                >,
            >(&raw const (*this).entries_),
        ) {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_6, vector_string);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_4.p(),
                                            c"unknown selection strategy '".as_ptr(),
                                            name,
                                        );
                                        t_4.live()
                                    },
                                    c"' (known: ".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                JoinNames(t_5.p(), {
                                    Self::Names(t_6.p(), this);
                                    t_6.live()
                                });
                                t_5.live()
                            },
                        );
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return __Cr_unique_ptr_3dab3::<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>::new_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if !ValidateParams(
            <basic_string<i8>>::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >::__Cr_op_arrow_const_d574b(&raw const found))
            .second
            .params,
            error,
        ) {
            return __Cr_unique_ptr_3dab3::<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>::new_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let mut selector: __Cr_unique_ptr_3dab3<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>> =
            rt::known(
                (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                            pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        >,
                    >,
                >::__Cr_op_arrow_const_d574b(&raw const found))
                .second
                .factory,
            )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if op_eq::<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>(selector, std::ptr::null_mut::<rt::c_void>())
            && !<basic_string<i8>>::__Cr_empty_const_672c8(error)
        {
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_7.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_8.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c"selection strategy '".as_ptr(), name);
                                t_9.live()
                            },
                            c"': ".as_ptr(),
                        );
                        t_8.live()
                    },
                    error,
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_7.live());
            }
        }
        core::mem::forget(_selector);
        selector
    }

    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_4df19(
            ret,
            __Cr_map_a2b55::<
                basic_string<i8>,
                SelectorRegistry_Entry<T>,
                __Cr_less_755af<basic_string<i8>>,
                allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
            >::size(&raw const (*this).entries_),
        );
        let mut begin_1 = __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::begin_const::<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(&raw const (*this).entries_);
        let end_1 = __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::end_const::<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(&raw const (*this).entries_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(begin_1, end_1)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, SelectorRegistry_Entry<T>>(parts);
            vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_names);
    }

    /// Documentation of all strategies and their parameters.
    pub unsafe fn Help(
        ret: *mut basic_string<i8>,
        this: *const Self,
        point_name: basic_string_view<i8, char_traits_i8>,
    ) {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"  ".as_ptr(), {
                                <basic_string<i8>>::ctor_string_view_0(t_4.p(), point_name, rt::zeroed!(allocator<i8>));
                                t_4.live()
                            });
                            t_3.live()
                        },
                        c" (default: ".as_ptr(),
                    );
                    t_2.live()
                },
                &raw const (*this).default_,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c")\n".as_ptr());
        }
        let _out = rt::guard(ret);
        let mut begin_1 = __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::begin_const::<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(&raw const (*this).entries_);
        let end_1 = __Cr_map_a2b55::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr_less_755af<basic_string<i8>>,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::end_const::<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(&raw const (*this).entries_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            SelectorRegistry_Entry<T>,
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >(begin_1, end_1)
        {
            let parts = __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, SelectorRegistry_Entry<T>>(parts);
            let entry = __Cr_get_T_604_94f2d::<basic_string<i8>, SelectorRegistry_Entry<T>>(parts);
            {
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_6.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_7.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(t_8.p(), c"    ".as_ptr(), name);
                                        t_8.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_7.live()
                            },
                            &raw const (*entry).doc,
                        );
                        t_6.live()
                    },
                    c"\n".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
            }
            for p in rt::each(
                vector_ParamSpec::begin_const(&raw const (*entry).params).__i_,
                vector_ParamSpec::end_const(&raw const (*entry).params).__i_,
            ) {
                {
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_9.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_10.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_11.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_12.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_13.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                                                t_14.p(),
                                                                c"      ".as_ptr(),
                                                                {
                                                                    <basic_string<i8>>::ctor_string_view_0(
                                                                        t_15.p(),
                                                                        (*p).name,
                                                                        rt::zeroed!(allocator<i8>),
                                                                    );
                                                                    t_15.live()
                                                                },
                                                            );
                                                            t_14.live()
                                                        },
                                                        c" = ".as_ptr(),
                                                    );
                                                    t_13.live()
                                                },
                                                {
                                                    <basic_string<i8>>::ctor_string_view_0(
                                                        t_16.p(),
                                                        (*p).default_value,
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_16.live()
                                                },
                                            );
                                            t_12.live()
                                        },
                                        c"  ".as_ptr(),
                                    );
                                    t_11.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_string_view_0(
                                        t_17.p(),
                                        (*p).doc,
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_17.live()
                                },
                            );
                            t_10.live()
                        },
                        c"\n".as_ptr(),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_9.live());
                }
            }
            __map_const_iterator::<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Entry<T> {
    pub name: basic_string<i8>,
    pub doc: basic_string<i8>,
    pub params: vector_ParamSpec,
    pub factory: Option<
        unsafe fn(
            *const JsonValue,
            *mut basic_string<i8>,
        ) -> __Cr_unique_ptr_3dab3<Selector<T>, __Cr_default_delete_b7b17<Selector<T>>>,
    >,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for SelectorRegistry_Entry<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistry_Entry<T>) { SelectorRegistry_Entry::<T>::dtor(this) }
}

impl<T: Copy> SelectorRegistry_Entry<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).doc, &raw mut (*p1).doc);
        (*this).params = vector_ParamSpec::__Cr_new_T_8c437(&raw mut (*p1).params);
        (*this).factory = (*p1).factory;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ParamSpec::__Cr_dtor_6810b(&raw mut (*this).params);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).doc);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
    }
}

impl SelectorRegistry<Program> {
    // --- template definitions ---------------------------------------------------

    pub unsafe fn redline_Instance_c61e6() -> *mut Self {
        if SelectorRegistry_const_Program_Instance_registry_guard.begin() {
            *SelectorRegistry_const_Program_Instance_registry.p() =
                SelectorRegistry_Instance_Lambda::<Program>::redline_call_const_317c2(
                    &SelectorRegistry_Instance_Lambda::<Program> { _empty: 0, _of: std::marker::PhantomData },
                );
            SelectorRegistry_const_Program_Instance_registry_guard.end();
        }
        *SelectorRegistry_const_Program_Instance_registry.p()
    }
}

impl SelectorRegistry<Generator> {
    pub unsafe fn redline_Instance_e18e8() -> *mut Self {
        if SelectorRegistry_Generator_Instance_registry_guard.begin() {
            *SelectorRegistry_Generator_Instance_registry.p() =
                SelectorRegistry_Instance_Lambda::<Generator>::redline_call_const_9ae60(
                    &SelectorRegistry_Instance_Lambda::<Generator> { _empty: 0, _of: std::marker::PhantomData },
                );
            SelectorRegistry_Generator_Instance_registry_guard.end();
        }
        *SelectorRegistry_Generator_Instance_registry.p()
    }
}

impl SelectorRegistry<Mutator> {
    pub unsafe fn redline_Instance_e0fbf() -> *mut Self {
        if SelectorRegistry_Mutator_Instance_registry_guard.begin() {
            *SelectorRegistry_Mutator_Instance_registry.p() =
                SelectorRegistry_Instance_Lambda::<Mutator>::redline_call_const_053b8(
                    &SelectorRegistry_Instance_Lambda::<Mutator> { _empty: 0, _of: std::marker::PhantomData },
                );
            SelectorRegistry_Mutator_Instance_registry_guard.end();
        }
        *SelectorRegistry_Mutator_Instance_registry.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Instance_Lambda<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl SelectorRegistry_Instance_Lambda<Program> {
    #[inline]
    pub unsafe fn redline_call_const_317c2(this: *const Self) -> *mut SelectorRegistry<Program> {
        let r = rt::operator_new(size_of::<SelectorRegistry<Program>>()) as *mut SelectorRegistry<Program>;
        *r = rt::zeroed!(SelectorRegistry<Program>);
        SelectorRegistry::<Program>::ctor(r);
        RegisterBuiltinSelectors_const_Program(r);
        r
    }
}

impl SelectorRegistry_Instance_Lambda<Generator> {
    #[inline]
    pub unsafe fn redline_call_const_9ae60(this: *const Self) -> *mut SelectorRegistry<Generator> {
        let r = rt::operator_new(size_of::<SelectorRegistry<Generator>>()) as *mut SelectorRegistry<Generator>;
        *r = rt::zeroed!(SelectorRegistry<Generator>);
        SelectorRegistry::<Generator>::ctor(r);
        RegisterBuiltinSelectors_Generator(r);
        r
    }
}

impl SelectorRegistry_Instance_Lambda<Mutator> {
    #[inline]
    pub unsafe fn redline_call_const_053b8(this: *const Self) -> *mut SelectorRegistry<Mutator> {
        let r = rt::operator_new(size_of::<SelectorRegistry<Mutator>>()) as *mut SelectorRegistry<Mutator>;
        *r = rt::zeroed!(SelectorRegistry<Mutator>);
        SelectorRegistry::<Mutator>::ctor(r);
        RegisterBuiltinSelectors_Mutator(r);
        r
    }
}

pub static SelectorRegistry_const_Program_Instance_registry: rt::Global<*mut SelectorRegistry<Program>> =
    rt::Global::zeroed();

pub static SelectorRegistry_Generator_Instance_registry: rt::Global<*mut SelectorRegistry<Generator>> =
    rt::Global::zeroed();

pub static SelectorRegistry_Mutator_Instance_registry: rt::Global<*mut SelectorRegistry<Mutator>> =
    rt::Global::zeroed();

pub static SelectorRegistry_Mutator_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static SelectorRegistry_Generator_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static SelectorRegistry_const_Program_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();
