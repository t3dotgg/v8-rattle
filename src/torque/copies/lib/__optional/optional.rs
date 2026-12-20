//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::__functional::function::__Cr_function_703b7;
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_08219;
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_67af3;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{
    MaybeSpecializationKey, __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_assign_base_bbc01,
    __Cr___optional_copy_assign_base_function_fn_0_414b2, __Cr___optional_copy_base_def05,
    __Cr___optional_copy_base_function_fn_0_0794e, __Cr___optional_destruct_base_48189,
    __Cr___optional_destruct_base_85709, __Cr___optional_move_assign_base_0df29,
    __Cr___optional_move_assign_base_a32dd, __Cr___optional_move_assign_base_function_fn_0_73532,
    __Cr___optional_move_base_function_fn_0_70ab8, __Cr___optional_storage_base_function_fn_a83b7, __Cr_optional_15d95,
    __Cr_optional_695cf, __Cr_optional_function_fn_dc3e4, __optional_copy_assign_base_Binding_LocalLabel_0,
    __optional_copy_assign_base_SpecializationKey_GenericType_0,
    __optional_copy_assign_base_Stack_DefinitionLocation_0, __optional_copy_assign_base_Stack_const_Type_ptr_0,
    __optional_copy_assign_base_Stack_string_0, __optional_copy_assign_base_pair_i32_i32_0,
    __optional_copy_assign_base_string_0, __optional_copy_base_AnnotationParameter_0,
    __optional_copy_base_Binding_LocalLabel_0, __optional_copy_base_BitField_0, __optional_copy_base_CfgAssembler_0,
    __optional_copy_base_ImplicitParameters_0, __optional_copy_base_IncludeGuardScope_0,
    __optional_copy_base_LocationReference_0, __optional_copy_base_NameAndType_0, __optional_copy_base_ParseResult_0,
    __optional_copy_base_SourceFileMap_0, __optional_copy_base_SpecializationKey_GenericType_0,
    __optional_copy_base_Stack_DefinitionLocation_0, __optional_copy_base_Stack_const_Type_ptr_0,
    __optional_copy_base_Stack_string_0, __optional_copy_base_TorqueMessage_0, __optional_copy_base_VisitResult_0,
    __optional_copy_base_string_0, __optional_copy_base_tuple_usize_string_0,
    __optional_copy_base_vector_TypeConstraint_0, __optional_copy_base_vector_TypeExpression_ptr_0,
    __optional_copy_base_vector_const_Type_ptr_0, __optional_destruct_base_Stack_string_0,
    __optional_destruct_base_pair_i32_i32_1, __optional_move_assign_base_Binding_LocalLabel_0,
    __optional_move_assign_base_SpecializationKey_GenericType_0,
    __optional_move_assign_base_Stack_DefinitionLocation_0, __optional_move_assign_base_Stack_const_Type_ptr_0,
    __optional_move_assign_base_Stack_string_0, __optional_move_assign_base_pair_i32_i32_0,
    __optional_move_assign_base_string_0, __optional_move_base_252d, __optional_move_base_AnnotationParameter_0,
    __optional_move_base_Binding_LocalLabel_0, __optional_move_base_BitField_0, __optional_move_base_CfgAssembler_0,
    __optional_move_base_ImplicitParameters_0, __optional_move_base_IncludeGuardScope_0,
    __optional_move_base_LocationReference_0, __optional_move_base_NameAndType_0, __optional_move_base_ParseResult_0,
    __optional_move_base_SourceFileMap_0, __optional_move_base_SpecializationKey_GenericType_0,
    __optional_move_base_Stack_DefinitionLocation_0, __optional_move_base_Stack_const_Type_ptr_0,
    __optional_move_base_Stack_string_0, __optional_move_base_TorqueMessage_0, __optional_move_base_VisitResult_0,
    __optional_move_base_string_0, __optional_move_base_tuple_usize_string_0,
    __optional_move_base_vector_TypeConstraint_0, __optional_move_base_vector_TypeExpression_ptr_0,
    __optional_move_base_vector_const_Type_ptr_0, __optional_storage_base_0d08,
    __optional_storage_base_AnnotationParameter, __optional_storage_base_Binding_LocalLabel,
    __optional_storage_base_BitField, __optional_storage_base_Callable_ptr, __optional_storage_base_CfgAssembler,
    __optional_storage_base_ClassFieldIndexInfo, __optional_storage_base_ImplicitParameters,
    __optional_storage_base_IncludeGuardScope, __optional_storage_base_LocationReference,
    __optional_storage_base_NameAndType, __optional_storage_base_ParseResult, __optional_storage_base_SourceFileMap,
    __optional_storage_base_SourcePosition, __optional_storage_base_SpecializationKey_GenericType,
    __optional_storage_base_Stack_DefinitionLocation, __optional_storage_base_Stack_const_Type_ptr,
    __optional_storage_base_Stack_string, __optional_storage_base_TorqueMessage, __optional_storage_base_VisitResult,
    __optional_storage_base_const_AggregateType_ptr, __optional_storage_base_const_Callable_ptr,
    __optional_storage_base_const_Type_ptr, __optional_storage_base_pair_i32_i32, __optional_storage_base_string,
    __optional_storage_base_tuple_usize_string, __optional_storage_base_vector_TypeConstraint,
    __optional_storage_base_vector_TypeExpression_ptr, __optional_storage_base_vector_const_Type_ptr,
    optional_Binding_LocalLabel, optional_Stack_DefinitionLocation, optional_Stack_const_Type_ptr,
    optional_Stack_string, optional_pair_i32_i32, optional_string,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_TypeConstraint, vector_TypeExpression_ptr, vector_const_Type_ptr};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_usize_string;
use crate::src::torque::ast::{AnnotationParameter, ClassFieldIndexInfo, ImplicitParameters, SpecializationDeclaration};
use crate::src::torque::cfg::CfgAssembler;
use crate::src::torque::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_4d227, __construct_at_0bbb,
    __construct_at_1b74, __construct_at_4877, __construct_at_7758, __construct_at_8d98, __construct_at_9287,
    __construct_at_9fe9, __construct_at_BitField_BitField_BitField_ptr, __construct_at_BitField_c49e,
    __construct_at_CfgAssembler_377b, __construct_at_ParseResult_8387, __construct_at_SourceFileMap_91ad,
    __construct_at_SourceFileMap_c1d4, __construct_at_TorqueMessage_5630, __construct_at_VisitResult_12c1,
    __construct_at_VisitResult_9ae1, __construct_at_VisitResult_d843, __construct_at_a3e1, __construct_at_c6ed,
    __construct_at_f381, __construct_at_function_fn_127a, __construct_at_function_fn_6fe1,
    __construct_at_string_string_string_ptr,
};
use crate::src::torque::cpp_builder::{File, IncludeGuardScope};
use crate::src::torque::declarable::{Callable, GenericType};
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocationReference};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::{AggregateType, BitField, NameAndType, SpecializationKey, Type, VisitResult};
use crate::src::torque::utils::{Stack, TorqueMessage};
use rt::offset_of;

impl rt::Destroy for __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut LocationReference>>) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut LocationReference>>::__Cr_dtor_9e649(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<tuple_usize_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<tuple_usize_string>) {
        __Cr___optional_destruct_base_85709::<tuple_usize_string>::__Cr_dtor_1792b(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<vector_const_Type_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<vector_const_Type_ptr>) {
        __Cr___optional_destruct_base_85709::<vector_const_Type_ptr>::__Cr_dtor_ceaeb(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<vector_TypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<vector_TypeConstraint>) {
        __Cr___optional_destruct_base_85709::<vector_TypeConstraint>::__Cr_dtor_ceaeb(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<vector_TypeExpression_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<vector_TypeExpression_ptr>) {
        __Cr___optional_destruct_base_85709::<vector_TypeExpression_ptr>::__Cr_dtor_ceaeb(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<AnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<AnnotationParameter>) {
        __Cr___optional_destruct_base_85709::<AnnotationParameter>::__Cr_dtor_7f17c(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<Binding<LocalLabel>>) {
        let _hidden = rt::hide_thrown();
        __Cr___optional_destruct_base_85709::<Binding<LocalLabel>>::__Cr_dtor_afc2c(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<BitField>) {
        __Cr___optional_destruct_base_85709::<BitField>::__Cr_dtor_3a812(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<CfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<CfgAssembler>) {
        __Cr___optional_destruct_base_85709::<CfgAssembler>::__Cr_dtor_319ef(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<ImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<ImplicitParameters>) {
        __Cr___optional_destruct_base_85709::<ImplicitParameters>::__Cr_dtor_590cf(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<LocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<LocationReference>) {
        __Cr___optional_destruct_base_85709::<LocationReference>::__Cr_dtor_b24e0(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<NameAndType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<NameAndType>) {
        __Cr___optional_destruct_base_85709::<NameAndType>::__Cr_dtor_a1ee1(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<ParseResult>) {
        __Cr___optional_destruct_base_85709::<ParseResult>::__Cr_dtor_2e70d(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<SourceFileMap>) {
        __Cr___optional_destruct_base_85709::<SourceFileMap>::__Cr_dtor_28eca(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>>) {
        __Cr___optional_destruct_base_85709::<SpecializationKey<GenericType>>::__Cr_dtor_04d77(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<Stack<*const Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<Stack<*const Type>>) {
        __Cr___optional_destruct_base_85709::<Stack<*const Type>>::__Cr_dtor_71f3d(this)
    }
}

impl rt::Destroy for __optional_destruct_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_Stack_string_0) {
        __optional_destruct_base_Stack_string_0::__Cr_dtor_fe84b(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<Stack<DefinitionLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<Stack<DefinitionLocation>>) {
        __Cr___optional_destruct_base_85709::<Stack<DefinitionLocation>>::__Cr_dtor_71f3d(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<TorqueMessage>) {
        __Cr___optional_destruct_base_85709::<TorqueMessage>::__Cr_dtor_29ffa(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<VisitResult>) {
        __Cr___optional_destruct_base_85709::<VisitResult>::__Cr_dtor_4dc7e(this)
    }
}

impl rt::Destroy for __Cr___optional_destruct_base_85709<IncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<IncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        __Cr___optional_destruct_base_85709::<IncludeGuardScope>::__Cr_dtor_efba7(this)
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut LocationReference>> {
    #[inline]
    pub unsafe fn __Cr_dtor_9e649(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut LocationReference>>::__Cr_dtor_534b0(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_function_fn(p1: in_place_t, __args: *mut __Cr_function_703b7<*mut LocationReference>) -> Self {
        Self {
            __val_: <__Cr_function_703b7<*mut LocationReference>>::__Cr_new_function_fn_ref_dcadf(__args),
            __engaged_: true,
        }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_usize_string> {
    #[inline]
    pub unsafe fn __Cr_dtor_1792b(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_usize_string::__Cr_dtor_d3199(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_tuple_usize_string(this: *mut Self, p1: in_place_t, __args: *mut tuple_usize_string) {
        tuple_usize_string::__Cr_ctor_tuple_usize_string_ref_612ae(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<AnnotationParameter> {
    #[inline]
    pub unsafe fn __Cr_dtor_7f17c(this: *mut Self) {
        if (*this).__engaged_ {
            AnnotationParameter::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_AnnotationParameter(this: *mut Self, p1: in_place_t, __args: *mut AnnotationParameter) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<Binding<LocalLabel>> {
    #[inline]
    pub unsafe fn __Cr_dtor_afc2c(this: *mut Self) {
        if (*this).__engaged_ {
            Binding::<LocalLabel>::torque_dtor_930c6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f3584(this: *mut Self) {
        if (*this).__engaged_ {
            Binding::<LocalLabel>::torque_dtor_930c6(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<BitField> {
    #[inline]
    pub unsafe fn __Cr_dtor_3a812(this: *mut Self) {
        if (*this).__engaged_ {
            BitField::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f2d13(this: *mut Self) {
        if (*this).__engaged_ {
            BitField::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CfgAssembler> {
    #[inline]
    pub unsafe fn __Cr_dtor_319ef(this: *mut Self) {
        if (*this).__engaged_ {
            CfgAssembler::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0a332(this: *mut Self) {
        if (*this).__engaged_ {
            CfgAssembler::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ImplicitParameters> {
    #[inline]
    pub unsafe fn __Cr_dtor_590cf(this: *mut Self) {
        if (*this).__engaged_ {
            ImplicitParameters::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_ImplicitParameters(p1: in_place_t, __args: *mut ImplicitParameters) -> Self {
        Self { __val_: ImplicitParameters::new(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<LocationReference> {
    #[inline]
    pub unsafe fn __Cr_dtor_b24e0(this: *mut Self) {
        if (*this).__engaged_ {
            LocationReference::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_LocationReference_ref(this: *mut Self, p1: in_place_t, __args: *mut LocationReference) {
        LocationReference::torque_ctor_LocationReference_ref_27d21(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_LocationReference(this: *mut Self, p1: in_place_t, __args: *mut LocationReference) {
        LocationReference::torque_ctor_LocationReference_ref_5a2c3(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<NameAndType> {
    #[inline]
    pub unsafe fn __Cr_dtor_a1ee1(this: *mut Self) {
        if (*this).__engaged_ {
            NameAndType::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_NameAndType_ref(this: *mut Self, p1: in_place_t, __args: *const NameAndType) {
        NameAndType::torque_ctor_NameAndType_ref_67b48(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<ParseResult> {
    #[inline]
    pub unsafe fn __Cr_dtor_2e70d(this: *mut Self) {
        if (*this).__engaged_ {
            ParseResult::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_ParseResult(p1: in_place_t, __args: *mut ParseResult) -> Self {
        Self { __val_: ParseResult::new(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<SourceFileMap> {
    #[inline]
    pub unsafe fn __Cr_dtor_28eca(this: *mut Self) {
        if (*this).__engaged_ {
            SourceFileMap::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>> {
    #[inline]
    pub unsafe fn __Cr_dtor_04d77(this: *mut Self) {
        if (*this).__engaged_ {
            SpecializationKey::<GenericType>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_SpecializationKey_GenericType(
        p1: in_place_t,
        __args: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self { __val_: SpecializationKey::<GenericType>::new(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fe84b(this: *mut Self) {
        if (*this).__engaged_ {
            Stack::<basic_string<i8>>::torque_dtor_0ad5f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_e9d86(this: *mut Self) {
        if (*this).__engaged_ {
            Stack::<basic_string<i8>>::torque_dtor_0ad5f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<TorqueMessage> {
    #[inline]
    pub unsafe fn __Cr_dtor_29ffa(this: *mut Self) {
        if (*this).__engaged_ {
            TorqueMessage::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<VisitResult> {
    #[inline]
    pub unsafe fn __Cr_dtor_4dc7e(this: *mut Self) {
        if (*this).__engaged_ {
            VisitResult::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_73fb6(this: *mut Self) {
        if (*this).__engaged_ {
            VisitResult::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<IncludeGuardScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_efba7(this: *mut Self) {
        if (*this).__engaged_ {
            IncludeGuardScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_217eb(this: *mut Self) {
        if (*this).__engaged_ {
            IncludeGuardScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<basic_string<i8>> {
    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, p1: in_place_t, __args: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<Stack<*const Type>> {
    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_ccb8c(
        this: *mut Self,
        p1: in_place_t,
        __args: *const Stack<*const Type>,
    ) {
        Stack::<*const Type>::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_88b69(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Stack<*const Type>,
    ) {
        Stack::<*const Type>::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<vector_const_Type_ptr> {
    #[inline]
    pub unsafe fn __Cr_reset_9bbd4(this: *mut Self) {
        if (*this).__engaged_ {
            vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_48189<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn new_42ff(p1: in_place_t, __args: *mut SpecializationDeclaration) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_storage_base_0d08 {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationDeclaration_ptr_ref(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*const SpecializationDeclaration>::new_42ff(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr___optional_storage_base_function_fn_a83b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_storage_base_function_fn_a83b7) {
        __Cr___optional_storage_base_function_fn_a83b7::__Cr_dtor_6a23c(this)
    }
}

impl __Cr___optional_storage_base_function_fn_a83b7 {
    #[inline]
    pub unsafe fn new_in_place_t_function_fn_ref(
        p1: in_place_t,
        p2: *mut __Cr_function_703b7<*mut LocationReference>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut LocationReference>>::new_function_fn(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6a23c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut LocationReference>>::__Cr_dtor_9e649(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut LocationReference>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_7b9ca(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut LocationReference>,
    ) {
        __construct_at_function_fn_127a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_41c29(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut LocationReference>,
    ) {
        __construct_at_function_fn_6fe1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_c152(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_0794e) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_7b9ca(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_ff34(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_70ab8) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_41c29(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_7c315(this: *mut Self, p1: in_place_t, p2: *mut basic_string<i8>) {
        __Cr___optional_destruct_base_85709::<basic_string<i8>>::ctor_string_ref(
            this as *mut __Cr___optional_destruct_base_85709<basic_string<i8>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_30098(this: *mut Self, __args: *const basic_string<i8>) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_4d227(
            &raw mut (*this).base.__val_,
            __args,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_string_string_ref_163_41524(this: *mut Self, __args: *mut basic_string<i8>) {
        __construct_at_string_string_string_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_4b25(this: *mut Self, __opt: *const __optional_copy_base_string_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_string_ref_string_ref_163_30098(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_fef1e(
        this: *mut Self,
        __opt: *mut __optional_move_base_string_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_string_string_ref_163_41524(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_8108(this: *mut Self, __opt: *const __optional_copy_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged_ {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_const_24041(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<basic_string<i8>>::__Cr_reset_7b03d(
                this as *mut __Cr___optional_destruct_base_85709<basic_string<i8>>,
            );
        } else {
            Self::__Cr___construct_string_ref_string_ref_163_30098(
                this,
                Self::__Cr___get_const_24041(&raw const (*__opt).base.base.base),
            );
        }
    }

    #[inline]
    pub unsafe fn __assign_from_0266(this: *mut Self, __opt: *mut __optional_move_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<basic_string<i8>>::__Cr_reset_7b03d(
                this as *mut __Cr___optional_destruct_base_85709<basic_string<i8>>,
            );
        } else {
            Self::__Cr___construct_string_string_ref_163_41524(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_tuple_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_tuple_usize_string) {
        __optional_storage_base_tuple_usize_string::__Cr_dtor_d4790(this)
    }
}

impl __optional_storage_base_tuple_usize_string {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_usize_string_ref(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __Cr___optional_destruct_base_85709::<tuple_usize_string>::ctor_tuple_usize_string(
            this as *mut __Cr___optional_destruct_base_85709<tuple_usize_string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d4790(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_usize_string>::__Cr_dtor_1792b(
            this as *mut __Cr___optional_destruct_base_85709<tuple_usize_string>,
        );
    }
}

impl rt::Destroy for __optional_storage_base_vector_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_const_Type_ptr) {
        __optional_storage_base_vector_const_Type_ptr::__Cr_dtor_0a0a9(this)
    }
}

impl rt::Destroy for __optional_storage_base_vector_TypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_TypeConstraint) {
        __optional_storage_base_vector_TypeConstraint::__Cr_dtor_0a0a9(this)
    }
}

impl rt::Destroy for __optional_storage_base_vector_TypeExpression_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_TypeExpression_ptr) {
        __optional_storage_base_vector_TypeExpression_ptr::__Cr_dtor_0a0a9(this)
    }
}

impl rt::Destroy for __optional_storage_base_AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_AnnotationParameter) {
        __optional_storage_base_AnnotationParameter::__Cr_dtor_5c57e(this)
    }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn ctor_in_place_t_AnnotationParameter_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AnnotationParameter,
    ) {
        __Cr___optional_destruct_base_85709::<AnnotationParameter>::ctor_AnnotationParameter(
            this as *mut __Cr___optional_destruct_base_85709<AnnotationParameter>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5c57e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<AnnotationParameter>::__Cr_dtor_7f17c(
            this as *mut __Cr___optional_destruct_base_85709<AnnotationParameter>,
        );
    }

    #[inline]
    pub unsafe fn __construct_AnnotationParameter(this: *mut Self, __args: *mut AnnotationParameter) {
        __construct_at_f381(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_e8a9(this: *mut Self, __opt: *mut __optional_move_base_AnnotationParameter_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_AnnotationParameter(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base_Binding_LocalLabel::__Cr_dtor_ed29f(this)
    }
}

impl __optional_storage_base_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_ed29f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Binding<LocalLabel>>::__Cr_dtor_afc2c(
            this as *mut __Cr___optional_destruct_base_85709<Binding<LocalLabel>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_0d8c(
        this: *mut Self,
        __args: *mut BindingsManager<LocalLabel>,
        __args_2: *const i8,
        __args_3: *mut LocalLabel,
    ) {
        __construct_at_9fe9(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl rt::Destroy for __optional_storage_base_BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_BitField) {
        __optional_storage_base_BitField::__Cr_dtor_6744d(this)
    }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __Cr_dtor_6744d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<BitField>::__Cr_dtor_3a812(
            this as *mut __Cr___optional_destruct_base_85709<BitField>,
        );
    }

    #[inline]
    pub unsafe fn __construct_BitField_ref(this: *mut Self, __args: *const BitField) {
        __construct_at_BitField_c49e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_BitField(this: *mut Self, __args: *mut BitField) {
        __construct_at_BitField_BitField_BitField_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_15fc(this: *mut Self, __opt: *const __optional_copy_base_BitField_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_BitField_ref(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from___optional_move_base_BitField_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_BitField_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_BitField(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_61d8(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                BitField::torque_op_assign_BitField_ref_30d96(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<BitField>::__Cr_reset_f2d13(
                this as *mut __Cr___optional_destruct_base_85709<BitField>,
            );
        } else {
            Self::__construct_BitField(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_CfgAssembler) {
        __optional_storage_base_CfgAssembler::__Cr_dtor_3bff3(this)
    }
}

impl __optional_storage_base_CfgAssembler {
    #[inline]
    pub unsafe fn __Cr_dtor_3bff3(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CfgAssembler>::__Cr_dtor_319ef(
            this as *mut __Cr___optional_destruct_base_85709<CfgAssembler>,
        );
    }

    #[inline]
    pub unsafe fn __construct_CfgAssembler(this: *mut Self, __args: *mut CfgAssembler) {
        __construct_at_CfgAssembler_377b(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl rt::Destroy for __optional_storage_base_ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_ImplicitParameters) {
        __optional_storage_base_ImplicitParameters::__Cr_dtor_a5aa1(this)
    }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn new_in_place_t_ImplicitParameters_ref(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<ImplicitParameters>::new_ImplicitParameters(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a5aa1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ImplicitParameters>::__Cr_dtor_590cf(
            this as *mut __Cr___optional_destruct_base_85709<ImplicitParameters>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ImplicitParameters(this: *mut Self, __args: *mut ImplicitParameters) {
        __construct_at_a3e1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_da28(this: *mut Self, __opt: *mut __optional_move_base_ImplicitParameters_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_ImplicitParameters(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_LocationReference) {
        __optional_storage_base_LocationReference::__Cr_dtor_d9285(this)
    }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_096fc(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __Cr___optional_destruct_base_85709::<LocationReference>::ctor_LocationReference_ref(
            this as *mut __Cr___optional_destruct_base_85709<LocationReference>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_fc803(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __Cr___optional_destruct_base_85709::<LocationReference>::ctor_LocationReference(
            this as *mut __Cr___optional_destruct_base_85709<LocationReference>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d9285(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<LocationReference>::__Cr_dtor_b24e0(
            this as *mut __Cr___optional_destruct_base_85709<LocationReference>,
        );
    }

    #[inline]
    pub unsafe fn __construct_LocationReference_ref(this: *mut Self, __args: *const LocationReference) {
        __construct_at_7758(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_LocationReference(this: *mut Self, __args: *mut LocationReference) {
        __construct_at_0bbb(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_0806(this: *mut Self, __opt: *const __optional_copy_base_LocationReference_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_LocationReference_ref(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_727d(this: *mut Self, __opt: *mut __optional_move_base_LocationReference_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_LocationReference(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_NameAndType) {
        __optional_storage_base_NameAndType::__Cr_dtor_7c4ca(this)
    }
}

impl __optional_storage_base_NameAndType {
    #[inline]
    pub unsafe fn ctor_in_place_t_NameAndType_ref(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __Cr___optional_destruct_base_85709::<NameAndType>::ctor_NameAndType_ref(
            this as *mut __Cr___optional_destruct_base_85709<NameAndType>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7c4ca(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<NameAndType>::__Cr_dtor_a1ee1(
            this as *mut __Cr___optional_destruct_base_85709<NameAndType>,
        );
    }
}

impl rt::Destroy for __optional_storage_base_ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_ParseResult) {
        __optional_storage_base_ParseResult::__Cr_dtor_63e3f(this)
    }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn new_in_place_t_ParseResult_ref(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<ParseResult>::new_ParseResult(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63e3f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ParseResult>::__Cr_dtor_2e70d(
            this as *mut __Cr___optional_destruct_base_85709<ParseResult>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ParseResult(this: *mut Self, __args: *mut ParseResult) {
        __construct_at_ParseResult_8387(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_24e4(this: *mut Self, __opt: *mut __optional_move_base_ParseResult_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_ParseResult(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_SourceFileMap) {
        __optional_storage_base_SourceFileMap::__Cr_dtor_d68e3(this)
    }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr_dtor_d68e3(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SourceFileMap>::__Cr_dtor_28eca(
            this as *mut __Cr___optional_destruct_base_85709<SourceFileMap>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_SourceFileMap_ref_SourceFileMap_ref_163_542a1(
        this: *mut Self,
        __args: *mut SourceFileMap,
    ) {
        __construct_at_SourceFileMap_c1d4(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_SourceFileMap(this: *mut Self, __args: *mut SourceFileMap) {
        __construct_at_SourceFileMap_91ad(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_9a75(this: *mut Self, __opt: *mut __optional_move_base_SourceFileMap_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_SourceFileMap(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_SpecializationKey_GenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_SpecializationKey_GenericType) {
        __optional_storage_base_SpecializationKey_GenericType::__Cr_dtor_be60d(this)
    }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationKey_GenericType_ref(
        p1: in_place_t,
        p2: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self {
            base:
                __Cr___optional_destruct_base_85709::<SpecializationKey<GenericType>>::new_SpecializationKey_GenericType(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_be60d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SpecializationKey<GenericType>>::__Cr_dtor_04d77(
            this as *mut __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_7f52(this: *mut Self, __args: *const SpecializationKey<GenericType>) {
        __construct_at_c6ed(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_d5f4(
        this: *mut Self,
        __opt: *const __optional_copy_base_SpecializationKey_GenericType_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_7f52(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_Stack_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_const_Type_ptr) {
        __optional_storage_base_Stack_const_Type_ptr::__Cr_dtor_8c5d1(this)
    }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_1a06a(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack<*const Type>,
    ) {
        __Cr___optional_destruct_base_85709::<Stack<*const Type>>::__Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_ccb8c(this as *mut __Cr___optional_destruct_base_85709<Stack<*const Type>>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_504f7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack<*const Type>,
    ) {
        __Cr___optional_destruct_base_85709::<Stack<*const Type>>::__Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_88b69(this as *mut __Cr___optional_destruct_base_85709<Stack<*const Type>>, p1, p2);
    }

    #[inline]
    pub unsafe fn __construct_Stack_const_Type_ptr_ref(this: *mut Self, __args: *mut Stack<*const Type>) {
        __construct_at_8d98(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_486c(this: *mut Self, __opt: *mut __optional_move_base_Stack_const_Type_ptr_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_T_163_7e2a3(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_Stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_string) {
        __optional_storage_base_Stack_string::__Cr_dtor_65924(this)
    }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __Cr_dtor_65924(this: *mut Self) {
        __optional_destruct_base_Stack_string_0::__Cr_dtor_fe84b(this as *mut __optional_destruct_base_Stack_string_0);
    }

    #[inline]
    pub unsafe fn __assign_from_f412(this: *mut Self, __opt: *mut __optional_move_assign_base_Stack_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                Stack::<basic_string<i8>>::op_assign_Stack_string_ref(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_Stack_string_0::__Cr_reset_e9d86(
                this as *mut __optional_destruct_base_Stack_string_0,
            );
        } else {
            Self::__Cr___construct_T_163_7e2a3(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_Stack_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_DefinitionLocation) {
        __optional_storage_base_Stack_DefinitionLocation::__Cr_dtor_8c5d1(this)
    }
}

impl rt::Destroy for __optional_storage_base_TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_TorqueMessage) {
        __optional_storage_base_TorqueMessage::__Cr_dtor_59dfb(this)
    }
}

impl __optional_storage_base_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_59dfb(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<TorqueMessage>::__Cr_dtor_29ffa(
            this as *mut __Cr___optional_destruct_base_85709<TorqueMessage>,
        );
    }

    #[inline]
    pub unsafe fn __construct_TorqueMessage_ref(this: *mut Self, __args: *mut TorqueMessage) {
        __construct_at_TorqueMessage_5630(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl rt::Destroy for __optional_storage_base_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_VisitResult) {
        __optional_storage_base_VisitResult::__Cr_dtor_39fc9(this)
    }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __Cr_dtor_39fc9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<VisitResult>::__Cr_dtor_4dc7e(
            this as *mut __Cr___optional_destruct_base_85709<VisitResult>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_VisitResult_ref_VisitResult_ref_163_201d4(
        this: *mut Self,
        __args: *const VisitResult,
    ) {
        __construct_at_VisitResult_d843(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_VisitResult_ref_VisitResult_ref_163_6e978(
        this: *mut Self,
        __args: *mut VisitResult,
    ) {
        __construct_at_VisitResult_9ae1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_VisitResult(this: *mut Self, __args: *mut VisitResult) {
        __construct_at_VisitResult_12c1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_48e1(this: *mut Self, __opt: *const __optional_copy_base_VisitResult_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_VisitResult_ref_VisitResult_ref_163_201d4(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_75f4(this: *mut Self, __opt: *mut __optional_move_base_VisitResult_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_VisitResult(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_c5b1(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                VisitResult::torque_op_assign_VisitResult_ref_6850e(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<VisitResult>::__Cr_reset_73fb6(
                this as *mut __Cr___optional_destruct_base_85709<VisitResult>,
            );
        } else {
            Self::__construct_VisitResult(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base_IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base_IncludeGuardScope::__Cr_dtor_97e91(this)
    }
}

impl __optional_storage_base_IncludeGuardScope {
    #[inline]
    pub unsafe fn __Cr_dtor_97e91(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<IncludeGuardScope>::__Cr_dtor_efba7(
            this as *mut __Cr___optional_destruct_base_85709<IncludeGuardScope>,
        );
    }

    #[inline]
    pub unsafe fn __construct_File_ptr_string(this: *mut Self, __args: *mut File, __args_2: *mut basic_string<i8>) {
        __construct_at_1b74(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn __construct_Callable_ptr(this: *mut Self, __args: *mut Callable) {
        __construct_at_9287(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_Callable_ptr(
        this: *mut Self,
        __opt: *mut __Cr_optional_15d95<*mut Callable>,
    ) {
        if (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::__construct_Callable_ptr(
                this,
                *__optional_storage_base_Callable_ptr::__Cr___get_cdaef(
                    __opt as *mut __optional_storage_base_Callable_ptr,
                ),
            );
        }
    }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __construct_vector_const_Type_ptr_ref(this: *mut Self, __args: *mut vector_const_Type_ptr) {
        __construct_at_4877(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __assign_from_187f(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<
            vector_const_Type_ptr,
            __optional_move_base_vector_const_Type_ptr_0,
        >,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<vector_const_Type_ptr>::__Cr_reset_9bbd4(
                this as *mut __Cr___optional_destruct_base_85709<vector_const_Type_ptr>,
            );
        } else {
            Self::__Cr___construct_T_163_93e79(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __construct_SourcePosition_ref(this: *mut Self, __args: *mut SourcePosition) {
        __Cr___construct_at_T_T_43_08219::<SourcePosition>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn __assign_from_c5ac(this: *mut Self, __opt: *const __optional_copy_assign_base_pair_i32_i32_0) {
        if (*this).base.__engaged_ == (*__opt).base.base.base.__Cr_has_value_const_bef97() {
            if (*this).base.__engaged_ {
                pair::<i32, i32>::__Cr_op_assign_T_137b1(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_const_c6d5b(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_pair_i32_i32_1::reset(this as *mut __optional_destruct_base_pair_i32_i32_1);
        } else {
            Self::__Cr___construct_T_163_2ad53(this, *Self::__Cr___get_const_c6d5b(&raw const (*__opt).base.base.base));
        }
    }
}

impl __Cr___optional_copy_base_def05<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationDeclaration_ptr_ref(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: __optional_storage_base_0d08::new_in_place_t_SpecializationDeclaration_ptr_ref(p1, p2) }
    }
}

impl rt::Destroy for __Cr___optional_copy_base_function_fn_0_0794e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_copy_base_function_fn_0_0794e) {
        __Cr___optional_copy_base_function_fn_0_0794e::__Cr_dtor_95d4e(this)
    }
}

impl __Cr___optional_copy_base_function_fn_0_0794e {
    #[inline]
    pub unsafe fn new_in_place_t_function_fn_ref(
        p1: in_place_t,
        p2: *mut __Cr_function_703b7<*mut LocationReference>,
    ) -> Self {
        Self {
            base: __Cr___optional_storage_base_function_fn_a83b7::new_in_place_t_function_fn_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_95d4e(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_a83b7::__Cr_dtor_6a23c(
            this as *mut __Cr___optional_storage_base_function_fn_a83b7,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_1a3c1(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_a83b7::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_a83b7, base.__engaged_) + size_of::<bool>(),
        );

        __Cr___optional_storage_base_function_fn_a83b7::__construct_from_c152(
            this as *mut __Cr___optional_storage_base_function_fn_a83b7,
            __opt,
        );
    }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_e1c8e(this: *mut Self, p1: in_place_t, p2: *mut basic_string<i8>) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_7c315(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_string_0_ref_d0c63(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_string::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_string, base.__engaged_) + size_of::<bool>(),
        );

        __optional_storage_base_string::__construct_from_4b25(this as *mut __optional_storage_base_string, __opt);
    }
}

impl rt::Destroy for __optional_copy_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_tuple_usize_string_0) {
        __optional_copy_base_tuple_usize_string_0::__Cr_dtor_c485c(this)
    }
}

impl __optional_copy_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_usize_string_ref(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_storage_base_tuple_usize_string::ctor_in_place_t_tuple_usize_string_ref(
            this as *mut __optional_storage_base_tuple_usize_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c485c(this: *mut Self) {
        __optional_storage_base_tuple_usize_string::__Cr_dtor_d4790(
            this as *mut __optional_storage_base_tuple_usize_string,
        );
    }
}

impl rt::Destroy for __optional_copy_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_const_Type_ptr_0) {
        __optional_copy_base_vector_const_Type_ptr_0::__Cr_dtor_d83db(this)
    }
}

impl rt::Destroy for __optional_copy_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_TypeConstraint_0) {
        __optional_copy_base_vector_TypeConstraint_0::__Cr_dtor_d83db(this)
    }
}

impl rt::Destroy for __optional_copy_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_TypeExpression_ptr_0) {
        __optional_copy_base_vector_TypeExpression_ptr_0::__Cr_dtor_d83db(this)
    }
}

impl rt::Destroy for __optional_copy_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_AnnotationParameter_0) {
        __optional_copy_base_AnnotationParameter_0::__Cr_dtor_fb0c2(this)
    }
}

impl __optional_copy_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_AnnotationParameter_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AnnotationParameter,
    ) {
        __optional_storage_base_AnnotationParameter::ctor_in_place_t_AnnotationParameter_ref(
            this as *mut __optional_storage_base_AnnotationParameter,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fb0c2(this: *mut Self) {
        __optional_storage_base_AnnotationParameter::__Cr_dtor_5c57e(
            this as *mut __optional_storage_base_AnnotationParameter,
        );
    }
}

impl rt::Destroy for __optional_copy_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_base_Binding_LocalLabel_0::__Cr_dtor_6a613(this)
    }
}

impl __optional_copy_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6a613(this: *mut Self) {
        __optional_storage_base_Binding_LocalLabel::__Cr_dtor_ed29f(
            this as *mut __optional_storage_base_Binding_LocalLabel,
        );
    }
}

impl rt::Destroy for __optional_copy_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_BitField_0) {
        __optional_copy_base_BitField_0::__Cr_dtor_86c3c(this)
    }
}

impl __optional_copy_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_86c3c(this: *mut Self) {
        __optional_storage_base_BitField::__Cr_dtor_6744d(this as *mut __optional_storage_base_BitField);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_base_BitField_0_ref(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_BitField::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_BitField, base.__engaged_) + size_of::<bool>(),
        );

        __optional_storage_base_BitField::__construct_from_15fc(this as *mut __optional_storage_base_BitField, __opt);
    }
}

impl rt::Destroy for __optional_copy_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_CfgAssembler_0) {
        __optional_copy_base_CfgAssembler_0::__Cr_dtor_f282a(this)
    }
}

impl __optional_copy_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_f282a(this: *mut Self) {
        __optional_storage_base_CfgAssembler::__Cr_dtor_3bff3(this as *mut __optional_storage_base_CfgAssembler);
    }
}

impl rt::Destroy for __optional_copy_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_ImplicitParameters_0) {
        __optional_copy_base_ImplicitParameters_0::__Cr_dtor_78fb1(this)
    }
}

impl __optional_copy_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ImplicitParameters_ref(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self {
            base: __optional_storage_base_ImplicitParameters::new_in_place_t_ImplicitParameters_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78fb1(this: *mut Self) {
        __optional_storage_base_ImplicitParameters::__Cr_dtor_a5aa1(
            this as *mut __optional_storage_base_ImplicitParameters,
        );
    }
}

impl rt::Destroy for __optional_copy_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_LocationReference_0) {
        __optional_copy_base_LocationReference_0::__Cr_dtor_2631d(this)
    }
}

impl __optional_copy_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_1c02a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_storage_base_LocationReference::__Cr_ctor_in_place_t_LocationReference_ref_096fc(
            this as *mut __optional_storage_base_LocationReference,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_96fb0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_storage_base_LocationReference::__Cr_ctor_in_place_t_LocationReference_ref_fc803(
            this as *mut __optional_storage_base_LocationReference,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2631d(this: *mut Self) {
        __optional_storage_base_LocationReference::__Cr_dtor_d9285(
            this as *mut __optional_storage_base_LocationReference,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_base_LocationReference_0_ref(this: *mut Self, __opt: *const Self) {
        __optional_storage_base_LocationReference::__Cr_ctor_95bcf(
            this as *mut __optional_storage_base_LocationReference,
        );

        __optional_storage_base_LocationReference::__construct_from_0806(
            this as *mut __optional_storage_base_LocationReference,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_copy_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_NameAndType_0) {
        __optional_copy_base_NameAndType_0::__Cr_dtor_d7c29(this)
    }
}

impl __optional_copy_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_NameAndType_ref(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_storage_base_NameAndType::ctor_in_place_t_NameAndType_ref(
            this as *mut __optional_storage_base_NameAndType,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d7c29(this: *mut Self) {
        __optional_storage_base_NameAndType::__Cr_dtor_7c4ca(this as *mut __optional_storage_base_NameAndType);
    }
}

impl rt::Destroy for __optional_copy_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_ParseResult_0) {
        __optional_copy_base_ParseResult_0::__Cr_dtor_41525(this)
    }
}

impl __optional_copy_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ParseResult_ref(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self {
            base: __optional_storage_base_ParseResult::new_in_place_t_ParseResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_41525(this: *mut Self) {
        __optional_storage_base_ParseResult::__Cr_dtor_63e3f(this as *mut __optional_storage_base_ParseResult);
    }
}

impl rt::Destroy for __optional_copy_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_SourceFileMap_0) {
        __optional_copy_base_SourceFileMap_0::__Cr_dtor_95b5d(this)
    }
}

impl __optional_copy_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_95b5d(this: *mut Self) {
        __optional_storage_base_SourceFileMap::__Cr_dtor_d68e3(this as *mut __optional_storage_base_SourceFileMap);
    }
}

impl rt::Destroy for __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_SpecializationKey_GenericType_0) {
        __optional_copy_base_SpecializationKey_GenericType_0::__Cr_dtor_8a608(this)
    }
}

impl __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationKey_GenericType_ref(
        p1: in_place_t,
        p2: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_SpecializationKey_GenericType::new_in_place_t_SpecializationKey_GenericType_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8a608(this: *mut Self) {
        __optional_storage_base_SpecializationKey_GenericType::__Cr_dtor_be60d(
            this as *mut __optional_storage_base_SpecializationKey_GenericType,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_base_SpecializationKey_GenericType_0_ref(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_SpecializationKey_GenericType::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_SpecializationKey_GenericType, base.__engaged_) + size_of::<bool>(),
        );

        __optional_storage_base_SpecializationKey_GenericType::__construct_from_d5f4(
            this as *mut __optional_storage_base_SpecializationKey_GenericType,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_copy_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_const_Type_ptr_0) {
        __optional_copy_base_Stack_const_Type_ptr_0::__Cr_dtor_d6d1b(this)
    }
}

impl __optional_copy_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_0d398(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack<*const Type>,
    ) {
        __optional_storage_base_Stack_const_Type_ptr::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_1a06a(
            this as *mut __optional_storage_base_Stack_const_Type_ptr,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_bd34a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack<*const Type>,
    ) {
        __optional_storage_base_Stack_const_Type_ptr::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_504f7(
            this as *mut __optional_storage_base_Stack_const_Type_ptr,
            p1,
            p2,
        );
    }
}

impl rt::Destroy for __optional_copy_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_string_0) {
        __optional_copy_base_Stack_string_0::__Cr_dtor_17bb2(this)
    }
}

impl __optional_copy_base_Stack_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_17bb2(this: *mut Self) {
        __optional_storage_base_Stack_string::__Cr_dtor_65924(this as *mut __optional_storage_base_Stack_string);
    }
}

impl rt::Destroy for __optional_copy_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_DefinitionLocation_0) {
        __optional_copy_base_Stack_DefinitionLocation_0::__Cr_dtor_d6d1b(this)
    }
}

impl rt::Destroy for __optional_copy_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_TorqueMessage_0) {
        __optional_copy_base_TorqueMessage_0::__Cr_dtor_459e5(this)
    }
}

impl __optional_copy_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_459e5(this: *mut Self) {
        __optional_storage_base_TorqueMessage::__Cr_dtor_59dfb(this as *mut __optional_storage_base_TorqueMessage);
    }
}

impl rt::Destroy for __optional_copy_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_VisitResult_0) {
        __optional_copy_base_VisitResult_0::__Cr_dtor_31db1(this)
    }
}

impl __optional_copy_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_31db1(this: *mut Self) {
        __optional_storage_base_VisitResult::__Cr_dtor_39fc9(this as *mut __optional_storage_base_VisitResult);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_base_VisitResult_0_ref(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_VisitResult::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_VisitResult, base.__engaged_) + size_of::<bool>(),
        );

        __optional_storage_base_VisitResult::__construct_from_48e1(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_copy_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_base_IncludeGuardScope_0::__Cr_dtor_ce5d4(this)
    }
}

impl __optional_copy_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ce5d4(this: *mut Self) {
        __optional_storage_base_IncludeGuardScope::__Cr_dtor_97e91(
            this as *mut __optional_storage_base_IncludeGuardScope,
        );
    }
}

impl __optional_move_base_252d {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationDeclaration_ptr_ref(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*const SpecializationDeclaration>::new_in_place_t_SpecializationDeclaration_ptr_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr___optional_move_base_function_fn_0_70ab8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_move_base_function_fn_0_70ab8) {
        __Cr___optional_move_base_function_fn_0_70ab8::__Cr_dtor_9699d(this)
    }
}

impl __Cr___optional_move_base_function_fn_0_70ab8 {
    #[inline]
    pub unsafe fn new_in_place_t_function_fn_ref(
        p1: in_place_t,
        p2: *mut __Cr_function_703b7<*mut LocationReference>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_function_fn_0_0794e::new_in_place_t_function_fn_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9699d(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_0794e::__Cr_dtor_95d4e(
            this as *mut __Cr___optional_copy_base_function_fn_0_0794e,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_cdf0a(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_0794e::__Cr_ctor___optional_copy_base_function_fn_0_ref_1a3c1(
            this as *mut __Cr___optional_copy_base_function_fn_0_0794e,
            p1 as *const __Cr___optional_copy_base_function_fn_0_0794e,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_836a1(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_0794e::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_0794e, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_a83b7::__construct_from_ff34(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_8884b(this: *mut Self, p1: in_place_t, p2: *mut basic_string<i8>) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_e1c8e(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_0c0c3(this: *mut Self, p1: *const Self) {
        __optional_copy_base_string_0::__Cr_ctor___optional_copy_base_string_0_ref_d0c63(
            this as *mut __optional_copy_base_string_0,
            p1 as *const __optional_copy_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_ea4d4(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_string_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_string_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_string::__Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_fef1e(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_tuple_usize_string_0) {
        __optional_move_base_tuple_usize_string_0::__Cr_dtor_fb46e(this)
    }
}

impl __optional_move_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_usize_string_ref(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_copy_base_tuple_usize_string_0::ctor_in_place_t_tuple_usize_string_ref(
            this as *mut __optional_copy_base_tuple_usize_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fb46e(this: *mut Self) {
        __optional_copy_base_tuple_usize_string_0::__Cr_dtor_c485c(
            this as *mut __optional_copy_base_tuple_usize_string_0,
        );
    }
}

impl rt::Destroy for __optional_move_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_const_Type_ptr_0) {
        __optional_move_base_vector_const_Type_ptr_0::__Cr_dtor_408bd(this)
    }
}

impl rt::Destroy for __optional_move_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_TypeConstraint_0) {
        __optional_move_base_vector_TypeConstraint_0::__Cr_dtor_408bd(this)
    }
}

impl rt::Destroy for __optional_move_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_TypeExpression_ptr_0) {
        __optional_move_base_vector_TypeExpression_ptr_0::__Cr_dtor_408bd(this)
    }
}

impl rt::Destroy for __optional_move_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_AnnotationParameter_0) {
        __optional_move_base_AnnotationParameter_0::__Cr_dtor_fdb93(this)
    }
}

impl __optional_move_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_AnnotationParameter_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AnnotationParameter,
    ) {
        __optional_copy_base_AnnotationParameter_0::ctor_in_place_t_AnnotationParameter_ref(
            this as *mut __optional_copy_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fdb93(this: *mut Self) {
        __optional_copy_base_AnnotationParameter_0::__Cr_dtor_fb0c2(
            this as *mut __optional_copy_base_AnnotationParameter_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_AnnotationParameter_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_AnnotationParameter_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_AnnotationParameter_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_AnnotationParameter::__construct_from_e8a9(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_base_Binding_LocalLabel_0::__Cr_dtor_a8771(this)
    }
}

impl __optional_move_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a8771(this: *mut Self) {
        __optional_copy_base_Binding_LocalLabel_0::__Cr_dtor_6a613(
            this as *mut __optional_copy_base_Binding_LocalLabel_0,
        );
    }
}

impl rt::Destroy for __optional_move_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_BitField_0) {
        __optional_move_base_BitField_0::__Cr_dtor_85514(this)
    }
}

impl __optional_move_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_85514(this: *mut Self) {
        __optional_copy_base_BitField_0::__Cr_dtor_86c3c(this as *mut __optional_copy_base_BitField_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_BitField_0_ref_77422(this: *mut Self, p1: *const Self) {
        __optional_copy_base_BitField_0::ctor___optional_copy_base_BitField_0_ref(
            this as *mut __optional_copy_base_BitField_0,
            p1 as *const __optional_copy_base_BitField_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_BitField_0_ref_54fdb(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_BitField_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_BitField_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_BitField::__construct_from___optional_move_base_BitField_0(
            this as *mut __optional_storage_base_BitField,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_move_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_CfgAssembler_0) {
        __optional_move_base_CfgAssembler_0::__Cr_dtor_971d4(this)
    }
}

impl __optional_move_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_971d4(this: *mut Self) {
        __optional_copy_base_CfgAssembler_0::__Cr_dtor_f282a(this as *mut __optional_copy_base_CfgAssembler_0);
    }
}

impl rt::Destroy for __optional_move_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_ImplicitParameters_0) {
        __optional_move_base_ImplicitParameters_0::__Cr_dtor_9e056(this)
    }
}

impl __optional_move_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ImplicitParameters_ref(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self {
            base: __optional_copy_base_ImplicitParameters_0::new_in_place_t_ImplicitParameters_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9e056(this: *mut Self) {
        __optional_copy_base_ImplicitParameters_0::__Cr_dtor_78fb1(
            this as *mut __optional_copy_base_ImplicitParameters_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_ImplicitParameters_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ImplicitParameters_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_ImplicitParameters_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_ImplicitParameters::__construct_from_da28(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_LocationReference_0) {
        __optional_move_base_LocationReference_0::__Cr_dtor_676ab(this)
    }
}

impl __optional_move_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_dafe7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_copy_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_96fb0(
            this as *mut __optional_copy_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_76d40(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_copy_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_1c02a(
            this as *mut __optional_copy_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_676ab(this: *mut Self) {
        __optional_copy_base_LocationReference_0::__Cr_dtor_2631d(
            this as *mut __optional_copy_base_LocationReference_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_LocationReference_0_ref_7b57d(this: *mut Self, p1: *const Self) {
        __optional_copy_base_LocationReference_0::ctor___optional_copy_base_LocationReference_0_ref(
            this as *mut __optional_copy_base_LocationReference_0,
            p1 as *const __optional_copy_base_LocationReference_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_LocationReference_0_ref_9053c(this: *mut Self, __opt: *mut Self) {
        __optional_copy_base_LocationReference_0::ctor(this as *mut __optional_copy_base_LocationReference_0);
        __optional_storage_base_LocationReference::__construct_from_727d(
            this as *mut __optional_storage_base_LocationReference,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_move_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_NameAndType_0) {
        __optional_move_base_NameAndType_0::__Cr_dtor_a1a6f(this)
    }
}

impl __optional_move_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_NameAndType_ref(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_copy_base_NameAndType_0::ctor_in_place_t_NameAndType_ref(
            this as *mut __optional_copy_base_NameAndType_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a1a6f(this: *mut Self) {
        __optional_copy_base_NameAndType_0::__Cr_dtor_d7c29(this as *mut __optional_copy_base_NameAndType_0);
    }
}

impl rt::Destroy for __optional_move_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_ParseResult_0) {
        __optional_move_base_ParseResult_0::__Cr_dtor_f96da(this)
    }
}

impl __optional_move_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ParseResult_ref(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self {
            base: __optional_copy_base_ParseResult_0::new_in_place_t_ParseResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f96da(this: *mut Self) {
        __optional_copy_base_ParseResult_0::__Cr_dtor_41525(this as *mut __optional_copy_base_ParseResult_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_ParseResult_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ParseResult_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_ParseResult_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_ParseResult::__construct_from_24e4(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_SourceFileMap_0) {
        __optional_move_base_SourceFileMap_0::__Cr_dtor_2e77a(this)
    }
}

impl __optional_move_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2e77a(this: *mut Self) {
        __optional_copy_base_SourceFileMap_0::__Cr_dtor_95b5d(this as *mut __optional_copy_base_SourceFileMap_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_SourceFileMap_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_SourceFileMap_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_SourceFileMap_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_SourceFileMap::__construct_from_9a75(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_SpecializationKey_GenericType_0) {
        __optional_move_base_SpecializationKey_GenericType_0::__Cr_dtor_65341(this)
    }
}

impl __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationKey_GenericType_ref(
        p1: in_place_t,
        p2: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self {
            base:
                __optional_copy_base_SpecializationKey_GenericType_0::new_in_place_t_SpecializationKey_GenericType_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_65341(this: *mut Self) {
        __optional_copy_base_SpecializationKey_GenericType_0::__Cr_dtor_8a608(
            this as *mut __optional_copy_base_SpecializationKey_GenericType_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_SpecializationKey_GenericType_0_ref(this: *mut Self, p1: *const Self) {
        __optional_copy_base_SpecializationKey_GenericType_0::ctor___optional_copy_base_SpecializationKey_GenericType_0_ref(this as *mut __optional_copy_base_SpecializationKey_GenericType_0, p1 as *const __optional_copy_base_SpecializationKey_GenericType_0);
    }
}

impl rt::Destroy for __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_const_Type_ptr_0) {
        __optional_move_base_Stack_const_Type_ptr_0::__Cr_dtor_f9e5d(this)
    }
}

impl __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_f3989(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack<*const Type>,
    ) {
        __optional_copy_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_0d398(
            this as *mut __optional_copy_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a95cb(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack<*const Type>,
    ) {
        __optional_copy_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_bd34a(
            this as *mut __optional_copy_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_Stack_const_Type_ptr_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_Stack_const_Type_ptr_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_Stack_const_Type_ptr_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_Stack_const_Type_ptr::__construct_from_486c(&raw mut (*this).base.base, __opt);
    }
}

impl rt::Destroy for __optional_move_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_string_0) {
        __optional_move_base_Stack_string_0::__Cr_dtor_ce2fd(this)
    }
}

impl __optional_move_base_Stack_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ce2fd(this: *mut Self) {
        __optional_copy_base_Stack_string_0::__Cr_dtor_17bb2(this as *mut __optional_copy_base_Stack_string_0);
    }
}

impl rt::Destroy for __optional_move_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_DefinitionLocation_0) {
        __optional_move_base_Stack_DefinitionLocation_0::__Cr_dtor_f9e5d(this)
    }
}

impl rt::Destroy for __optional_move_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_TorqueMessage_0) {
        __optional_move_base_TorqueMessage_0::__Cr_dtor_4de5f(this)
    }
}

impl __optional_move_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_4de5f(this: *mut Self) {
        __optional_copy_base_TorqueMessage_0::__Cr_dtor_459e5(this as *mut __optional_copy_base_TorqueMessage_0);
    }
}

impl rt::Destroy for __optional_move_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_VisitResult_0) {
        __optional_move_base_VisitResult_0::__Cr_dtor_3ba22(this)
    }
}

impl __optional_move_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_3ba22(this: *mut Self) {
        __optional_copy_base_VisitResult_0::__Cr_dtor_31db1(this as *mut __optional_copy_base_VisitResult_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_VisitResult_0_ref_f3761(this: *mut Self, p1: *const Self) {
        __optional_copy_base_VisitResult_0::ctor___optional_copy_base_VisitResult_0_ref(
            this as *mut __optional_copy_base_VisitResult_0,
            p1 as *const __optional_copy_base_VisitResult_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_VisitResult_0_ref_59c68(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_VisitResult_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_VisitResult_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_VisitResult::__construct_from_75f4(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
    }
}

impl rt::Destroy for __optional_move_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_base_IncludeGuardScope_0::__Cr_dtor_a662e(this)
    }
}

impl __optional_move_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a662e(this: *mut Self) {
        __optional_copy_base_IncludeGuardScope_0::__Cr_dtor_ce5d4(
            this as *mut __optional_copy_base_IncludeGuardScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_754c9<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationDeclaration_ptr_ref(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: __optional_move_base_252d::new_in_place_t_SpecializationDeclaration_ptr_ref(p1, p2) }
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_function_fn_0_414b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_copy_assign_base_function_fn_0_414b2) {
        __Cr___optional_copy_assign_base_function_fn_0_414b2::__Cr_dtor_31fa6(this)
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_414b2 {
    #[inline]
    pub unsafe fn new_in_place_t_function_fn_ref(
        p1: in_place_t,
        p2: *mut __Cr_function_703b7<*mut LocationReference>,
    ) -> Self {
        Self {
            base: __Cr___optional_move_base_function_fn_0_70ab8::new_in_place_t_function_fn_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_31fa6(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_70ab8::__Cr_dtor_9699d(
            this as *mut __Cr___optional_move_base_function_fn_0_70ab8,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_24b11(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_70ab8::__Cr_ctor___optional_move_base_function_fn_0_ref_cdf0a(
            this as *mut __Cr___optional_move_base_function_fn_0_70ab8,
            p1 as *const __Cr___optional_move_base_function_fn_0_70ab8,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_2801f(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_70ab8::__Cr_ctor___optional_move_base_function_fn_0_ref_836a1(
            this as *mut __Cr___optional_move_base_function_fn_0_70ab8,
            p1 as *mut __Cr___optional_move_base_function_fn_0_70ab8,
        );
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_8e711(this: *mut Self, p1: in_place_t, p2: *mut basic_string<i8>) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_8884b(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_268c3(this: *mut Self, p1: *const Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_0c0c3(
            this as *mut __optional_move_base_string_0,
            p1 as *const __optional_move_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_27e81(this: *mut Self, p1: *mut Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_ea4d4(
            this as *mut __optional_move_base_string_0,
            p1 as *mut __optional_move_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___optional_copy_assign_base_string_0_ref_181a2(
        this: *mut Self,
        __opt: *const Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_8108(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<tuple_usize_string, __optional_move_base_tuple_usize_string_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            tuple_usize_string,
            __optional_move_base_tuple_usize_string_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_dtor_471ed(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_usize_string, __optional_move_base_tuple_usize_string_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_usize_string_ref(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_move_base_tuple_usize_string_0::ctor_in_place_t_tuple_usize_string_ref(
            this as *mut __optional_move_base_tuple_usize_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_471ed(this: *mut Self) {
        __optional_move_base_tuple_usize_string_0::__Cr_dtor_fb46e(
            this as *mut __optional_move_base_tuple_usize_string_0,
        );
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            vector_const_Type_ptr,
            __optional_move_base_vector_const_Type_ptr_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_dtor_82285(this)
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            vector_TypeConstraint,
            __optional_move_base_vector_TypeConstraint_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>::__Cr_dtor_82285(this)
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<
        vector_TypeExpression_ptr,
        __optional_move_base_vector_TypeExpression_ptr_0,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            vector_TypeExpression_ptr,
            __optional_move_base_vector_TypeExpression_ptr_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            vector_TypeExpression_ptr,
            __optional_move_base_vector_TypeExpression_ptr_0,
        >::__Cr_dtor_82285(this)
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            AnnotationParameter,
            __optional_move_base_AnnotationParameter_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_a7186(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_AnnotationParameter_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AnnotationParameter,
    ) {
        __optional_move_base_AnnotationParameter_0::ctor_in_place_t_AnnotationParameter_ref(
            this as *mut __optional_move_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7186(this: *mut Self) {
        __optional_move_base_AnnotationParameter_0::__Cr_dtor_fdb93(
            this as *mut __optional_move_base_AnnotationParameter_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_AnnotationParameter_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_AnnotationParameter_0::ctor___optional_move_base_AnnotationParameter_0_ref(
            this as *mut __optional_move_base_AnnotationParameter_0,
            p1 as *mut __optional_move_base_AnnotationParameter_0,
        );
    }
}

impl rt::Destroy for __optional_copy_assign_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_assign_base_Binding_LocalLabel_0::__Cr_dtor_1fec5(this)
    }
}

impl __optional_copy_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1fec5(this: *mut Self) {
        __optional_move_base_Binding_LocalLabel_0::__Cr_dtor_a8771(
            this as *mut __optional_move_base_Binding_LocalLabel_0,
        );
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>) {
        __Cr___optional_copy_assign_base_bbc01::<BitField, __optional_move_base_BitField_0>::__Cr_dtor_62c37(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_62c37(this: *mut Self) {
        __optional_move_base_BitField_0::__Cr_dtor_85514(this as *mut __optional_move_base_BitField_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_BitField_0_ref_0505c(this: *mut Self, p1: *const Self) {
        __optional_move_base_BitField_0::__Cr_ctor___optional_move_base_BitField_0_ref_77422(
            this as *mut __optional_move_base_BitField_0,
            p1 as *const __optional_move_base_BitField_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_BitField_0_ref_dd458(this: *mut Self, p1: *mut Self) {
        __optional_move_base_BitField_0::__Cr_ctor___optional_move_base_BitField_0_ref_54fdb(
            this as *mut __optional_move_base_BitField_0,
            p1 as *mut __optional_move_base_BitField_0,
        );
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<CfgAssembler, __optional_move_base_CfgAssembler_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<CfgAssembler, __optional_move_base_CfgAssembler_0>::__Cr_dtor_3e636(
            this,
        )
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3e636(this: *mut Self) {
        __optional_move_base_CfgAssembler_0::__Cr_dtor_971d4(this as *mut __optional_move_base_CfgAssembler_0);
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<ImplicitParameters, __optional_move_base_ImplicitParameters_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_0b73f(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ImplicitParameters_ref(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self {
            base: __optional_move_base_ImplicitParameters_0::new_in_place_t_ImplicitParameters_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0b73f(this: *mut Self) {
        __optional_move_base_ImplicitParameters_0::__Cr_dtor_9e056(
            this as *mut __optional_move_base_ImplicitParameters_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_ImplicitParameters_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ImplicitParameters_0::ctor___optional_move_base_ImplicitParameters_0_ref(
            this as *mut __optional_move_base_ImplicitParameters_0,
            p1 as *mut __optional_move_base_ImplicitParameters_0,
        );
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_dtor_ecc0c(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_f7150(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_move_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_76d40(
            this as *mut __optional_move_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_9b1e9(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_move_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_dafe7(
            this as *mut __optional_move_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ecc0c(this: *mut Self) {
        __optional_move_base_LocationReference_0::__Cr_dtor_676ab(
            this as *mut __optional_move_base_LocationReference_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_LocationReference_0_abcb6(this: *mut Self, p1: *const Self) {
        __optional_move_base_LocationReference_0::__Cr_ctor___optional_move_base_LocationReference_0_ref_7b57d(
            this as *mut __optional_move_base_LocationReference_0,
            p1 as *const __optional_move_base_LocationReference_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_LocationReference_0_41c2a(this: *mut Self, p1: *mut Self) {
        __optional_move_base_LocationReference_0::__Cr_ctor___optional_move_base_LocationReference_0_ref_9053c(
            this as *mut __optional_move_base_LocationReference_0,
            p1 as *mut __optional_move_base_LocationReference_0,
        );
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<NameAndType, __optional_move_base_NameAndType_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<NameAndType, __optional_move_base_NameAndType_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<NameAndType, __optional_move_base_NameAndType_0>::__Cr_dtor_78693(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<NameAndType, __optional_move_base_NameAndType_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_NameAndType_ref(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_move_base_NameAndType_0::ctor_in_place_t_NameAndType_ref(
            this as *mut __optional_move_base_NameAndType_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78693(this: *mut Self) {
        __optional_move_base_NameAndType_0::__Cr_dtor_a1a6f(this as *mut __optional_move_base_NameAndType_0);
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_dtor_54831(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ParseResult_ref(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self {
            base: __optional_move_base_ParseResult_0::new_in_place_t_ParseResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_54831(this: *mut Self) {
        __optional_move_base_ParseResult_0::__Cr_dtor_f96da(this as *mut __optional_move_base_ParseResult_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_ParseResult_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ParseResult_0::ctor___optional_move_base_ParseResult_0_ref(
            this as *mut __optional_move_base_ParseResult_0,
            p1 as *mut __optional_move_base_ParseResult_0,
        );
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_72896(
            this,
        )
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_72896(this: *mut Self) {
        __optional_move_base_SourceFileMap_0::__Cr_dtor_2e77a(this as *mut __optional_move_base_SourceFileMap_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_SourceFileMap_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_SourceFileMap_0::ctor___optional_move_base_SourceFileMap_0_ref(
            this as *mut __optional_move_base_SourceFileMap_0,
            p1 as *mut __optional_move_base_SourceFileMap_0,
        );
    }
}

impl rt::Destroy for __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_SpecializationKey_GenericType_0) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::__Cr_dtor_3e37f(this)
    }
}

impl __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationKey_GenericType_ref(
        p1: in_place_t,
        p2: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self {
            base:
                __optional_move_base_SpecializationKey_GenericType_0::new_in_place_t_SpecializationKey_GenericType_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3e37f(this: *mut Self) {
        __optional_move_base_SpecializationKey_GenericType_0::__Cr_dtor_65341(
            this as *mut __optional_move_base_SpecializationKey_GenericType_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_SpecializationKey_GenericType_0_ref(
        this: *mut Self,
        p1: *const Self,
    ) {
        __optional_move_base_SpecializationKey_GenericType_0::ctor___optional_move_base_SpecializationKey_GenericType_0_ref(this as *mut __optional_move_base_SpecializationKey_GenericType_0, p1 as *const __optional_move_base_SpecializationKey_GenericType_0);
    }
}

impl rt::Destroy for __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_const_Type_ptr_0) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::__Cr_dtor_b80b7(this)
    }
}

impl __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a13f7(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack<*const Type>,
    ) {
        __optional_move_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_f3989(
            this as *mut __optional_move_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_aa705(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack<*const Type>,
    ) {
        __optional_move_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a95cb(
            this as *mut __optional_move_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_Stack_const_Type_ptr_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_Stack_const_Type_ptr_0::ctor___optional_move_base_Stack_const_Type_ptr_0_ref(
            this as *mut __optional_move_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_move_base_Stack_const_Type_ptr_0,
        );
    }
}

impl rt::Destroy for __optional_copy_assign_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_string_0) {
        __optional_copy_assign_base_Stack_string_0::__Cr_dtor_b7171(this)
    }
}

impl __optional_copy_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b7171(this: *mut Self) {
        __optional_move_base_Stack_string_0::__Cr_dtor_ce2fd(this as *mut __optional_move_base_Stack_string_0);
    }
}

impl rt::Destroy for __optional_copy_assign_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_DefinitionLocation_0) {
        __optional_copy_assign_base_Stack_DefinitionLocation_0::__Cr_dtor_b80b7(this)
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<TorqueMessage, __optional_move_base_TorqueMessage_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_fb707(
            this,
        )
    }
}

impl __Cr___optional_copy_assign_base_bbc01<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_fb707(this: *mut Self) {
        __optional_move_base_TorqueMessage_0::__Cr_dtor_4de5f(this as *mut __optional_move_base_TorqueMessage_0);
    }
}

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_e934a(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e934a(this: *mut Self) {
        __optional_move_base_VisitResult_0::__Cr_dtor_3ba22(this as *mut __optional_move_base_VisitResult_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_158b6(this: *mut Self, p1: *const Self) {
        __optional_move_base_VisitResult_0::__Cr_ctor___optional_move_base_VisitResult_0_ref_f3761(
            this as *mut __optional_move_base_VisitResult_0,
            p1 as *const __optional_move_base_VisitResult_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_feda6(this: *mut Self, p1: *mut Self) {
        __optional_move_base_VisitResult_0::__Cr_ctor___optional_move_base_VisitResult_0_ref_59c68(
            this as *mut __optional_move_base_VisitResult_0,
            p1 as *mut __optional_move_base_VisitResult_0,
        );
    }
}

impl rt::Destroy
    for __Cr___optional_copy_assign_base_bbc01<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_copy_assign_base_bbc01<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>,
    ) {
        let _hidden = rt::hide_thrown();
        __Cr___optional_copy_assign_base_bbc01::<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>::__Cr_dtor_7fbc7(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7fbc7(this: *mut Self) {
        __optional_move_base_IncludeGuardScope_0::__Cr_dtor_a662e(
            this as *mut __optional_move_base_IncludeGuardScope_0,
        );
    }
}

impl __optional_copy_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn op_assign___optional_copy_assign_base_pair_i32_i32_0_ref(
        this: *mut Self,
        __opt: *const Self,
    ) -> *mut Self {
        __optional_storage_base_pair_i32_i32::__assign_from_c5ac(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl __Cr___optional_move_assign_base_0df29<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationDeclaration_ptr_ref(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const SpecializationDeclaration>::new_in_place_t_SpecializationDeclaration_ptr_ref(p1, p2) }
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_function_fn_0_73532 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_move_assign_base_function_fn_0_73532) {
        __Cr___optional_move_assign_base_function_fn_0_73532::__Cr_dtor_9b553(this)
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_73532 {
    #[inline]
    pub unsafe fn new_in_place_t_function_fn_ref(
        p1: in_place_t,
        p2: *mut __Cr_function_703b7<*mut LocationReference>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_function_fn_0_414b2::new_in_place_t_function_fn_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9b553(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_414b2::__Cr_dtor_31fa6(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_414b2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_db109(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_414b2::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_24b11(this as *mut __Cr___optional_copy_assign_base_function_fn_0_414b2, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_414b2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_a2074(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_414b2::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_2801f(this as *mut __Cr___optional_copy_assign_base_function_fn_0_414b2, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_414b2);
    }
}

impl rt::Destroy for __optional_move_assign_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_string_0) {
        __optional_move_assign_base_string_0::__Cr_dtor_76160(this)
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_44cef(this: *mut Self, p1: in_place_t, p2: *mut basic_string<i8>) {
        __optional_copy_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_8e711(
            this as *mut __optional_copy_assign_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_35564(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_string_0::__Cr_ctor___optional_copy_assign_base_string_0_ref_268c3(
            this as *mut __optional_copy_assign_base_string_0,
            __opt as *const __optional_copy_assign_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_2e543(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_string_0::__Cr_ctor___optional_copy_assign_base_string_0_ref_27e81(
            this as *mut __optional_copy_assign_base_string_0,
            p1 as *mut __optional_copy_assign_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___optional_move_assign_base_string_0_ref_27b28(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        __optional_copy_assign_base_string_0::__Cr_op_assign___optional_copy_assign_base_string_0_ref_181a2(
            this as *mut __optional_copy_assign_base_string_0,
            p1 as *const __optional_copy_assign_base_string_0,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___optional_move_assign_base_string_0_ref_81c86(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_0266(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<tuple_usize_string, __optional_move_base_tuple_usize_string_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            tuple_usize_string,
            __optional_move_base_tuple_usize_string_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_dtor_5743d(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_usize_string, __optional_move_base_tuple_usize_string_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_usize_string_ref(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::ctor_in_place_t_tuple_usize_string_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_usize_string, __optional_move_base_tuple_usize_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5743d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_dtor_471ed(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            vector_const_Type_ptr,
            __optional_move_base_vector_const_Type_ptr_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_dtor_5dd65(this)
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            vector_TypeConstraint,
            __optional_move_base_vector_TypeConstraint_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>::__Cr_dtor_5dd65(this)
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<
        vector_TypeExpression_ptr,
        __optional_move_base_vector_TypeExpression_ptr_0,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            vector_TypeExpression_ptr,
            __optional_move_base_vector_TypeExpression_ptr_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<
            vector_TypeExpression_ptr,
            __optional_move_base_vector_TypeExpression_ptr_0,
        >::__Cr_dtor_5dd65(this)
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            AnnotationParameter,
            __optional_move_base_AnnotationParameter_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_7316a(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_AnnotationParameter_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AnnotationParameter,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_in_place_t_AnnotationParameter_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7316a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_a7186(this as *mut __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_AnnotationParameter_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor___optional_copy_assign_base_AnnotationParameter_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
    }
}

impl rt::Destroy for __optional_move_assign_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_assign_base_Binding_LocalLabel_0::__Cr_dtor_7d194(this)
    }
}

impl __optional_move_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7d194(this: *mut Self) {
        __optional_copy_assign_base_Binding_LocalLabel_0::__Cr_dtor_1fec5(
            this as *mut __optional_copy_assign_base_Binding_LocalLabel_0,
        );
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>) {
        __Cr___optional_move_assign_base_a32dd::<BitField, __optional_move_base_BitField_0>::__Cr_dtor_2dbed(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2dbed(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<BitField, __optional_move_base_BitField_0>::__Cr_dtor_62c37(
            this as *mut __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_BitField_0_ref_126bf(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_bbc01::<BitField, __optional_move_base_BitField_0>::__Cr_ctor___optional_copy_assign_base_BitField_0_ref_0505c(this as *mut __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>, __opt as *const __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_BitField_0_ref_06509(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<BitField, __optional_move_base_BitField_0>::__Cr_ctor___optional_copy_assign_base_BitField_0_ref_dd458(this as *mut __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<BitField, __optional_move_base_BitField_0>);
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_BitField_0_ref(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_BitField::__assign_from_61d8(this as *mut __optional_storage_base_BitField, __opt);
        this
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<CfgAssembler, __optional_move_base_CfgAssembler_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<CfgAssembler, __optional_move_base_CfgAssembler_0>::__Cr_dtor_e14b1(
            this,
        )
    }
}

impl __Cr___optional_move_assign_base_a32dd<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e14b1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CfgAssembler, __optional_move_base_CfgAssembler_0>::__Cr_dtor_3e636(
            this as *mut __Cr___optional_copy_assign_base_bbc01<CfgAssembler, __optional_move_base_CfgAssembler_0>,
        );
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<ImplicitParameters, __optional_move_base_ImplicitParameters_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<
            ImplicitParameters,
            __optional_move_base_ImplicitParameters_0,
        >,
    ) {
        __Cr___optional_move_assign_base_a32dd::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_f1901(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ImplicitParameters_ref(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::new_in_place_t_ImplicitParameters_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f1901(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_0b73f(this as *mut __Cr___optional_copy_assign_base_bbc01<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_ImplicitParameters_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor___optional_copy_assign_base_ImplicitParameters_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<ImplicitParameters, __optional_move_base_ImplicitParameters_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_dtor_82510(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_da706(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor_in_place_t_LocationReference_ref_9b1e9(this as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_8f651(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor_in_place_t_LocationReference_ref_f7150(this as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_82510(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_dtor_ecc0c(this as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_LocationReference_0_6ee4b(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor___optional_copy_assign_base_LocationReference_0_abcb6(this as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>, __opt as *const __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_LocationReference_0_3fa65(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor___optional_copy_assign_base_LocationReference_0_41c2a(this as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<LocationReference, __optional_move_base_LocationReference_0>);
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<NameAndType, __optional_move_base_NameAndType_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<NameAndType, __optional_move_base_NameAndType_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<NameAndType, __optional_move_base_NameAndType_0>::__Cr_dtor_48997(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<NameAndType, __optional_move_base_NameAndType_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_NameAndType_ref(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __Cr___optional_copy_assign_base_bbc01::<NameAndType, __optional_move_base_NameAndType_0>::ctor_in_place_t_NameAndType_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<NameAndType, __optional_move_base_NameAndType_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48997(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<NameAndType, __optional_move_base_NameAndType_0>::__Cr_dtor_78693(
            this as *mut __Cr___optional_copy_assign_base_bbc01<NameAndType, __optional_move_base_NameAndType_0>,
        );
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_dtor_2516b(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ParseResult_ref(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<ParseResult, __optional_move_base_ParseResult_0>::new_in_place_t_ParseResult_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2516b(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_dtor_54831(
            this as *mut __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_ParseResult_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ParseResult, __optional_move_base_ParseResult_0>::ctor___optional_copy_assign_base_ParseResult_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<ParseResult, __optional_move_base_ParseResult_0>);
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_c54bb(
            this,
        )
    }
}

impl __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c54bb(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_72896(
            this as *mut __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_SourceFileMap_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SourceFileMap, __optional_move_base_SourceFileMap_0>::ctor___optional_copy_assign_base_SourceFileMap_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<SourceFileMap, __optional_move_base_SourceFileMap_0>);
    }
}

impl rt::Destroy for __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_SpecializationKey_GenericType_0) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::__Cr_dtor_c9275(this)
    }
}

impl __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t_SpecializationKey_GenericType_ref(
        p1: in_place_t,
        p2: *mut SpecializationKey<GenericType>,
    ) -> Self {
        Self { base: __optional_copy_assign_base_SpecializationKey_GenericType_0::new_in_place_t_SpecializationKey_GenericType_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c9275(this: *mut Self) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::__Cr_dtor_3e37f(
            this as *mut __optional_copy_assign_base_SpecializationKey_GenericType_0,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_SpecializationKey_GenericType_0_ref(
        this: *mut Self,
        __opt: *const Self,
    ) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::ctor___optional_copy_assign_base_SpecializationKey_GenericType_0_ref(this as *mut __optional_copy_assign_base_SpecializationKey_GenericType_0, __opt as *const __optional_copy_assign_base_SpecializationKey_GenericType_0);
    }
}

impl rt::Destroy for __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_const_Type_ptr_0) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::__Cr_dtor_82439(this)
    }
}

impl __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_dfa1d(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack<*const Type>,
    ) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a13f7(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_5a874(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack<*const Type>,
    ) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_aa705(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_Stack_const_Type_ptr_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::ctor___optional_copy_assign_base_Stack_const_Type_ptr_0_ref(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
        );
    }
}

impl rt::Destroy for __optional_move_assign_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_string_0) {
        __optional_move_assign_base_Stack_string_0::__Cr_dtor_0c6be(this)
    }
}

impl __optional_move_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_0c6be(this: *mut Self) {
        __optional_copy_assign_base_Stack_string_0::__Cr_dtor_b7171(
            this as *mut __optional_copy_assign_base_Stack_string_0,
        );
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_Stack_string_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_Stack_string::__assign_from_f412(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl rt::Destroy for __optional_move_assign_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_DefinitionLocation_0) {
        __optional_move_assign_base_Stack_DefinitionLocation_0::__Cr_dtor_82439(this)
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<TorqueMessage, __optional_move_base_TorqueMessage_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_ca1b8(
            this,
        )
    }
}

impl __Cr___optional_move_assign_base_a32dd<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ca1b8(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_fb707(
            this as *mut __Cr___optional_copy_assign_base_bbc01<TorqueMessage, __optional_move_base_TorqueMessage_0>,
        );
    }
}

impl rt::Destroy for __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>,
    ) {
        __Cr___optional_move_assign_base_a32dd::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_08132(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_08132(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_e934a(
            this as *mut __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_VisitResult_0_ref_89465(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_bbc01::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_158b6(this as *mut __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>, __opt as *const __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_VisitResult_0_ref_20daa(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_feda6(this as *mut __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<VisitResult, __optional_move_base_VisitResult_0>);
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_VisitResult_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_VisitResult::__assign_from_c5b1(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
        this
    }
}

impl rt::Destroy
    for __Cr___optional_move_assign_base_a32dd<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr___optional_move_assign_base_a32dd<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>,
    ) {
        let _hidden = rt::hide_thrown();
        __Cr___optional_move_assign_base_a32dd::<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>::__Cr_dtor_18a9d(this)
    }
}

impl __Cr___optional_move_assign_base_a32dd<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_18a9d(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>::__Cr_dtor_7fbc7(this as *mut __Cr___optional_copy_assign_base_bbc01<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>);
    }
}

impl __optional_move_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_pair_i32_i32_0_ref(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        __optional_copy_assign_base_pair_i32_i32_0::op_assign___optional_copy_assign_base_pair_i32_i32_0_ref(
            this as *mut __optional_copy_assign_base_pair_i32_i32_0,
            p1 as *const __optional_copy_assign_base_pair_i32_i32_0,
        );
        this
    }
}

impl __Cr___optional_move_assign_base_a32dd<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0> {
    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_vector_const_Type_ptr_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_vector_const_Type_ptr::__assign_from_187f(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl rt::Destroy for __Cr_optional_function_fn_dc3e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_function_fn_dc3e4) {
        __Cr_optional_function_fn_dc3e4::__Cr_dtor_589c3(this)
    }
}

impl __Cr_optional_function_fn_dc3e4 {
    #[inline]
    pub unsafe fn __Cr_dtor_589c3(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_73532::__Cr_dtor_9b553(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_73532,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_8dcaa(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_73532::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_db109(this as *mut __Cr___optional_move_assign_base_function_fn_0_73532, p1 as *const __Cr___optional_move_assign_base_function_fn_0_73532);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_f0e61(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_73532::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_a2074(this as *mut __Cr___optional_move_assign_base_function_fn_0_73532, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_73532);
    }

    #[inline]
    pub unsafe fn new_function_fn_0(__v: *mut __Cr_function_703b7<*mut LocationReference>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_function_fn_0_73532::new_in_place_t_function_fn_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>) {
        __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_dtor_dd825(this)
    }
}

impl __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dd825(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_dtor_5743d(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
    }

    #[inline]
    pub unsafe fn ctor_tuple_usize_string_0(this: *mut Self, __v: *mut tuple_usize_string) {
        __Cr___optional_move_assign_base_a32dd::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::ctor_in_place_t_tuple_usize_string_ref(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_usize_string, __optional_move_base_tuple_usize_string_0>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>,
    ) {
        __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_dtor_79b1d(
            this,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>,
    ) {
        __Cr_optional_695cf::<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0>::__Cr_dtor_79b1d(
            this,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>,
    ) {
        __Cr_optional_695cf::<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>::__Cr_dtor_79b1d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>) {
        __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_5ff30(this)
    }
}

impl __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5ff30(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_7316a(this as *mut __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
    }

    #[inline]
    pub unsafe fn ctor_optional_AnnotationParameter_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor___optional_move_assign_base_AnnotationParameter_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
    }

    #[inline]
    pub unsafe fn ctor_AnnotationParameter_0(this: *mut Self, __v: *mut AnnotationParameter) {
        __Cr___optional_move_assign_base_a32dd::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_in_place_t_AnnotationParameter_ref(this as *mut __Cr___optional_move_assign_base_a32dd<AnnotationParameter, __optional_move_base_AnnotationParameter_0>, in_place, __v);
    }
}

impl rt::Destroy for optional_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        optional_Binding_LocalLabel::__Cr_dtor_0ba4f(this)
    }
}

impl optional_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_0ba4f(this: *mut Self) {
        __optional_move_assign_base_Binding_LocalLabel_0::__Cr_dtor_7d194(
            this as *mut __optional_move_assign_base_Binding_LocalLabel_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_e7db(
        this: *mut Self,
        __args: *mut *mut BindingsManager<LocalLabel>,
        __args_2: *const *const i8,
        __args_3: *mut LocalLabel,
    ) -> *mut Binding<LocalLabel> {
        __Cr___optional_destruct_base_85709::<Binding<LocalLabel>>::__Cr_reset_f3584(
            this as *mut __Cr___optional_destruct_base_85709<Binding<LocalLabel>>,
        );
        __optional_storage_base_Binding_LocalLabel::__construct_0d8c(
            this as *mut __optional_storage_base_Binding_LocalLabel,
            *__args,
            *__args_2,
            __args_3,
        );
        __optional_storage_base_Binding_LocalLabel::__Cr___get_724cd(
            this as *mut __optional_storage_base_Binding_LocalLabel,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<BitField, __optional_move_base_BitField_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<BitField, __optional_move_base_BitField_0>) {
        __Cr_optional_695cf::<BitField, __optional_move_base_BitField_0>::__Cr_dtor_aa6e6(this)
    }
}

impl __Cr_optional_695cf<BitField, __optional_move_base_BitField_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_aa6e6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<BitField, __optional_move_base_BitField_0>::__Cr_dtor_2dbed(
            this as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_BitField_ref_62e42(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_a32dd::<BitField, __optional_move_base_BitField_0>::__Cr_ctor___optional_move_assign_base_BitField_0_ref_126bf(this as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>, p1 as *const __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_BitField_ref_b3d0f(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<BitField, __optional_move_base_BitField_0>::__Cr_ctor___optional_move_assign_base_BitField_0_ref_06509(this as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>);
    }

    #[inline]
    pub unsafe fn op_assign_optional_BitField_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<BitField, __optional_move_base_BitField_0>::op_assign___optional_move_assign_base_BitField_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<BitField, __optional_move_base_BitField_0>);
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn op_assign_BitField_0(this: *mut Self, __v: *mut BitField) -> *mut Self {
        if __optional_storage_base_BitField::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base_BitField)
        {
            BitField::torque_op_assign_BitField_ref_30d96(
                __optional_storage_base_BitField::__Cr___get_724cd(this as *mut __optional_storage_base_BitField),
                __v,
            );
        } else {
            __optional_storage_base_BitField::__construct_BitField(this as *mut __optional_storage_base_BitField, __v);
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<CfgAssembler, __optional_move_base_CfgAssembler_0>) {
        __Cr_optional_695cf::<CfgAssembler, __optional_move_base_CfgAssembler_0>::__Cr_dtor_d55e9(this)
    }
}

impl __Cr_optional_695cf<CfgAssembler, __optional_move_base_CfgAssembler_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d55e9(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CfgAssembler, __optional_move_base_CfgAssembler_0>::__Cr_dtor_e14b1(
            this as *mut __Cr___optional_move_assign_base_a32dd<CfgAssembler, __optional_move_base_CfgAssembler_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_578a3(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<CfgAssembler>::__Cr_reset_0a332(
            this as *mut __Cr___optional_destruct_base_85709<CfgAssembler>,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_CfgAssembler_0(this: *mut Self, __v: *mut CfgAssembler) -> *mut Self {
        if __optional_storage_base_CfgAssembler::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_CfgAssembler,
        ) {
            CfgAssembler::op_assign(
                __optional_storage_base_CfgAssembler::__Cr___get_724cd(
                    this as *mut __optional_storage_base_CfgAssembler,
                ),
                __v,
            );
        } else {
            __optional_storage_base_CfgAssembler::__construct_CfgAssembler(
                this as *mut __optional_storage_base_CfgAssembler,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>) {
        __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_a3f10(this)
    }
}

impl __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a3f10(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_f1901(this as *mut __Cr___optional_move_assign_base_a32dd<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    }

    #[inline]
    pub unsafe fn ctor_optional_ImplicitParameters_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor___optional_move_assign_base_ImplicitParameters_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ImplicitParameters, __optional_move_base_ImplicitParameters_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
    }

    #[inline]
    pub unsafe fn new_ImplicitParameters_0(__v: *mut ImplicitParameters) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::new_in_place_t_ImplicitParameters_ref(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<LocationReference, __optional_move_base_LocationReference_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<LocationReference, __optional_move_base_LocationReference_0>) {
        __Cr_optional_695cf::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_dtor_e1b3f(this)
    }
}

impl __Cr_optional_695cf<LocationReference, __optional_move_base_LocationReference_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_e1b3f(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_dtor_82510(this as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_LocationReference_ref_6d47f(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor___optional_move_assign_base_LocationReference_0_6ee4b(this as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>, p1 as *const __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_LocationReference_ref_88e62(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor___optional_move_assign_base_LocationReference_0_3fa65(this as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>);
    }

    #[inline]
    pub unsafe fn ctor_LocationReference_ref_0(this: *mut Self, __v: *mut LocationReference) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor_in_place_t_LocationReference_ref_8f651(this as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_LocationReference_0(this: *mut Self, __v: *mut LocationReference) {
        __Cr___optional_move_assign_base_a32dd::<LocationReference, __optional_move_base_LocationReference_0>::__Cr_ctor_in_place_t_LocationReference_ref_da706(this as *mut __Cr___optional_move_assign_base_a32dd<LocationReference, __optional_move_base_LocationReference_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn op_assign_LocationReference_0(this: *mut Self, __v: *mut LocationReference) -> *mut Self {
        if __optional_storage_base_LocationReference::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_LocationReference,
        ) {
            LocationReference::op_assign(
                __optional_storage_base_LocationReference::__Cr___get_724cd(
                    this as *mut __optional_storage_base_LocationReference,
                ),
                __v,
            );
        } else {
            __optional_storage_base_LocationReference::__construct_LocationReference(
                this as *mut __optional_storage_base_LocationReference,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>) {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_dtor_94654(this)
    }
}

impl __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_94654(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_dtor_2516b(
            this as *mut __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_ParseResult_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ParseResult, __optional_move_base_ParseResult_0>::ctor___optional_move_assign_base_ParseResult_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<ParseResult, __optional_move_base_ParseResult_0>);
    }
}

impl rt::Destroy for __Cr_optional_695cf<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<SourceFileMap, __optional_move_base_SourceFileMap_0>) {
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_b5afc(this)
    }
}

impl __Cr_optional_695cf<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5afc(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_c54bb(
            this as *mut __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_SourceFileMap_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SourceFileMap, __optional_move_base_SourceFileMap_0>::ctor___optional_move_assign_base_SourceFileMap_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<SourceFileMap, __optional_move_base_SourceFileMap_0>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(
        this: *mut Self,
        __v: *mut SourceFileMap,
    ) -> *mut Self {
        if __optional_storage_base_SourceFileMap::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            SourceFileMap::op_assign(
                __optional_storage_base_SourceFileMap::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_SourceFileMap::__Cr___construct_SourceFileMap_ref_SourceFileMap_ref_163_542a1(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for MaybeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeSpecializationKey) { MaybeSpecializationKey::__Cr_dtor_6a176(this) }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn __Cr_dtor_6a176(this: *mut Self) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::__Cr_dtor_c9275(
            this as *mut __optional_move_assign_base_SpecializationKey_GenericType_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_MaybeSpecializationKey_ref(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::ctor___optional_move_assign_base_SpecializationKey_GenericType_0_ref(this as *mut __optional_move_assign_base_SpecializationKey_GenericType_0, p1 as *const __optional_move_assign_base_SpecializationKey_GenericType_0);
    }

    #[inline]
    pub unsafe fn new_SpecializationKey_GenericType_0(__v: *mut SpecializationKey<GenericType>) -> Self {
        Self { base: __optional_move_assign_base_SpecializationKey_GenericType_0::new_in_place_t_SpecializationKey_GenericType_ref(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_value_const_0be17(this: *const Self) -> *const SpecializationKey<GenericType> {
        if !__optional_storage_base_SpecializationKey_GenericType::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_67af3();
        }
        __optional_storage_base_SpecializationKey_GenericType::__Cr___get_const_24041(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

impl rt::Destroy for optional_Stack_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_const_Type_ptr) { optional_Stack_const_Type_ptr::__Cr_dtor_e3323(this) }
}

impl rt::Destroy for optional_Stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_string) { optional_Stack_string::__Cr_dtor_6fef5(this) }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn __Cr_dtor_6fef5(this: *mut Self) {
        __optional_move_assign_base_Stack_string_0::__Cr_dtor_0c6be(
            this as *mut __optional_move_assign_base_Stack_string_0,
        );
    }

    #[inline]
    pub unsafe fn op_assign_optional_Stack_string_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_Stack_string_0::op_assign___optional_move_assign_base_Stack_string_0_ref(
            this as *mut __optional_move_assign_base_Stack_string_0,
            p1 as *mut __optional_move_assign_base_Stack_string_0,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_Stack_string_0(this: *mut Self, __v: *mut Stack<basic_string<i8>>) -> *mut Self {
        if __optional_storage_base_Stack_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base)
        {
            Stack::<basic_string<i8>>::op_assign_Stack_string_ref(
                __optional_storage_base_Stack_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Stack_string::__Cr___construct_T_163_7e2a3(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for optional_Stack_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_DefinitionLocation) {
        optional_Stack_DefinitionLocation::__Cr_dtor_e3323(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<TorqueMessage, __optional_move_base_TorqueMessage_0>) {
        __Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_8dec0(this)
    }
}

impl __Cr_optional_695cf<TorqueMessage, __optional_move_base_TorqueMessage_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8dec0(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_ca1b8(
            this as *mut __Cr___optional_move_assign_base_a32dd<TorqueMessage, __optional_move_base_TorqueMessage_0>,
        );
    }

    #[inline]
    pub unsafe fn op_assign_TorqueMessage_ref_0(this: *mut Self, __v: *mut TorqueMessage) -> *mut Self {
        if __optional_storage_base_TorqueMessage::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_TorqueMessage,
        ) {
            TorqueMessage::torque_op_assign_TorqueMessage_ref_60102(
                __optional_storage_base_TorqueMessage::__Cr___get_724cd(
                    this as *mut __optional_storage_base_TorqueMessage,
                ),
                __v,
            );
        } else {
            __optional_storage_base_TorqueMessage::__construct_TorqueMessage_ref(
                this as *mut __optional_storage_base_TorqueMessage,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0>) {
        __Cr_optional_695cf::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_61dea(this)
    }
}

impl __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_61dea(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_08132(
            this as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_VisitResult_ref_19f69(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_a32dd::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_ctor___optional_move_assign_base_VisitResult_0_ref_89465(this as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>, p1 as *const __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_VisitResult_ref_b33f1(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_ctor___optional_move_assign_base_VisitResult_0_ref_20daa(this as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_abaaa(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<VisitResult>::__Cr_reset_73fb6(
            this as *mut __Cr___optional_destruct_base_85709<VisitResult>,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_optional_VisitResult_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<VisitResult, __optional_move_base_VisitResult_0>::op_assign___optional_move_assign_base_VisitResult_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<VisitResult, __optional_move_base_VisitResult_0>);
        this
    }

    #[inline]
    pub unsafe fn op_assign_VisitResult_ref_0(this: *mut Self, __v: *mut VisitResult) -> *mut Self {
        if __optional_storage_base_VisitResult::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_VisitResult,
        ) {
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                __optional_storage_base_VisitResult::__Cr___get_724cd(this as *mut __optional_storage_base_VisitResult),
                __v,
            );
        } else {
            __optional_storage_base_VisitResult::__Cr___construct_VisitResult_ref_VisitResult_ref_163_6e978(
                this as *mut __optional_storage_base_VisitResult,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_VisitResult_0(this: *mut Self, __v: *mut VisitResult) -> *mut Self {
        if __optional_storage_base_VisitResult::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base_VisitResult,
        ) {
            VisitResult::torque_op_assign_VisitResult_ref_6850e(
                __optional_storage_base_VisitResult::__Cr___get_724cd(this as *mut __optional_storage_base_VisitResult),
                __v,
            );
        } else {
            __optional_storage_base_VisitResult::__construct_VisitResult(
                this as *mut __optional_storage_base_VisitResult,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>) {
        let _hidden = rt::hide_thrown();
        __Cr_optional_695cf::<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>::__Cr_dtor_5e31a(this)
    }
}

impl __Cr_optional_695cf<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5e31a(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>::__Cr_dtor_18a9d(this as *mut __Cr___optional_move_assign_base_a32dd<IncludeGuardScope, __optional_move_base_IncludeGuardScope_0>);
    }

    #[inline]
    pub unsafe fn emplace_File_ptr_string_0(
        this: *mut Self,
        __args: *mut *mut File,
        __args_2: *mut basic_string<i8>,
    ) -> *mut IncludeGuardScope {
        __Cr___optional_destruct_base_85709::<IncludeGuardScope>::__Cr_reset_217eb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_IncludeGuardScope::__construct_File_ptr_string(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_IncludeGuardScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_string_ref_c1eb7(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_string_0::__Cr_ctor___optional_move_assign_base_string_0_ref_35564(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *const __optional_move_assign_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_string_ref_aba3b(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_string_0::__Cr_ctor___optional_move_assign_base_string_0_ref_2e543(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_956fb(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_27b28(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *const __optional_move_assign_base_string_0,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_dc68f(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_81c86(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_0_string_ref_444_24273(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_string::__Cr___construct_string_ref_string_ref_163_30098(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_0_string_ref_444_2a0fe(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_string::__Cr___construct_string_string_ref_163_41524(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_value_585ec(this: *mut Self) -> *mut basic_string<i8> {
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            __Cr___throw_bad_optional_access_67af3();
        }
        __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn ctor_optional_Stack_const_Type_ptr_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::ctor___optional_move_assign_base_Stack_const_Type_ptr_0_ref(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(
        this: *mut Self,
        __v: *const Stack<*const Type>,
    ) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_dfa1d(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_5119f(
        this: *mut Self,
        __v: *mut Stack<*const Type>,
    ) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_5a874(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn op_assign_Stack_const_Type_ptr_ref_0(this: *mut Self, __v: *mut Stack<*const Type>) -> *mut Self {
        if __optional_storage_base_Stack_const_Type_ptr::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            Stack::<*const Type>::op_assign(
                __optional_storage_base_Stack_const_Type_ptr::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_Stack_const_Type_ptr::__construct_Stack_const_Type_ptr_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn new_c9fe(__v: *mut SpecializationDeclaration) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const SpecializationDeclaration>::new_in_place_t_SpecializationDeclaration_ptr_ref(in_place, __v) }
    }
}

impl __Cr_optional_695cf<NameAndType, __optional_move_base_NameAndType_0> {
    #[inline]
    pub unsafe fn ctor_NameAndType_ref_0(this: *mut Self, __v: *const NameAndType) {
        __Cr___optional_move_assign_base_a32dd::<NameAndType, __optional_move_base_NameAndType_0>::ctor_in_place_t_NameAndType_ref(this as *mut __Cr___optional_move_assign_base_a32dd<NameAndType, __optional_move_base_NameAndType_0>, in_place, __v);
    }
}

impl __Cr_optional_15d95<*const Callable> {
    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn ctor_Callable_ptr_0(this: *mut Self, __v: *mut __Cr_optional_15d95<*mut Callable>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<*const Callable>::__Cr_new_51559();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_move_assign_base_0df29<*const Callable>, base.base.base.base.base.__engaged_)
                + size_of::<bool>(),
        );
        __optional_storage_base_const_Callable_ptr::__construct_from_optional_Callable_ptr(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl optional_pair_i32_i32 {
    #[inline]
    pub unsafe fn op_assign_optional_pair_i32_i32_ref(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_pair_i32_i32_0::op_assign___optional_move_assign_base_pair_i32_i32_0_ref(
            this as *mut __optional_move_assign_base_pair_i32_i32_0,
            p1 as *const __optional_move_assign_base_pair_i32_i32_0,
        );
        this
    }
}

impl __Cr_optional_695cf<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0> {
    #[inline]
    pub unsafe fn op_assign_optional_vector_const_Type_ptr_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::op_assign___optional_move_assign_base_vector_const_Type_ptr_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>);
        this
    }

    #[inline]
    pub unsafe fn op_assign_vector_const_Type_ptr_ref_0(this: *mut Self, __v: *mut vector_const_Type_ptr) -> *mut Self {
        if __optional_storage_base_vector_const_Type_ptr::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            vector_const_Type_ptr::__Cr_op_assign_T_9e5ab(
                __optional_storage_base_vector_const_Type_ptr::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_vector_const_Type_ptr::__construct_vector_const_Type_ptr_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<vector_TypeConstraint, __optional_move_base_vector_TypeConstraint_0> {
    #[inline]
    pub unsafe fn op_assign_vector_TypeConstraint_0(this: *mut Self, __v: *mut vector_TypeConstraint) -> *mut Self {
        if __optional_storage_base_vector_TypeConstraint::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            vector_TypeConstraint::__Cr_op_assign_T_b4737(
                __optional_storage_base_vector_TypeConstraint::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_vector_TypeConstraint::__Cr___construct_T_163_93e79(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<ClassFieldIndexInfo> {
    #[inline]
    pub unsafe fn op_assign_ClassFieldIndexInfo_0(this: *mut Self, __v: ClassFieldIndexInfo) -> *mut Self {
        if __optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base_ClassFieldIndexInfo::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                __v;
        } else {
            __optional_storage_base_ClassFieldIndexInfo::__Cr___construct_T_163_2ad53(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<SourcePosition> {
    #[inline]
    pub unsafe fn op_assign_SourcePosition_ref_0(this: *mut Self, __v: *mut SourcePosition) -> *mut Self {
        if __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base_SourcePosition::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) = *__v;
        } else {
            __optional_storage_base_SourcePosition::__construct_SourcePosition_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<*const Type> {
    #[inline]
    pub unsafe fn value_or_mutrtcvoid_const(this: *const Self, __v: *mut *mut rt::c_void) -> *const Type {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_const_Type_ptr::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
        } else {
            std::ptr::null::<Type>()
        }
    }
}

impl __Cr_optional_15d95<*const AggregateType> {
    #[inline]
    pub unsafe fn value_or_mutrtcvoid(this: *mut Self, __v: *mut *mut rt::c_void) -> *const AggregateType {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_const_AggregateType_ptr::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            std::ptr::null::<AggregateType>()
        }
    }
}
