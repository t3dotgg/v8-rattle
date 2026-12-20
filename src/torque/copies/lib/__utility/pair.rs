//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_82742, strong_ordering, weak_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair, pair_61bd, pair_GenericCallable_ptr_string, pair_const_DefinitionLocation_string,
    pair_const_ExternMacro_ptr_string, pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_0af9,
    pair_const_string_2a2a, pair_const_string_5287, pair_const_string_61c3, pair_const_string_7ce9,
    pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_Symbol, pair_const_string_VisitResult,
    pair_const_string_ab2a, pair_const_string_b4f6, pair_const_string_bool, pair_const_string_const_ClassType_ptr,
    pair_const_string_const_string, pair_const_string_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_c912, vector_const_Type_ptr};
use crate::lib::map::map_string_SourcePosition;
use crate::lib::set::{set_SourceId, set_const_Item_ptr};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::torque::ast::AnnotationParameter;
use crate::src::torque::declarable::{Callable, GenericCallable, TorqueMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::GlobalContext_PerFileStreams;
use crate::src::torque::implementation_visitor::LocalValue;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{PublishDiagnosticsParams, Request};
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{Type, VisitResult};

impl rt::Destroy for pair_const_fn_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_fn_Symbol) { pair_const_fn_Symbol::__Cr_dtor_59758(this) }
}

impl pair_const_fn_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_59758(this: *mut Self) { Symbol::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn new_fn_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_fn_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_fn_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const Option<unsafe fn(*mut *const i8) -> bool>>(__first_args),
            second: Symbol::new(),
        }
    }
}

impl rt::Destroy for pair_61bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_61bd) { pair_61bd::__Cr_dtor_67692(this) }
}

impl pair_61bd {
    #[inline]
    pub unsafe fn __Cr_dtor_67692(this: *mut Self) { set_const_Item_ptr::__Cr_dtor_335df(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_pair_usize_Symbol_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_pair_usize_Symbol_ptr_ref,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_pair_usize_Symbol_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_pair_usize_Symbol_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_pair_usize_Symbol_ptr_ref,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut pair<usize, *mut Symbol>>(__first_args);
        set_const_Item_ptr::ctor(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair_const_string_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_bool) { pair_const_string_bool::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_61c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_61c3) { pair_const_string_61c3::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_const_ClassType_ptr) {
        pair_const_string_const_ClassType_ptr::__Cr_dtor_aa801(this)
    }
}

impl rt::Destroy for pair_const_string_2a2a {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_2a2a) { pair_const_string_2a2a::__Cr_dtor_0d716(this) }
}

impl pair_const_string_2a2a {
    #[inline]
    pub unsafe fn __Cr_dtor_0d716(this: *mut Self) {
        map_string_SourcePosition::__Cr_dtor_80209(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_3299a(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b4849(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b4849(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        map_string_SourcePosition::ctor(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair_const_string_5287 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_5287) { pair_const_string_5287::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_0af9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_0af9) { pair_const_string_0af9::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_ab2a {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_ab2a) { pair_const_string_ab2a::__Cr_dtor_22d62(this) }
}

impl pair_const_string_ab2a {
    #[inline]
    pub unsafe fn __Cr_dtor_22d62(this: *mut Self) {
        pair::<AnnotationParameter, SourcePosition>::__Cr_dtor_bc8d4(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_const_string_ab2a_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);

        pair::<AnnotationParameter, SourcePosition>::__Cr_ctor_pair_d14d_ref_0d3d1(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn ctor_a1fb(
        this: *mut Self,
        __t1: *const basic_string<i8>,
        __t2: *const pair<AnnotationParameter, SourcePosition>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);

        pair::<AnnotationParameter, SourcePosition>::__Cr_ctor_pair_d14d_ref_6dfc7(&raw mut (*this).second, __t2);
    }
}

impl rt::Destroy for pair_const_string_7ce9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_7ce9) { pair_const_string_7ce9::__Cr_dtor_55309(this) }
}

impl rt::Destroy for pair_const_string_b4f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_b4f6) { pair_const_string_b4f6::__Cr_dtor_55309(this) }
}

impl rt::Destroy for pair_const_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_usize) { pair_const_string_usize::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_LocalValue) { pair_const_string_LocalValue::__Cr_dtor_0ffc1(this) }
}

impl pair_const_string_LocalValue {
    #[inline]
    pub unsafe fn __Cr_dtor_0ffc1(this: *mut Self) {
        LocalValue::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_const_string_LocalValue_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);

        LocalValue::torque_ctor_LocalValue_ref_7c69e(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_LocalValue_0(this: *mut Self, __u1: *const basic_string<i8>, __u2: *mut LocalValue) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);

        LocalValue::torque_ctor_LocalValue_ref_7c69e(&raw mut (*this).second, __u2);
    }
}

impl rt::Destroy for pair_const_string_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_Symbol) { pair_const_string_Symbol::__Cr_dtor_1489a(this) }
}

impl pair_const_string_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_1489a(this: *mut Self) {
        Symbol::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_bdd5d(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_4519c(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_4519c(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        (*this).second = Symbol::new();
    }
}

impl rt::Destroy for pair_const_string_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_VisitResult) { pair_const_string_VisitResult::__Cr_dtor_232fb(this) }
}

impl pair_const_string_VisitResult {
    #[inline]
    pub unsafe fn __Cr_dtor_232fb(this: *mut Self) {
        VisitResult::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1bf94(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e503c(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e503c(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        (*this).second = VisitResult::new();
    }
}

impl rt::Destroy for pair_const_string_JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_JsonValue) { pair_const_string_JsonValue::__Cr_dtor_3f12b(this) }
}

impl rt::Destroy for pair<vector_const_Type_ptr, *const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<vector_const_Type_ptr, *const Type>) {
        pair::<vector_const_Type_ptr, *const Type>::__Cr_dtor_d792f(this)
    }
}

impl rt::Destroy for pair<vector_const_Type_ptr, *mut Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<vector_const_Type_ptr, *mut Callable>) {
        pair::<vector_const_Type_ptr, *mut Callable>::__Cr_dtor_d792f(this)
    }
}

impl rt::Destroy for pair_const_ExternMacro_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_ExternMacro_ptr_string) {
        pair_const_ExternMacro_ptr_string::__Cr_dtor_8fd1f(this)
    }
}

impl rt::Destroy for pair<SourceId, set_SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, set_SourceId>) { pair::<SourceId, set_SourceId>::__Cr_dtor_157a9(this) }
}

impl rt::Destroy for pair<SourceId, vector_c912> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, vector_c912>) { pair::<SourceId, vector_c912>::__Cr_dtor_38f89(this) }
}

impl rt::Destroy for pair<SourceId, vector_Declarable_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, vector_Declarable_ptr>) {
        pair::<SourceId, vector_Declarable_ptr>::__Cr_dtor_38f89(this)
    }
}

impl rt::Destroy for pair<SourceId, GlobalContext_PerFileStreams> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, GlobalContext_PerFileStreams>) {
        pair::<SourceId, GlobalContext_PerFileStreams>::__Cr_dtor_dc60d(this)
    }
}

impl pair<SourceId, GlobalContext_PerFileStreams> {
    #[inline]
    pub unsafe fn __Cr_dtor_dc60d(this: *mut Self) { GlobalContext_PerFileStreams::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__b783b(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_cd2e3(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_cd2e3(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const SourceId>(__first_args);
        GlobalContext_PerFileStreams::ctor(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair_const_SourceId_4ea1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_4ea1) { pair_const_SourceId_4ea1::__Cr_dtor_da7b3(this) }
}

impl pair_const_SourceId_4ea1 {
    #[inline]
    pub unsafe fn __Cr_dtor_da7b3(this: *mut Self) {
        Request::<PublishDiagnosticsParams>::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__ada91(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_42716(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_42716(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const SourceId>(__first_args);
        Request::<PublishDiagnosticsParams>::ls_ctor_2ea12(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair<i32, unique_ptr_InstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, unique_ptr_InstanceTypeTree>) {
        pair::<i32, unique_ptr_InstanceTypeTree>::__Cr_dtor_d1401(this)
    }
}

impl rt::Destroy for pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>) {
        pair::<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>::__Cr_dtor_d1401(this)
    }
}

impl rt::Destroy for pair<AnnotationParameter, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<AnnotationParameter, SourcePosition>) {
        pair::<AnnotationParameter, SourcePosition>::__Cr_dtor_bc8d4(this)
    }
}

impl pair<AnnotationParameter, SourcePosition> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc8d4(this: *mut Self) { AnnotationParameter::dtor(&raw mut (*this).first); }

    #[inline]
    pub unsafe fn __Cr_ctor_pair_d14d_ref_6dfc7(this: *mut Self, p1: *const Self) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_pair_d14d_ref_0d3d1(this: *mut Self, p1: *mut Self) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn ctor_329b(this: *mut Self, __u1: *const AnnotationParameter, __u2: *mut SourcePosition) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl rt::Destroy for pair_const_DefinitionLocation_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_DefinitionLocation_string) {
        pair_const_DefinitionLocation_string::__Cr_dtor_8fd1f(this)
    }
}

impl rt::Destroy for pair_GenericCallable_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_GenericCallable_ptr_string) {
        pair_GenericCallable_ptr_string::__Cr_dtor_8fd1f(this)
    }
}

impl pair_const_string_const_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_string_string_ref_4f9d5(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);

        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_07d9(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).first);
        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_7bc95(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_66183(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_i8_array_ref_0(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *const [i8; 24],
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);

        <basic_string<i8>>::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_string_i8_array_ref_0(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *const [i8; 27]) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);

        <basic_string<i8>>::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83de5(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_f2d26(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_90e46(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e3fc1(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_pair_string_string_ref_ae216(this: *mut Self, __p: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).first, &raw mut (*__p).first);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_f2d26(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e3fc1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );

        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_JsonValue_ref_eccc6(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_431e(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).first);
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn ctor_string_JsonValue_0(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).second, &raw mut (*__p).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_be8e2(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b9ffe(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7b13a(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_cecfa(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b9ffe(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_cecfa(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );

        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }
}

impl pair_const_DefinitionLocation_string {
    #[inline]
    pub unsafe fn ctor_beae(this: *mut Self, __t1: *const DefinitionLocation, __t2: *const basic_string<i8>) {
        (*this).first = *__t1;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __t2);
    }

    #[inline]
    pub unsafe fn ctor_DefinitionLocation_ref_string_0(
        this: *mut Self,
        __u1: *const DefinitionLocation,
        __u2: *mut basic_string<i8>,
    ) {
        (*this).first = *__u1;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_DefinitionLocation_string_0(this: *mut Self, __p: *mut Self) {
        (*this).first = (*__p).first;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1063e(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_374e9(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_374e9(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = false;
    }
}

impl pair<vector_const_Type_ptr, *const Type> {
    #[inline]
    pub unsafe fn __Cr_ctor_vector_const_Type_ptr_ref_piecewise_construct_t_tuple_vector_const_Type_p_ef878(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_vector_const_Type_ptr_ref_0_piecewise_construct_t_tuple_vector_const_Type_p_9db15(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_const_Type_ptr_ref_0_piecewise_construct_t_tuple_vector_const_Type_p_9db15(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const vector_const_Type_ptr>(__first_args),
        );
        (*this).second = std::ptr::null::<Type>();
    }
}

impl pair<vector_const_Type_ptr, *mut Callable> {
    #[inline]
    pub unsafe fn __Cr_ctor_vector_const_Type_ptr_ref_piecewise_construct_t_tuple_vector_const_Type_p_b0d3a(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_vector_const_Type_ptr_ref_0_piecewise_construct_t_tuple_vector_const_Type_p_ddf93(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_const_Type_ptr_ref_0_piecewise_construct_t_tuple_vector_const_Type_p_ddf93(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const vector_const_Type_ptr>(__first_args),
        );
        (*this).second = std::ptr::null_mut::<Callable>();
    }
}

impl pair<SourceId, set_SourceId> {
    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__1aa55(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_165c2(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_SourceId_ref_0_piecewise_construct_t_tuple_SourceId_ref_ref_tu_165c2(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const SourceId>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const SourceId>(__first_args);
        set_SourceId::ctor(&raw mut (*this).second);
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn op_eq_usize_Symbol_ptr_3289(__x: pair<usize, *mut Symbol>, __y: pair<usize, *mut Symbol>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_cmp_TorqueMacro_ptr_8c0f(
    __x: pair<*mut TorqueMacro, SourceId>,
    __y: pair<*mut TorqueMacro, SourceId>,
) -> weak_ordering {
    let c: strong_ordering =
        Lambda::__Cr_call_T_T_const_28_7435d::<TorqueMacro>(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_82742(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c.__Cr_to_weak_ordering_const_c8a8d();
    }
    Lambda::call_SourceId_SourceId(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn make_pair_7d56(
    ret: *mut pair_const_DefinitionLocation_string,
    __t1: *const DefinitionLocation,
    __t2: *const basic_string<i8>,
) {
    pair_const_DefinitionLocation_string::ctor_beae(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_DefinitionLocation_ref_string(
    ret: *mut pair_const_DefinitionLocation_string,
    __t1: *const DefinitionLocation,
    __t2: *mut basic_string<i8>,
) {
    pair_const_DefinitionLocation_string::ctor_DefinitionLocation_ref_string_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_bc82(
    ret: *mut pair_GenericCallable_ptr_string,
    __t1: *mut GenericCallable,
    __t2: *const basic_string<i8>,
) {
    pair_GenericCallable_ptr_string::__Cr_ctor_T_string_ref_155_04ce5(ret, __t1, __t2);
}
