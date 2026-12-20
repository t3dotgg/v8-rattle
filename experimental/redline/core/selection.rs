// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/selection.cc, experimental/redline/core/selection.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__functional::function::{
    __Cr_function_fn_46bab, __Cr_function_fn_76416, __Cr_function_fn_8027d, __Cr_function_fn_fcf10,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_string_JsonValue_ptr, op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    op_eq_Selector_Mutator_7c4b, op_eq_ceca, op_eq_e648, unique_ptr_Selector_Generator, unique_ptr_Selector_Mutator,
    unique_ptr_Selector_const_Program,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_6adb5,
    __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_77c53,
    __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_a3e08,
    __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_574b2,
    __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_9b946,
    __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_f30b9, __Cr_pair_const_string_Entry_2a43b,
    __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78, get_0_string_JsonValue,
    get_1_string_JsonValue, pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_FakeComponent_ptr, vector_Generator_ptr, vector_Mutator_ptr, vector_ParamSpec, vector_const_Program_ptr,
    vector_pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::map::{
    __Cr_map_string_Entry_6911d, __Cr_map_string_Entry_97a73, __Cr_map_string_Entry_a6503, __map_const_iterator_5da5,
    __map_const_iterator_6339, __map_const_iterator_bdb0, op_eq___map_const_iterator_5da5_ref,
    op_eq___map_const_iterator_6339_ref, op_eq___map_const_iterator_bdb0_ref, op_ne___map_const_iterator_5da5_ref,
    op_ne___map_const_iterator_6339_ref, op_ne___map_const_iterator_bdb0_ref,
};
use crate::experimental::redline::core_::adaptive_selector::AdaptiveSelector_FakeComponent;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::corpus::corpus::RegisterBuiltinSelectors_const_Program;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::generators::RegisterBuiltinSelectors_Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::RegisterBuiltinSelectors_Mutator;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::{vector_pair_string_f64, vector_u32};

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

pub unsafe fn ValidateParams(
    strategy: string_view,
    params: *const JsonValue,
    specs: *const vector_ParamSpec,
    error: *mut string,
) -> bool {
    if JsonValue::is_null(params) {
        return true;
    }
    let mut prefix = rt::room!(string);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"selection strategy '".as_ptr(), {
            string::ctor_string_view_0(t_2.p(), strategy, rt::zeroed!(allocator_i8));
            t_2.live()
        });
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut prefix, t_1.live(), c"': ".as_ptr());
    }
    let _prefix = rt::guard(&raw mut prefix);
    if !JsonValue::is_object(params) {
        {
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_3.p(),
                &raw const prefix,
                c"\"params\" must be an object".as_ptr(),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_3.live())
        };
        return false;
    }
    let range_1: *const vector_pair_string_JsonValue = JsonValue::as_object(params);
    let mut begin_1 = vector_pair_string_JsonValue::begin(range_1);
    let end_1 = vector_pair_string_JsonValue::end_const(range_1);
    while !op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref(begin_1, end_1) {
        let parts: *const pair_string_JsonValue = begin_1.op_deref();
        let key: *const string = get_0_string_JsonValue(parts);
        let value: *const JsonValue = get_1_string_JsonValue(parts);
        let mut spec_: *const ParamSpec = std::ptr::null::<ParamSpec>();
        for s in rt::each(vector_ParamSpec::begin(specs).__i_, vector_ParamSpec::end(specs).__i_) {
            if op_eq_i8_char_traits_i8_1((*s).name, string::to_string_view(key)) {
                spec_ = s;
                break;
            }
        }
        if spec_.is_null() {
            let mut known = vector_string::__Cr_new_5aa64();
            let _known = rt::guard(&raw mut known);
            vector_string::__Cr_reserve_usize_5c159(&raw mut known, vector_ParamSpec::size(specs));
            for s in rt::each(vector_ParamSpec::begin(specs).__i_, vector_ParamSpec::end(specs).__i_) {
                vector_string::__Cr_emplace_back_string_view_ref_string_view_ref_1084_df5ce(
                    &raw mut known,
                    &raw const (*s).name,
                );
            }
            string::__Cr_op_assign_string_ref_d0e05(error, &raw const prefix);
            string::op_add_assign_i8_ptr(error, c"unknown parameter '".as_ptr());
            string::op_add_assign_string_ref(error, key);
            string::op_add_assign(error, 39);
            if vector_string::__Cr_empty_const_18faa(&raw const known) {
                string::op_add_assign_i8_ptr(error, c" (it takes no parameters)".as_ptr());
            } else {
                string::op_add_assign_i8_ptr(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t_4, string);
                    JoinNames(t_4.p(), &raw const known);
                    string::op_add_assign_string_ref(error, t_4.live())
                };
                string::op_add_assign(error, b')' as i8);
            }
            return false;
        }
        if !HasType(value, (*spec_).type_) {
            string::__Cr_op_assign_string_ref_d0e05(error, &raw const prefix);
            string::op_add_assign_i8_ptr(error, c"parameter '".as_ptr());
            string::op_add_assign_string_ref(error, key);
            string::op_add_assign_i8_ptr(error, c"' must be a ".as_ptr());
            string::op_add_assign_i8_ptr(error, TypeName((*spec_).type_));
            return false;
        }
        __wrap_iter_const_pair_string_JsonValue_ptr::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn ReadWeightOverrides(
    params: *const JsonValue,
    out: *mut vector_pair_string_f64,
    error: *mut string,
) -> bool {
    vector_pair_string_f64::clear(out);
    if JsonValue::is_null(params) || !JsonValue::Has(params, string_view { __data_: c"weights".as_ptr(), __size_: 7 }) {
        return true;
    }
    let weights: *const JsonValue = JsonValue::Get(params, string_view { __data_: c"weights".as_ptr(), __size_: 7 });
    if !JsonValue::is_object(weights) {
        string::op_assign_i8_ptr(error, c"\"weights\" must be an object of {\"Name\": number}".as_ptr());
        return false;
    }
    let range_1: *const vector_pair_string_JsonValue = JsonValue::as_object(weights);
    let mut begin_1 = vector_pair_string_JsonValue::begin(range_1);
    let end_1 = vector_pair_string_JsonValue::end_const(range_1);
    while !op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref(begin_1, end_1) {
        let parts: *const pair_string_JsonValue = begin_1.op_deref();
        let name: *const string = get_0_string_JsonValue(parts);
        let value: *const JsonValue = get_1_string_JsonValue(parts);
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"weight of '".as_ptr(), name);
                        t_2.live()
                    },
                    c"' must be a non-negative number".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return false;
        }
        vector_pair_string_f64::emplace_back_string_ref_f64(out, name, &mut JsonValue::as_number(value));
        __wrap_iter_const_pair_string_JsonValue_ptr::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn JoinNames(ret: *mut string, names: *const vector_string) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    for n in
        rt::each(vector_string::__Cr_begin_const_912fb(names).__i_, vector_string::__Cr_end_const_a4519(names).__i_)
    {
        if !string::empty(ret) {
            string::op_add_assign_i8_ptr(ret, c", ".as_ptr());
        }
        string::op_add_assign_string_ref(ret, n);
    }
    _out.forget();
}

// What happened with the last pick, reported back to the strategy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionOutcome {
    pub kind: SelectionOutcome_Kind,
    pub interesting: bool,
    pub time_us: usize,
}

impl SelectionOutcome {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: selection_outcome_kind::kNoop, interesting: false, time_us: 0 } }
}

pub type SelectionOutcome_Kind = i32;
pub mod selection_outcome_kind {
    pub const kNoop: i32 = 0;
    pub const kInvalid: i32 = 1;
    pub const kSucceeded: i32 = 2;
    pub const kFailed: i32 = 3;
    pub const kTimedOut: i32 = 4;
    pub const kCrashed: i32 = 5;
}

// The configured strategy of one selection point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionConfig {
    pub strategy: string,
    pub params: JsonValue,
}

impl rt::Destroy for SelectionConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectionConfig) { SelectionConfig::dtor(this) }
}

impl SelectionConfig {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).strategy);
        JsonValue::ctor(&raw mut (*this).params);
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionConfig_ref_e256e(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).strategy, &raw const (*p1).strategy);
        JsonValue::redline_ctor_JsonValue_ref_034e9(&raw mut (*this).params, &raw const (*p1).params);
    }

    #[inline]
    pub unsafe fn redline_ctor_SelectionConfig_ref_eab18(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).params, &raw mut (*p1).params);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).strategy, &raw mut (*p1).strategy);
        JsonValue::redline_op_assign_JsonValue_ref_7f82a(&raw mut (*this).params, &raw mut (*p1).params);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).params);
        string::dtor(&raw mut (*this).strategy);
    }
}

// A parameter a strategy accepts. Used to validate the configuration and to
// print the documentation (`redline fuzz --help-config`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamSpec {
    pub name: string_view,
    pub type_: ParamSpec_Type,
    pub default_value: string_view,
    pub doc: string_view,
}

pub type ParamSpec_Type = i32;
pub mod param_spec_type {
    pub const kNumber: i32 = 0;
    pub const kBool: i32 = 1;
    pub const kString: i32 = 2;
    pub const kObject: i32 = 3;
}

// One strategy instance per selection point. T is Mutator, Generator or
// Program. Candidates are passed as a vector of pointers whose order is
// stable (registration order for mutators and generators, insertion order
// for the corpus); picks are indices into that vector.
//
// Threading: mutator and generator selectors are shared by all workers and
// must be stateless between calls or synchronize their own state. Corpus
// selectors are called with the corpus lock held.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_const_Program_vtable {
    pub destroy: unsafe fn(*mut Selector_const_Program),
    pub delete: unsafe fn(*mut Selector_const_Program),
    pub name: unsafe fn(*const Selector_const_Program) -> string_view,
    pub Initialize: unsafe fn(*mut Selector_const_Program, *const vector_const_Program_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut Selector_const_Program, *const vector_const_Program_ptr, usize),
    pub Pick: unsafe fn(
        *mut Selector_const_Program,
        *const vector_const_Program_ptr,
        *mut Random,
        *const __Cr_function_fn_8027d,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut Selector_const_Program,
        *const vector_const_Program_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_8027d,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut Selector_const_Program, *const Program, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const Selector_const_Program) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut Selector_const_Program, *mut Selector_const_Program),
    pub OnCrashEdges: unsafe fn(*mut Selector_const_Program, *const vector_u32),
    pub WeightOf: unsafe fn(*const Selector_const_Program, *const Program) -> f64,
    pub SetWeight: unsafe fn(*mut Selector_const_Program, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const Selector_const_Program),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_const_Program {
    pub vptr: *const rt::Table,
}

pub static Selector_const_Program_VTABLE: rt::Const<(rt::VTable<Selector_const_Program_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_const_Program_vtable {
            destroy: Selector_const_Program::dtor,
            delete: |p0| unsafe {
                Selector_const_Program::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector_const_Program::Initialize,
            OnAdded: Selector_const_Program::OnAdded,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector_const_Program::PickRelated,
            OnOutcome: Selector_const_Program::OnOutcome,
            WantsHitEdges: Selector_const_Program::WantsHitEdges,
            AttachSeedStrategy: Selector_const_Program::AttachSeedStrategy,
            OnCrashEdges: Selector_const_Program::OnCrashEdges,
            WeightOf: Selector_const_Program::WeightOf,
            SetWeight: Selector_const_Program::SetWeight,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector_const_Program {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Selector_const_Program_VTABLE.0.0.slots as *const rt::Table }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_FakeComponent_vtable {
    pub destroy: unsafe fn(*mut Selector_FakeComponent),
    pub delete: unsafe fn(*mut Selector_FakeComponent),
    pub name: unsafe fn(*const Selector_FakeComponent) -> string_view,
    pub Initialize: unsafe fn(*mut Selector_FakeComponent, *const vector_FakeComponent_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut Selector_FakeComponent, *const vector_FakeComponent_ptr, usize),
    pub Pick: unsafe fn(
        *mut Selector_FakeComponent,
        *const vector_FakeComponent_ptr,
        *mut Random,
        *const __Cr_function_fn_76416,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut Selector_FakeComponent,
        *const vector_FakeComponent_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_76416,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut Selector_FakeComponent, *mut FakeComponent, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const Selector_FakeComponent) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut Selector_FakeComponent, *mut Selector_FakeComponent),
    pub OnCrashEdges: unsafe fn(*mut Selector_FakeComponent, *const vector_u32),
    pub WeightOf: unsafe fn(*const Selector_FakeComponent, *const FakeComponent) -> f64,
    pub SetWeight: unsafe fn(*mut Selector_FakeComponent, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const Selector_FakeComponent),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_FakeComponent {
    pub vptr: *const rt::Table,
}

pub static Selector_FakeComponent_VTABLE: rt::Const<(rt::VTable<Selector_FakeComponent_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_FakeComponent_vtable {
            destroy: Selector_FakeComponent::dtor,
            delete: |p0| unsafe {
                Selector_FakeComponent::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector_FakeComponent::Initialize,
            OnAdded: Selector_FakeComponent::OnAdded,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector_FakeComponent::PickRelated,
            OnOutcome: Selector_FakeComponent::OnOutcome,
            WantsHitEdges: Selector_FakeComponent::WantsHitEdges,
            AttachSeedStrategy: Selector_FakeComponent::AttachSeedStrategy,
            OnCrashEdges: Selector_FakeComponent::OnCrashEdges,
            WeightOf: Selector_FakeComponent::WeightOf,
            SetWeight: Selector_FakeComponent::SetWeight,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Selector_FakeComponent_VTABLE.0.0.slots as *const rt::Table }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Generator_vtable {
    pub destroy: unsafe fn(*mut Selector_Generator),
    pub delete: unsafe fn(*mut Selector_Generator),
    pub name: unsafe fn(*const Selector_Generator) -> string_view,
    pub Initialize: unsafe fn(*mut Selector_Generator, *const vector_Generator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut Selector_Generator, *const vector_Generator_ptr, usize),
    pub Pick: unsafe fn(
        *mut Selector_Generator,
        *const vector_Generator_ptr,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut Selector_Generator,
        *const vector_Generator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_fcf10,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut Selector_Generator, *mut Generator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const Selector_Generator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut Selector_Generator, *mut Selector_Generator),
    pub OnCrashEdges: unsafe fn(*mut Selector_Generator, *const vector_u32),
    pub WeightOf: unsafe fn(*const Selector_Generator, *const Generator) -> f64,
    pub SetWeight: unsafe fn(*mut Selector_Generator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const Selector_Generator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Generator {
    pub vptr: *const rt::Table,
}

pub static Selector_Generator_VTABLE: rt::Const<(rt::VTable<Selector_Generator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Selector_Generator_vtable {
            destroy: Selector_Generator::dtor,
            delete: |p0| unsafe {
                Selector_Generator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| rt::pure_virtual(),
            Initialize: Selector_Generator::Initialize,
            OnAdded: Selector_Generator::OnAdded,
            Pick: |p0, p1, p2, p3| rt::pure_virtual(),
            PickRelated: Selector_Generator::PickRelated,
            OnOutcome: Selector_Generator::OnOutcome,
            WantsHitEdges: Selector_Generator::WantsHitEdges,
            AttachSeedStrategy: Selector_Generator::AttachSeedStrategy,
            OnCrashEdges: Selector_Generator::OnCrashEdges,
            WeightOf: Selector_Generator::WeightOf,
            SetWeight: Selector_Generator::SetWeight,
            Params: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Selector_Generator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Selector_Generator_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Mutator_vtable {
    pub destroy: unsafe fn(*mut Selector_Mutator),
    pub delete: unsafe fn(*mut Selector_Mutator),
    pub name: unsafe fn(*const Selector_Mutator) -> string_view,
    pub Initialize: unsafe fn(*mut Selector_Mutator, *const vector_Mutator_ptr, *mut string) -> bool,
    pub OnAdded: unsafe fn(*mut Selector_Mutator, *const vector_Mutator_ptr, usize),
    pub Pick: unsafe fn(
        *mut Selector_Mutator,
        *const vector_Mutator_ptr,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub PickRelated: unsafe fn(
        *mut Selector_Mutator,
        *const vector_Mutator_ptr,
        usize,
        *mut Random,
        *const __Cr_function_fn_46bab,
    ) -> usize,
    pub OnOutcome: unsafe fn(*mut Selector_Mutator, *mut Mutator, *const SelectionOutcome),
    pub WantsHitEdges: unsafe fn(*const Selector_Mutator) -> bool,
    pub AttachSeedStrategy: unsafe fn(*mut Selector_Mutator, *mut Selector_Mutator),
    pub OnCrashEdges: unsafe fn(*mut Selector_Mutator, *const vector_u32),
    pub WeightOf: unsafe fn(*const Selector_Mutator, *const Mutator) -> f64,
    pub SetWeight: unsafe fn(*mut Selector_Mutator, string_view, f64) -> bool,
    pub Params: unsafe fn(*mut JsonObject, *const Selector_Mutator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Mutator {
    pub vptr: *const rt::Table,
}

pub static Selector_Mutator_VTABLE: rt::Const<(rt::VTable<Selector_Mutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Selector_Mutator_vtable {
        destroy: Selector_Mutator::dtor,
        delete: |p0| unsafe {
            Selector_Mutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| rt::pure_virtual(),
        Initialize: Selector_Mutator::Initialize,
        OnAdded: Selector_Mutator::OnAdded,
        Pick: |p0, p1, p2, p3| rt::pure_virtual(),
        PickRelated: Selector_Mutator::PickRelated,
        OnOutcome: Selector_Mutator::OnOutcome,
        WantsHitEdges: Selector_Mutator::WantsHitEdges,
        AttachSeedStrategy: Selector_Mutator::AttachSeedStrategy,
        OnCrashEdges: Selector_Mutator::OnCrashEdges,
        WeightOf: Selector_Mutator::WeightOf,
        SetWeight: Selector_Mutator::SetWeight,
        Params: |p0, p1| rt::pure_virtual(),
    },
},));

impl Selector_Mutator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Selector_Mutator_VTABLE.0.0.slots as *const rt::Table } }
}

impl Selector_const_Program {
    pub const kNoChoice: usize = usize::MAX;
}

impl Selector_FakeComponent {
    pub const kNoChoice: usize = usize::MAX;
}

impl Selector_Generator {
    pub const kNoChoice: usize = usize::MAX;
}

impl Selector_Mutator {
    pub const kNoChoice: usize = usize::MAX;
}

impl Selector_const_Program {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl Selector_const_Program {
    // Called once before the first pick with the candidates known at that
    // time (the corpus may still be empty); strategies validate the
    // parameters that refer to candidates here (e.g. weight names).
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_const_Program_ptr, error: *mut string) -> bool {
        true
    }
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_FakeComponent_ptr, error: *mut string) -> bool {
        true
    }
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Generator_ptr, error: *mut string) -> bool {
        true
    }
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, candidates: *const vector_Mutator_ptr, error: *mut string) -> bool {
        true
    }
}

impl Selector_const_Program {
    // A candidate was appended (corpus growth).
    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_const_Program_ptr, index: usize) {}
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_FakeComponent_ptr, index: usize) {}
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_Generator_ptr, index: usize) {}
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn OnAdded(this: *mut Self, candidates: *const vector_Mutator_ptr, index: usize) {}
}

impl Selector_const_Program {
    // Picks a candidate to go with `anchor` (the splice partner); an anchor
    // past the end means "exclude nothing". The default picks like Pick()
    // but never `anchor`.
    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_const_Program_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_8027d,
    ) -> usize {
        rt::large_temp!(t_1, __Cr_function_fn_8027d);
        ((**(this as *const *const Selector_const_Program_vtable)).Pick)(this, candidates, rng, {
            __Cr_function_fn_8027d::__Cr_ctor_Lambda_void_Lambda_647_10501(
                t_1.p(),
                Selector_const_Program_PickRelated_Lambda { anchor: &raw mut anchor, candidates, eligible },
            );
            t_1.live()
        })
    }
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_FakeComponent_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_76416,
    ) -> usize {
        rt::large_temp!(t_1, __Cr_function_fn_76416);
        AdaptiveSelector_FakeComponent::Pick(this as *mut AdaptiveSelector_FakeComponent, candidates, rng, {
            __Cr_function_fn_76416::__Cr_ctor_Lambda_void_Lambda_647_d503e(
                t_1.p(),
                Selector_FakeComponent_PickRelated_Lambda { anchor: &raw mut anchor, candidates, eligible },
            );
            t_1.live()
        })
    }
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_Generator_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_fcf10,
    ) -> usize {
        rt::large_temp!(t_1, __Cr_function_fn_fcf10);
        ((**(this as *const *const Selector_Generator_vtable)).Pick)(this, candidates, rng, {
            __Cr_function_fn_fcf10::__Cr_ctor_Lambda_void_Lambda_647_d69d4(
                t_1.p(),
                Selector_Generator_PickRelated_Lambda { anchor: &raw mut anchor, candidates, eligible },
            );
            t_1.live()
        })
    }
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn PickRelated(
        this: *mut Self,
        candidates: *const vector_Mutator_ptr,
        mut anchor: usize,
        rng: *mut Random,
        eligible: *const __Cr_function_fn_46bab,
    ) -> usize {
        rt::large_temp!(t_1, __Cr_function_fn_46bab);
        ((**(this as *const *const Selector_Mutator_vtable)).Pick)(this, candidates, rng, {
            __Cr_function_fn_46bab::__Cr_ctor_Lambda_void_Lambda_647_2f857(
                t_1.p(),
                Selector_Mutator_PickRelated_Lambda { anchor: &raw mut anchor, candidates, eligible },
            );
            t_1.live()
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Mutator_PickRelated_Lambda {
    pub anchor: *mut usize,
    pub candidates: *const vector_Mutator_ptr,
    pub eligible: *const __Cr_function_fn_46bab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_Generator_PickRelated_Lambda {
    pub anchor: *mut usize,
    pub candidates: *const vector_Generator_ptr,
    pub eligible: *const __Cr_function_fn_fcf10,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_FakeComponent_PickRelated_Lambda {
    pub anchor: *mut usize,
    pub candidates: *const vector_FakeComponent_ptr,
    pub eligible: *const __Cr_function_fn_76416,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selector_const_Program_PickRelated_Lambda {
    pub anchor: *mut usize,
    pub candidates: *const vector_const_Program_ptr,
    pub eligible: *const __Cr_function_fn_8027d,
}

impl Selector_const_Program_PickRelated_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const Program) -> bool {
        (*(*this).anchor >= vector_const_Program_ptr::size((*this).candidates)
            || c != *vector_const_Program_ptr::op_index((*this).candidates, *(*this).anchor))
            && __Cr_function_fn_8027d::call((*this).eligible, c)
    }
}

impl Selector_FakeComponent_PickRelated_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const FakeComponent) -> bool {
        (*(*this).anchor >= vector_FakeComponent_ptr::size((*this).candidates)
            || c != *vector_FakeComponent_ptr::op_index_const((*this).candidates, *(*this).anchor)
                as *const FakeComponent)
            && __Cr_function_fn_76416::call((*this).eligible, c)
    }
}

impl Selector_Generator_PickRelated_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const Generator) -> bool {
        (*(*this).anchor >= vector_Generator_ptr::size((*this).candidates)
            || c != *vector_Generator_ptr::op_index_const((*this).candidates, *(*this).anchor) as *const Generator)
            && __Cr_function_fn_fcf10::call((*this).eligible, c)
    }
}

impl Selector_Mutator_PickRelated_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *const Mutator) -> bool {
        (*(*this).anchor >= vector_Mutator_ptr::size((*this).candidates)
            || c != *vector_Mutator_ptr::op_index_const((*this).candidates, *(*this).anchor) as *const Mutator)
            && __Cr_function_fn_46bab::call((*this).eligible, c)
    }
}

impl Selector_const_Program {
    // Feedback for the strategy; the default strategies ignore it.
    #[inline]
    pub unsafe fn OnOutcome(this: *mut Self, picked: *const Program, outcome: *const SelectionOutcome) {}
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn OnOutcome(this: *mut Self, picked: *mut FakeComponent, outcome: *const SelectionOutcome) {}
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn OnOutcome(this: *mut Self, picked: *mut Generator, outcome: *const SelectionOutcome) {}
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn OnOutcome(this: *mut Self, picked: *mut Mutator, outcome: *const SelectionOutcome) {}
}

impl Selector_const_Program {
    // Corpus strategies only: true if the strategy needs every edge a new
    // program reaches deterministically (Program::hit_edges), which costs one
    // extra execution per corpus addition.
    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { false }
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { false }
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { false }
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn WantsHitEdges(this: *const Self) -> bool { false }
}

impl Selector_const_Program {
    // Corpus strategies only: called on the partner strategy with the seed
    // strategy, so that the two can share state (e.g. seed ages).
    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Self) {}
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Self) {}
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Self) {}
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn AttachSeedStrategy(this: *mut Self, seeds: *mut Self) {}
}

impl Selector_const_Program {
    // Corpus strategies only: the edges of a crash that reproduces. Treating
    // them as already covered steers seeds away from the same crash.
    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_u32) {}
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_u32) {}
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_u32) {}
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn OnCrashEdges(this: *mut Self, edges: *const vector_u32) {}
}

impl Selector_const_Program {
    // Static weights, for strategies that have them (the stats tables and
    // the --mutator-weights/--generator-weights shorthands use these).
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Program) -> f64 { 1.0 }
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const FakeComponent) -> f64 { 1.0 }
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Generator) -> f64 { 1.0 }
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn WeightOf(this: *const Self, candidate: *const Mutator) -> f64 { 1.0 }
}

impl Selector_const_Program {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector_FakeComponent {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector_Generator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

impl Selector_Mutator {
    #[inline]
    pub unsafe fn SetWeight(this: *mut Self, candidate_name: string_view, weight: f64) -> bool { false }
}

// Name -> factory. One registry per candidate type; the built-in strategies
// are registered by RegisterBuiltinSelectors<T>() (defined next to the
// strategies: corpus.cc, mutators.cc, generators.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_const_Program {
    pub entries_: __Cr_map_string_Entry_a6503,
    pub default_: string,
}

impl SelectorRegistry_const_Program {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr_map_string_Entry_a6503::ctor(&raw mut (*this).entries_);
        string::ctor(&raw mut (*this).default_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Generator {
    pub entries_: __Cr_map_string_Entry_97a73,
    pub default_: string,
}

impl SelectorRegistry_Generator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr_map_string_Entry_97a73::ctor(&raw mut (*this).entries_);
        string::ctor(&raw mut (*this).default_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Mutator {
    pub entries_: __Cr_map_string_Entry_6911d,
    pub default_: string,
}

impl SelectorRegistry_Mutator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr_map_string_Entry_6911d::ctor(&raw mut (*this).entries_);
        string::ctor(&raw mut (*this).default_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_const_Program_Entry {
    pub name: string,
    pub doc: string,
    pub params: vector_ParamSpec,
    pub factory: Option<unsafe fn(*const JsonValue, *mut string) -> unique_ptr_Selector_const_Program>,
}

impl rt::Destroy for SelectorRegistry_const_Program_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistry_const_Program_Entry) {
        SelectorRegistry_const_Program_Entry::dtor(this)
    }
}

impl SelectorRegistry_const_Program_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).doc, &raw mut (*p1).doc);
        (*this).params = vector_ParamSpec::new_vector_ParamSpec_ref(&raw mut (*p1).params);
        (*this).factory = (*p1).factory;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ParamSpec::dtor(&raw mut (*this).params);
        string::dtor(&raw mut (*this).doc);
        string::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Generator_Entry {
    pub name: string,
    pub doc: string,
    pub params: vector_ParamSpec,
    pub factory: Option<unsafe fn(*const JsonValue, *mut string) -> unique_ptr_Selector_Generator>,
}

impl rt::Destroy for SelectorRegistry_Generator_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistry_Generator_Entry) { SelectorRegistry_Generator_Entry::dtor(this) }
}

impl SelectorRegistry_Generator_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).doc, &raw mut (*p1).doc);
        (*this).params = vector_ParamSpec::new_vector_ParamSpec_ref(&raw mut (*p1).params);
        (*this).factory = (*p1).factory;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ParamSpec::dtor(&raw mut (*this).params);
        string::dtor(&raw mut (*this).doc);
        string::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Mutator_Entry {
    pub name: string,
    pub doc: string,
    pub params: vector_ParamSpec,
    pub factory: Option<unsafe fn(*const JsonValue, *mut string) -> unique_ptr_Selector_Mutator>,
}

impl rt::Destroy for SelectorRegistry_Mutator_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SelectorRegistry_Mutator_Entry) { SelectorRegistry_Mutator_Entry::dtor(this) }
}

impl SelectorRegistry_Mutator_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).doc, &raw mut (*p1).doc);
        (*this).params = vector_ParamSpec::new_vector_ParamSpec_ref(&raw mut (*p1).params);
        (*this).factory = (*p1).factory;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ParamSpec::dtor(&raw mut (*this).params);
        string::dtor(&raw mut (*this).doc);
        string::dtor(&raw mut (*this).name);
    }
}

impl SelectorRegistry_const_Program {
    #[inline]
    pub unsafe fn Register(this: *mut Self, entry: *mut SelectorRegistry_const_Program_Entry) {
        __Cr_map_string_Entry_a6503::emplace_string_ref_Entry(&raw mut (*this).entries_, &raw mut (*entry).name, entry);
    }
}

impl SelectorRegistry_Generator {
    #[inline]
    pub unsafe fn Register(this: *mut Self, entry: *mut SelectorRegistry_Generator_Entry) {
        __Cr_map_string_Entry_97a73::emplace_string_ref_Entry(&raw mut (*this).entries_, &raw mut (*entry).name, entry);
    }
}

impl SelectorRegistry_Mutator {
    #[inline]
    pub unsafe fn Register(this: *mut Self, entry: *mut SelectorRegistry_Mutator_Entry) {
        __Cr_map_string_Entry_6911d::emplace_string_ref_Entry(&raw mut (*this).entries_, &raw mut (*entry).name, entry);
    }
}

impl SelectorRegistry_const_Program {
    // The strategy used when the configuration names none.
    #[inline]
    pub unsafe fn SetDefault(this: *mut Self, name: string_view) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).default_, t_1.live())
        };
    }
}

impl SelectorRegistry_Generator {
    #[inline]
    pub unsafe fn SetDefault(this: *mut Self, name: string_view) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).default_, t_1.live())
        };
    }
}

impl SelectorRegistry_Mutator {
    #[inline]
    pub unsafe fn SetDefault(this: *mut Self, name: string_view) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).default_, t_1.live())
        };
    }
}

impl SelectorRegistry_const_Program {
    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const string { &raw const (*this).default_ }
}

impl SelectorRegistry_Generator {
    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const string { &raw const (*this).default_ }
}

impl SelectorRegistry_Mutator {
    #[inline]
    pub unsafe fn default_name(this: *const Self) -> *const string { &raw const (*this).default_ }
}

impl SelectorRegistry_const_Program {
    pub unsafe fn Instance() -> *mut Self {
        if SelectorRegistry_const_Program_Instance_registry_guard.begin() {
            *SelectorRegistry_const_Program_Instance_registry.p() =
                SelectorRegistry_const_Program_Instance_Lambda::call(&SelectorRegistry_const_Program_Instance_Lambda {
                    _empty: 0,
                });
            SelectorRegistry_const_Program_Instance_registry_guard.end();
        }
        *SelectorRegistry_const_Program_Instance_registry.p()
    }
}

impl SelectorRegistry_Generator {
    pub unsafe fn Instance() -> *mut Self {
        if SelectorRegistry_Generator_Instance_registry_guard.begin() {
            *SelectorRegistry_Generator_Instance_registry.p() =
                SelectorRegistry_Generator_Instance_Lambda::call(&SelectorRegistry_Generator_Instance_Lambda {
                    _empty: 0,
                });
            SelectorRegistry_Generator_Instance_registry_guard.end();
        }
        *SelectorRegistry_Generator_Instance_registry.p()
    }
}

impl SelectorRegistry_Mutator {
    pub unsafe fn Instance() -> *mut Self {
        if SelectorRegistry_Mutator_Instance_registry_guard.begin() {
            *SelectorRegistry_Mutator_Instance_registry.p() =
                SelectorRegistry_Mutator_Instance_Lambda::call(&SelectorRegistry_Mutator_Instance_Lambda { _empty: 0 });
            SelectorRegistry_Mutator_Instance_registry_guard.end();
        }
        *SelectorRegistry_Mutator_Instance_registry.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_const_Program_Instance_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Generator_Instance_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectorRegistry_Mutator_Instance_Lambda {
    pub _empty: u8,
}

impl SelectorRegistry_const_Program_Instance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut SelectorRegistry_const_Program {
        let r: *mut SelectorRegistry_const_Program =
            rt::operator_new(size_of::<SelectorRegistry_const_Program>()) as *mut SelectorRegistry_const_Program;
        *r = rt::zeroed!(SelectorRegistry_const_Program);
        SelectorRegistry_const_Program::ctor(r);
        RegisterBuiltinSelectors_const_Program(r);
        r
    }
}

impl SelectorRegistry_Generator_Instance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut SelectorRegistry_Generator {
        let r: *mut SelectorRegistry_Generator =
            rt::operator_new(size_of::<SelectorRegistry_Generator>()) as *mut SelectorRegistry_Generator;
        *r = rt::zeroed!(SelectorRegistry_Generator);
        SelectorRegistry_Generator::ctor(r);
        RegisterBuiltinSelectors_Generator(r);
        r
    }
}

impl SelectorRegistry_Mutator_Instance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut SelectorRegistry_Mutator {
        let r: *mut SelectorRegistry_Mutator =
            rt::operator_new(size_of::<SelectorRegistry_Mutator>()) as *mut SelectorRegistry_Mutator;
        *r = rt::zeroed!(SelectorRegistry_Mutator);
        SelectorRegistry_Mutator::ctor(r);
        RegisterBuiltinSelectors_Mutator(r);
        r
    }
}

pub static SelectorRegistry_const_Program_Instance_registry: rt::Global<*mut SelectorRegistry_const_Program> =
    rt::Global::zeroed();

pub static SelectorRegistry_Generator_Instance_registry: rt::Global<*mut SelectorRegistry_Generator> =
    rt::Global::zeroed();

pub static SelectorRegistry_Mutator_Instance_registry: rt::Global<*mut SelectorRegistry_Mutator> = rt::Global::zeroed();

pub static SelectorRegistry_Mutator_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static SelectorRegistry_Generator_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static SelectorRegistry_const_Program_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SelectorRegistry_const_Program {
    pub unsafe fn Create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut string,
    ) -> unique_ptr_Selector_const_Program {
        let name: *const string = if string::empty(&raw const (*config).strategy) {
            &raw const (*this).default_
        } else {
            &raw const (*config).strategy
        };
        let found = __Cr_map_string_Entry_a6503::find(&raw const (*this).entries_, name);
        if op_eq___map_const_iterator_6339_ref(found, __Cr_map_string_Entry_a6503::end(&raw const (*this).entries_)) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_6, vector_string);
                rt::temp!(t_5, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return unique_ptr_Selector_const_Program::new_8d6c(std::ptr::null_mut::<rt::c_void>());
        }
        if !ValidateParams(
            string::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator_6339::op_arrow(&raw const found)).second.params,
            error,
        ) {
            return unique_ptr_Selector_const_Program::new_8d6c(std::ptr::null_mut::<rt::c_void>());
        }
        let mut selector: unique_ptr_Selector_const_Program = rt::known(
            (*__map_const_iterator_6339::op_arrow(&raw const found)).second.factory,
        )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if op_eq_e648(selector, std::ptr::null_mut::<rt::c_void>()) && !string::empty(error) {
            {
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_7.live())
            };
        }
        _selector.forget();
        selector
    }
}

impl SelectorRegistry_Generator {
    pub unsafe fn Create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut string,
    ) -> unique_ptr_Selector_Generator {
        let name: *const string = if string::empty(&raw const (*config).strategy) {
            &raw const (*this).default_
        } else {
            &raw const (*config).strategy
        };
        let found = __Cr_map_string_Entry_97a73::find(&raw const (*this).entries_, name);
        if op_eq___map_const_iterator_bdb0_ref(found, __Cr_map_string_Entry_97a73::end(&raw const (*this).entries_)) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_6, vector_string);
                rt::temp!(t_5, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return unique_ptr_Selector_Generator::new_f085(std::ptr::null_mut::<rt::c_void>());
        }
        if !ValidateParams(
            string::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator_bdb0::op_arrow(&raw const found)).second.params,
            error,
        ) {
            return unique_ptr_Selector_Generator::new_f085(std::ptr::null_mut::<rt::c_void>());
        }
        let mut selector: unique_ptr_Selector_Generator = rt::known(
            (*__map_const_iterator_bdb0::op_arrow(&raw const found)).second.factory,
        )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if op_eq_ceca(selector, std::ptr::null_mut::<rt::c_void>()) && !string::empty(error) {
            {
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_7.live())
            };
        }
        _selector.forget();
        selector
    }
}

impl SelectorRegistry_Mutator {
    pub unsafe fn Create(
        this: *const Self,
        config: *const SelectionConfig,
        error: *mut string,
    ) -> unique_ptr_Selector_Mutator {
        let name: *const string = if string::empty(&raw const (*config).strategy) {
            &raw const (*this).default_
        } else {
            &raw const (*config).strategy
        };
        let found = __Cr_map_string_Entry_6911d::find(&raw const (*this).entries_, name);
        if op_eq___map_const_iterator_5da5_ref(found, __Cr_map_string_Entry_6911d::end(&raw const (*this).entries_)) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_6, vector_string);
                rt::temp!(t_5, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return unique_ptr_Selector_Mutator::new_f0f6(std::ptr::null_mut::<rt::c_void>());
        }
        if !ValidateParams(
            string::to_string_view(name),
            &raw const (*config).params,
            &raw const (*__map_const_iterator_5da5::op_arrow(&raw const found)).second.params,
            error,
        ) {
            return unique_ptr_Selector_Mutator::new_f0f6(std::ptr::null_mut::<rt::c_void>());
        }
        let mut selector: unique_ptr_Selector_Mutator = rt::known(
            (*__map_const_iterator_5da5::op_arrow(&raw const found)).second.factory,
        )(&raw const (*config).params, error);
        let _selector = rt::guard(&raw mut selector);
        if op_eq_Selector_Mutator_7c4b(selector, std::ptr::null_mut::<rt::c_void>()) && !string::empty(error) {
            {
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_7.live())
            };
        }
        _selector.forget();
        selector
    }
}

impl SelectorRegistry_const_Program {
    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_5aa64();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_5c159(ret, __Cr_map_string_Entry_a6503::size(&raw const (*this).entries_));
        let mut begin_1 = __Cr_map_string_Entry_a6503::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_a6503::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_6339_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_2a43b =
                __map_const_iterator_6339::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_6adb5(parts);
            let entry: *const SelectorRegistry_const_Program_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_574b2(parts);
            vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            __map_const_iterator_6339::op_inc(&raw mut begin_1);
        }
        _names.forget();
    }
}

impl SelectorRegistry_Generator {
    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_5aa64();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_5c159(ret, __Cr_map_string_Entry_97a73::size(&raw const (*this).entries_));
        let mut begin_1 = __Cr_map_string_Entry_97a73::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_97a73::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_bdb0_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_cdd78 =
                __map_const_iterator_bdb0::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_77c53(parts);
            let entry: *const SelectorRegistry_Generator_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_f30b9(parts);
            vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            __map_const_iterator_bdb0::op_inc(&raw mut begin_1);
        }
        _names.forget();
    }
}

impl SelectorRegistry_Mutator {
    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_5aa64();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_5c159(ret, __Cr_map_string_Entry_6911d::size(&raw const (*this).entries_));
        let mut begin_1 = __Cr_map_string_Entry_6911d::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_6911d::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_5da5_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_90ce0 =
                __map_const_iterator_5da5::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_a3e08(parts);
            let entry: *const SelectorRegistry_Mutator_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_9b946(parts);
            vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            __map_const_iterator_5da5::op_inc(&raw mut begin_1);
        }
        _names.forget();
    }
}

impl SelectorRegistry_const_Program {
    pub unsafe fn Help(ret: *mut string, this: *const Self, point_name: string_view) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"  ".as_ptr(), {
                                string::ctor_string_view_0(t_4.p(), point_name, rt::zeroed!(allocator_i8));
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
        let mut begin_1 = __Cr_map_string_Entry_a6503::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_a6503::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_6339_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_2a43b =
                __map_const_iterator_6339::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_6adb5(parts);
            let entry: *const SelectorRegistry_const_Program_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_574b2(parts);
            {
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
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
                string::op_add_assign_string_ref(ret, t_5.live())
            };
            let range_2: *const vector_ParamSpec = &raw const (*entry).params;
            for p in rt::each(vector_ParamSpec::begin(range_2).__i_, vector_ParamSpec::end(range_2).__i_) {
                {
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_16, string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, string);
                    rt::temp!(t_17, string);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, string);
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
                                                                    string::ctor_string_view_0(
                                                                        t_15.p(),
                                                                        (*p).name,
                                                                        rt::zeroed!(allocator_i8),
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
                                                    string::ctor_string_view_0(
                                                        t_16.p(),
                                                        (*p).default_value,
                                                        rt::zeroed!(allocator_i8),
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
                                    string::ctor_string_view_0(t_17.p(), (*p).doc, rt::zeroed!(allocator_i8));
                                    t_17.live()
                                },
                            );
                            t_10.live()
                        },
                        c"\n".as_ptr(),
                    );
                    string::op_add_assign_string_ref(ret, t_9.live())
                };
            }
            __map_const_iterator_6339::op_inc(&raw mut begin_1);
        }
        _out.forget();
    }
}

impl SelectorRegistry_Generator {
    pub unsafe fn Help(ret: *mut string, this: *const Self, point_name: string_view) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"  ".as_ptr(), {
                                string::ctor_string_view_0(t_4.p(), point_name, rt::zeroed!(allocator_i8));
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
        let mut begin_1 = __Cr_map_string_Entry_97a73::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_97a73::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_bdb0_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_cdd78 =
                __map_const_iterator_bdb0::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_77c53(parts);
            let entry: *const SelectorRegistry_Generator_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_f30b9(parts);
            {
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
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
                string::op_add_assign_string_ref(ret, t_5.live())
            };
            let range_2: *const vector_ParamSpec = &raw const (*entry).params;
            for p in rt::each(vector_ParamSpec::begin(range_2).__i_, vector_ParamSpec::end(range_2).__i_) {
                {
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_16, string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, string);
                    rt::temp!(t_17, string);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, string);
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
                                                                    string::ctor_string_view_0(
                                                                        t_15.p(),
                                                                        (*p).name,
                                                                        rt::zeroed!(allocator_i8),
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
                                                    string::ctor_string_view_0(
                                                        t_16.p(),
                                                        (*p).default_value,
                                                        rt::zeroed!(allocator_i8),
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
                                    string::ctor_string_view_0(t_17.p(), (*p).doc, rt::zeroed!(allocator_i8));
                                    t_17.live()
                                },
                            );
                            t_10.live()
                        },
                        c"\n".as_ptr(),
                    );
                    string::op_add_assign_string_ref(ret, t_9.live())
                };
            }
            __map_const_iterator_bdb0::op_inc(&raw mut begin_1);
        }
        _out.forget();
    }
}

impl SelectorRegistry_Mutator {
    pub unsafe fn Help(ret: *mut string, this: *const Self, point_name: string_view) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"  ".as_ptr(), {
                                string::ctor_string_view_0(t_4.p(), point_name, rt::zeroed!(allocator_i8));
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
        let mut begin_1 = __Cr_map_string_Entry_6911d::begin(&raw const (*this).entries_);
        let end_1 = __Cr_map_string_Entry_6911d::end(&raw const (*this).entries_);
        while op_ne___map_const_iterator_5da5_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_const_string_Entry_90ce0 =
                __map_const_iterator_5da5::op_deref(&raw const begin_1);
            let name: *const string = __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_a3e08(parts);
            let entry: *const SelectorRegistry_Mutator_Entry =
                __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_9b946(parts);
            {
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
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
                string::op_add_assign_string_ref(ret, t_5.live())
            };
            let range_2: *const vector_ParamSpec = &raw const (*entry).params;
            for p in rt::each(vector_ParamSpec::begin(range_2).__i_, vector_ParamSpec::end(range_2).__i_) {
                {
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_16, string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, string);
                    rt::temp!(t_17, string);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, string);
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
                                                                    string::ctor_string_view_0(
                                                                        t_15.p(),
                                                                        (*p).name,
                                                                        rt::zeroed!(allocator_i8),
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
                                                    string::ctor_string_view_0(
                                                        t_16.p(),
                                                        (*p).default_value,
                                                        rt::zeroed!(allocator_i8),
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
                                    string::ctor_string_view_0(t_17.p(), (*p).doc, rt::zeroed!(allocator_i8));
                                    t_17.live()
                                },
                            );
                            t_10.live()
                        },
                        c"\n".as_ptr(),
                    );
                    string::op_add_assign_string_ref(ret, t_9.live())
                };
            }
            __map_const_iterator_5da5::op_inc(&raw mut begin_1);
        }
        _out.forget();
    }
}
