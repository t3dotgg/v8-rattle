//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_67af3;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{
    __optional_copy_assign_base_string_0, __optional_copy_base_string_0, __optional_destruct_base_string_0,
    __optional_move_assign_base_i32_1, __optional_move_assign_base_string_0, __optional_move_assign_base_usize_1,
    __optional_move_base_string_0, __optional_storage_base_i32, __optional_storage_base_string,
    __optional_storage_base_usize, optional_i32, optional_string, optional_usize,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::string::string;
use crate::src::torque::ast::{
    AnnotationParameter, ClassBody, ClassFieldIndexInfo, ConditionalExpression, Expression, ExpressionStatement,
    Identifier, ImplicitParameters, IntrinsicCallExpression, SpecializationDeclaration, Statement, TypeDeclaration,
    TypeExpression, VarDeclarationStatement,
};
use crate::src::torque::cfg::{Block, CfgAssembler};
use crate::src::torque::copies::lib::__functional::function::__Cr_function_fn_c4f1c;
use crate::src::torque::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227, __construct_at_0bbb,
    __construct_at_16b3, __construct_at_1b74, __construct_at_2137, __construct_at_4877, __construct_at_4eff,
    __construct_at_60b9, __construct_at_7758, __construct_at_87c9, __construct_at_8d98, __construct_at_8fc1,
    __construct_at_9287, __construct_at_94f9, __construct_at_9fe9, __construct_at_BitField_BitField_BitField_ptr,
    __construct_at_BitField_c49e, __construct_at_CfgAssembler_377b, __construct_at_Expression_ptr_9fbe,
    __construct_at_ParseResult_8387, __construct_at_SourceFileMap_91ad, __construct_at_SourceFileMap_c1d4,
    __construct_at_SourcePosition_6430, __construct_at_Stack_string_b1a2, __construct_at_Statement_ptr_6eb4,
    __construct_at_TorqueMessage_5630, __construct_at_VisitResult_12c1, __construct_at_VisitResult_9ae1,
    __construct_at_VisitResult_d843, __construct_at_a3e1, __construct_at_a70f, __construct_at_c6ed,
    __construct_at_cdc6, __construct_at_f381, __construct_at_function_fn_127a, __construct_at_function_fn_6fe1,
    __construct_at_pair_i32_i32_e462, __construct_at_string_string_string_ptr,
};
use crate::src::torque::copies::lib::__utility::swap::{swap_Binding_LocalLabel_ptr, swap_Binding_LocalValue_ptr};
use crate::src::torque::copies::lib::__vector::vector::{
    vector_TypeConstraint, vector_TypeExpression_ptr, vector_const_Type_ptr,
};
use crate::src::torque::copies::lib::tuple::tuple_usize_string;
use crate::src::torque::cpp_builder::{File, IncludeGuardScope};
use crate::src::torque::declarable::{Builtin, Builtin_Kind, Callable, GenericType};
use crate::src::torque::earley_parser::{ParseResult, Symbol};
use crate::src::torque::implementation_visitor::{
    Binding_LocalLabel, Binding_LocalValue, BindingsManager_LocalLabel, LocalLabel, LocationReference,
};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::layout_loader::StorageCategory;
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::types::{
    AggregateType, BitField, ClassType, NameAndType, ObjectSlotKind, SpecializationKey_GenericType, StructType, Type,
    VisitResult,
};
use crate::src::torque::utils::{StackRange, Stack_DefinitionLocation, Stack_const_Type_ptr, Stack_string, TorqueMessage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_function_fn_0 {
    pub __val_: __Cr_function_fn_c4f1c,
    pub __engaged_: bool,
}

impl __optional_destruct_base_function_fn_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_function_fn_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_function_fn_0) {
        __optional_destruct_base_function_fn_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_tuple_usize_string_0 {
    pub __val_: tuple_usize_string,
    pub __engaged_: bool,
}

impl __optional_destruct_base_tuple_usize_string_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_tuple_usize_string_0) {
        __optional_destruct_base_tuple_usize_string_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_vector_const_Type_ptr_0 {
    pub __val_: vector_const_Type_ptr,
    pub __engaged_: bool,
}

impl __optional_destruct_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_vector_const_Type_ptr_0) {
        __optional_destruct_base_vector_const_Type_ptr_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_vector_TypeConstraint_0 {
    pub __val_: vector_TypeConstraint,
    pub __engaged_: bool,
}

impl __optional_destruct_base_vector_TypeConstraint_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_vector_TypeConstraint_0) {
        __optional_destruct_base_vector_TypeConstraint_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_vector_TypeExpression_ptr_0 {
    pub __val_: vector_TypeExpression_ptr,
    pub __engaged_: bool,
}

impl __optional_destruct_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_vector_TypeExpression_ptr_0) {
        __optional_destruct_base_vector_TypeExpression_ptr_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_AnnotationParameter_0 {
    pub __val_: AnnotationParameter,
    pub __engaged_: bool,
}

impl __optional_destruct_base_AnnotationParameter_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_AnnotationParameter_0) {
        __optional_destruct_base_AnnotationParameter_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Binding_LocalLabel_0 {
    pub __val_: Binding_LocalLabel,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Binding_LocalLabel_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base_Binding_LocalLabel_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_BitField_0 {
    pub __val_: BitField,
    pub __engaged_: bool,
}

impl __optional_destruct_base_BitField_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_BitField_0) {
        __optional_destruct_base_BitField_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_CfgAssembler_0 {
    pub __val_: CfgAssembler,
    pub __engaged_: bool,
}

impl __optional_destruct_base_CfgAssembler_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_CfgAssembler_0) {
        __optional_destruct_base_CfgAssembler_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ImplicitParameters_0 {
    pub __val_: ImplicitParameters,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ImplicitParameters_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_ImplicitParameters_0) {
        __optional_destruct_base_ImplicitParameters_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_LocationReference_0 {
    pub __val_: LocationReference,
    pub __engaged_: bool,
}

impl __optional_destruct_base_LocationReference_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_LocationReference_0) {
        __optional_destruct_base_LocationReference_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_NameAndType_0 {
    pub __val_: NameAndType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_NameAndType_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_NameAndType_0) {
        __optional_destruct_base_NameAndType_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ParseResult_0 {
    pub __val_: ParseResult,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ParseResult_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_ParseResult_0) {
        __optional_destruct_base_ParseResult_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SourceFileMap_0 {
    pub __val_: SourceFileMap,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SourceFileMap_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_SourceFileMap_0) {
        __optional_destruct_base_SourceFileMap_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SpecializationKey_GenericType_0 {
    pub __val_: SpecializationKey_GenericType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_SpecializationKey_GenericType_0) {
        __optional_destruct_base_SpecializationKey_GenericType_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Stack_const_Type_ptr_0 {
    pub __val_: Stack_const_Type_ptr,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_Stack_const_Type_ptr_0) {
        __optional_destruct_base_Stack_const_Type_ptr_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Stack_string_0 {
    pub __val_: Stack_string,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_Stack_string_0) {
        __optional_destruct_base_Stack_string_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Stack_DefinitionLocation_0 {
    pub __val_: Stack_DefinitionLocation,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_Stack_DefinitionLocation_0) {
        __optional_destruct_base_Stack_DefinitionLocation_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TorqueMessage_0 {
    pub __val_: TorqueMessage,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TorqueMessage_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_TorqueMessage_0) {
        __optional_destruct_base_TorqueMessage_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_VisitResult_0 {
    pub __val_: VisitResult,
    pub __engaged_: bool,
}

impl __optional_destruct_base_VisitResult_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_VisitResult_0) {
        __optional_destruct_base_VisitResult_0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_IncludeGuardScope_0 {
    pub __val_: IncludeGuardScope,
    pub __engaged_: bool,
}

impl __optional_destruct_base_IncludeGuardScope_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base_IncludeGuardScope_0::dtor(this)
    }
}

impl __optional_destruct_base_function_fn_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_function_fn_c4f1c::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_usize_string::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            vector_const_Type_ptr::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            vector_TypeConstraint::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            vector_TypeExpression_ptr::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            AnnotationParameter::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Binding_LocalLabel::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_BitField_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            BitField::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            CfgAssembler::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            ImplicitParameters::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_LocationReference_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            LocationReference::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_NameAndType_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            NameAndType::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_ParseResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            ParseResult::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            SourceFileMap::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            SpecializationKey_GenericType::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Stack_const_Type_ptr::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Stack_string::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Stack_DefinitionLocation::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            TorqueMessage::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_VisitResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            VisitResult::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            IncludeGuardScope::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_function_fn_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(__Cr_function_fn_c4f1c), __engaged_: false } }
}

impl __optional_destruct_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(tuple_usize_string), __engaged_: false } }
}

impl __optional_destruct_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(vector_const_Type_ptr), __engaged_: false } }
}

impl __optional_destruct_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(vector_TypeConstraint), __engaged_: false } }
}

impl __optional_destruct_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(vector_TypeExpression_ptr), __engaged_: false } }
}

impl __optional_destruct_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(AnnotationParameter), __engaged_: false } }
}

impl __optional_destruct_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Binding_LocalLabel), __engaged_: false } }
}

impl __optional_destruct_base_BitField_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(BitField), __engaged_: false } }
}

impl __optional_destruct_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(ImplicitParameters), __engaged_: false } }
}

impl __optional_destruct_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_NameAndType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(NameAndType), __engaged_: false } }
}

impl __optional_destruct_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(ParseResult), __engaged_: false } }
}

impl __optional_destruct_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SourceFileMap), __engaged_: false } }
}

impl __optional_destruct_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SpecializationKey_GenericType), __engaged_: false } }
}

impl __optional_destruct_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Stack_const_Type_ptr), __engaged_: false } }
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Stack_string), __engaged_: false } }
}

impl __optional_destruct_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Stack_DefinitionLocation), __engaged_: false } }
}

impl __optional_destruct_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TorqueMessage), __engaged_: false } }
}

impl __optional_destruct_base_VisitResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(VisitResult), __engaged_: false } }
}

impl __optional_destruct_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(IncludeGuardScope), __engaged_: false } }
}

impl __optional_destruct_base_function_fn_0 {
    #[inline]
    pub unsafe fn new_function_fn(p1: in_place_t, __args: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { __val_: __Cr_function_fn_c4f1c::__Cr_new_function_fn_ref_dcadf(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_in_place_t_string_ref_96_f400b(
        this: *mut Self,
        p1: in_place_t,
        __args: *const string,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_const_string(this: *mut Self, p1: in_place_t, __args: *const string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_in_place_t_string_ref_96_c019c(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut string,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor_tuple_usize_string(this: *mut Self, p1: in_place_t, __args: *mut tuple_usize_string) {
        tuple_usize_string::__Cr_ctor_tuple_usize_string_ref_612ae(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new_vector_TypeExpression_ptr(p1: in_place_t, __args: *mut vector_TypeExpression_ptr) -> Self {
        Self { __val_: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_AnnotationParameter(this: *mut Self, p1: in_place_t, __args: *mut AnnotationParameter) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_ImplicitParameters(p1: in_place_t, __args: *mut ImplicitParameters) -> Self {
        Self { __val_: ImplicitParameters::new(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_LocationReference_0 {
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

impl __optional_destruct_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor_NameAndType_ref(this: *mut Self, p1: in_place_t, __args: *const NameAndType) {
        NameAndType::torque_ctor_NameAndType_ref_67b48(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_ParseResult(p1: in_place_t, __args: *mut ParseResult) -> Self {
        Self { __val_: ParseResult::new(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_SpecializationKey_GenericType(
        p1: in_place_t,
        __args: *mut SpecializationKey_GenericType,
    ) -> Self {
        Self { __val_: SpecializationKey_GenericType::new(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_ccb8c(
        this: *mut Self,
        p1: in_place_t,
        __args: *const Stack_const_Type_ptr,
    ) {
        Stack_const_Type_ptr::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_88b69(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Stack_const_Type_ptr,
    ) {
        Stack_const_Type_ptr::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn new_Stack_const_Type_ptr(p1: in_place_t, __args: *mut Stack_const_Type_ptr) -> Self {
        Self { __val_: Stack_const_Type_ptr::new_Stack_const_Type_ptr_ref(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new_Stack_string(p1: in_place_t, __args: *mut Stack_string) -> Self {
        Self { __val_: Stack_string::new_Stack_string_ref(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_reset_9fbd7(this: *mut Self) {
        if (*this).__engaged_ {
            string::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            vector_const_Type_ptr::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Binding_LocalLabel::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_BitField_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            BitField::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            CfgAssembler::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Stack_string_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Stack_string::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_VisitResult_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            VisitResult::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            IncludeGuardScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_AggregateType_ptr_1 {
    pub __val_: *const AggregateType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_const_AggregateType_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_Callable_ptr_1 {
    pub __val_: *const Callable,
    pub __engaged_: bool,
}

impl __optional_destruct_base_const_Callable_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_ClassType_ptr_1 {
    pub __val_: *const ClassType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_const_ClassType_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_b04a {
    pub __val_: *const SpecializationDeclaration,
    pub __engaged_: bool,
}

impl __optional_destruct_base_b04a {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_StructType_ptr_1 {
    pub __val_: *const StructType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_const_StructType_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_Type_ptr_1 {
    pub __val_: *const Type,
    pub __engaged_: bool,
}

impl __optional_destruct_base_const_Type_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut __optional_destruct_base_const_Type_ptr_1_Union) =
            *(p1 as *mut __optional_destruct_base_const_Type_ptr_1_Union);
        (*this).__engaged_ = (*p1).__engaged_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_pair_i32_i32_1 {
    pub __val_: pair_i32_i32,
    pub __engaged_: bool,
}

impl __optional_destruct_base_pair_i32_i32_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_StorageCategory_1 {
    pub __val_: StorageCategory,
    pub __engaged_: bool,
}

impl __optional_destruct_base_StorageCategory_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    pub __val_: *mut Binding_LocalLabel,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        *(this as *mut __optional_destruct_base_Binding_LocalLabel_ptr_1_Union) =
            *(p1 as *const __optional_destruct_base_Binding_LocalLabel_ptr_1_Union);
        (*this).__engaged_ = (*p1).__engaged_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Binding_LocalValue_ptr_1 {
    pub __val_: *mut Binding_LocalValue,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        *(this as *mut __optional_destruct_base_Binding_LocalValue_ptr_1_Union) =
            *(p1 as *const __optional_destruct_base_Binding_LocalValue_ptr_1_Union);
        (*this).__engaged_ = (*p1).__engaged_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Block_ptr_1 {
    pub __val_: *mut Block,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Block_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Builtin_ptr_1 {
    pub __val_: *mut Builtin,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Builtin_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Kind_1 {
    pub __val_: Builtin_Kind,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Kind_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Callable_ptr_1 {
    pub __val_: *mut Callable,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Callable_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ClassBody_ptr_1 {
    pub __val_: *mut ClassBody,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ClassBody_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ClassFieldIndexInfo_1 {
    pub __val_: ClassFieldIndexInfo,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ClassFieldIndexInfo_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_DefinitionLocation_1 {
    pub __val_: DefinitionLocation,
    pub __engaged_: bool,
}

impl __optional_destruct_base_DefinitionLocation_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Expression_ptr_1 {
    pub __val_: *mut Expression,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Expression_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_GenericType_ptr_1 {
    pub __val_: *mut GenericType,
    pub __engaged_: bool,
}

impl __optional_destruct_base_GenericType_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Identifier_ptr_1 {
    pub __val_: *mut Identifier,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Identifier_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ObjectSlotKind_1 {
    pub __val_: ObjectSlotKind,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ObjectSlotKind_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SourceId_1 {
    pub __val_: SourceId,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SourceId_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SourcePosition_1 {
    pub __val_: SourcePosition,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SourcePosition_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_StackRange_1 {
    pub __val_: StackRange,
    pub __engaged_: bool,
}

impl __optional_destruct_base_StackRange_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Statement_ptr_1 {
    pub __val_: *mut Statement,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Statement_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Symbol_ptr_1 {
    pub __val_: *mut Symbol,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Symbol_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TypeDeclaration_ptr_1 {
    pub __val_: *mut TypeDeclaration,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TypeDeclaration_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TypeExpression_ptr_1 {
    pub __val_: *mut TypeExpression,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TypeExpression_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_VarDeclarationStatement_ptr_1 {
    pub __val_: *mut VarDeclarationStatement,
    pub __engaged_: bool,
}

impl __optional_destruct_base_VarDeclarationStatement_ptr_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_const_Type_ptr_1_Union {
    pub __val_: *const Type,
}

impl __optional_destruct_base_const_Type_ptr_1_Union {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Binding_LocalLabel_ptr_1_Union {
    pub __val_: *mut Binding_LocalLabel,
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1_Union {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Binding_LocalValue_ptr_1_Union {
    pub __val_: *mut Binding_LocalValue,
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1_Union {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<AggregateType>(), __engaged_: false } }
}

impl __optional_destruct_base_const_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<Callable>(), __engaged_: false } }
}

impl __optional_destruct_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<ClassType>(), __engaged_: false } }
}

impl __optional_destruct_base_b04a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<SpecializationDeclaration>(), __engaged_: false } }
}

impl __optional_destruct_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<StructType>(), __engaged_: false } }
}

impl __optional_destruct_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null::<Type>(), __engaged_: false } }
}

impl __optional_destruct_base_pair_i32_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(pair_i32_i32), __engaged_: false } }
}

impl __optional_destruct_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Binding_LocalLabel>(), __engaged_: false } }
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Binding_LocalValue>(), __engaged_: false } }
}

impl __optional_destruct_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Block>(), __engaged_: false } }
}

impl __optional_destruct_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Builtin>(), __engaged_: false } }
}

impl __optional_destruct_base_Kind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Callable>(), __engaged_: false } }
}

impl __optional_destruct_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<ClassBody>(), __engaged_: false } }
}

impl __optional_destruct_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(ClassFieldIndexInfo), __engaged_: false } }
}

impl __optional_destruct_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(DefinitionLocation), __engaged_: false } }
}

impl __optional_destruct_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Expression>(), __engaged_: false } }
}

impl __optional_destruct_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<GenericType>(), __engaged_: false } }
}

impl __optional_destruct_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Identifier>(), __engaged_: false } }
}

impl __optional_destruct_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_SourceId_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SourceId), __engaged_: false } }
}

impl __optional_destruct_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SourcePosition), __engaged_: false } }
}

impl __optional_destruct_base_StackRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(StackRange), __engaged_: false } }
}

impl __optional_destruct_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Statement>(), __engaged_: false } }
}

impl __optional_destruct_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<Symbol>(), __engaged_: false } }
}

impl __optional_destruct_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<TypeDeclaration>(), __engaged_: false } }
}

impl __optional_destruct_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<TypeExpression>(), __engaged_: false } }
}

impl __optional_destruct_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: std::ptr::null_mut::<VarDeclarationStatement>(), __engaged_: false } }
}

impl __optional_destruct_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new_const_AggregateType_ptr(p1: in_place_t, __args: *const AggregateType) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new_const_ClassType_ptr(p1: in_place_t, __args: *const ClassType) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_b04a {
    #[inline]
    pub unsafe fn new_42ff(p1: in_place_t, __args: *mut SpecializationDeclaration) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new_const_StructType_ptr(p1: in_place_t, __args: *const StructType) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_Type_ptr_ref_in_place_t_Type_ptr_ref_132_39bfd(p1: in_place_t, __args: *const Type) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_const_Type_ptr(p1: in_place_t, __args: *const Type) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_Type_ptr_ref_in_place_t_Type_ptr_ref_132_95d41(p1: in_place_t, __args: *const Type) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_pair_i32_i32_1 {
    #[inline]
    pub unsafe fn new_pair_i32_i32(p1: in_place_t, __args: pair_i32_i32) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new_StorageCategory(p1: in_place_t, __args: StorageCategory) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new_Binding_LocalLabel_ptr(p1: in_place_t, __args: *mut Binding_LocalLabel) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn new_Binding_LocalValue_ptr_ref(p1: in_place_t, __args: *mut Binding_LocalValue) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Binding_LocalValue_ptr(p1: in_place_t, __args: *mut Binding_LocalValue) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn new_Block_ptr_ref(p1: in_place_t, __args: *mut Block) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Block_ptr(p1: in_place_t, __args: *mut Block) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new_Builtin_ptr(p1: in_place_t, __args: *mut Builtin) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Kind_1 {
    #[inline]
    pub unsafe fn new_Kind(p1: in_place_t, __args: Builtin_Kind) -> Self { Self { __val_: __args, __engaged_: true } }
}

impl __optional_destruct_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new_Callable_ptr_ref(p1: in_place_t, __args: *mut Callable) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new_ClassBody_ptr(p1: in_place_t, __args: *mut ClassBody) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new_ClassFieldIndexInfo(p1: in_place_t, __args: ClassFieldIndexInfo) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new_DefinitionLocation(p1: in_place_t, __args: *mut DefinitionLocation) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }
}

impl __optional_destruct_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new_Expression_ptr_ref(p1: in_place_t, __args: *mut Expression) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Expression_ptr(p1: in_place_t, __args: *mut Expression) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_IntrinsicCallExpression_ptr(p1: in_place_t, __args: *mut IntrinsicCallExpression) -> Self {
        Self { __val_: __args as *mut Expression, __engaged_: true }
    }
}

impl __optional_destruct_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new_GenericType_ptr(p1: in_place_t, __args: *mut GenericType) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new_Identifier_ptr(p1: in_place_t, __args: *mut Identifier) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn new_ObjectSlotKind_ref(p1: in_place_t, __args: ObjectSlotKind) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_ObjectSlotKind(p1: in_place_t, __args: ObjectSlotKind) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_SourceId_1 {
    #[inline]
    pub unsafe fn new_SourceId_ref(p1: in_place_t, __args: SourceId) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn __Cr_new_SourcePosition_ref_in_place_t_SourcePosition_ref_132_5362c(
        p1: in_place_t,
        __args: *const SourcePosition,
    ) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_SourcePosition_ref_in_place_t_SourcePosition_ref_132_01314(
        p1: in_place_t,
        __args: *mut SourcePosition,
    ) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }
}

impl __optional_destruct_base_StackRange_1 {
    #[inline]
    pub unsafe fn __Cr_new_StackRange_ref_in_place_t_StackRange_ref_132_4761e(
        p1: in_place_t,
        __args: StackRange,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_StackRange_ref_in_place_t_StackRange_ref_132_efb88(
        p1: in_place_t,
        __args: StackRange,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn new_Statement_ptr_ref(p1: in_place_t, __args: *mut Statement) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_Statement_ptr(p1: in_place_t, __args: *mut Statement) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new_Symbol_ptr(p1: in_place_t, __args: *mut Symbol) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new_TypeDeclaration_ptr_ref(p1: in_place_t, __args: *mut TypeDeclaration) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new_TypeExpression_ptr(p1: in_place_t, __args: *mut TypeExpression) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new_VarDeclarationStatement_ptr(p1: in_place_t, __args: *mut VarDeclarationStatement) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_pair_i32_i32_1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_const_AggregateType_ptr {
    pub base: __optional_destruct_base_const_AggregateType_ptr_1,
}

impl __optional_storage_base_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const AggregateType) -> Self {
        Self { base: __optional_destruct_base_const_AggregateType_ptr_1::new_const_AggregateType_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_const_AggregateType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_const_Callable_ptr {
    pub base: __optional_destruct_base_const_Callable_ptr_1,
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_const_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_const_ClassType_ptr {
    pub base: __optional_destruct_base_const_ClassType_ptr_1,
}

impl __optional_storage_base_const_ClassType_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const ClassType) -> Self {
        Self { base: __optional_destruct_base_const_ClassType_ptr_1::new_const_ClassType_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_const_ClassType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_0d08 {
    pub base: __optional_destruct_base_b04a,
}

impl __optional_storage_base_0d08 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_destruct_base_b04a::new_42ff(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_b04a::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_const_StructType_ptr {
    pub base: __optional_destruct_base_const_StructType_ptr_1,
}

impl __optional_storage_base_const_StructType_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const StructType) -> Self {
        Self { base: __optional_destruct_base_const_StructType_ptr_1::new_const_StructType_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_const_StructType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_const_Type_ptr {
    pub base: __optional_destruct_base_const_Type_ptr_1,
}

impl __optional_storage_base_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_0c1b0(p1: in_place_t, p2: *const Type) -> Self {
        Self {
            base: __optional_destruct_base_const_Type_ptr_1::__Cr_new_Type_ptr_ref_in_place_t_Type_ptr_ref_132_95d41(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_e63cb(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_destruct_base_const_Type_ptr_1::new_const_Type_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_96e42(p1: in_place_t, p2: *const Type) -> Self {
        Self {
            base: __optional_destruct_base_const_Type_ptr_1::__Cr_new_Type_ptr_ref_in_place_t_Type_ptr_ref_132_39bfd(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_const_Type_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_destruct_base_const_Type_ptr_1::op_assign(
            this as *mut __optional_destruct_base_const_Type_ptr_1,
            p1 as *mut __optional_destruct_base_const_Type_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_function_fn {
    pub base: __optional_destruct_base_function_fn_0,
}

impl rt::Destroy for __optional_storage_base_function_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_function_fn) {
        __optional_storage_base_function_fn::dtor(this)
    }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_destruct_base_function_fn_0::new_function_fn(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_function_fn_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_function_fn_0::dtor(this as *mut __optional_destruct_base_function_fn_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_pair_i32_i32 {
    pub base: __optional_destruct_base_pair_i32_i32_1,
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: pair_i32_i32) -> Self {
        Self { base: __optional_destruct_base_pair_i32_i32_1::new_pair_i32_i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_pair_i32_i32_1::new() } }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_51499(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_destruct_base_string_0::__Cr_ctor_string_ref_in_place_t_string_ref_96_f400b(
            this as *mut __optional_destruct_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_79e81(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_destruct_base_string_0::ctor_const_string(this as *mut __optional_destruct_base_string_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_7c315(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_destruct_base_string_0::__Cr_ctor_string_ref_in_place_t_string_ref_96_c019c(
            this as *mut __optional_destruct_base_string_0,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_tuple_usize_string {
    pub base: __optional_destruct_base_tuple_usize_string_0,
}

impl rt::Destroy for __optional_storage_base_tuple_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_tuple_usize_string) {
        __optional_storage_base_tuple_usize_string::dtor(this)
    }
}

impl __optional_storage_base_tuple_usize_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_destruct_base_tuple_usize_string_0::ctor_tuple_usize_string(
            this as *mut __optional_destruct_base_tuple_usize_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_tuple_usize_string_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_tuple_usize_string_0::dtor(this as *mut __optional_destruct_base_tuple_usize_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_vector_const_Type_ptr {
    pub base: __optional_destruct_base_vector_const_Type_ptr_0,
}

impl rt::Destroy for __optional_storage_base_vector_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_const_Type_ptr) {
        __optional_storage_base_vector_const_Type_ptr::dtor(this)
    }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_vector_const_Type_ptr_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_vector_const_Type_ptr_0::dtor(
            this as *mut __optional_destruct_base_vector_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_vector_TypeConstraint {
    pub base: __optional_destruct_base_vector_TypeConstraint_0,
}

impl rt::Destroy for __optional_storage_base_vector_TypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_TypeConstraint) {
        __optional_storage_base_vector_TypeConstraint::dtor(this)
    }
}

impl __optional_storage_base_vector_TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_vector_TypeConstraint_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_vector_TypeConstraint_0::dtor(
            this as *mut __optional_destruct_base_vector_TypeConstraint_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_vector_TypeExpression_ptr {
    pub base: __optional_destruct_base_vector_TypeExpression_ptr_0,
}

impl rt::Destroy for __optional_storage_base_vector_TypeExpression_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_vector_TypeExpression_ptr) {
        __optional_storage_base_vector_TypeExpression_ptr::dtor(this)
    }
}

impl __optional_storage_base_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_destruct_base_vector_TypeExpression_ptr_0::new_vector_TypeExpression_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_vector_TypeExpression_ptr_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_vector_TypeExpression_ptr_0::dtor(
            this as *mut __optional_destruct_base_vector_TypeExpression_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_StorageCategory {
    pub base: __optional_destruct_base_StorageCategory_1,
}

impl __optional_storage_base_StorageCategory {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: StorageCategory) -> Self {
        Self { base: __optional_destruct_base_StorageCategory_1::new_StorageCategory(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_StorageCategory_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_AnnotationParameter {
    pub base: __optional_destruct_base_AnnotationParameter_0,
}

impl rt::Destroy for __optional_storage_base_AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_AnnotationParameter) {
        __optional_storage_base_AnnotationParameter::dtor(this)
    }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut AnnotationParameter) {
        __optional_destruct_base_AnnotationParameter_0::ctor_AnnotationParameter(
            this as *mut __optional_destruct_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_AnnotationParameter_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_AnnotationParameter_0::dtor(
            this as *mut __optional_destruct_base_AnnotationParameter_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Binding_LocalLabel_ptr {
    pub base: __optional_destruct_base_Binding_LocalLabel_ptr_1,
}

impl __optional_storage_base_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_destruct_base_Binding_LocalLabel_ptr_1::new_Binding_LocalLabel_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Binding_LocalLabel_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_destruct_base_Binding_LocalLabel_ptr_1::op_assign(
            this as *mut __optional_destruct_base_Binding_LocalLabel_ptr_1,
            p1 as *const __optional_destruct_base_Binding_LocalLabel_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Binding_LocalLabel {
    pub base: __optional_destruct_base_Binding_LocalLabel_0,
}

impl rt::Destroy for __optional_storage_base_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base_Binding_LocalLabel::dtor(this)
    }
}

impl __optional_storage_base_Binding_LocalLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Binding_LocalLabel_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Binding_LocalLabel_0::dtor(this as *mut __optional_destruct_base_Binding_LocalLabel_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Binding_LocalValue_ptr {
    pub base: __optional_destruct_base_Binding_LocalValue_ptr_1,
}

impl __optional_storage_base_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_6e4ab(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self { base: __optional_destruct_base_Binding_LocalValue_ptr_1::new_Binding_LocalValue_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_a311d(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self { base: __optional_destruct_base_Binding_LocalValue_ptr_1::new_Binding_LocalValue_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Binding_LocalValue_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_destruct_base_Binding_LocalValue_ptr_1::op_assign(
            this as *mut __optional_destruct_base_Binding_LocalValue_ptr_1,
            p1 as *const __optional_destruct_base_Binding_LocalValue_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_BitField {
    pub base: __optional_destruct_base_BitField_0,
}

impl rt::Destroy for __optional_storage_base_BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_BitField) { __optional_storage_base_BitField::dtor(this) }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_BitField_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_BitField_0::dtor(this as *mut __optional_destruct_base_BitField_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Block_ptr {
    pub base: __optional_destruct_base_Block_ptr_1,
}

impl __optional_storage_base_Block_ptr {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_5cc02(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_destruct_base_Block_ptr_1::new_Block_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_54894(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_destruct_base_Block_ptr_1::new_Block_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Block_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Builtin_ptr {
    pub base: __optional_destruct_base_Builtin_ptr_1,
}

impl __optional_storage_base_Builtin_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Builtin) -> Self {
        Self { base: __optional_destruct_base_Builtin_ptr_1::new_Builtin_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Builtin_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Kind {
    pub base: __optional_destruct_base_Kind_1,
}

impl __optional_storage_base_Kind {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: Builtin_Kind) -> Self {
        Self { base: __optional_destruct_base_Kind_1::new_Kind(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Kind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Callable_ptr {
    pub base: __optional_destruct_base_Callable_ptr_1,
}

impl __optional_storage_base_Callable_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Callable) -> Self {
        Self { base: __optional_destruct_base_Callable_ptr_1::new_Callable_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_CfgAssembler {
    pub base: __optional_destruct_base_CfgAssembler_0,
}

impl rt::Destroy for __optional_storage_base_CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_CfgAssembler) {
        __optional_storage_base_CfgAssembler::dtor(this)
    }
}

impl __optional_storage_base_CfgAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_CfgAssembler_0::ctor(this as *mut __optional_destruct_base_CfgAssembler_0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_CfgAssembler_0::dtor(this as *mut __optional_destruct_base_CfgAssembler_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ClassBody_ptr {
    pub base: __optional_destruct_base_ClassBody_ptr_1,
}

impl __optional_storage_base_ClassBody_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ClassBody) -> Self {
        Self { base: __optional_destruct_base_ClassBody_ptr_1::new_ClassBody_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ClassBody_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ClassFieldIndexInfo {
    pub base: __optional_destruct_base_ClassFieldIndexInfo_1,
}

impl __optional_storage_base_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_destruct_base_ClassFieldIndexInfo_1::new_ClassFieldIndexInfo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ClassFieldIndexInfo_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_DefinitionLocation {
    pub base: __optional_destruct_base_DefinitionLocation_1,
}

impl __optional_storage_base_DefinitionLocation {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut DefinitionLocation) -> Self {
        Self { base: __optional_destruct_base_DefinitionLocation_1::new_DefinitionLocation(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_DefinitionLocation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Expression_ptr {
    pub base: __optional_destruct_base_Expression_ptr_1,
}

impl __optional_storage_base_Expression_ptr {
    #[inline]
    pub unsafe fn new_in_place_t_IntrinsicCallExpression_ptr_ref(
        p1: in_place_t,
        p2: *mut IntrinsicCallExpression,
    ) -> Self {
        Self { base: __optional_destruct_base_Expression_ptr_1::new_IntrinsicCallExpression_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_a21ee(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_destruct_base_Expression_ptr_1::new_Expression_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_296e4(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_destruct_base_Expression_ptr_1::new_Expression_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Expression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_GenericType_ptr {
    pub base: __optional_destruct_base_GenericType_ptr_1,
}

impl __optional_storage_base_GenericType_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut GenericType) -> Self {
        Self { base: __optional_destruct_base_GenericType_ptr_1::new_GenericType_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_GenericType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Identifier_ptr {
    pub base: __optional_destruct_base_Identifier_ptr_1,
}

impl __optional_storage_base_Identifier_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Identifier) -> Self {
        Self { base: __optional_destruct_base_Identifier_ptr_1::new_Identifier_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Identifier_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ImplicitParameters {
    pub base: __optional_destruct_base_ImplicitParameters_0,
}

impl rt::Destroy for __optional_storage_base_ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_ImplicitParameters) {
        __optional_storage_base_ImplicitParameters::dtor(this)
    }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __optional_destruct_base_ImplicitParameters_0::new_ImplicitParameters(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ImplicitParameters_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_ImplicitParameters_0::dtor(this as *mut __optional_destruct_base_ImplicitParameters_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_LocationReference {
    pub base: __optional_destruct_base_LocationReference_0,
}

impl rt::Destroy for __optional_storage_base_LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_LocationReference) {
        __optional_storage_base_LocationReference::dtor(this)
    }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_096fc(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_destruct_base_LocationReference_0::ctor_LocationReference_ref(
            this as *mut __optional_destruct_base_LocationReference_0,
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
        __optional_destruct_base_LocationReference_0::ctor_LocationReference(
            this as *mut __optional_destruct_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_LocationReference_0::ctor(this as *mut __optional_destruct_base_LocationReference_0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_LocationReference_0::dtor(this as *mut __optional_destruct_base_LocationReference_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_NameAndType {
    pub base: __optional_destruct_base_NameAndType_0,
}

impl rt::Destroy for __optional_storage_base_NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_NameAndType) {
        __optional_storage_base_NameAndType::dtor(this)
    }
}

impl __optional_storage_base_NameAndType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_destruct_base_NameAndType_0::ctor_NameAndType_ref(
            this as *mut __optional_destruct_base_NameAndType_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_NameAndType_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_NameAndType_0::dtor(this as *mut __optional_destruct_base_NameAndType_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ObjectSlotKind {
    pub base: __optional_destruct_base_ObjectSlotKind_1,
}

impl __optional_storage_base_ObjectSlotKind {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_e3403(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_destruct_base_ObjectSlotKind_1::new_ObjectSlotKind_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_eaa0a(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_destruct_base_ObjectSlotKind_1::new_ObjectSlotKind(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ObjectSlotKind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ParseResult {
    pub base: __optional_destruct_base_ParseResult_0,
}

impl rt::Destroy for __optional_storage_base_ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_ParseResult) {
        __optional_storage_base_ParseResult::dtor(this)
    }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __optional_destruct_base_ParseResult_0::new_ParseResult(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ParseResult_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_ParseResult_0::dtor(this as *mut __optional_destruct_base_ParseResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SourceFileMap {
    pub base: __optional_destruct_base_SourceFileMap_0,
}

impl rt::Destroy for __optional_storage_base_SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_SourceFileMap) {
        __optional_storage_base_SourceFileMap::dtor(this)
    }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SourceFileMap_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_SourceFileMap_0::dtor(this as *mut __optional_destruct_base_SourceFileMap_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SourceId {
    pub base: __optional_destruct_base_SourceId_1,
}

impl __optional_storage_base_SourceId {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SourceId) -> Self {
        Self { base: __optional_destruct_base_SourceId_1::new_SourceId_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SourceId_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SourcePosition {
    pub base: __optional_destruct_base_SourcePosition_1,
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_88ce4(p1: in_place_t, p2: *const SourcePosition) -> Self {
        Self { base: __optional_destruct_base_SourcePosition_1::__Cr_new_SourcePosition_ref_in_place_t_SourcePosition_ref_132_5362c(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_c6818(p1: in_place_t, p2: *mut SourcePosition) -> Self {
        Self { base: __optional_destruct_base_SourcePosition_1::__Cr_new_SourcePosition_ref_in_place_t_SourcePosition_ref_132_01314(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SourcePosition_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SpecializationKey_GenericType {
    pub base: __optional_destruct_base_SpecializationKey_GenericType_0,
}

impl rt::Destroy for __optional_storage_base_SpecializationKey_GenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_SpecializationKey_GenericType) {
        __optional_storage_base_SpecializationKey_GenericType::dtor(this)
    }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationKey_GenericType) -> Self {
        Self {
            base: __optional_destruct_base_SpecializationKey_GenericType_0::new_SpecializationKey_GenericType(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SpecializationKey_GenericType_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_SpecializationKey_GenericType_0::dtor(
            this as *mut __optional_destruct_base_SpecializationKey_GenericType_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Stack_const_Type_ptr {
    pub base: __optional_destruct_base_Stack_const_Type_ptr_0,
}

impl rt::Destroy for __optional_storage_base_Stack_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_const_Type_ptr) {
        __optional_storage_base_Stack_const_Type_ptr::dtor(this)
    }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_destruct_base_Stack_const_Type_ptr_0::new_Stack_const_Type_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_1a06a(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack_const_Type_ptr,
    ) {
        __optional_destruct_base_Stack_const_Type_ptr_0::__Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_ccb8c(this as *mut __optional_destruct_base_Stack_const_Type_ptr_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_504f7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Stack_const_Type_ptr,
    ) {
        __optional_destruct_base_Stack_const_Type_ptr_0::__Cr_ctor_Stack_const_Type_ptr_ref_in_place_t_Stack_const_Type_ptr_ref_96_88b69(this as *mut __optional_destruct_base_Stack_const_Type_ptr_0, p1, p2);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Stack_const_Type_ptr_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Stack_const_Type_ptr_0::dtor(
            this as *mut __optional_destruct_base_Stack_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Stack_string {
    pub base: __optional_destruct_base_Stack_string_0,
}

impl rt::Destroy for __optional_storage_base_Stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_string) {
        __optional_storage_base_Stack_string::dtor(this)
    }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_string) -> Self {
        Self { base: __optional_destruct_base_Stack_string_0::new_Stack_string(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Stack_string_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Stack_string_0::dtor(this as *mut __optional_destruct_base_Stack_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Stack_DefinitionLocation {
    pub base: __optional_destruct_base_Stack_DefinitionLocation_0,
}

impl rt::Destroy for __optional_storage_base_Stack_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_Stack_DefinitionLocation) {
        __optional_storage_base_Stack_DefinitionLocation::dtor(this)
    }
}

impl __optional_storage_base_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Stack_DefinitionLocation_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Stack_DefinitionLocation_0::dtor(
            this as *mut __optional_destruct_base_Stack_DefinitionLocation_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_StackRange {
    pub base: __optional_destruct_base_StackRange_1,
}

impl __optional_storage_base_StackRange {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_5f1e7(p1: in_place_t, p2: StackRange) -> Self {
        Self {
            base: __optional_destruct_base_StackRange_1::__Cr_new_StackRange_ref_in_place_t_StackRange_ref_132_efb88(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_ea35c(p1: in_place_t, p2: StackRange) -> Self {
        Self {
            base: __optional_destruct_base_StackRange_1::__Cr_new_StackRange_ref_in_place_t_StackRange_ref_132_4761e(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_StackRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Statement_ptr {
    pub base: __optional_destruct_base_Statement_ptr_1,
}

impl __optional_storage_base_Statement_ptr {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_c1095(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_destruct_base_Statement_ptr_1::new_Statement_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_c29df(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_destruct_base_Statement_ptr_1::new_Statement_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Statement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Symbol_ptr {
    pub base: __optional_destruct_base_Symbol_ptr_1,
}

impl __optional_storage_base_Symbol_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Symbol) -> Self {
        Self { base: __optional_destruct_base_Symbol_ptr_1::new_Symbol_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Symbol_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TorqueMessage {
    pub base: __optional_destruct_base_TorqueMessage_0,
}

impl rt::Destroy for __optional_storage_base_TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_TorqueMessage) {
        __optional_storage_base_TorqueMessage::dtor(this)
    }
}

impl __optional_storage_base_TorqueMessage {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TorqueMessage_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_TorqueMessage_0::dtor(this as *mut __optional_destruct_base_TorqueMessage_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TypeDeclaration_ptr {
    pub base: __optional_destruct_base_TypeDeclaration_ptr_1,
}

impl __optional_storage_base_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeDeclaration) -> Self {
        Self { base: __optional_destruct_base_TypeDeclaration_ptr_1::new_TypeDeclaration_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TypeDeclaration_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TypeExpression_ptr {
    pub base: __optional_destruct_base_TypeExpression_ptr_1,
}

impl __optional_storage_base_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeExpression) -> Self {
        Self { base: __optional_destruct_base_TypeExpression_ptr_1::new_TypeExpression_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TypeExpression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_VarDeclarationStatement_ptr {
    pub base: __optional_destruct_base_VarDeclarationStatement_ptr_1,
}

impl __optional_storage_base_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_destruct_base_VarDeclarationStatement_ptr_1::new_VarDeclarationStatement_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_VarDeclarationStatement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_VisitResult {
    pub base: __optional_destruct_base_VisitResult_0,
}

impl rt::Destroy for __optional_storage_base_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_VisitResult) {
        __optional_storage_base_VisitResult::dtor(this)
    }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_VisitResult_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_VisitResult_0::dtor(this as *mut __optional_destruct_base_VisitResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_IncludeGuardScope {
    pub base: __optional_destruct_base_IncludeGuardScope_0,
}

impl rt::Destroy for __optional_storage_base_IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base_IncludeGuardScope::dtor(this)
    }
}

impl __optional_storage_base_IncludeGuardScope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_IncludeGuardScope_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_IncludeGuardScope_0::dtor(this as *mut __optional_destruct_base_IncludeGuardScope_0);
    }
}

impl __optional_storage_base_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_const_ClassType_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_0d08 {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_const_StructType_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_const_Type_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr_has_value_const_a6d5d(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_has_value_const_f8dab(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_tuple_usize_string {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_vector_TypeConstraint {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr_has_value_const_ae4cb(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_StorageCategory {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Block_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Builtin_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Kind {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Callable_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_CfgAssembler {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_ClassBody_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_DefinitionLocation {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Expression_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_GenericType_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Identifier_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_ObjectSlotKind {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn __Cr_has_value_const_a6605(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr_has_value_const_13340(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_SourceId {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_has_value_const_139c1(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_StackRange {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Statement_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_Symbol_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_has_value_const_0aaf2(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TypeExpression_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const AggregateType { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const Callable { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_ClassType_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const ClassType { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_0d08 {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const SpecializationDeclaration { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_StructType_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const StructType { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_Type_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *const Type { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr___get_f0ea8(this: *mut Self) -> *mut i32 { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn __Cr___get_b1e8f(this: *mut Self) -> *mut __Cr_function_fn_c4f1c { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___get_ec85f(this: *mut Self) -> *mut string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_tuple_usize_string {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut tuple_usize_string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr___get_b0bf6(this: *mut Self) -> *mut vector_const_Type_ptr { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_vector_TypeConstraint {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut vector_TypeConstraint { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr___get_c575f(this: *mut Self) -> *mut usize { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_StorageCategory {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut StorageCategory { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Binding_LocalLabel { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Binding_LocalLabel { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Binding_LocalValue { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __Cr___get_5ee87(this: *mut Self) -> *mut BitField { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Block_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Block { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Builtin_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Builtin { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Kind {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Builtin_Kind { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Callable_ptr {
    #[inline]
    pub unsafe fn __Cr___get_bb51c(this: *mut Self) -> *mut *mut Callable { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_CfgAssembler {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut CfgAssembler { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ClassBody_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut ClassBody { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut ClassFieldIndexInfo { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_DefinitionLocation {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut DefinitionLocation { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Expression_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Expression { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_GenericType_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut GenericType { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Identifier_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Identifier { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn __Cr___get_d55d0(this: *mut Self) -> *mut ImplicitParameters { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __Cr___get_bffe4(this: *mut Self) -> *mut LocationReference { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ObjectSlotKind {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut ObjectSlotKind { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn __Cr___get_3d2f6(this: *mut Self) -> *mut ParseResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr___get_9f283(this: *mut Self) -> *mut SourceFileMap { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SourceId {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut SourceId { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __Cr___get_28b1c(this: *mut Self) -> *mut SourcePosition { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut SpecializationKey_GenericType { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr___get_623ae(this: *mut Self) -> *mut Stack_const_Type_ptr { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __Cr___get_2836f(this: *mut Self) -> *mut Stack_string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Stack_DefinitionLocation { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_StackRange {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut StackRange { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Statement_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Statement { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Symbol_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut Symbol { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr___get_cd290(this: *mut Self) -> *mut TorqueMessage { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut TypeDeclaration { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TypeExpression_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut TypeExpression { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut *mut VarDeclarationStatement { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __Cr___get_d86eb(this: *mut Self) -> *mut VisitResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_IncludeGuardScope {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut IncludeGuardScope { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_StructType_ptr {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const *const StructType { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_const_Type_ptr {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const *const Type { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr___get_const_fdc90(this: *const Self) -> *const i32 { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const __Cr_function_fn_c4f1c { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *const pair_i32_i32 { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___get_const_e4813(this: *const Self) -> *const string { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr___get_const_2af28(this: *const Self) -> *const usize { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const AnnotationParameter { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const BitField { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_Block_ptr {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const *mut Block { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const ClassFieldIndexInfo { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_DefinitionLocation {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const DefinitionLocation { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const LocationReference { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __Cr___get_const_29a79(this: *const Self) -> *const SourcePosition { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const SpecializationKey_GenericType {
        &raw const (*this).base.__val_
    }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const Stack_const_Type_ptr { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const Stack_string { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const Stack_DefinitionLocation { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_StackRange {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const StackRange { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_TypeExpression_ptr {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const *mut TypeExpression { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const VisitResult { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn __Cr___get_1b898(this: *mut Self) -> *mut __Cr_function_fn_c4f1c { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___get_67697(this: *mut Self) -> *mut string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr___get_52e19(this: *mut Self) -> *mut vector_const_Type_ptr { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut vector_TypeExpression_ptr { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut AnnotationParameter { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __Cr___get_bcd83(this: *mut Self) -> *mut BitField { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Callable_ptr {
    #[inline]
    pub unsafe fn __Cr___get_5888d(this: *mut Self) -> *mut *mut Callable { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn __Cr___get_18dab(this: *mut Self) -> *mut ImplicitParameters { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __Cr___get_a861a(this: *mut Self) -> *mut LocationReference { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn __Cr___get_c64b7(this: *mut Self) -> *mut ParseResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr___get_fa0a9(this: *mut Self) -> *mut SourceFileMap { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr___get_b82f3(this: *mut Self) -> *mut Stack_const_Type_ptr { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __Cr___get_c4ed3(this: *mut Self) -> *mut Stack_string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __Cr___get_98c4f(this: *mut Self) -> *mut VisitResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn __construct_Callable_ptr(this: *mut Self, __args: *mut Callable) {
        __construct_at_9287(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn __construct_function_fn_ref(this: *mut Self, __args: *const __Cr_function_fn_c4f1c) {
        __construct_at_function_fn_127a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_function_fn(this: *mut Self, __args: *mut __Cr_function_fn_c4f1c) {
        __construct_at_function_fn_6fe1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn __construct_pair_i32_i32_ref(this: *mut Self, __args: pair_i32_i32) {
        __construct_at_pair_i32_i32_e462(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_30098(this: *mut Self, __args: *const string) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227(
            &raw mut (*this).base.__val_,
            __args,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_string_string_ref_163_41524(this: *mut Self, __args: *mut string) {
        __construct_at_string_string_string_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __construct_vector_const_Type_ptr_ref(this: *mut Self, __args: *mut vector_const_Type_ptr) {
        __construct_at_4877(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_vector_const_Type_ptr(this: *mut Self, __args: *mut vector_const_Type_ptr) {
        __construct_at_94f9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_vector_TypeConstraint {
    #[inline]
    pub unsafe fn __construct_vector_TypeConstraint(this: *mut Self, __args: *mut vector_TypeConstraint) {
        __construct_at_8fc1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn __construct_vector_TypeExpression_ptr(this: *mut Self, __args: *mut vector_TypeExpression_ptr) {
        __construct_at_2137(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn __construct_AnnotationParameter(this: *mut Self, __args: *mut AnnotationParameter) {
        __construct_at_f381(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn __construct_Binding_LocalLabel_ptr(this: *mut Self, __args: *mut Binding_LocalLabel) {
        __construct_at_16b3(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __construct_0d8c(
        this: *mut Self,
        __args: *mut BindingsManager_LocalLabel,
        __args_2: *const i8,
        __args_3: *mut LocalLabel,
    ) {
        __construct_at_9fe9(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn __construct_Binding_LocalValue_ptr(this: *mut Self, __args: *mut Binding_LocalValue) {
        __construct_at_60b9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_BitField {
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
}

impl __optional_storage_base_CfgAssembler {
    #[inline]
    pub unsafe fn __construct_CfgAssembler(this: *mut Self, __args: *mut CfgAssembler) {
        __construct_at_CfgAssembler_377b(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn __construct_ClassFieldIndexInfo(this: *mut Self, __args: ClassFieldIndexInfo) {
        __construct_at_4eff(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Expression_ptr {
    #[inline]
    pub unsafe fn __construct_ConditionalExpression_ptr(this: *mut Self, __args: *mut ConditionalExpression) {
        __construct_at_Expression_ptr_9fbe(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn __construct_ImplicitParameters(this: *mut Self, __args: *mut ImplicitParameters) {
        __construct_at_a3e1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_LocationReference {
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
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn __construct_ParseResult(this: *mut Self, __args: *mut ParseResult) {
        __construct_at_ParseResult_8387(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SourceFileMap {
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
}

impl __optional_storage_base_SourcePosition {
    #[inline]
    pub unsafe fn __construct_SourcePosition_ref(this: *mut Self, __args: *mut SourcePosition) {
        __construct_at_SourcePosition_6430(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn __construct_7f52(this: *mut Self, __args: *const SpecializationKey_GenericType) {
        __construct_at_c6ed(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr___construct_Stack_const_Type_ptr_ref_Stack_const_Type_ptr_ref_163_bae8d(
        this: *mut Self,
        __args: *const Stack_const_Type_ptr,
    ) {
        __construct_at_cdc6(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_Stack_const_Type_ptr_ref_Stack_const_Type_ptr_ref_163_c4748(
        this: *mut Self,
        __args: *mut Stack_const_Type_ptr,
    ) {
        __construct_at_8d98(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_Stack_const_Type_ptr(this: *mut Self, __args: *mut Stack_const_Type_ptr) {
        __construct_at_87c9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __construct_Stack_string(this: *mut Self, __args: *mut Stack_string) {
        __construct_at_Stack_string_b1a2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn __construct_Stack_DefinitionLocation_ref(this: *mut Self, __args: *const Stack_DefinitionLocation) {
        __construct_at_a70f(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Statement_ptr {
    #[inline]
    pub unsafe fn __construct_ExpressionStatement_ptr(this: *mut Self, __args: *mut ExpressionStatement) {
        __construct_at_Statement_ptr_6eb4(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TorqueMessage {
    #[inline]
    pub unsafe fn __construct_TorqueMessage_ref(this: *mut Self, __args: *mut TorqueMessage) {
        __construct_at_TorqueMessage_5630(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_VisitResult {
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
}

impl __optional_storage_base_IncludeGuardScope {
    #[inline]
    pub unsafe fn __construct_File_ptr_string(this: *mut Self, __args: *mut File, __args_2: *mut string) {
        __construct_at_1b74(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_const_Callable_ptr {
    #[inline]
    pub unsafe fn __construct_from_optional_Callable_ptr(this: *mut Self, __opt: *mut optional_Callable_ptr) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_Callable_ptr(
                this,
                *__optional_storage_base_Callable_ptr::__Cr___get_5888d(&raw mut (*__opt).base.base.base.base.base),
            );
        }
    }
}

impl __optional_storage_base_function_fn {
    #[inline]
    pub unsafe fn __construct_from_c152(this: *mut Self, __opt: *const __optional_copy_base_function_fn_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_function_fn_ref(this, Self::__get_const(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_ff34(this: *mut Self, __opt: *mut __optional_move_base_function_fn_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_function_fn(this, Self::__Cr___get_1b898(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __construct_from_4b25(this: *mut Self, __opt: *const __optional_copy_base_string_0) {
        if Self::__Cr_has_value_const_f8dab(__opt as *const Self) {
            Self::__Cr___construct_string_ref_string_ref_163_30098(
                this,
                Self::__Cr___get_const_e4813(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_fef1e(
        this: *mut Self,
        __opt: *mut __optional_move_base_string_0,
    ) {
        if Self::__Cr_has_value_const_f8dab(&raw const (*__opt).base.base) {
            Self::__Cr___construct_string_string_ref_163_41524(
                this,
                Self::__Cr___get_67697(&raw mut (*__opt).base.base),
            );
        }
    }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __construct_from_6f28(this: *mut Self, __opt: *mut __optional_move_base_vector_const_Type_ptr_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_vector_const_Type_ptr(this, Self::__Cr___get_52e19(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn __construct_from_03e5(this: *mut Self, __opt: *mut __optional_move_base_vector_TypeExpression_ptr_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_vector_TypeExpression_ptr(this, Self::__get(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_AnnotationParameter {
    #[inline]
    pub unsafe fn __construct_from_e8a9(this: *mut Self, __opt: *mut __optional_move_base_AnnotationParameter_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_AnnotationParameter(this, Self::__get(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __construct_from_15fc(this: *mut Self, __opt: *const __optional_copy_base_BitField_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_BitField_ref(this, Self::__get_const(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from___optional_move_base_BitField_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_BitField_0,
    ) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_BitField(this, Self::__Cr___get_bcd83(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_ImplicitParameters {
    #[inline]
    pub unsafe fn __construct_from_da28(this: *mut Self, __opt: *mut __optional_move_base_ImplicitParameters_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_ImplicitParameters(this, Self::__Cr___get_18dab(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_LocationReference {
    #[inline]
    pub unsafe fn __construct_from_0806(this: *mut Self, __opt: *const __optional_copy_base_LocationReference_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_LocationReference_ref(this, Self::__get_const(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_727d(this: *mut Self, __opt: *mut __optional_move_base_LocationReference_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_LocationReference(this, Self::__Cr___get_a861a(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_ParseResult {
    #[inline]
    pub unsafe fn __construct_from_24e4(this: *mut Self, __opt: *mut __optional_move_base_ParseResult_0) {
        if Self::__Cr_has_value_const_a6605(&raw const (*__opt).base.base) {
            Self::__construct_ParseResult(this, Self::__Cr___get_c64b7(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __construct_from_9a75(this: *mut Self, __opt: *mut __optional_move_base_SourceFileMap_0) {
        if Self::__Cr_has_value_const_13340(&raw const (*__opt).base.base) {
            Self::__construct_SourceFileMap(this, Self::__Cr___get_fa0a9(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_SpecializationKey_GenericType {
    #[inline]
    pub unsafe fn __construct_from_d5f4(
        this: *mut Self,
        __opt: *const __optional_copy_base_SpecializationKey_GenericType_0,
    ) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_7f52(this, Self::__get_const(__opt as *const Self));
        }
    }
}

impl __optional_storage_base_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __construct_from_486c(this: *mut Self, __opt: *mut __optional_move_base_Stack_const_Type_ptr_0) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_Stack_const_Type_ptr(this, Self::__Cr___get_b82f3(&raw mut (*__opt).base.base));
        }
    }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __construct_from_48e1(this: *mut Self, __opt: *const __optional_copy_base_VisitResult_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__Cr___construct_VisitResult_ref_VisitResult_ref_163_201d4(
                this,
                Self::__get_const(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_75f4(this: *mut Self, __opt: *mut __optional_move_base_VisitResult_0) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_VisitResult(this, Self::__Cr___get_98c4f(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_pair_i32_i32 {
    #[inline]
    pub unsafe fn __assign_from_c5ac(this: *mut Self, __opt: *const __optional_copy_assign_base_pair_i32_i32_0) {
        if (*this).base.__engaged_ == (*__opt).base.base.base.has_value() {
            if (*this).base.__engaged_ {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_92b4e(
                    &raw mut (*this).base.__val_,
                    Self::__get(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_pair_i32_i32_1::reset(this as *mut __optional_destruct_base_pair_i32_i32_1);
        } else {
            Self::__construct_pair_i32_i32_ref(this, *Self::__get(&raw const (*__opt).base.base.base));
        }
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __assign_from_8108(this: *mut Self, __opt: *const __optional_copy_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_f8dab(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged_ {
                string::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_const_e4813(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_string_0::__Cr_reset_9fbd7(this as *mut __optional_destruct_base_string_0);
        } else {
            Self::__Cr___construct_string_ref_string_ref_163_30098(
                this,
                Self::__Cr___get_const_e4813(&raw const (*__opt).base.base.base),
            );
        }
    }

    #[inline]
    pub unsafe fn __assign_from_0266(this: *mut Self, __opt: *mut __optional_move_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_f8dab(&raw const (*__opt).base.base.base.base) {
            if (*this).base.__engaged_ {
                string::__Cr_op_assign_string_ref_7549b(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_67697(&raw mut (*__opt).base.base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_string_0::__Cr_reset_9fbd7(this as *mut __optional_destruct_base_string_0);
        } else {
            Self::__Cr___construct_string_string_ref_163_41524(
                this,
                Self::__Cr___get_67697(&raw mut (*__opt).base.base.base.base),
            );
        }
    }
}

impl __optional_storage_base_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __assign_from_187f(this: *mut Self, __opt: *mut __optional_move_assign_base_vector_const_Type_ptr_0) {
        if (*this).base.__engaged_ == Self::has_value(&raw const (*__opt).base.base.base.base) {
            if (*this).base.__engaged_ {
                vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_72ad9(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_52e19(&raw mut (*__opt).base.base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_vector_const_Type_ptr_0::reset(
                this as *mut __optional_destruct_base_vector_const_Type_ptr_0,
            );
        } else {
            Self::__construct_vector_const_Type_ptr(
                this,
                Self::__Cr___get_52e19(&raw mut (*__opt).base.base.base.base),
            );
        }
    }
}

impl __optional_storage_base_BitField {
    #[inline]
    pub unsafe fn __assign_from_61d8(this: *mut Self, __opt: *mut __optional_move_assign_base_BitField_0) {
        if (*this).base.__engaged_ == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged_ {
                BitField::torque_op_assign_BitField_ref_30d96(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_bcd83(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_BitField_0::reset(this as *mut __optional_destruct_base_BitField_0);
        } else {
            Self::__construct_BitField(this, Self::__Cr___get_bcd83(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_Stack_string {
    #[inline]
    pub unsafe fn __assign_from_f412(this: *mut Self, __opt: *mut __optional_move_assign_base_Stack_string_0) {
        if (*this).base.__engaged_ == Self::has_value(&raw const (*__opt).base.base.base.base) {
            if (*this).base.__engaged_ {
                Stack_string::op_assign(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_c4ed3(&raw mut (*__opt).base.base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_Stack_string_0::reset(this as *mut __optional_destruct_base_Stack_string_0);
        } else {
            Self::__construct_Stack_string(this, Self::__Cr___get_c4ed3(&raw mut (*__opt).base.base.base.base));
        }
    }
}

impl __optional_storage_base_VisitResult {
    #[inline]
    pub unsafe fn __assign_from_c5b1(this: *mut Self, __opt: *mut __optional_move_assign_base_VisitResult_0) {
        if (*this).base.__engaged_ == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged_ {
                VisitResult::torque_op_assign_VisitResult_ref_6850e(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_98c4f(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_VisitResult_0::reset(this as *mut __optional_destruct_base_VisitResult_0);
        } else {
            Self::__construct_VisitResult(this, Self::__Cr___get_98c4f(__opt as *mut Self));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_const_AggregateType_ptr_1 {
    pub base: __optional_storage_base_const_AggregateType_ptr,
}

impl __optional_copy_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_const_AggregateType_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const AggregateType) -> Self {
        Self { base: __optional_storage_base_const_AggregateType_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_const_Callable_ptr_1 {
    pub base: __optional_storage_base_const_Callable_ptr,
}

impl __optional_copy_base_const_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_const_Callable_ptr::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_const_ClassType_ptr_1 {
    pub base: __optional_storage_base_const_ClassType_ptr,
}

impl __optional_copy_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_const_ClassType_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const ClassType) -> Self {
        Self { base: __optional_storage_base_const_ClassType_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_3a83 {
    pub base: __optional_storage_base_0d08,
}

impl __optional_copy_base_3a83 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_0d08::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_storage_base_0d08::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_const_StructType_ptr_1 {
    pub base: __optional_storage_base_const_StructType_ptr,
}

impl __optional_copy_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_const_StructType_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const StructType) -> Self {
        Self { base: __optional_storage_base_const_StructType_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_const_Type_ptr_1 {
    pub base: __optional_storage_base_const_Type_ptr,
}

impl __optional_copy_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_const_Type_ptr::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_dae72(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_storage_base_const_Type_ptr::__Cr_new_in_place_t_Type_ptr_ref_0c1b0(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_c17e8(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_storage_base_const_Type_ptr::__Cr_new_in_place_t_Type_ptr_ref_96e42(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_8af8a(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_storage_base_const_Type_ptr::__Cr_new_in_place_t_Type_ptr_ref_e63cb(p1, p2) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_storage_base_const_Type_ptr::op_assign(
            this as *mut __optional_storage_base_const_Type_ptr,
            p1 as *mut __optional_storage_base_const_Type_ptr,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_pair_i32_i32_1 {
    pub base: __optional_storage_base_pair_i32_i32,
}

impl __optional_copy_base_pair_i32_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_pair_i32_i32::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: pair_i32_i32) -> Self {
        Self { base: __optional_storage_base_pair_i32_i32::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_StorageCategory_1 {
    pub base: __optional_storage_base_StorageCategory,
}

impl __optional_copy_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_StorageCategory::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: StorageCategory) -> Self {
        Self { base: __optional_storage_base_StorageCategory::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Binding_LocalLabel_ptr_1 {
    pub base: __optional_storage_base_Binding_LocalLabel_ptr,
}

impl __optional_copy_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Binding_LocalLabel_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_storage_base_Binding_LocalLabel_ptr::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_storage_base_Binding_LocalLabel_ptr::op_assign(
            this as *mut __optional_storage_base_Binding_LocalLabel_ptr,
            p1 as *const __optional_storage_base_Binding_LocalLabel_ptr,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Binding_LocalValue_ptr_1 {
    pub base: __optional_storage_base_Binding_LocalValue_ptr,
}

impl __optional_copy_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Binding_LocalValue_ptr::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_f1523(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_storage_base_Binding_LocalValue_ptr::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_6e4ab(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_9cb61(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_storage_base_Binding_LocalValue_ptr::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_a311d(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_storage_base_Binding_LocalValue_ptr::op_assign(
            this as *mut __optional_storage_base_Binding_LocalValue_ptr,
            p1 as *const __optional_storage_base_Binding_LocalValue_ptr,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Block_ptr_1 {
    pub base: __optional_storage_base_Block_ptr,
}

impl __optional_copy_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Block_ptr::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_c2043(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_storage_base_Block_ptr::__Cr_new_in_place_t_Block_ptr_ref_54894(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_66583(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_storage_base_Block_ptr::__Cr_new_in_place_t_Block_ptr_ref_5cc02(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Builtin_ptr_1 {
    pub base: __optional_storage_base_Builtin_ptr,
}

impl __optional_copy_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Builtin_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Builtin) -> Self {
        Self { base: __optional_storage_base_Builtin_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Kind_1 {
    pub base: __optional_storage_base_Kind,
}

impl __optional_copy_base_Kind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Kind::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: Builtin_Kind) -> Self {
        Self { base: __optional_storage_base_Kind::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Callable_ptr_1 {
    pub base: __optional_storage_base_Callable_ptr,
}

impl __optional_copy_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Callable_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Callable) -> Self {
        Self { base: __optional_storage_base_Callable_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ClassBody_ptr_1 {
    pub base: __optional_storage_base_ClassBody_ptr,
}

impl __optional_copy_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ClassBody_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ClassBody) -> Self {
        Self { base: __optional_storage_base_ClassBody_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ClassFieldIndexInfo_1 {
    pub base: __optional_storage_base_ClassFieldIndexInfo,
}

impl __optional_copy_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ClassFieldIndexInfo::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_storage_base_ClassFieldIndexInfo::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_DefinitionLocation_1 {
    pub base: __optional_storage_base_DefinitionLocation,
}

impl __optional_copy_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_DefinitionLocation::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut DefinitionLocation) -> Self {
        Self { base: __optional_storage_base_DefinitionLocation::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Expression_ptr_1 {
    pub base: __optional_storage_base_Expression_ptr,
}

impl __optional_copy_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Expression_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_IntrinsicCallExpression_ptr_ref(
        p1: in_place_t,
        p2: *mut IntrinsicCallExpression,
    ) -> Self {
        Self { base: __optional_storage_base_Expression_ptr::new_in_place_t_IntrinsicCallExpression_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_ae74e(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_storage_base_Expression_ptr::__Cr_new_in_place_t_Expression_ptr_ref_296e4(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_bb263(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_storage_base_Expression_ptr::__Cr_new_in_place_t_Expression_ptr_ref_a21ee(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_GenericType_ptr_1 {
    pub base: __optional_storage_base_GenericType_ptr,
}

impl __optional_copy_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_GenericType_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut GenericType) -> Self {
        Self { base: __optional_storage_base_GenericType_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Identifier_ptr_1 {
    pub base: __optional_storage_base_Identifier_ptr,
}

impl __optional_copy_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Identifier_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Identifier) -> Self {
        Self { base: __optional_storage_base_Identifier_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ObjectSlotKind_1 {
    pub base: __optional_storage_base_ObjectSlotKind,
}

impl __optional_copy_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ObjectSlotKind::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_9b997(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_storage_base_ObjectSlotKind::__Cr_new_in_place_t_ObjectSlotKind_ref_e3403(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_38368(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_storage_base_ObjectSlotKind::__Cr_new_in_place_t_ObjectSlotKind_ref_eaa0a(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SourceId_1 {
    pub base: __optional_storage_base_SourceId,
}

impl __optional_copy_base_SourceId_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SourceId::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SourceId) -> Self {
        Self { base: __optional_storage_base_SourceId::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SourcePosition_1 {
    pub base: __optional_storage_base_SourcePosition,
}

impl __optional_copy_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SourcePosition::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_e18d8(p1: in_place_t, p2: *const SourcePosition) -> Self {
        Self { base: __optional_storage_base_SourcePosition::__Cr_new_in_place_t_SourcePosition_ref_88ce4(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_9facd(p1: in_place_t, p2: *mut SourcePosition) -> Self {
        Self { base: __optional_storage_base_SourcePosition::__Cr_new_in_place_t_SourcePosition_ref_c6818(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_StackRange_1 {
    pub base: __optional_storage_base_StackRange,
}

impl __optional_copy_base_StackRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_StackRange::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_de83b(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_storage_base_StackRange::__Cr_new_in_place_t_StackRange_ref_ea35c(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_c556c(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_storage_base_StackRange::__Cr_new_in_place_t_StackRange_ref_5f1e7(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Statement_ptr_1 {
    pub base: __optional_storage_base_Statement_ptr,
}

impl __optional_copy_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Statement_ptr::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_fa60d(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_storage_base_Statement_ptr::__Cr_new_in_place_t_Statement_ptr_ref_c1095(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_4cc1a(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_storage_base_Statement_ptr::__Cr_new_in_place_t_Statement_ptr_ref_c29df(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Symbol_ptr_1 {
    pub base: __optional_storage_base_Symbol_ptr,
}

impl __optional_copy_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Symbol_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Symbol) -> Self {
        Self { base: __optional_storage_base_Symbol_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TypeDeclaration_ptr_1 {
    pub base: __optional_storage_base_TypeDeclaration_ptr,
}

impl __optional_copy_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TypeDeclaration_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeDeclaration) -> Self {
        Self { base: __optional_storage_base_TypeDeclaration_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TypeExpression_ptr_1 {
    pub base: __optional_storage_base_TypeExpression_ptr,
}

impl __optional_copy_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TypeExpression_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeExpression) -> Self {
        Self { base: __optional_storage_base_TypeExpression_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_VarDeclarationStatement_ptr_1 {
    pub base: __optional_storage_base_VarDeclarationStatement_ptr,
}

impl __optional_copy_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_VarDeclarationStatement_ptr::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_storage_base_VarDeclarationStatement_ptr::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_function_fn_0 {
    pub base: __optional_storage_base_function_fn,
}

impl rt::Destroy for __optional_copy_base_function_fn_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_function_fn_0) { __optional_copy_base_function_fn_0::dtor(this) }
}

impl __optional_copy_base_function_fn_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_storage_base_function_fn::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_function_fn::dtor(this as *mut __optional_storage_base_function_fn);
    }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_04b22(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_79e81(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_e9d94(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_51499(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_e1c8e(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_7c315(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_tuple_usize_string_0 {
    pub base: __optional_storage_base_tuple_usize_string,
}

impl rt::Destroy for __optional_copy_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_tuple_usize_string_0) {
        __optional_copy_base_tuple_usize_string_0::dtor(this)
    }
}

impl __optional_copy_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_storage_base_tuple_usize_string::ctor(
            this as *mut __optional_storage_base_tuple_usize_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_tuple_usize_string::dtor(this as *mut __optional_storage_base_tuple_usize_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_vector_const_Type_ptr_0 {
    pub base: __optional_storage_base_vector_const_Type_ptr,
}

impl rt::Destroy for __optional_copy_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_const_Type_ptr_0) {
        __optional_copy_base_vector_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_copy_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_vector_const_Type_ptr::dtor(this as *mut __optional_storage_base_vector_const_Type_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_vector_TypeConstraint_0 {
    pub base: __optional_storage_base_vector_TypeConstraint,
}

impl rt::Destroy for __optional_copy_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_TypeConstraint_0) {
        __optional_copy_base_vector_TypeConstraint_0::dtor(this)
    }
}

impl __optional_copy_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_vector_TypeConstraint::dtor(this as *mut __optional_storage_base_vector_TypeConstraint);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_vector_TypeExpression_ptr_0 {
    pub base: __optional_storage_base_vector_TypeExpression_ptr,
}

impl rt::Destroy for __optional_copy_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_vector_TypeExpression_ptr_0) {
        __optional_copy_base_vector_TypeExpression_ptr_0::dtor(this)
    }
}

impl __optional_copy_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_storage_base_vector_TypeExpression_ptr::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_vector_TypeExpression_ptr::dtor(
            this as *mut __optional_storage_base_vector_TypeExpression_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_AnnotationParameter_0 {
    pub base: __optional_storage_base_AnnotationParameter,
}

impl rt::Destroy for __optional_copy_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_AnnotationParameter_0) {
        __optional_copy_base_AnnotationParameter_0::dtor(this)
    }
}

impl __optional_copy_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut AnnotationParameter) {
        __optional_storage_base_AnnotationParameter::ctor(
            this as *mut __optional_storage_base_AnnotationParameter,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_AnnotationParameter::dtor(this as *mut __optional_storage_base_AnnotationParameter);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Binding_LocalLabel_0 {
    pub base: __optional_storage_base_Binding_LocalLabel,
}

impl rt::Destroy for __optional_copy_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_base_Binding_LocalLabel_0::dtor(this)
    }
}

impl __optional_copy_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Binding_LocalLabel::dtor(this as *mut __optional_storage_base_Binding_LocalLabel);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_BitField_0 {
    pub base: __optional_storage_base_BitField,
}

impl rt::Destroy for __optional_copy_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_BitField_0) { __optional_copy_base_BitField_0::dtor(this) }
}

impl __optional_copy_base_BitField_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_BitField::dtor(this as *mut __optional_storage_base_BitField);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_CfgAssembler_0 {
    pub base: __optional_storage_base_CfgAssembler,
}

impl rt::Destroy for __optional_copy_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_CfgAssembler_0) {
        __optional_copy_base_CfgAssembler_0::dtor(this)
    }
}

impl __optional_copy_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_CfgAssembler::dtor(this as *mut __optional_storage_base_CfgAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ImplicitParameters_0 {
    pub base: __optional_storage_base_ImplicitParameters,
}

impl rt::Destroy for __optional_copy_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_ImplicitParameters_0) {
        __optional_copy_base_ImplicitParameters_0::dtor(this)
    }
}

impl __optional_copy_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __optional_storage_base_ImplicitParameters::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_ImplicitParameters::dtor(this as *mut __optional_storage_base_ImplicitParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_LocationReference_0 {
    pub base: __optional_storage_base_LocationReference,
}

impl rt::Destroy for __optional_copy_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_LocationReference_0) {
        __optional_copy_base_LocationReference_0::dtor(this)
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
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_LocationReference::dtor(this as *mut __optional_storage_base_LocationReference);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_NameAndType_0 {
    pub base: __optional_storage_base_NameAndType,
}

impl rt::Destroy for __optional_copy_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_NameAndType_0) { __optional_copy_base_NameAndType_0::dtor(this) }
}

impl __optional_copy_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_storage_base_NameAndType::ctor(this as *mut __optional_storage_base_NameAndType, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_NameAndType::dtor(this as *mut __optional_storage_base_NameAndType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ParseResult_0 {
    pub base: __optional_storage_base_ParseResult,
}

impl rt::Destroy for __optional_copy_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_ParseResult_0) { __optional_copy_base_ParseResult_0::dtor(this) }
}

impl __optional_copy_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __optional_storage_base_ParseResult::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_ParseResult::dtor(this as *mut __optional_storage_base_ParseResult);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SourceFileMap_0 {
    pub base: __optional_storage_base_SourceFileMap,
}

impl rt::Destroy for __optional_copy_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_SourceFileMap_0) {
        __optional_copy_base_SourceFileMap_0::dtor(this)
    }
}

impl __optional_copy_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_SourceFileMap::dtor(this as *mut __optional_storage_base_SourceFileMap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SpecializationKey_GenericType_0 {
    pub base: __optional_storage_base_SpecializationKey_GenericType,
}

impl rt::Destroy for __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_SpecializationKey_GenericType_0) {
        __optional_copy_base_SpecializationKey_GenericType_0::dtor(this)
    }
}

impl __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationKey_GenericType) -> Self {
        Self { base: __optional_storage_base_SpecializationKey_GenericType::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_SpecializationKey_GenericType::dtor(
            this as *mut __optional_storage_base_SpecializationKey_GenericType,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Stack_const_Type_ptr_0 {
    pub base: __optional_storage_base_Stack_const_Type_ptr,
}

impl rt::Destroy for __optional_copy_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_const_Type_ptr_0) {
        __optional_copy_base_Stack_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_copy_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_storage_base_Stack_const_Type_ptr::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_0d398(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack_const_Type_ptr,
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
        p2: *mut Stack_const_Type_ptr,
    ) {
        __optional_storage_base_Stack_const_Type_ptr::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_504f7(
            this as *mut __optional_storage_base_Stack_const_Type_ptr,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Stack_const_Type_ptr::dtor(this as *mut __optional_storage_base_Stack_const_Type_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Stack_string_0 {
    pub base: __optional_storage_base_Stack_string,
}

impl rt::Destroy for __optional_copy_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_string_0) {
        __optional_copy_base_Stack_string_0::dtor(this)
    }
}

impl __optional_copy_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_string) -> Self {
        Self { base: __optional_storage_base_Stack_string::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Stack_string::dtor(this as *mut __optional_storage_base_Stack_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Stack_DefinitionLocation_0 {
    pub base: __optional_storage_base_Stack_DefinitionLocation,
}

impl rt::Destroy for __optional_copy_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_Stack_DefinitionLocation_0) {
        __optional_copy_base_Stack_DefinitionLocation_0::dtor(this)
    }
}

impl __optional_copy_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Stack_DefinitionLocation::dtor(
            this as *mut __optional_storage_base_Stack_DefinitionLocation,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TorqueMessage_0 {
    pub base: __optional_storage_base_TorqueMessage,
}

impl rt::Destroy for __optional_copy_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_TorqueMessage_0) {
        __optional_copy_base_TorqueMessage_0::dtor(this)
    }
}

impl __optional_copy_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_TorqueMessage::dtor(this as *mut __optional_storage_base_TorqueMessage);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_VisitResult_0 {
    pub base: __optional_storage_base_VisitResult,
}

impl rt::Destroy for __optional_copy_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_VisitResult_0) { __optional_copy_base_VisitResult_0::dtor(this) }
}

impl __optional_copy_base_VisitResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_VisitResult::dtor(this as *mut __optional_storage_base_VisitResult);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_IncludeGuardScope_0 {
    pub base: __optional_storage_base_IncludeGuardScope,
}

impl rt::Destroy for __optional_copy_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_base_IncludeGuardScope_0::dtor(this)
    }
}

impl __optional_copy_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_IncludeGuardScope::dtor(this as *mut __optional_storage_base_IncludeGuardScope);
    }
}

impl __optional_copy_base_function_fn_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_function_fn::new() } }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_db465() -> Self { Self { base: __optional_storage_base_string::new() } }
}

impl __optional_copy_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_tuple_usize_string::new() } }
}

impl __optional_copy_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_vector_const_Type_ptr::new() } }
}

impl __optional_copy_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_vector_TypeConstraint::new() } }
}

impl __optional_copy_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_vector_TypeExpression_ptr::new() } }
}

impl __optional_copy_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_AnnotationParameter::new() } }
}

impl __optional_copy_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Binding_LocalLabel::new() } }
}

impl __optional_copy_base_BitField_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_BitField::new() } }
}

impl __optional_copy_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_CfgAssembler::ctor(this as *mut __optional_storage_base_CfgAssembler);
    }
}

impl __optional_copy_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ImplicitParameters::new() } }
}

impl __optional_copy_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_LocationReference::ctor(this as *mut __optional_storage_base_LocationReference);
    }
}

impl __optional_copy_base_NameAndType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_NameAndType::new() } }
}

impl __optional_copy_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ParseResult::new() } }
}

impl __optional_copy_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SourceFileMap::new() } }
}

impl __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SpecializationKey_GenericType::new() } }
}

impl __optional_copy_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Stack_const_Type_ptr::new() } }
}

impl __optional_copy_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Stack_string::new() } }
}

impl __optional_copy_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Stack_DefinitionLocation::new() } }
}

impl __optional_copy_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TorqueMessage::new() } }
}

impl __optional_copy_base_VisitResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_VisitResult::new() } }
}

impl __optional_copy_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_IncludeGuardScope::new() } }
}

impl __optional_copy_base_function_fn_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_function_fn::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __optional_storage_base_function_fn::__construct_from_c152(
            this as *mut __optional_storage_base_function_fn,
            __opt,
        );
    }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_string_0_ref_d0c63(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_string::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_string::__construct_from_4b25(this as *mut __optional_storage_base_string, __opt);
    }
}

impl __optional_copy_base_BitField_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_BitField::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 73usize);
        __optional_storage_base_BitField::__construct_from_15fc(this as *mut __optional_storage_base_BitField, __opt);
    }
}

impl __optional_copy_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor___optional_copy_base_LocationReference_0_ref(this: *mut Self, __opt: *const Self) {
        __optional_storage_base_LocationReference::ctor(this as *mut __optional_storage_base_LocationReference);
        __optional_storage_base_LocationReference::__construct_from_0806(
            this as *mut __optional_storage_base_LocationReference,
            __opt,
        );
    }
}

impl __optional_copy_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_SpecializationKey_GenericType::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __optional_storage_base_SpecializationKey_GenericType::__construct_from_d5f4(
            this as *mut __optional_storage_base_SpecializationKey_GenericType,
            __opt,
        );
    }
}

impl __optional_copy_base_VisitResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_VisitResult::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 65usize);
        __optional_storage_base_VisitResult::__construct_from_48e1(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_const_AggregateType_ptr_1 {
    pub base: __optional_copy_base_const_AggregateType_ptr_1,
}

impl __optional_move_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const AggregateType) -> Self {
        Self { base: __optional_copy_base_const_AggregateType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_const_AggregateType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_const_Callable_ptr_1 {
    pub base: __optional_copy_base_const_Callable_ptr_1,
}

impl __optional_move_base_const_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_const_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_const_ClassType_ptr_1 {
    pub base: __optional_copy_base_const_ClassType_ptr_1,
}

impl __optional_move_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const ClassType) -> Self {
        Self { base: __optional_copy_base_const_ClassType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_const_ClassType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_252d {
    pub base: __optional_copy_base_3a83,
}

impl __optional_move_base_252d {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_copy_base_3a83::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_3a83::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_const_StructType_ptr_1 {
    pub base: __optional_copy_base_const_StructType_ptr_1,
}

impl __optional_move_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const StructType) -> Self {
        Self { base: __optional_copy_base_const_StructType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_const_StructType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_const_Type_ptr_1 {
    pub base: __optional_copy_base_const_Type_ptr_1,
}

impl __optional_move_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_1d5d8(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_8af8a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_288aa(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_dae72(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_3a743(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_c17e8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_const_Type_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_copy_base_const_Type_ptr_1::op_assign(
            this as *mut __optional_copy_base_const_Type_ptr_1,
            p1 as *mut __optional_copy_base_const_Type_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_pair_i32_i32_1 {
    pub base: __optional_copy_base_pair_i32_i32_1,
}

impl __optional_move_base_pair_i32_i32_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: pair_i32_i32) -> Self {
        Self { base: __optional_copy_base_pair_i32_i32_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_pair_i32_i32_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_StorageCategory_1 {
    pub base: __optional_copy_base_StorageCategory_1,
}

impl __optional_move_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: StorageCategory) -> Self {
        Self { base: __optional_copy_base_StorageCategory_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_StorageCategory_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Binding_LocalLabel_ptr_1 {
    pub base: __optional_copy_base_Binding_LocalLabel_ptr_1,
}

impl __optional_move_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_copy_base_Binding_LocalLabel_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Binding_LocalLabel_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_base_Binding_LocalLabel_ptr_1::op_assign(
            this as *mut __optional_copy_base_Binding_LocalLabel_ptr_1,
            p1 as *const __optional_copy_base_Binding_LocalLabel_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Binding_LocalValue_ptr_1 {
    pub base: __optional_copy_base_Binding_LocalValue_ptr_1,
}

impl __optional_move_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_6d3b9(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_copy_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_f1523(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_adad7(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_copy_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_9cb61(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Binding_LocalValue_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_base_Binding_LocalValue_ptr_1::op_assign(
            this as *mut __optional_copy_base_Binding_LocalValue_ptr_1,
            p1 as *const __optional_copy_base_Binding_LocalValue_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Block_ptr_1 {
    pub base: __optional_copy_base_Block_ptr_1,
}

impl __optional_move_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_3a918(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_copy_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_66583(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_c3034(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_copy_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_c2043(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Block_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Builtin_ptr_1 {
    pub base: __optional_copy_base_Builtin_ptr_1,
}

impl __optional_move_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Builtin) -> Self {
        Self { base: __optional_copy_base_Builtin_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Builtin_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Kind_1 {
    pub base: __optional_copy_base_Kind_1,
}

impl __optional_move_base_Kind_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: Builtin_Kind) -> Self {
        Self { base: __optional_copy_base_Kind_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Kind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Callable_ptr_1 {
    pub base: __optional_copy_base_Callable_ptr_1,
}

impl __optional_move_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Callable) -> Self {
        Self { base: __optional_copy_base_Callable_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ClassBody_ptr_1 {
    pub base: __optional_copy_base_ClassBody_ptr_1,
}

impl __optional_move_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ClassBody) -> Self {
        Self { base: __optional_copy_base_ClassBody_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ClassBody_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ClassFieldIndexInfo_1 {
    pub base: __optional_copy_base_ClassFieldIndexInfo_1,
}

impl __optional_move_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_copy_base_ClassFieldIndexInfo_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ClassFieldIndexInfo_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_DefinitionLocation_1 {
    pub base: __optional_copy_base_DefinitionLocation_1,
}

impl __optional_move_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut DefinitionLocation) -> Self {
        Self { base: __optional_copy_base_DefinitionLocation_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_DefinitionLocation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Expression_ptr_1 {
    pub base: __optional_copy_base_Expression_ptr_1,
}

impl __optional_move_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t_IntrinsicCallExpression_ptr_ref(
        p1: in_place_t,
        p2: *mut IntrinsicCallExpression,
    ) -> Self {
        Self { base: __optional_copy_base_Expression_ptr_1::new_in_place_t_IntrinsicCallExpression_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_a74dd(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_copy_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_ae74e(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_0a461(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_copy_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_bb263(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Expression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_GenericType_ptr_1 {
    pub base: __optional_copy_base_GenericType_ptr_1,
}

impl __optional_move_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut GenericType) -> Self {
        Self { base: __optional_copy_base_GenericType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_GenericType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Identifier_ptr_1 {
    pub base: __optional_copy_base_Identifier_ptr_1,
}

impl __optional_move_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Identifier) -> Self {
        Self { base: __optional_copy_base_Identifier_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Identifier_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ObjectSlotKind_1 {
    pub base: __optional_copy_base_ObjectSlotKind_1,
}

impl __optional_move_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_7dc6f(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_copy_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_9b997(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_7dfb3(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_copy_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_38368(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ObjectSlotKind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SourceId_1 {
    pub base: __optional_copy_base_SourceId_1,
}

impl __optional_move_base_SourceId_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SourceId) -> Self {
        Self { base: __optional_copy_base_SourceId_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SourceId_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SourcePosition_1 {
    pub base: __optional_copy_base_SourcePosition_1,
}

impl __optional_move_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_1e649(p1: in_place_t, p2: *const SourcePosition) -> Self {
        Self { base: __optional_copy_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_e18d8(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_232f2(p1: in_place_t, p2: *mut SourcePosition) -> Self {
        Self { base: __optional_copy_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_9facd(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SourcePosition_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_StackRange_1 {
    pub base: __optional_copy_base_StackRange_1,
}

impl __optional_move_base_StackRange_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_b3a85(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_copy_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_c556c(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_535a2(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_copy_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_de83b(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_StackRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Statement_ptr_1 {
    pub base: __optional_copy_base_Statement_ptr_1,
}

impl __optional_move_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_94513(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_copy_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_4cc1a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_f8dae(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_copy_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_fa60d(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Statement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Symbol_ptr_1 {
    pub base: __optional_copy_base_Symbol_ptr_1,
}

impl __optional_move_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Symbol) -> Self {
        Self { base: __optional_copy_base_Symbol_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Symbol_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TypeDeclaration_ptr_1 {
    pub base: __optional_copy_base_TypeDeclaration_ptr_1,
}

impl __optional_move_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeDeclaration) -> Self {
        Self { base: __optional_copy_base_TypeDeclaration_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TypeDeclaration_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TypeExpression_ptr_1 {
    pub base: __optional_copy_base_TypeExpression_ptr_1,
}

impl __optional_move_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeExpression) -> Self {
        Self { base: __optional_copy_base_TypeExpression_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TypeExpression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_VarDeclarationStatement_ptr_1 {
    pub base: __optional_copy_base_VarDeclarationStatement_ptr_1,
}

impl __optional_move_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_copy_base_VarDeclarationStatement_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_VarDeclarationStatement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_function_fn_0 {
    pub base: __optional_copy_base_function_fn_0,
}

impl rt::Destroy for __optional_move_base_function_fn_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_function_fn_0) { __optional_move_base_function_fn_0::dtor(this) }
}

impl __optional_move_base_function_fn_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_copy_base_function_fn_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_function_fn_0::dtor(this as *mut __optional_copy_base_function_fn_0);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_3f6cb(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_04b22(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_d7ae3(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_e9d94(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_8884b(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_e1c8e(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_tuple_usize_string_0 {
    pub base: __optional_copy_base_tuple_usize_string_0,
}

impl rt::Destroy for __optional_move_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_tuple_usize_string_0) {
        __optional_move_base_tuple_usize_string_0::dtor(this)
    }
}

impl __optional_move_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_copy_base_tuple_usize_string_0::ctor(this as *mut __optional_copy_base_tuple_usize_string_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_tuple_usize_string_0::dtor(this as *mut __optional_copy_base_tuple_usize_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_vector_const_Type_ptr_0 {
    pub base: __optional_copy_base_vector_const_Type_ptr_0,
}

impl rt::Destroy for __optional_move_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_const_Type_ptr_0) {
        __optional_move_base_vector_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_move_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_vector_const_Type_ptr_0::dtor(this as *mut __optional_copy_base_vector_const_Type_ptr_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_vector_TypeConstraint_0 {
    pub base: __optional_copy_base_vector_TypeConstraint_0,
}

impl rt::Destroy for __optional_move_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_TypeConstraint_0) {
        __optional_move_base_vector_TypeConstraint_0::dtor(this)
    }
}

impl __optional_move_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_vector_TypeConstraint_0::dtor(this as *mut __optional_copy_base_vector_TypeConstraint_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_vector_TypeExpression_ptr_0 {
    pub base: __optional_copy_base_vector_TypeExpression_ptr_0,
}

impl rt::Destroy for __optional_move_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_vector_TypeExpression_ptr_0) {
        __optional_move_base_vector_TypeExpression_ptr_0::dtor(this)
    }
}

impl __optional_move_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_copy_base_vector_TypeExpression_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_vector_TypeExpression_ptr_0::dtor(
            this as *mut __optional_copy_base_vector_TypeExpression_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_AnnotationParameter_0 {
    pub base: __optional_copy_base_AnnotationParameter_0,
}

impl rt::Destroy for __optional_move_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_AnnotationParameter_0) {
        __optional_move_base_AnnotationParameter_0::dtor(this)
    }
}

impl __optional_move_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut AnnotationParameter) {
        __optional_copy_base_AnnotationParameter_0::ctor(
            this as *mut __optional_copy_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_AnnotationParameter_0::dtor(this as *mut __optional_copy_base_AnnotationParameter_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Binding_LocalLabel_0 {
    pub base: __optional_copy_base_Binding_LocalLabel_0,
}

impl rt::Destroy for __optional_move_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_base_Binding_LocalLabel_0::dtor(this)
    }
}

impl __optional_move_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Binding_LocalLabel_0::dtor(this as *mut __optional_copy_base_Binding_LocalLabel_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_BitField_0 {
    pub base: __optional_copy_base_BitField_0,
}

impl rt::Destroy for __optional_move_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_BitField_0) { __optional_move_base_BitField_0::dtor(this) }
}

impl __optional_move_base_BitField_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_BitField_0::dtor(this as *mut __optional_copy_base_BitField_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_CfgAssembler_0 {
    pub base: __optional_copy_base_CfgAssembler_0,
}

impl rt::Destroy for __optional_move_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_CfgAssembler_0) {
        __optional_move_base_CfgAssembler_0::dtor(this)
    }
}

impl __optional_move_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_CfgAssembler_0::dtor(this as *mut __optional_copy_base_CfgAssembler_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ImplicitParameters_0 {
    pub base: __optional_copy_base_ImplicitParameters_0,
}

impl rt::Destroy for __optional_move_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_ImplicitParameters_0) {
        __optional_move_base_ImplicitParameters_0::dtor(this)
    }
}

impl __optional_move_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __optional_copy_base_ImplicitParameters_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_ImplicitParameters_0::dtor(this as *mut __optional_copy_base_ImplicitParameters_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_LocationReference_0 {
    pub base: __optional_copy_base_LocationReference_0,
}

impl rt::Destroy for __optional_move_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_LocationReference_0) {
        __optional_move_base_LocationReference_0::dtor(this)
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
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_LocationReference_0::dtor(this as *mut __optional_copy_base_LocationReference_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_NameAndType_0 {
    pub base: __optional_copy_base_NameAndType_0,
}

impl rt::Destroy for __optional_move_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_NameAndType_0) { __optional_move_base_NameAndType_0::dtor(this) }
}

impl __optional_move_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_copy_base_NameAndType_0::ctor(this as *mut __optional_copy_base_NameAndType_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_NameAndType_0::dtor(this as *mut __optional_copy_base_NameAndType_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ParseResult_0 {
    pub base: __optional_copy_base_ParseResult_0,
}

impl rt::Destroy for __optional_move_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_ParseResult_0) { __optional_move_base_ParseResult_0::dtor(this) }
}

impl __optional_move_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __optional_copy_base_ParseResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_ParseResult_0::dtor(this as *mut __optional_copy_base_ParseResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SourceFileMap_0 {
    pub base: __optional_copy_base_SourceFileMap_0,
}

impl rt::Destroy for __optional_move_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_SourceFileMap_0) {
        __optional_move_base_SourceFileMap_0::dtor(this)
    }
}

impl __optional_move_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_SourceFileMap_0::dtor(this as *mut __optional_copy_base_SourceFileMap_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SpecializationKey_GenericType_0 {
    pub base: __optional_copy_base_SpecializationKey_GenericType_0,
}

impl rt::Destroy for __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_SpecializationKey_GenericType_0) {
        __optional_move_base_SpecializationKey_GenericType_0::dtor(this)
    }
}

impl __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationKey_GenericType) -> Self {
        Self { base: __optional_copy_base_SpecializationKey_GenericType_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_SpecializationKey_GenericType_0::dtor(
            this as *mut __optional_copy_base_SpecializationKey_GenericType_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Stack_const_Type_ptr_0 {
    pub base: __optional_copy_base_Stack_const_Type_ptr_0,
}

impl rt::Destroy for __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_const_Type_ptr_0) {
        __optional_move_base_Stack_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_copy_base_Stack_const_Type_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_f3989(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack_const_Type_ptr,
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
        p2: *mut Stack_const_Type_ptr,
    ) {
        __optional_copy_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_bd34a(
            this as *mut __optional_copy_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Stack_const_Type_ptr_0::dtor(this as *mut __optional_copy_base_Stack_const_Type_ptr_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Stack_string_0 {
    pub base: __optional_copy_base_Stack_string_0,
}

impl rt::Destroy for __optional_move_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_string_0) {
        __optional_move_base_Stack_string_0::dtor(this)
    }
}

impl __optional_move_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_string) -> Self {
        Self { base: __optional_copy_base_Stack_string_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Stack_string_0::dtor(this as *mut __optional_copy_base_Stack_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Stack_DefinitionLocation_0 {
    pub base: __optional_copy_base_Stack_DefinitionLocation_0,
}

impl rt::Destroy for __optional_move_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_Stack_DefinitionLocation_0) {
        __optional_move_base_Stack_DefinitionLocation_0::dtor(this)
    }
}

impl __optional_move_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Stack_DefinitionLocation_0::dtor(
            this as *mut __optional_copy_base_Stack_DefinitionLocation_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TorqueMessage_0 {
    pub base: __optional_copy_base_TorqueMessage_0,
}

impl rt::Destroy for __optional_move_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_TorqueMessage_0) {
        __optional_move_base_TorqueMessage_0::dtor(this)
    }
}

impl __optional_move_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_TorqueMessage_0::dtor(this as *mut __optional_copy_base_TorqueMessage_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_VisitResult_0 {
    pub base: __optional_copy_base_VisitResult_0,
}

impl rt::Destroy for __optional_move_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_VisitResult_0) { __optional_move_base_VisitResult_0::dtor(this) }
}

impl __optional_move_base_VisitResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_VisitResult_0::dtor(this as *mut __optional_copy_base_VisitResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_IncludeGuardScope_0 {
    pub base: __optional_copy_base_IncludeGuardScope_0,
}

impl rt::Destroy for __optional_move_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_base_IncludeGuardScope_0::dtor(this)
    }
}

impl __optional_move_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_IncludeGuardScope_0::dtor(this as *mut __optional_copy_base_IncludeGuardScope_0);
    }
}

impl __optional_move_base_function_fn_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_function_fn_0::new() } }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_bce78() -> Self { Self { base: __optional_copy_base_string_0::__Cr_new_db465() } }
}

impl __optional_move_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_tuple_usize_string_0::new() } }
}

impl __optional_move_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_vector_const_Type_ptr_0::new() } }
}

impl __optional_move_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_vector_TypeConstraint_0::new() } }
}

impl __optional_move_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_vector_TypeExpression_ptr_0::new() } }
}

impl __optional_move_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_AnnotationParameter_0::new() } }
}

impl __optional_move_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Binding_LocalLabel_0::new() } }
}

impl __optional_move_base_BitField_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_BitField_0::new() } }
}

impl __optional_move_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_CfgAssembler_0::ctor(this as *mut __optional_copy_base_CfgAssembler_0);
    }
}

impl __optional_move_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ImplicitParameters_0::new() } }
}

impl __optional_move_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_LocationReference_0::ctor(this as *mut __optional_copy_base_LocationReference_0);
    }
}

impl __optional_move_base_NameAndType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_NameAndType_0::new() } }
}

impl __optional_move_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ParseResult_0::new() } }
}

impl __optional_move_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SourceFileMap_0::new() } }
}

impl __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SpecializationKey_GenericType_0::new() } }
}

impl __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Stack_const_Type_ptr_0::new() } }
}

impl __optional_move_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Stack_string_0::new() } }
}

impl __optional_move_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Stack_DefinitionLocation_0::new() } }
}

impl __optional_move_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TorqueMessage_0::new() } }
}

impl __optional_move_base_VisitResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_VisitResult_0::new() } }
}

impl __optional_move_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_IncludeGuardScope_0::new() } }
}

impl __optional_move_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_cdf0a(this: *mut Self, p1: *const Self) {
        __optional_copy_base_function_fn_0::ctor(
            this as *mut __optional_copy_base_function_fn_0,
            p1 as *const __optional_copy_base_function_fn_0,
        );
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_0c0c3(this: *mut Self, p1: *const Self) {
        __optional_copy_base_string_0::__Cr_ctor___optional_copy_base_string_0_ref_d0c63(
            this as *mut __optional_copy_base_string_0,
            p1 as *const __optional_copy_base_string_0,
        );
    }
}

impl __optional_move_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_BitField_0_ref_77422(this: *mut Self, p1: *const Self) {
        __optional_copy_base_BitField_0::ctor(
            this as *mut __optional_copy_base_BitField_0,
            p1 as *const __optional_copy_base_BitField_0,
        );
    }
}

impl __optional_move_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_LocationReference_0_ref_7b57d(this: *mut Self, p1: *const Self) {
        __optional_copy_base_LocationReference_0::ctor___optional_copy_base_LocationReference_0_ref(
            this as *mut __optional_copy_base_LocationReference_0,
            p1 as *const __optional_copy_base_LocationReference_0,
        );
    }
}

impl __optional_move_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        __optional_copy_base_SpecializationKey_GenericType_0::ctor(
            this as *mut __optional_copy_base_SpecializationKey_GenericType_0,
            p1 as *const __optional_copy_base_SpecializationKey_GenericType_0,
        );
    }
}

impl __optional_move_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_VisitResult_0_ref_f3761(this: *mut Self, p1: *const Self) {
        __optional_copy_base_VisitResult_0::ctor(
            this as *mut __optional_copy_base_VisitResult_0,
            p1 as *const __optional_copy_base_VisitResult_0,
        );
    }
}

impl __optional_move_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_836a1(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_function_fn_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __optional_storage_base_function_fn::__construct_from_ff34(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_string_0_ref_ea4d4(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_string_0::__Cr_new_db465();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_string::__Cr___construct_from___optional_move_base_string_0___optional_move_base_string_0_ref_170_fef1e(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_vector_const_Type_ptr_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_vector_const_Type_ptr::__construct_from_6f28(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_vector_TypeExpression_ptr_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_vector_TypeExpression_ptr::__construct_from_03e5(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_AnnotationParameter_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __optional_storage_base_AnnotationParameter::__construct_from_e8a9(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_BitField_0_ref_54fdb(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_BitField_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 73usize);
        __optional_storage_base_BitField::__construct_from___optional_move_base_BitField_0(
            this as *mut __optional_storage_base_BitField,
            __opt,
        );
    }
}

impl __optional_move_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ImplicitParameters_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 33usize);
        __optional_storage_base_ImplicitParameters::__construct_from_da28(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_LocationReference_0_ref_9053c(this: *mut Self, __opt: *mut Self) {
        __optional_copy_base_LocationReference_0::ctor(this as *mut __optional_copy_base_LocationReference_0);
        __optional_storage_base_LocationReference::__construct_from_727d(
            this as *mut __optional_storage_base_LocationReference,
            __opt,
        );
    }
}

impl __optional_move_base_ParseResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ParseResult_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 9usize);
        __optional_storage_base_ParseResult::__construct_from_24e4(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_SourceFileMap_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 49usize);
        __optional_storage_base_SourceFileMap::__construct_from_9a75(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_Stack_const_Type_ptr_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base_Stack_const_Type_ptr::__construct_from_486c(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_VisitResult_0_ref_59c68(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_VisitResult_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 65usize);
        __optional_storage_base_VisitResult::__construct_from_75f4(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_const_AggregateType_ptr_1 {
    pub base: __optional_move_base_const_AggregateType_ptr_1,
}

impl __optional_copy_assign_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_const_AggregateType_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const AggregateType) -> Self {
        Self { base: __optional_move_base_const_AggregateType_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_const_Callable_ptr_1 {
    pub base: __optional_move_base_const_Callable_ptr_1,
}

impl __optional_copy_assign_base_const_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_const_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_const_ClassType_ptr_1 {
    pub base: __optional_move_base_const_ClassType_ptr_1,
}

impl __optional_copy_assign_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_const_ClassType_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const ClassType) -> Self {
        Self { base: __optional_move_base_const_ClassType_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_6a1c {
    pub base: __optional_move_base_252d,
}

impl __optional_copy_assign_base_6a1c {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_252d::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_move_base_252d::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_const_StructType_ptr_1 {
    pub base: __optional_move_base_const_StructType_ptr_1,
}

impl __optional_copy_assign_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_const_StructType_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const StructType) -> Self {
        Self { base: __optional_move_base_const_StructType_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_const_Type_ptr_1 {
    pub base: __optional_move_base_const_Type_ptr_1,
}

impl __optional_copy_assign_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_const_Type_ptr_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_a856f(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_move_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_288aa(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_d2269(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_move_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_1d5d8(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_bb191(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_move_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_3a743(p1, p2) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_base_const_Type_ptr_1::op_assign(
            this as *mut __optional_move_base_const_Type_ptr_1,
            p1 as *mut __optional_move_base_const_Type_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_StorageCategory_1 {
    pub base: __optional_move_base_StorageCategory_1,
}

impl __optional_copy_assign_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_StorageCategory_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: StorageCategory) -> Self {
        Self { base: __optional_move_base_StorageCategory_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Binding_LocalLabel_ptr_1 {
    pub base: __optional_move_base_Binding_LocalLabel_ptr_1,
}

impl __optional_copy_assign_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Binding_LocalLabel_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_move_base_Binding_LocalLabel_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_base_Binding_LocalLabel_ptr_1::op_assign(
            this as *mut __optional_move_base_Binding_LocalLabel_ptr_1,
            p1 as *const __optional_move_base_Binding_LocalLabel_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Binding_LocalValue_ptr_1 {
    pub base: __optional_move_base_Binding_LocalValue_ptr_1,
}

impl __optional_copy_assign_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Binding_LocalValue_ptr_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_4b64e(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_move_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_6d3b9(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_4dd18(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self {
            base: __optional_move_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_adad7(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_base_Binding_LocalValue_ptr_1::op_assign(
            this as *mut __optional_move_base_Binding_LocalValue_ptr_1,
            p1 as *const __optional_move_base_Binding_LocalValue_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Block_ptr_1 {
    pub base: __optional_move_base_Block_ptr_1,
}

impl __optional_copy_assign_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Block_ptr_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_a38de(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_move_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_c3034(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_201c8(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_move_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_3a918(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Builtin_ptr_1 {
    pub base: __optional_move_base_Builtin_ptr_1,
}

impl __optional_copy_assign_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Builtin_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Builtin) -> Self {
        Self { base: __optional_move_base_Builtin_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Kind_1 {
    pub base: __optional_move_base_Kind_1,
}

impl __optional_copy_assign_base_Kind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Kind_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: Builtin_Kind) -> Self {
        Self { base: __optional_move_base_Kind_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Callable_ptr_1 {
    pub base: __optional_move_base_Callable_ptr_1,
}

impl __optional_copy_assign_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Callable_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Callable) -> Self {
        Self { base: __optional_move_base_Callable_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ClassBody_ptr_1 {
    pub base: __optional_move_base_ClassBody_ptr_1,
}

impl __optional_copy_assign_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ClassBody_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ClassBody) -> Self {
        Self { base: __optional_move_base_ClassBody_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ClassFieldIndexInfo_1 {
    pub base: __optional_move_base_ClassFieldIndexInfo_1,
}

impl __optional_copy_assign_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ClassFieldIndexInfo_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_move_base_ClassFieldIndexInfo_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_DefinitionLocation_1 {
    pub base: __optional_move_base_DefinitionLocation_1,
}

impl __optional_copy_assign_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_DefinitionLocation_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut DefinitionLocation) -> Self {
        Self { base: __optional_move_base_DefinitionLocation_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Expression_ptr_1 {
    pub base: __optional_move_base_Expression_ptr_1,
}

impl __optional_copy_assign_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Expression_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_IntrinsicCallExpression_ptr_ref(
        p1: in_place_t,
        p2: *mut IntrinsicCallExpression,
    ) -> Self {
        Self { base: __optional_move_base_Expression_ptr_1::new_in_place_t_IntrinsicCallExpression_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_2e02a(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_move_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_0a461(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_563dc(p1: in_place_t, p2: *mut Expression) -> Self {
        Self { base: __optional_move_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_a74dd(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_GenericType_ptr_1 {
    pub base: __optional_move_base_GenericType_ptr_1,
}

impl __optional_copy_assign_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_GenericType_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut GenericType) -> Self {
        Self { base: __optional_move_base_GenericType_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Identifier_ptr_1 {
    pub base: __optional_move_base_Identifier_ptr_1,
}

impl __optional_copy_assign_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Identifier_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Identifier) -> Self {
        Self { base: __optional_move_base_Identifier_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ObjectSlotKind_1 {
    pub base: __optional_move_base_ObjectSlotKind_1,
}

impl __optional_copy_assign_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ObjectSlotKind_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_3698b(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_move_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_7dc6f(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_fed94(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self { base: __optional_move_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_7dfb3(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SourceId_1 {
    pub base: __optional_move_base_SourceId_1,
}

impl __optional_copy_assign_base_SourceId_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SourceId_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SourceId) -> Self {
        Self { base: __optional_move_base_SourceId_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SourcePosition_1 {
    pub base: __optional_move_base_SourcePosition_1,
}

impl __optional_copy_assign_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SourcePosition_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_a8c63(p1: in_place_t, p2: *const SourcePosition) -> Self {
        Self { base: __optional_move_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_1e649(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_497cb(p1: in_place_t, p2: *mut SourcePosition) -> Self {
        Self { base: __optional_move_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_232f2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_StackRange_1 {
    pub base: __optional_move_base_StackRange_1,
}

impl __optional_copy_assign_base_StackRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_StackRange_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_3e88d(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_move_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_b3a85(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_a265b(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_move_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_535a2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Statement_ptr_1 {
    pub base: __optional_move_base_Statement_ptr_1,
}

impl __optional_copy_assign_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Statement_ptr_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_adafd(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_move_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_f8dae(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_dd1cc(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_move_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_94513(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Symbol_ptr_1 {
    pub base: __optional_move_base_Symbol_ptr_1,
}

impl __optional_copy_assign_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Symbol_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Symbol) -> Self {
        Self { base: __optional_move_base_Symbol_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TypeDeclaration_ptr_1 {
    pub base: __optional_move_base_TypeDeclaration_ptr_1,
}

impl __optional_copy_assign_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TypeDeclaration_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeDeclaration) -> Self {
        Self { base: __optional_move_base_TypeDeclaration_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TypeExpression_ptr_1 {
    pub base: __optional_move_base_TypeExpression_ptr_1,
}

impl __optional_copy_assign_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TypeExpression_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeExpression) -> Self {
        Self { base: __optional_move_base_TypeExpression_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_VarDeclarationStatement_ptr_1 {
    pub base: __optional_move_base_VarDeclarationStatement_ptr_1,
}

impl __optional_copy_assign_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_VarDeclarationStatement_ptr_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_move_base_VarDeclarationStatement_ptr_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_function_fn_0 {
    pub base: __optional_move_base_function_fn_0,
}

impl rt::Destroy for __optional_copy_assign_base_function_fn_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_function_fn_0) {
        __optional_copy_assign_base_function_fn_0::dtor(this)
    }
}

impl __optional_copy_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_move_base_function_fn_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_function_fn_0::dtor(this as *mut __optional_move_base_function_fn_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_pair_i32_i32_0 {
    pub base: __optional_move_base_pair_i32_i32_1,
}

impl __optional_copy_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: pair_i32_i32) -> Self {
        Self { base: __optional_move_base_pair_i32_i32_1::new_in_place_t(p1, p2) }
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_4a91e(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_3f6cb(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_749db(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_d7ae3(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_8e711(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_8884b(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_tuple_usize_string_0 {
    pub base: __optional_move_base_tuple_usize_string_0,
}

impl rt::Destroy for __optional_copy_assign_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_tuple_usize_string_0) {
        __optional_copy_assign_base_tuple_usize_string_0::dtor(this)
    }
}

impl __optional_copy_assign_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_move_base_tuple_usize_string_0::ctor(this as *mut __optional_move_base_tuple_usize_string_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_tuple_usize_string_0::dtor(this as *mut __optional_move_base_tuple_usize_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_vector_const_Type_ptr_0 {
    pub base: __optional_move_base_vector_const_Type_ptr_0,
}

impl rt::Destroy for __optional_copy_assign_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_vector_const_Type_ptr_0) {
        __optional_copy_assign_base_vector_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_copy_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_vector_const_Type_ptr_0::dtor(this as *mut __optional_move_base_vector_const_Type_ptr_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_vector_TypeConstraint_0 {
    pub base: __optional_move_base_vector_TypeConstraint_0,
}

impl rt::Destroy for __optional_copy_assign_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_vector_TypeConstraint_0) {
        __optional_copy_assign_base_vector_TypeConstraint_0::dtor(this)
    }
}

impl __optional_copy_assign_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_vector_TypeConstraint_0::dtor(this as *mut __optional_move_base_vector_TypeConstraint_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_vector_TypeExpression_ptr_0 {
    pub base: __optional_move_base_vector_TypeExpression_ptr_0,
}

impl rt::Destroy for __optional_copy_assign_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_vector_TypeExpression_ptr_0) {
        __optional_copy_assign_base_vector_TypeExpression_ptr_0::dtor(this)
    }
}

impl __optional_copy_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_move_base_vector_TypeExpression_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_vector_TypeExpression_ptr_0::dtor(
            this as *mut __optional_move_base_vector_TypeExpression_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_AnnotationParameter_0 {
    pub base: __optional_move_base_AnnotationParameter_0,
}

impl rt::Destroy for __optional_copy_assign_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_AnnotationParameter_0) {
        __optional_copy_assign_base_AnnotationParameter_0::dtor(this)
    }
}

impl __optional_copy_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut AnnotationParameter) {
        __optional_move_base_AnnotationParameter_0::ctor_in_place_t(
            this as *mut __optional_move_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_AnnotationParameter_0::dtor(this as *mut __optional_move_base_AnnotationParameter_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Binding_LocalLabel_0 {
    pub base: __optional_move_base_Binding_LocalLabel_0,
}

impl rt::Destroy for __optional_copy_assign_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_assign_base_Binding_LocalLabel_0::dtor(this)
    }
}

impl __optional_copy_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Binding_LocalLabel_0::dtor(this as *mut __optional_move_base_Binding_LocalLabel_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_BitField_0 {
    pub base: __optional_move_base_BitField_0,
}

impl rt::Destroy for __optional_copy_assign_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_BitField_0) {
        __optional_copy_assign_base_BitField_0::dtor(this)
    }
}

impl __optional_copy_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_BitField_0::dtor(this as *mut __optional_move_base_BitField_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_CfgAssembler_0 {
    pub base: __optional_move_base_CfgAssembler_0,
}

impl rt::Destroy for __optional_copy_assign_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_CfgAssembler_0) {
        __optional_copy_assign_base_CfgAssembler_0::dtor(this)
    }
}

impl __optional_copy_assign_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_CfgAssembler_0::dtor(this as *mut __optional_move_base_CfgAssembler_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ImplicitParameters_0 {
    pub base: __optional_move_base_ImplicitParameters_0,
}

impl rt::Destroy for __optional_copy_assign_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_ImplicitParameters_0) {
        __optional_copy_assign_base_ImplicitParameters_0::dtor(this)
    }
}

impl __optional_copy_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __optional_move_base_ImplicitParameters_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_ImplicitParameters_0::dtor(this as *mut __optional_move_base_ImplicitParameters_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_LocationReference_0 {
    pub base: __optional_move_base_LocationReference_0,
}

impl rt::Destroy for __optional_copy_assign_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_LocationReference_0) {
        __optional_copy_assign_base_LocationReference_0::dtor(this)
    }
}

impl __optional_copy_assign_base_LocationReference_0 {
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
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_LocationReference_0::dtor(this as *mut __optional_move_base_LocationReference_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_NameAndType_0 {
    pub base: __optional_move_base_NameAndType_0,
}

impl rt::Destroy for __optional_copy_assign_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_NameAndType_0) {
        __optional_copy_assign_base_NameAndType_0::dtor(this)
    }
}

impl __optional_copy_assign_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_move_base_NameAndType_0::ctor(this as *mut __optional_move_base_NameAndType_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_NameAndType_0::dtor(this as *mut __optional_move_base_NameAndType_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ParseResult_0 {
    pub base: __optional_move_base_ParseResult_0,
}

impl rt::Destroy for __optional_copy_assign_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_ParseResult_0) {
        __optional_copy_assign_base_ParseResult_0::dtor(this)
    }
}

impl __optional_copy_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __optional_move_base_ParseResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_ParseResult_0::dtor(this as *mut __optional_move_base_ParseResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SourceFileMap_0 {
    pub base: __optional_move_base_SourceFileMap_0,
}

impl rt::Destroy for __optional_copy_assign_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_SourceFileMap_0) {
        __optional_copy_assign_base_SourceFileMap_0::dtor(this)
    }
}

impl __optional_copy_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_SourceFileMap_0::dtor(this as *mut __optional_move_base_SourceFileMap_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    pub base: __optional_move_base_SpecializationKey_GenericType_0,
}

impl rt::Destroy for __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_SpecializationKey_GenericType_0) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::dtor(this)
    }
}

impl __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationKey_GenericType) -> Self {
        Self { base: __optional_move_base_SpecializationKey_GenericType_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_SpecializationKey_GenericType_0::dtor(
            this as *mut __optional_move_base_SpecializationKey_GenericType_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    pub base: __optional_move_base_Stack_const_Type_ptr_0,
}

impl rt::Destroy for __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_const_Type_ptr_0) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_move_base_Stack_const_Type_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a13f7(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack_const_Type_ptr,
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
        p2: *mut Stack_const_Type_ptr,
    ) {
        __optional_move_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_a95cb(
            this as *mut __optional_move_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Stack_const_Type_ptr_0::dtor(this as *mut __optional_move_base_Stack_const_Type_ptr_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Stack_string_0 {
    pub base: __optional_move_base_Stack_string_0,
}

impl rt::Destroy for __optional_copy_assign_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_string_0) {
        __optional_copy_assign_base_Stack_string_0::dtor(this)
    }
}

impl __optional_copy_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_string) -> Self {
        Self { base: __optional_move_base_Stack_string_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Stack_string_0::dtor(this as *mut __optional_move_base_Stack_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Stack_DefinitionLocation_0 {
    pub base: __optional_move_base_Stack_DefinitionLocation_0,
}

impl rt::Destroy for __optional_copy_assign_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_Stack_DefinitionLocation_0) {
        __optional_copy_assign_base_Stack_DefinitionLocation_0::dtor(this)
    }
}

impl __optional_copy_assign_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Stack_DefinitionLocation_0::dtor(
            this as *mut __optional_move_base_Stack_DefinitionLocation_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TorqueMessage_0 {
    pub base: __optional_move_base_TorqueMessage_0,
}

impl rt::Destroy for __optional_copy_assign_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_TorqueMessage_0) {
        __optional_copy_assign_base_TorqueMessage_0::dtor(this)
    }
}

impl __optional_copy_assign_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_TorqueMessage_0::dtor(this as *mut __optional_move_base_TorqueMessage_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_VisitResult_0 {
    pub base: __optional_move_base_VisitResult_0,
}

impl rt::Destroy for __optional_copy_assign_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_VisitResult_0) {
        __optional_copy_assign_base_VisitResult_0::dtor(this)
    }
}

impl __optional_copy_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_VisitResult_0::dtor(this as *mut __optional_move_base_VisitResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_IncludeGuardScope_0 {
    pub base: __optional_move_base_IncludeGuardScope_0,
}

impl rt::Destroy for __optional_copy_assign_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_copy_assign_base_IncludeGuardScope_0::dtor(this)
    }
}

impl __optional_copy_assign_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_IncludeGuardScope_0::dtor(this as *mut __optional_move_base_IncludeGuardScope_0);
    }
}

impl __optional_copy_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_function_fn_0::new() } }
}

impl __optional_copy_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_pair_i32_i32_1::new() } }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_a01ac() -> Self { Self { base: __optional_move_base_string_0::__Cr_new_bce78() } }
}

impl __optional_copy_assign_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_tuple_usize_string_0::new() } }
}

impl __optional_copy_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_vector_const_Type_ptr_0::new() } }
}

impl __optional_copy_assign_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_vector_TypeConstraint_0::new() } }
}

impl __optional_copy_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_vector_TypeExpression_ptr_0::new() } }
}

impl __optional_copy_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_AnnotationParameter_0::new() } }
}

impl __optional_copy_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Binding_LocalLabel_0::new() } }
}

impl __optional_copy_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_BitField_0::new() } }
}

impl __optional_copy_assign_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_CfgAssembler_0::ctor(this as *mut __optional_move_base_CfgAssembler_0);
    }
}

impl __optional_copy_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ImplicitParameters_0::new() } }
}

impl __optional_copy_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_LocationReference_0::ctor(this as *mut __optional_move_base_LocationReference_0);
    }
}

impl __optional_copy_assign_base_NameAndType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_NameAndType_0::new() } }
}

impl __optional_copy_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ParseResult_0::new() } }
}

impl __optional_copy_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SourceFileMap_0::new() } }
}

impl __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SpecializationKey_GenericType_0::new() } }
}

impl __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Stack_const_Type_ptr_0::new() } }
}

impl __optional_copy_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Stack_string_0::new() } }
}

impl __optional_copy_assign_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Stack_DefinitionLocation_0::new() } }
}

impl __optional_copy_assign_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TorqueMessage_0::new() } }
}

impl __optional_copy_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_VisitResult_0::new() } }
}

impl __optional_copy_assign_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_IncludeGuardScope_0::new() } }
}

impl __optional_copy_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_24b11(this: *mut Self, p1: *const Self) {
        __optional_move_base_function_fn_0::__Cr_ctor___optional_move_base_function_fn_0_ref_cdf0a(
            this as *mut __optional_move_base_function_fn_0,
            p1 as *const __optional_move_base_function_fn_0,
        );
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_268c3(this: *mut Self, p1: *const Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_0c0c3(
            this as *mut __optional_move_base_string_0,
            p1 as *const __optional_move_base_string_0,
        );
    }
}

impl __optional_copy_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_BitField_0_ref_0505c(this: *mut Self, p1: *const Self) {
        __optional_move_base_BitField_0::__Cr_ctor___optional_move_base_BitField_0_ref_77422(
            this as *mut __optional_move_base_BitField_0,
            p1 as *const __optional_move_base_BitField_0,
        );
    }
}

impl __optional_copy_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_LocationReference_0_abcb6(this: *mut Self, p1: *const Self) {
        __optional_move_base_LocationReference_0::__Cr_ctor___optional_move_base_LocationReference_0_ref_7b57d(
            this as *mut __optional_move_base_LocationReference_0,
            p1 as *const __optional_move_base_LocationReference_0,
        );
    }
}

impl __optional_copy_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        __optional_move_base_SpecializationKey_GenericType_0::ctor(
            this as *mut __optional_move_base_SpecializationKey_GenericType_0,
            p1 as *const __optional_move_base_SpecializationKey_GenericType_0,
        );
    }
}

impl __optional_copy_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_158b6(this: *mut Self, p1: *const Self) {
        __optional_move_base_VisitResult_0::__Cr_ctor___optional_move_base_VisitResult_0_ref_f3761(
            this as *mut __optional_move_base_VisitResult_0,
            p1 as *const __optional_move_base_VisitResult_0,
        );
    }
}

impl __optional_copy_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_2801f(this: *mut Self, p1: *mut Self) {
        __optional_move_base_function_fn_0::__Cr_ctor___optional_move_base_function_fn_0_ref_836a1(
            this as *mut __optional_move_base_function_fn_0,
            p1 as *mut __optional_move_base_function_fn_0,
        );
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_string_0_ref_27e81(this: *mut Self, p1: *mut Self) {
        __optional_move_base_string_0::__Cr_ctor___optional_move_base_string_0_ref_ea4d4(
            this as *mut __optional_move_base_string_0,
            p1 as *mut __optional_move_base_string_0,
        );
    }
}

impl __optional_copy_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_vector_const_Type_ptr_0::ctor(
            this as *mut __optional_move_base_vector_const_Type_ptr_0,
            p1 as *mut __optional_move_base_vector_const_Type_ptr_0,
        );
    }
}

impl __optional_copy_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_vector_TypeExpression_ptr_0::ctor(
            this as *mut __optional_move_base_vector_TypeExpression_ptr_0,
            p1 as *mut __optional_move_base_vector_TypeExpression_ptr_0,
        );
    }
}

impl __optional_copy_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_AnnotationParameter_0::ctor(
            this as *mut __optional_move_base_AnnotationParameter_0,
            p1 as *mut __optional_move_base_AnnotationParameter_0,
        );
    }
}

impl __optional_copy_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_BitField_0_ref_dd458(this: *mut Self, p1: *mut Self) {
        __optional_move_base_BitField_0::__Cr_ctor___optional_move_base_BitField_0_ref_54fdb(
            this as *mut __optional_move_base_BitField_0,
            p1 as *mut __optional_move_base_BitField_0,
        );
    }
}

impl __optional_copy_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ImplicitParameters_0::ctor(
            this as *mut __optional_move_base_ImplicitParameters_0,
            p1 as *mut __optional_move_base_ImplicitParameters_0,
        );
    }
}

impl __optional_copy_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_LocationReference_0_41c2a(this: *mut Self, p1: *mut Self) {
        __optional_move_base_LocationReference_0::__Cr_ctor___optional_move_base_LocationReference_0_ref_9053c(
            this as *mut __optional_move_base_LocationReference_0,
            p1 as *mut __optional_move_base_LocationReference_0,
        );
    }
}

impl __optional_copy_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ParseResult_0::ctor(
            this as *mut __optional_move_base_ParseResult_0,
            p1 as *mut __optional_move_base_ParseResult_0,
        );
    }
}

impl __optional_copy_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_SourceFileMap_0::ctor(
            this as *mut __optional_move_base_SourceFileMap_0,
            p1 as *mut __optional_move_base_SourceFileMap_0,
        );
    }
}

impl __optional_copy_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_Stack_const_Type_ptr_0::ctor(
            this as *mut __optional_move_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_move_base_Stack_const_Type_ptr_0,
        );
    }
}

impl __optional_copy_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_feda6(this: *mut Self, p1: *mut Self) {
        __optional_move_base_VisitResult_0::__Cr_ctor___optional_move_base_VisitResult_0_ref_59c68(
            this as *mut __optional_move_base_VisitResult_0,
            p1 as *mut __optional_move_base_VisitResult_0,
        );
    }
}

impl __optional_copy_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __opt: *const Self) -> *mut Self {
        __optional_storage_base_pair_i32_i32::__assign_from_c5ac(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_op_assign___optional_copy_assign_base_string_0_ref_181a2(
        this: *mut Self,
        __opt: *const Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_8108(&raw mut (*this).base.base.base, __opt);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_const_AggregateType_ptr_1 {
    pub base: __optional_copy_assign_base_const_AggregateType_ptr_1,
}

impl __optional_move_assign_base_const_AggregateType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const AggregateType) -> Self {
        Self { base: __optional_copy_assign_base_const_AggregateType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_const_AggregateType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_const_Callable_ptr_1 {
    pub base: __optional_copy_assign_base_const_Callable_ptr_1,
}

impl __optional_move_assign_base_const_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_const_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_const_ClassType_ptr_1 {
    pub base: __optional_copy_assign_base_const_ClassType_ptr_1,
}

impl __optional_move_assign_base_const_ClassType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const ClassType) -> Self {
        Self { base: __optional_copy_assign_base_const_ClassType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_const_ClassType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_51af {
    pub base: __optional_copy_assign_base_6a1c,
}

impl __optional_move_assign_base_51af {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_copy_assign_base_6a1c::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_6a1c::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_const_StructType_ptr_1 {
    pub base: __optional_copy_assign_base_const_StructType_ptr_1,
}

impl __optional_move_assign_base_const_StructType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const StructType) -> Self {
        Self { base: __optional_copy_assign_base_const_StructType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_const_StructType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_const_Type_ptr_1 {
    pub base: __optional_copy_assign_base_const_Type_ptr_1,
}

impl __optional_move_assign_base_const_Type_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_e8734(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_a856f(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_54d6a(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_d2269(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Type_ptr_ref_daea0(p1: in_place_t, p2: *const Type) -> Self {
        Self { base: __optional_copy_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_bb191(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_const_Type_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_copy_assign_base_const_Type_ptr_1::op_assign(
            this as *mut __optional_copy_assign_base_const_Type_ptr_1,
            p1 as *mut __optional_copy_assign_base_const_Type_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_StorageCategory_1 {
    pub base: __optional_copy_assign_base_StorageCategory_1,
}

impl __optional_move_assign_base_StorageCategory_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: StorageCategory) -> Self {
        Self { base: __optional_copy_assign_base_StorageCategory_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_StorageCategory_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Binding_LocalLabel_ptr_1 {
    pub base: __optional_copy_assign_base_Binding_LocalLabel_ptr_1,
}

impl __optional_move_assign_base_Binding_LocalLabel_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_copy_assign_base_Binding_LocalLabel_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Binding_LocalLabel_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_assign_base_Binding_LocalLabel_ptr_1::op_assign(
            this as *mut __optional_copy_assign_base_Binding_LocalLabel_ptr_1,
            p1 as *const __optional_copy_assign_base_Binding_LocalLabel_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Binding_LocalValue_ptr_1 {
    pub base: __optional_copy_assign_base_Binding_LocalValue_ptr_1,
}

impl __optional_move_assign_base_Binding_LocalValue_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_0333d(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self { base: __optional_copy_assign_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_4dd18(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Binding_LocalValue_ptr_ref_c674a(
        p1: in_place_t,
        p2: *mut Binding_LocalValue,
    ) -> Self {
        Self { base: __optional_copy_assign_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_4b64e(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Binding_LocalValue_ptr_1::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_assign_base_Binding_LocalValue_ptr_1::op_assign(
            this as *mut __optional_copy_assign_base_Binding_LocalValue_ptr_1,
            p1 as *const __optional_copy_assign_base_Binding_LocalValue_ptr_1,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Block_ptr_1 {
    pub base: __optional_copy_assign_base_Block_ptr_1,
}

impl __optional_move_assign_base_Block_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_28162(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_copy_assign_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_201c8(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Block_ptr_ref_e370f(p1: in_place_t, p2: *mut Block) -> Self {
        Self { base: __optional_copy_assign_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_a38de(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Block_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Builtin_ptr_1 {
    pub base: __optional_copy_assign_base_Builtin_ptr_1,
}

impl __optional_move_assign_base_Builtin_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Builtin) -> Self {
        Self { base: __optional_copy_assign_base_Builtin_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Builtin_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Kind_1 {
    pub base: __optional_copy_assign_base_Kind_1,
}

impl __optional_move_assign_base_Kind_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: Builtin_Kind) -> Self {
        Self { base: __optional_copy_assign_base_Kind_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Kind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Callable_ptr_1 {
    pub base: __optional_copy_assign_base_Callable_ptr_1,
}

impl __optional_move_assign_base_Callable_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Callable) -> Self {
        Self { base: __optional_copy_assign_base_Callable_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Callable_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ClassBody_ptr_1 {
    pub base: __optional_copy_assign_base_ClassBody_ptr_1,
}

impl __optional_move_assign_base_ClassBody_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ClassBody) -> Self {
        Self { base: __optional_copy_assign_base_ClassBody_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ClassBody_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ClassFieldIndexInfo_1 {
    pub base: __optional_copy_assign_base_ClassFieldIndexInfo_1,
}

impl __optional_move_assign_base_ClassFieldIndexInfo_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_copy_assign_base_ClassFieldIndexInfo_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ClassFieldIndexInfo_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_DefinitionLocation_1 {
    pub base: __optional_copy_assign_base_DefinitionLocation_1,
}

impl __optional_move_assign_base_DefinitionLocation_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut DefinitionLocation) -> Self {
        Self { base: __optional_copy_assign_base_DefinitionLocation_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_DefinitionLocation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Expression_ptr_1 {
    pub base: __optional_copy_assign_base_Expression_ptr_1,
}

impl __optional_move_assign_base_Expression_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t_IntrinsicCallExpression_ptr_ref(
        p1: in_place_t,
        p2: *mut IntrinsicCallExpression,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_Expression_ptr_1::new_in_place_t_IntrinsicCallExpression_ptr_ref(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_cf1e8(p1: in_place_t, p2: *mut Expression) -> Self {
        Self {
            base: __optional_copy_assign_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_2e02a(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Expression_ptr_ref_4f40f(p1: in_place_t, p2: *mut Expression) -> Self {
        Self {
            base: __optional_copy_assign_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_563dc(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Expression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_GenericType_ptr_1 {
    pub base: __optional_copy_assign_base_GenericType_ptr_1,
}

impl __optional_move_assign_base_GenericType_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut GenericType) -> Self {
        Self { base: __optional_copy_assign_base_GenericType_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_GenericType_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Identifier_ptr_1 {
    pub base: __optional_copy_assign_base_Identifier_ptr_1,
}

impl __optional_move_assign_base_Identifier_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Identifier) -> Self {
        Self { base: __optional_copy_assign_base_Identifier_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Identifier_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ObjectSlotKind_1 {
    pub base: __optional_copy_assign_base_ObjectSlotKind_1,
}

impl __optional_move_assign_base_ObjectSlotKind_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_d9daa(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self {
            base: __optional_copy_assign_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_3698b(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_ObjectSlotKind_ref_12880(p1: in_place_t, p2: ObjectSlotKind) -> Self {
        Self {
            base: __optional_copy_assign_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_fed94(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ObjectSlotKind_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SourceId_1 {
    pub base: __optional_copy_assign_base_SourceId_1,
}

impl __optional_move_assign_base_SourceId_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SourceId) -> Self {
        Self { base: __optional_copy_assign_base_SourceId_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SourceId_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SourcePosition_1 {
    pub base: __optional_copy_assign_base_SourcePosition_1,
}

impl __optional_move_assign_base_SourcePosition_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_97f02(p1: in_place_t, p2: *const SourcePosition) -> Self {
        Self {
            base: __optional_copy_assign_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_a8c63(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_SourcePosition_ref_4d267(p1: in_place_t, p2: *mut SourcePosition) -> Self {
        Self {
            base: __optional_copy_assign_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_497cb(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SourcePosition_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_StackRange_1 {
    pub base: __optional_copy_assign_base_StackRange_1,
}

impl __optional_move_assign_base_StackRange_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_81473(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_copy_assign_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_a265b(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_StackRange_ref_1c7b5(p1: in_place_t, p2: StackRange) -> Self {
        Self { base: __optional_copy_assign_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_3e88d(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_StackRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Statement_ptr_1 {
    pub base: __optional_copy_assign_base_Statement_ptr_1,
}

impl __optional_move_assign_base_Statement_ptr_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_4b1b6(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_copy_assign_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_dd1cc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Statement_ptr_ref_7a493(p1: in_place_t, p2: *mut Statement) -> Self {
        Self { base: __optional_copy_assign_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_adafd(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Statement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Symbol_ptr_1 {
    pub base: __optional_copy_assign_base_Symbol_ptr_1,
}

impl __optional_move_assign_base_Symbol_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Symbol) -> Self {
        Self { base: __optional_copy_assign_base_Symbol_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Symbol_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TypeDeclaration_ptr_1 {
    pub base: __optional_copy_assign_base_TypeDeclaration_ptr_1,
}

impl __optional_move_assign_base_TypeDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeDeclaration) -> Self {
        Self { base: __optional_copy_assign_base_TypeDeclaration_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TypeDeclaration_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TypeExpression_ptr_1 {
    pub base: __optional_copy_assign_base_TypeExpression_ptr_1,
}

impl __optional_move_assign_base_TypeExpression_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut TypeExpression) -> Self {
        Self { base: __optional_copy_assign_base_TypeExpression_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TypeExpression_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_VarDeclarationStatement_ptr_1 {
    pub base: __optional_copy_assign_base_VarDeclarationStatement_ptr_1,
}

impl __optional_move_assign_base_VarDeclarationStatement_ptr_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_copy_assign_base_VarDeclarationStatement_ptr_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_VarDeclarationStatement_ptr_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_function_fn_0 {
    pub base: __optional_copy_assign_base_function_fn_0,
}

impl rt::Destroy for __optional_move_assign_base_function_fn_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_function_fn_0) {
        __optional_move_assign_base_function_fn_0::dtor(this)
    }
}

impl __optional_move_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_copy_assign_base_function_fn_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_function_fn_0::dtor(this as *mut __optional_copy_assign_base_function_fn_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_pair_i32_i32_0 {
    pub base: __optional_copy_assign_base_pair_i32_i32_0,
}

impl __optional_move_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: pair_i32_i32) -> Self {
        Self { base: __optional_copy_assign_base_pair_i32_i32_0::new_in_place_t(p1, p2) }
    }
}

impl rt::Destroy for __optional_move_assign_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_string_0) {
        __optional_move_assign_base_string_0::dtor(this)
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_d503b(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_copy_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_4a91e(
            this as *mut __optional_copy_assign_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_447e5(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_copy_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_749db(
            this as *mut __optional_copy_assign_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_44cef(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_copy_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_8e711(
            this as *mut __optional_copy_assign_base_string_0,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_tuple_usize_string_0 {
    pub base: __optional_copy_assign_base_tuple_usize_string_0,
}

impl rt::Destroy for __optional_move_assign_base_tuple_usize_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_tuple_usize_string_0) {
        __optional_move_assign_base_tuple_usize_string_0::dtor(this)
    }
}

impl __optional_move_assign_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut tuple_usize_string) {
        __optional_copy_assign_base_tuple_usize_string_0::ctor(
            this as *mut __optional_copy_assign_base_tuple_usize_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_tuple_usize_string_0::dtor(
            this as *mut __optional_copy_assign_base_tuple_usize_string_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_vector_const_Type_ptr_0 {
    pub base: __optional_copy_assign_base_vector_const_Type_ptr_0,
}

impl rt::Destroy for __optional_move_assign_base_vector_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_vector_const_Type_ptr_0) {
        __optional_move_assign_base_vector_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_move_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_vector_const_Type_ptr_0::dtor(
            this as *mut __optional_copy_assign_base_vector_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_vector_TypeConstraint_0 {
    pub base: __optional_copy_assign_base_vector_TypeConstraint_0,
}

impl rt::Destroy for __optional_move_assign_base_vector_TypeConstraint_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_vector_TypeConstraint_0) {
        __optional_move_assign_base_vector_TypeConstraint_0::dtor(this)
    }
}

impl __optional_move_assign_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_vector_TypeConstraint_0::dtor(
            this as *mut __optional_copy_assign_base_vector_TypeConstraint_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_vector_TypeExpression_ptr_0 {
    pub base: __optional_copy_assign_base_vector_TypeExpression_ptr_0,
}

impl rt::Destroy for __optional_move_assign_base_vector_TypeExpression_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_vector_TypeExpression_ptr_0) {
        __optional_move_assign_base_vector_TypeExpression_ptr_0::dtor(this)
    }
}

impl __optional_move_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_copy_assign_base_vector_TypeExpression_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_vector_TypeExpression_ptr_0::dtor(
            this as *mut __optional_copy_assign_base_vector_TypeExpression_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_AnnotationParameter_0 {
    pub base: __optional_copy_assign_base_AnnotationParameter_0,
}

impl rt::Destroy for __optional_move_assign_base_AnnotationParameter_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_AnnotationParameter_0) {
        __optional_move_assign_base_AnnotationParameter_0::dtor(this)
    }
}

impl __optional_move_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut AnnotationParameter) {
        __optional_copy_assign_base_AnnotationParameter_0::ctor_in_place_t(
            this as *mut __optional_copy_assign_base_AnnotationParameter_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_AnnotationParameter_0::dtor(
            this as *mut __optional_copy_assign_base_AnnotationParameter_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Binding_LocalLabel_0 {
    pub base: __optional_copy_assign_base_Binding_LocalLabel_0,
}

impl rt::Destroy for __optional_move_assign_base_Binding_LocalLabel_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Binding_LocalLabel_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_assign_base_Binding_LocalLabel_0::dtor(this)
    }
}

impl __optional_move_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Binding_LocalLabel_0::dtor(
            this as *mut __optional_copy_assign_base_Binding_LocalLabel_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_BitField_0 {
    pub base: __optional_copy_assign_base_BitField_0,
}

impl rt::Destroy for __optional_move_assign_base_BitField_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_BitField_0) {
        __optional_move_assign_base_BitField_0::dtor(this)
    }
}

impl __optional_move_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_BitField_0::dtor(this as *mut __optional_copy_assign_base_BitField_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_CfgAssembler_0 {
    pub base: __optional_copy_assign_base_CfgAssembler_0,
}

impl rt::Destroy for __optional_move_assign_base_CfgAssembler_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_CfgAssembler_0) {
        __optional_move_assign_base_CfgAssembler_0::dtor(this)
    }
}

impl __optional_move_assign_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_CfgAssembler_0::dtor(this as *mut __optional_copy_assign_base_CfgAssembler_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ImplicitParameters_0 {
    pub base: __optional_copy_assign_base_ImplicitParameters_0,
}

impl rt::Destroy for __optional_move_assign_base_ImplicitParameters_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_ImplicitParameters_0) {
        __optional_move_assign_base_ImplicitParameters_0::dtor(this)
    }
}

impl __optional_move_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ImplicitParameters) -> Self {
        Self { base: __optional_copy_assign_base_ImplicitParameters_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_ImplicitParameters_0::dtor(
            this as *mut __optional_copy_assign_base_ImplicitParameters_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_LocationReference_0 {
    pub base: __optional_copy_assign_base_LocationReference_0,
}

impl rt::Destroy for __optional_move_assign_base_LocationReference_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_LocationReference_0) {
        __optional_move_assign_base_LocationReference_0::dtor(this)
    }
}

impl __optional_move_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_da706(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_copy_assign_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_9b1e9(
            this as *mut __optional_copy_assign_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_LocationReference_ref_8f651(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut LocationReference,
    ) {
        __optional_copy_assign_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_f7150(
            this as *mut __optional_copy_assign_base_LocationReference_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_LocationReference_0::dtor(
            this as *mut __optional_copy_assign_base_LocationReference_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_NameAndType_0 {
    pub base: __optional_copy_assign_base_NameAndType_0,
}

impl rt::Destroy for __optional_move_assign_base_NameAndType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_NameAndType_0) {
        __optional_move_assign_base_NameAndType_0::dtor(this)
    }
}

impl __optional_move_assign_base_NameAndType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *const NameAndType) {
        __optional_copy_assign_base_NameAndType_0::ctor(this as *mut __optional_copy_assign_base_NameAndType_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_NameAndType_0::dtor(this as *mut __optional_copy_assign_base_NameAndType_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ParseResult_0 {
    pub base: __optional_copy_assign_base_ParseResult_0,
}

impl rt::Destroy for __optional_move_assign_base_ParseResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_ParseResult_0) {
        __optional_move_assign_base_ParseResult_0::dtor(this)
    }
}

impl __optional_move_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ParseResult) -> Self {
        Self { base: __optional_copy_assign_base_ParseResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_ParseResult_0::dtor(this as *mut __optional_copy_assign_base_ParseResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SourceFileMap_0 {
    pub base: __optional_copy_assign_base_SourceFileMap_0,
}

impl rt::Destroy for __optional_move_assign_base_SourceFileMap_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_SourceFileMap_0) {
        __optional_move_assign_base_SourceFileMap_0::dtor(this)
    }
}

impl __optional_move_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_SourceFileMap_0::dtor(this as *mut __optional_copy_assign_base_SourceFileMap_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SpecializationKey_GenericType_0 {
    pub base: __optional_copy_assign_base_SpecializationKey_GenericType_0,
}

impl rt::Destroy for __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_SpecializationKey_GenericType_0) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::dtor(this)
    }
}

impl __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut SpecializationKey_GenericType) -> Self {
        Self { base: __optional_copy_assign_base_SpecializationKey_GenericType_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::dtor(
            this as *mut __optional_copy_assign_base_SpecializationKey_GenericType_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Stack_const_Type_ptr_0 {
    pub base: __optional_copy_assign_base_Stack_const_Type_ptr_0,
}

impl rt::Destroy for __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_const_Type_ptr_0) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::dtor(this)
    }
}

impl __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_copy_assign_base_Stack_const_Type_ptr_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_dfa1d(
        this: *mut Self,
        p1: in_place_t,
        p2: *const Stack_const_Type_ptr,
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
        p2: *mut Stack_const_Type_ptr,
    ) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_aa705(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::dtor(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Stack_string_0 {
    pub base: __optional_copy_assign_base_Stack_string_0,
}

impl rt::Destroy for __optional_move_assign_base_Stack_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_string_0) {
        __optional_move_assign_base_Stack_string_0::dtor(this)
    }
}

impl __optional_move_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut Stack_string) -> Self {
        Self { base: __optional_copy_assign_base_Stack_string_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Stack_string_0::dtor(this as *mut __optional_copy_assign_base_Stack_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Stack_DefinitionLocation_0 {
    pub base: __optional_copy_assign_base_Stack_DefinitionLocation_0,
}

impl rt::Destroy for __optional_move_assign_base_Stack_DefinitionLocation_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_Stack_DefinitionLocation_0) {
        __optional_move_assign_base_Stack_DefinitionLocation_0::dtor(this)
    }
}

impl __optional_move_assign_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Stack_DefinitionLocation_0::dtor(
            this as *mut __optional_copy_assign_base_Stack_DefinitionLocation_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TorqueMessage_0 {
    pub base: __optional_copy_assign_base_TorqueMessage_0,
}

impl rt::Destroy for __optional_move_assign_base_TorqueMessage_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_TorqueMessage_0) {
        __optional_move_assign_base_TorqueMessage_0::dtor(this)
    }
}

impl __optional_move_assign_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_TorqueMessage_0::dtor(this as *mut __optional_copy_assign_base_TorqueMessage_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_VisitResult_0 {
    pub base: __optional_copy_assign_base_VisitResult_0,
}

impl rt::Destroy for __optional_move_assign_base_VisitResult_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_VisitResult_0) {
        __optional_move_assign_base_VisitResult_0::dtor(this)
    }
}

impl __optional_move_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_VisitResult_0::dtor(this as *mut __optional_copy_assign_base_VisitResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_IncludeGuardScope_0 {
    pub base: __optional_copy_assign_base_IncludeGuardScope_0,
}

impl rt::Destroy for __optional_move_assign_base_IncludeGuardScope_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base_IncludeGuardScope_0) {
        let _hidden = rt::hide_thrown();
        __optional_move_assign_base_IncludeGuardScope_0::dtor(this)
    }
}

impl __optional_move_assign_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_IncludeGuardScope_0::dtor(
            this as *mut __optional_copy_assign_base_IncludeGuardScope_0,
        );
    }
}

impl __optional_move_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_function_fn_0::new() } }
}

impl __optional_move_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_pair_i32_i32_0::new() } }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_341c9() -> Self { Self { base: __optional_copy_assign_base_string_0::__Cr_new_a01ac() } }
}

impl __optional_move_assign_base_tuple_usize_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_tuple_usize_string_0::new() } }
}

impl __optional_move_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_vector_const_Type_ptr_0::new() } }
}

impl __optional_move_assign_base_vector_TypeConstraint_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_vector_TypeConstraint_0::new() } }
}

impl __optional_move_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_vector_TypeExpression_ptr_0::new() } }
}

impl __optional_move_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_AnnotationParameter_0::new() } }
}

impl __optional_move_assign_base_Binding_LocalLabel_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Binding_LocalLabel_0::new() } }
}

impl __optional_move_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_BitField_0::new() } }
}

impl __optional_move_assign_base_CfgAssembler_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_CfgAssembler_0::ctor(this as *mut __optional_copy_assign_base_CfgAssembler_0);
    }
}

impl __optional_move_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ImplicitParameters_0::new() } }
}

impl __optional_move_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_LocationReference_0::ctor(
            this as *mut __optional_copy_assign_base_LocationReference_0,
        );
    }
}

impl __optional_move_assign_base_NameAndType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_NameAndType_0::new() } }
}

impl __optional_move_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ParseResult_0::new() } }
}

impl __optional_move_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SourceFileMap_0::new() } }
}

impl __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SpecializationKey_GenericType_0::new() } }
}

impl __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Stack_const_Type_ptr_0::new() } }
}

impl __optional_move_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Stack_string_0::new() } }
}

impl __optional_move_assign_base_Stack_DefinitionLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Stack_DefinitionLocation_0::new() } }
}

impl __optional_move_assign_base_TorqueMessage_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TorqueMessage_0::new() } }
}

impl __optional_move_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_VisitResult_0::new() } }
}

impl __optional_move_assign_base_IncludeGuardScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_IncludeGuardScope_0::new() } }
}

impl __optional_move_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_db109(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_function_fn_0::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_24b11(
            this as *mut __optional_copy_assign_base_function_fn_0,
            __opt as *const __optional_copy_assign_base_function_fn_0,
        );
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_35564(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_string_0::__Cr_ctor___optional_copy_assign_base_string_0_ref_268c3(
            this as *mut __optional_copy_assign_base_string_0,
            __opt as *const __optional_copy_assign_base_string_0,
        );
    }
}

impl __optional_move_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_BitField_0_ref_126bf(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_BitField_0::__Cr_ctor___optional_copy_assign_base_BitField_0_ref_0505c(
            this as *mut __optional_copy_assign_base_BitField_0,
            __opt as *const __optional_copy_assign_base_BitField_0,
        );
    }
}

impl __optional_move_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_LocationReference_0_6ee4b(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_LocationReference_0::__Cr_ctor___optional_copy_assign_base_LocationReference_0_abcb6(this as *mut __optional_copy_assign_base_LocationReference_0, __opt as *const __optional_copy_assign_base_LocationReference_0);
    }
}

impl __optional_move_assign_base_SpecializationKey_GenericType_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_SpecializationKey_GenericType_0::ctor(
            this as *mut __optional_copy_assign_base_SpecializationKey_GenericType_0,
            __opt as *const __optional_copy_assign_base_SpecializationKey_GenericType_0,
        );
    }
}

impl __optional_move_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_VisitResult_0_ref_89465(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_VisitResult_0::__Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_158b6(
            this as *mut __optional_copy_assign_base_VisitResult_0,
            __opt as *const __optional_copy_assign_base_VisitResult_0,
        );
    }
}

impl __optional_move_assign_base_function_fn_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_a2074(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_function_fn_0::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_2801f(
            this as *mut __optional_copy_assign_base_function_fn_0,
            p1 as *mut __optional_copy_assign_base_function_fn_0,
        );
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_string_0_ref_2e543(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_string_0::__Cr_ctor___optional_copy_assign_base_string_0_ref_27e81(
            this as *mut __optional_copy_assign_base_string_0,
            p1 as *mut __optional_copy_assign_base_string_0,
        );
    }
}

impl __optional_move_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_vector_const_Type_ptr_0::ctor(
            this as *mut __optional_copy_assign_base_vector_const_Type_ptr_0,
            p1 as *mut __optional_copy_assign_base_vector_const_Type_ptr_0,
        );
    }
}

impl __optional_move_assign_base_vector_TypeExpression_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_vector_TypeExpression_ptr_0::ctor(
            this as *mut __optional_copy_assign_base_vector_TypeExpression_ptr_0,
            p1 as *mut __optional_copy_assign_base_vector_TypeExpression_ptr_0,
        );
    }
}

impl __optional_move_assign_base_AnnotationParameter_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_AnnotationParameter_0::ctor(
            this as *mut __optional_copy_assign_base_AnnotationParameter_0,
            p1 as *mut __optional_copy_assign_base_AnnotationParameter_0,
        );
    }
}

impl __optional_move_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_BitField_0_ref_06509(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_BitField_0::__Cr_ctor___optional_copy_assign_base_BitField_0_ref_dd458(
            this as *mut __optional_copy_assign_base_BitField_0,
            p1 as *mut __optional_copy_assign_base_BitField_0,
        );
    }
}

impl __optional_move_assign_base_ImplicitParameters_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_ImplicitParameters_0::ctor(
            this as *mut __optional_copy_assign_base_ImplicitParameters_0,
            p1 as *mut __optional_copy_assign_base_ImplicitParameters_0,
        );
    }
}

impl __optional_move_assign_base_LocationReference_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_LocationReference_0_3fa65(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_LocationReference_0::__Cr_ctor___optional_copy_assign_base_LocationReference_0_41c2a(this as *mut __optional_copy_assign_base_LocationReference_0, p1 as *mut __optional_copy_assign_base_LocationReference_0);
    }
}

impl __optional_move_assign_base_ParseResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_ParseResult_0::ctor(
            this as *mut __optional_copy_assign_base_ParseResult_0,
            p1 as *mut __optional_copy_assign_base_ParseResult_0,
        );
    }
}

impl __optional_move_assign_base_SourceFileMap_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_SourceFileMap_0::ctor(
            this as *mut __optional_copy_assign_base_SourceFileMap_0,
            p1 as *mut __optional_copy_assign_base_SourceFileMap_0,
        );
    }
}

impl __optional_move_assign_base_Stack_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_Stack_const_Type_ptr_0::ctor(
            this as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_copy_assign_base_Stack_const_Type_ptr_0,
        );
    }
}

impl __optional_move_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_VisitResult_0_ref_20daa(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_VisitResult_0::__Cr_ctor___optional_copy_assign_base_VisitResult_0_ref_feda6(
            this as *mut __optional_copy_assign_base_VisitResult_0,
            p1 as *mut __optional_copy_assign_base_VisitResult_0,
        );
    }
}

impl __optional_move_assign_base_pair_i32_i32_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_assign_base_pair_i32_i32_0::op_assign(
            this as *mut __optional_copy_assign_base_pair_i32_i32_0,
            p1 as *const __optional_copy_assign_base_pair_i32_i32_0,
        );
        this
    }
}

impl __optional_move_assign_base_string_0 {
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

impl __optional_move_assign_base_vector_const_Type_ptr_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_vector_const_Type_ptr::__assign_from_187f(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl __optional_move_assign_base_BitField_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_BitField::__assign_from_61d8(this as *mut __optional_storage_base_BitField, __opt);
        this
    }
}

impl __optional_move_assign_base_Stack_string_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_Stack_string::__assign_from_f412(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl __optional_move_assign_base_VisitResult_0 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_VisitResult::__assign_from_c5b1(
            this as *mut __optional_storage_base_VisitResult,
            __opt,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_const_AggregateType_ptr {
    pub base: __optional_move_assign_base_const_AggregateType_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_const_Callable_ptr {
    pub base: __optional_move_assign_base_const_Callable_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_const_ClassType_ptr {
    pub base: __optional_move_assign_base_const_ClassType_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_3c68 {
    pub base: __optional_move_assign_base_51af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_const_StructType_ptr {
    pub base: __optional_move_assign_base_const_StructType_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_const_Type_ptr {
    pub base: __optional_move_assign_base_const_Type_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_function_fn {
    pub base: __optional_move_assign_base_function_fn_0,
}

impl rt::Destroy for optional_function_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_function_fn) { optional_function_fn::dtor(this) }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_function_fn_0::dtor(this as *mut __optional_move_assign_base_function_fn_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_pair_i32_i32 {
    pub base: __optional_move_assign_base_pair_i32_i32_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_tuple_usize_string {
    pub base: __optional_move_assign_base_tuple_usize_string_0,
}

impl rt::Destroy for optional_tuple_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_tuple_usize_string) { optional_tuple_usize_string::dtor(this) }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_tuple_usize_string_0::dtor(
            this as *mut __optional_move_assign_base_tuple_usize_string_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_vector_const_Type_ptr {
    pub base: __optional_move_assign_base_vector_const_Type_ptr_0,
}

impl rt::Destroy for optional_vector_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_vector_const_Type_ptr) { optional_vector_const_Type_ptr::dtor(this) }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_vector_const_Type_ptr_0::dtor(
            this as *mut __optional_move_assign_base_vector_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_vector_TypeConstraint {
    pub base: __optional_move_assign_base_vector_TypeConstraint_0,
}

impl rt::Destroy for optional_vector_TypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_vector_TypeConstraint) { optional_vector_TypeConstraint::dtor(this) }
}

impl optional_vector_TypeConstraint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_vector_TypeConstraint_0::dtor(
            this as *mut __optional_move_assign_base_vector_TypeConstraint_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_vector_TypeExpression_ptr {
    pub base: __optional_move_assign_base_vector_TypeExpression_ptr_0,
}

impl rt::Destroy for optional_vector_TypeExpression_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_vector_TypeExpression_ptr) { optional_vector_TypeExpression_ptr::dtor(this) }
}

impl optional_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_vector_TypeExpression_ptr_0::dtor(
            this as *mut __optional_move_assign_base_vector_TypeExpression_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_StorageCategory {
    pub base: __optional_move_assign_base_StorageCategory_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_AnnotationParameter {
    pub base: __optional_move_assign_base_AnnotationParameter_0,
}

impl rt::Destroy for optional_AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_AnnotationParameter) { optional_AnnotationParameter::dtor(this) }
}

impl optional_AnnotationParameter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_AnnotationParameter_0::dtor(
            this as *mut __optional_move_assign_base_AnnotationParameter_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Binding_LocalLabel_ptr {
    pub base: __optional_move_assign_base_Binding_LocalLabel_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Binding_LocalLabel {
    pub base: __optional_move_assign_base_Binding_LocalLabel_0,
}

impl rt::Destroy for optional_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        optional_Binding_LocalLabel::dtor(this)
    }
}

impl optional_Binding_LocalLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Binding_LocalLabel_0::dtor(
            this as *mut __optional_move_assign_base_Binding_LocalLabel_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Binding_LocalValue_ptr {
    pub base: __optional_move_assign_base_Binding_LocalValue_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_BitField {
    pub base: __optional_move_assign_base_BitField_0,
}

impl rt::Destroy for optional_BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_BitField) { optional_BitField::dtor(this) }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_BitField_0::dtor(this as *mut __optional_move_assign_base_BitField_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Block_ptr {
    pub base: __optional_move_assign_base_Block_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Builtin_ptr {
    pub base: __optional_move_assign_base_Builtin_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Kind {
    pub base: __optional_move_assign_base_Kind_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Callable_ptr {
    pub base: __optional_move_assign_base_Callable_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_CfgAssembler {
    pub base: __optional_move_assign_base_CfgAssembler_0,
}

impl rt::Destroy for optional_CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_CfgAssembler) { optional_CfgAssembler::dtor(this) }
}

impl optional_CfgAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_CfgAssembler_0::dtor(this as *mut __optional_move_assign_base_CfgAssembler_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ClassBody_ptr {
    pub base: __optional_move_assign_base_ClassBody_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ClassFieldIndexInfo {
    pub base: __optional_move_assign_base_ClassFieldIndexInfo_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_DefinitionLocation {
    pub base: __optional_move_assign_base_DefinitionLocation_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Expression_ptr {
    pub base: __optional_move_assign_base_Expression_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_GenericType_ptr {
    pub base: __optional_move_assign_base_GenericType_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Identifier_ptr {
    pub base: __optional_move_assign_base_Identifier_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ImplicitParameters {
    pub base: __optional_move_assign_base_ImplicitParameters_0,
}

impl rt::Destroy for optional_ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ImplicitParameters) { optional_ImplicitParameters::dtor(this) }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_ImplicitParameters_0::dtor(
            this as *mut __optional_move_assign_base_ImplicitParameters_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_LocationReference {
    pub base: __optional_move_assign_base_LocationReference_0,
}

impl rt::Destroy for optional_LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_LocationReference) { optional_LocationReference::dtor(this) }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_LocationReference_0::dtor(
            this as *mut __optional_move_assign_base_LocationReference_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_NameAndType {
    pub base: __optional_move_assign_base_NameAndType_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ObjectSlotKind {
    pub base: __optional_move_assign_base_ObjectSlotKind_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ParseResult {
    pub base: __optional_move_assign_base_ParseResult_0,
}

impl rt::Destroy for optional_ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ParseResult) { optional_ParseResult::dtor(this) }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_ParseResult_0::dtor(this as *mut __optional_move_assign_base_ParseResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_SourceFileMap {
    pub base: __optional_move_assign_base_SourceFileMap_0,
}

impl rt::Destroy for optional_SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_SourceFileMap) { optional_SourceFileMap::dtor(this) }
}

impl optional_SourceFileMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_SourceFileMap_0::dtor(this as *mut __optional_move_assign_base_SourceFileMap_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_SourceId {
    pub base: __optional_move_assign_base_SourceId_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_SourcePosition {
    pub base: __optional_move_assign_base_SourcePosition_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeSpecializationKey {
    pub base: __optional_move_assign_base_SpecializationKey_GenericType_0,
}

impl rt::Destroy for MaybeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeSpecializationKey) { MaybeSpecializationKey::dtor(this) }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::dtor(
            this as *mut __optional_move_assign_base_SpecializationKey_GenericType_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Stack_const_Type_ptr {
    pub base: __optional_move_assign_base_Stack_const_Type_ptr_0,
}

impl rt::Destroy for optional_Stack_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_const_Type_ptr) { optional_Stack_const_Type_ptr::dtor(this) }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::dtor(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Stack_string {
    pub base: __optional_move_assign_base_Stack_string_0,
}

impl rt::Destroy for optional_Stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_string) { optional_Stack_string::dtor(this) }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Stack_string_0::dtor(this as *mut __optional_move_assign_base_Stack_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Stack_DefinitionLocation {
    pub base: __optional_move_assign_base_Stack_DefinitionLocation_0,
}

impl rt::Destroy for optional_Stack_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Stack_DefinitionLocation) { optional_Stack_DefinitionLocation::dtor(this) }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Stack_DefinitionLocation_0::dtor(
            this as *mut __optional_move_assign_base_Stack_DefinitionLocation_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_StackRange {
    pub base: __optional_move_assign_base_StackRange_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Statement_ptr {
    pub base: __optional_move_assign_base_Statement_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Symbol_ptr {
    pub base: __optional_move_assign_base_Symbol_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TorqueMessage {
    pub base: __optional_move_assign_base_TorqueMessage_0,
}

impl rt::Destroy for optional_TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_TorqueMessage) { optional_TorqueMessage::dtor(this) }
}

impl optional_TorqueMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_TorqueMessage_0::dtor(this as *mut __optional_move_assign_base_TorqueMessage_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TypeDeclaration_ptr {
    pub base: __optional_move_assign_base_TypeDeclaration_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TypeExpression_ptr {
    pub base: __optional_move_assign_base_TypeExpression_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_VarDeclarationStatement_ptr {
    pub base: __optional_move_assign_base_VarDeclarationStatement_ptr_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_VisitResult {
    pub base: __optional_move_assign_base_VisitResult_0,
}

impl rt::Destroy for optional_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_VisitResult) { optional_VisitResult::dtor(this) }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_VisitResult_0::dtor(this as *mut __optional_move_assign_base_VisitResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_IncludeGuardScope {
    pub base: __optional_move_assign_base_IncludeGuardScope_0,
}

impl rt::Destroy for optional_IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        optional_IncludeGuardScope::dtor(this)
    }
}

impl optional_IncludeGuardScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_IncludeGuardScope_0::dtor(
            this as *mut __optional_move_assign_base_IncludeGuardScope_0,
        );
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_const_Type_ptr_1::new() } }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_new_447f7() -> Self { Self { base: __optional_move_assign_base_i32_1::new() } }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_function_fn_0::new() } }
}

impl optional_pair_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_pair_i32_i32_0::new() } }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_new_590fe() -> Self { Self { base: __optional_move_assign_base_string_0::__Cr_new_341c9() } }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_tuple_usize_string_0::new() } }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_vector_const_Type_ptr_0::new() } }
}

impl optional_vector_TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_vector_TypeConstraint_0::new() } }
}

impl optional_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_vector_TypeExpression_ptr_0::new() } }
}

impl optional_AnnotationParameter {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_AnnotationParameter_0::new() } }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Binding_LocalLabel_ptr_1::new() } }
}

impl optional_Binding_LocalLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Binding_LocalLabel_0::new() } }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Binding_LocalValue_ptr_1::new() } }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_BitField_0::new() } }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Block_ptr_1::new() } }
}

impl optional_CfgAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_assign_base_CfgAssembler_0::ctor(this as *mut __optional_move_assign_base_CfgAssembler_0);
    }
}

impl optional_ClassBody_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_ClassBody_ptr_1::new() } }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_ClassFieldIndexInfo_1::new() } }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Expression_ptr_1::new() } }
}

impl optional_Identifier_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Identifier_ptr_1::new() } }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_ImplicitParameters_0::new() } }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_assign_base_LocationReference_0::ctor(
            this as *mut __optional_move_assign_base_LocationReference_0,
        );
    }
}

impl optional_NameAndType {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_NameAndType_0::new() } }
}

impl optional_SourceFileMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_SourceFileMap_0::new() } }
}

impl optional_SourceId {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_SourceId_1::new() } }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_SourcePosition_1::new() } }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_SpecializationKey_GenericType_0::new() } }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Stack_string_0::new() } }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Stack_DefinitionLocation_0::new() } }
}

impl optional_StackRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_StackRange_1::new() } }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Statement_ptr_1::new() } }
}

impl optional_Symbol_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Symbol_ptr_1::new() } }
}

impl optional_TorqueMessage {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TorqueMessage_0::new() } }
}

impl optional_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TypeDeclaration_ptr_1::new() } }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TypeExpression_ptr_1::new() } }
}

impl optional_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_VarDeclarationStatement_ptr_1::new() } }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_VisitResult_0::new() } }
}

impl optional_IncludeGuardScope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_IncludeGuardScope_0::new() } }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_8dcaa(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_function_fn_0::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_db109(
            this as *mut __optional_move_assign_base_function_fn_0,
            p1 as *const __optional_move_assign_base_function_fn_0,
        );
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
}

impl optional_BitField {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_BitField_ref_62e42(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_BitField_0::__Cr_ctor___optional_move_assign_base_BitField_0_ref_126bf(
            this as *mut __optional_move_assign_base_BitField_0,
            p1 as *const __optional_move_assign_base_BitField_0,
        );
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_LocationReference_ref_6d47f(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_LocationReference_0::__Cr_ctor___optional_move_assign_base_LocationReference_0_6ee4b(this as *mut __optional_move_assign_base_LocationReference_0, p1 as *const __optional_move_assign_base_LocationReference_0);
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_SpecializationKey_GenericType_0::ctor(
            this as *mut __optional_move_assign_base_SpecializationKey_GenericType_0,
            p1 as *const __optional_move_assign_base_SpecializationKey_GenericType_0,
        );
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_VisitResult_ref_19f69(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_VisitResult_0::__Cr_ctor___optional_move_assign_base_VisitResult_0_ref_89465(
            this as *mut __optional_move_assign_base_VisitResult_0,
            p1 as *const __optional_move_assign_base_VisitResult_0,
        );
    }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_f0e61(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_function_fn_0::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_a2074(
            this as *mut __optional_move_assign_base_function_fn_0,
            p1 as *mut __optional_move_assign_base_function_fn_0,
        );
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_string_ref_aba3b(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_string_0::__Cr_ctor___optional_move_assign_base_string_0_ref_2e543(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
    }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_vector_const_Type_ptr_0::ctor(
            this as *mut __optional_move_assign_base_vector_const_Type_ptr_0,
            p1 as *mut __optional_move_assign_base_vector_const_Type_ptr_0,
        );
    }
}

impl optional_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_vector_TypeExpression_ptr_0::ctor(
            this as *mut __optional_move_assign_base_vector_TypeExpression_ptr_0,
            p1 as *mut __optional_move_assign_base_vector_TypeExpression_ptr_0,
        );
    }
}

impl optional_AnnotationParameter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_AnnotationParameter_0::ctor(
            this as *mut __optional_move_assign_base_AnnotationParameter_0,
            p1 as *mut __optional_move_assign_base_AnnotationParameter_0,
        );
    }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_BitField_ref_b3d0f(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_BitField_0::__Cr_ctor___optional_move_assign_base_BitField_0_ref_06509(
            this as *mut __optional_move_assign_base_BitField_0,
            p1 as *mut __optional_move_assign_base_BitField_0,
        );
    }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_ImplicitParameters_0::ctor(
            this as *mut __optional_move_assign_base_ImplicitParameters_0,
            p1 as *mut __optional_move_assign_base_ImplicitParameters_0,
        );
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_LocationReference_ref_88e62(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_LocationReference_0::__Cr_ctor___optional_move_assign_base_LocationReference_0_3fa65(this as *mut __optional_move_assign_base_LocationReference_0, p1 as *mut __optional_move_assign_base_LocationReference_0);
    }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_ParseResult_0::ctor(
            this as *mut __optional_move_assign_base_ParseResult_0,
            p1 as *mut __optional_move_assign_base_ParseResult_0,
        );
    }
}

impl optional_SourceFileMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_SourceFileMap_0::ctor(
            this as *mut __optional_move_assign_base_SourceFileMap_0,
            p1 as *mut __optional_move_assign_base_SourceFileMap_0,
        );
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::ctor(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
            p1 as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
        );
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn __Cr_ctor_optional_VisitResult_ref_b33f1(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_VisitResult_0::__Cr_ctor___optional_move_assign_base_VisitResult_0_ref_20daa(
            this as *mut __optional_move_assign_base_VisitResult_0,
            p1 as *mut __optional_move_assign_base_VisitResult_0,
        );
    }
}

impl optional_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_const_AggregateType_ptr_1::new() }
    }
}

impl optional_const_ClassType_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_const_ClassType_ptr_1::new() } }
}

impl optional_3c68 {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_51af::new() } }
}

impl optional_const_StructType_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_const_StructType_ptr_1::new() }
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_const_Type_ptr_1::new() }
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_1f7fd(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_i32_1::new() }
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_8e6df(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_string_0::__Cr_new_341c9() }
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_8d86b(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_usize_1::new() }
    }
}

impl optional_StorageCategory {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_StorageCategory_1::new() } }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_Binding_LocalValue_ptr_1::new() }
    }
}

impl optional_Builtin_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_Builtin_ptr_1::new() } }
}

impl optional_Kind {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_Kind_1::new() } }
}

impl optional_Callable_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_Callable_ptr_1::new() } }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_ClassFieldIndexInfo_1::new() }
    }
}

impl optional_DefinitionLocation {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_DefinitionLocation_1::new() } }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_Expression_ptr_1::new() }
    }
}

impl optional_GenericType_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_GenericType_ptr_1::new() } }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn ctor_nullopt_t(this: *mut Self, p1: nullopt_t) {
        __optional_move_assign_base_LocationReference_0::ctor(
            this as *mut __optional_move_assign_base_LocationReference_0,
        );
    }
}

impl optional_ObjectSlotKind {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_ObjectSlotKind_1::new() } }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_ParseResult_0::new() } }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_SourcePosition_1::new() }
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_SpecializationKey_GenericType_0::new() }
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_Stack_const_Type_ptr_0::new() }
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_Stack_string_0::new() }
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_Statement_ptr_1::new() }
    }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TypeExpression_ptr_1::new() }
    }
}

impl optional_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn new_const_AggregateType_ptr_0(__v: *const AggregateType) -> Self {
        Self { base: __optional_move_assign_base_const_AggregateType_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_const_ClassType_ptr {
    #[inline]
    pub unsafe fn new_const_ClassType_ptr_0(__v: *const ClassType) -> Self {
        Self { base: __optional_move_assign_base_const_ClassType_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_3c68 {
    #[inline]
    pub unsafe fn new_c9fe(__v: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_move_assign_base_51af::new_in_place_t(in_place, __v) }
    }
}

impl optional_const_StructType_ptr {
    #[inline]
    pub unsafe fn new_const_StructType_ptr_0(__v: *const StructType) -> Self {
        Self { base: __optional_move_assign_base_const_StructType_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(__v: *const Type) -> Self {
        Self {
            base: __optional_move_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_daea0(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_const_Type_ptr_0(__v: *const Type) -> Self {
        Self {
            base: __optional_move_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_54d6a(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(__v: *const Type) -> Self {
        Self {
            base: __optional_move_assign_base_const_Type_ptr_1::__Cr_new_in_place_t_Type_ptr_ref_e8734(in_place, __v),
        }
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_i32_ref_389_f5bea(__v: i32) -> Self {
        Self { base: __optional_move_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_07136(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_i32_ref_389_81999(__v: i32) -> Self {
        Self { base: __optional_move_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_551e3(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_0_i32_ref_389_48383(__v: i32) -> Self {
        Self { base: __optional_move_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_67a95(in_place, __v) }
    }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn new_function_fn_0(__v: *mut __Cr_function_fn_c4f1c) -> Self {
        Self { base: __optional_move_assign_base_function_fn_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_pair_i32_i32 {
    #[inline]
    pub unsafe fn new_pair_i32_i32_0(__v: pair_i32_i32) -> Self {
        Self { base: __optional_move_assign_base_pair_i32_i32_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_string_ref_389_70734(this: *mut Self, __v: *const string) {
        __optional_move_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_447e5(
            this as *mut __optional_move_assign_base_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_string_0(this: *mut Self, __v: *const string) {
        __optional_move_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_d503b(
            this as *mut __optional_move_assign_base_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_string_ref_389_cfa48(this: *mut Self, __v: *mut string) {
        __optional_move_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_44cef(
            this as *mut __optional_move_assign_base_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_0_string_ref_389_3ce25(this: *mut Self, __v: *mut string) {
        __optional_move_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_0e1ad(
            this as *mut __optional_move_assign_base_string_0,
            in_place,
            __v,
        );
    }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn ctor_tuple_usize_string_0(this: *mut Self, __v: *mut tuple_usize_string) {
        __optional_move_assign_base_tuple_usize_string_0::ctor(
            this as *mut __optional_move_assign_base_tuple_usize_string_0,
            in_place,
            __v,
        );
    }
}

impl optional_vector_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new_vector_TypeExpression_ptr_0(__v: *mut vector_TypeExpression_ptr) -> Self {
        Self { base: __optional_move_assign_base_vector_TypeExpression_ptr_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_usize_ref_389_3b1b4(__v: usize) -> Self {
        Self { base: __optional_move_assign_base_usize_1::__Cr_new_in_place_t_usize_ref_ab233(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_0_usize_ref_389_e8f9c(__v: usize) -> Self {
        Self { base: __optional_move_assign_base_usize_1::__Cr_new_in_place_t_usize_ref_7b41b(in_place, __v) }
    }
}

impl optional_StorageCategory {
    #[inline]
    pub unsafe fn new_StorageCategory_0(__v: StorageCategory) -> Self {
        Self { base: __optional_move_assign_base_StorageCategory_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_AnnotationParameter {
    #[inline]
    pub unsafe fn ctor_AnnotationParameter_0(this: *mut Self, __v: *mut AnnotationParameter) {
        __optional_move_assign_base_AnnotationParameter_0::ctor_in_place_t(
            this as *mut __optional_move_assign_base_AnnotationParameter_0,
            in_place,
            __v,
        );
    }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn new_Binding_LocalLabel_ptr_0(__v: *mut Binding_LocalLabel) -> Self {
        Self { base: __optional_move_assign_base_Binding_LocalLabel_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn new_Binding_LocalValue_ptr_ref_0(__v: *mut Binding_LocalValue) -> Self {
        Self { base: __optional_move_assign_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_c674a(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_Binding_LocalValue_ptr_0(__v: *mut Binding_LocalValue) -> Self {
        Self { base: __optional_move_assign_base_Binding_LocalValue_ptr_1::__Cr_new_in_place_t_Binding_LocalValue_ptr_ref_0333d(in_place, __v) }
    }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn new_Block_ptr_ref_0(__v: *mut Block) -> Self {
        Self { base: __optional_move_assign_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_28162(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_Block_ptr_0(__v: *mut Block) -> Self {
        Self { base: __optional_move_assign_base_Block_ptr_1::__Cr_new_in_place_t_Block_ptr_ref_e370f(in_place, __v) }
    }
}

impl optional_Builtin_ptr {
    #[inline]
    pub unsafe fn new_Builtin_ptr_0(__v: *mut Builtin) -> Self {
        Self { base: __optional_move_assign_base_Builtin_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_Kind {
    #[inline]
    pub unsafe fn new_Kind_0(__v: Builtin_Kind) -> Self {
        Self { base: __optional_move_assign_base_Kind_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_Callable_ptr {
    #[inline]
    pub unsafe fn new_Callable_ptr_ref_0(__v: *mut Callable) -> Self {
        Self { base: __optional_move_assign_base_Callable_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_ClassBody_ptr {
    #[inline]
    pub unsafe fn new_ClassBody_ptr_0(__v: *mut ClassBody) -> Self {
        Self { base: __optional_move_assign_base_ClassBody_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn new_ClassFieldIndexInfo_0(__v: ClassFieldIndexInfo) -> Self {
        Self { base: __optional_move_assign_base_ClassFieldIndexInfo_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_DefinitionLocation {
    #[inline]
    pub unsafe fn new_DefinitionLocation_0(__v: *mut DefinitionLocation) -> Self {
        Self { base: __optional_move_assign_base_DefinitionLocation_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn new_Expression_ptr_ref_0(__v: *mut Expression) -> Self {
        Self {
            base: __optional_move_assign_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_cf1e8(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Expression_ptr_0(__v: *mut Expression) -> Self {
        Self {
            base: __optional_move_assign_base_Expression_ptr_1::__Cr_new_in_place_t_Expression_ptr_ref_4f40f(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntrinsicCallExpression_ptr_0(__v: *mut IntrinsicCallExpression) -> Self {
        Self {
            base: __optional_move_assign_base_Expression_ptr_1::new_in_place_t_IntrinsicCallExpression_ptr_ref(
                in_place, __v,
            ),
        }
    }
}

impl optional_GenericType_ptr {
    #[inline]
    pub unsafe fn new_GenericType_ptr_0(__v: *mut GenericType) -> Self {
        Self { base: __optional_move_assign_base_GenericType_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_Identifier_ptr {
    #[inline]
    pub unsafe fn new_Identifier_ptr_0(__v: *mut Identifier) -> Self {
        Self { base: __optional_move_assign_base_Identifier_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn new_ImplicitParameters_0(__v: *mut ImplicitParameters) -> Self {
        Self { base: __optional_move_assign_base_ImplicitParameters_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn ctor_LocationReference_ref_0(this: *mut Self, __v: *mut LocationReference) {
        __optional_move_assign_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_8f651(
            this as *mut __optional_move_assign_base_LocationReference_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_LocationReference_0(this: *mut Self, __v: *mut LocationReference) {
        __optional_move_assign_base_LocationReference_0::__Cr_ctor_in_place_t_LocationReference_ref_da706(
            this as *mut __optional_move_assign_base_LocationReference_0,
            in_place,
            __v,
        );
    }
}

impl optional_NameAndType {
    #[inline]
    pub unsafe fn ctor_NameAndType_ref_0(this: *mut Self, __v: *const NameAndType) {
        __optional_move_assign_base_NameAndType_0::ctor(
            this as *mut __optional_move_assign_base_NameAndType_0,
            in_place,
            __v,
        );
    }
}

impl optional_ObjectSlotKind {
    #[inline]
    pub unsafe fn new_ObjectSlotKind_ref_0(__v: ObjectSlotKind) -> Self {
        Self {
            base: __optional_move_assign_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_d9daa(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ObjectSlotKind_0(__v: ObjectSlotKind) -> Self {
        Self {
            base: __optional_move_assign_base_ObjectSlotKind_1::__Cr_new_in_place_t_ObjectSlotKind_ref_12880(
                in_place, __v,
            ),
        }
    }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn __Cr_new_ParseResult_0_ParseResult_ref_389_16ce9(__v: *mut ParseResult) -> Self {
        Self { base: __optional_move_assign_base_ParseResult_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_SourceId {
    #[inline]
    pub unsafe fn new_SourceId_ref_0(__v: SourceId) -> Self {
        Self { base: __optional_move_assign_base_SourceId_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_new_SourcePosition_ref_0_SourcePosition_ref_389_111af(__v: *const SourcePosition) -> Self {
        Self {
            base: __optional_move_assign_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_97f02(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_SourcePosition_ref_0_SourcePosition_ref_389_14fd3(__v: *mut SourcePosition) -> Self {
        Self {
            base: __optional_move_assign_base_SourcePosition_1::__Cr_new_in_place_t_SourcePosition_ref_4d267(
                in_place, __v,
            ),
        }
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn new_SpecializationKey_GenericType_0(__v: *mut SpecializationKey_GenericType) -> Self {
        Self { base: __optional_move_assign_base_SpecializationKey_GenericType_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(
        this: *mut Self,
        __v: *const Stack_const_Type_ptr,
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
        __v: *mut Stack_const_Type_ptr,
    ) {
        __optional_move_assign_base_Stack_const_Type_ptr_0::__Cr_ctor_in_place_t_Stack_const_Type_ptr_ref_5a874(
            this as *mut __optional_move_assign_base_Stack_const_Type_ptr_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn new_Stack_const_Type_ptr_0(__v: *mut Stack_const_Type_ptr) -> Self {
        Self { base: __optional_move_assign_base_Stack_const_Type_ptr_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn new_Stack_string_0(__v: *mut Stack_string) -> Self {
        Self { base: __optional_move_assign_base_Stack_string_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_StackRange {
    #[inline]
    pub unsafe fn __Cr_new_StackRange_ref_0_StackRange_ref_389_bdb59(__v: StackRange) -> Self {
        Self { base: __optional_move_assign_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_81473(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_StackRange_ref_0_StackRange_ref_389_07cba(__v: StackRange) -> Self {
        Self { base: __optional_move_assign_base_StackRange_1::__Cr_new_in_place_t_StackRange_ref_1c7b5(in_place, __v) }
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn new_Statement_ptr_ref_0(__v: *mut Statement) -> Self {
        Self {
            base: __optional_move_assign_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_7a493(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Statement_ptr_0(__v: *mut Statement) -> Self {
        Self {
            base: __optional_move_assign_base_Statement_ptr_1::__Cr_new_in_place_t_Statement_ptr_ref_4b1b6(
                in_place, __v,
            ),
        }
    }
}

impl optional_Symbol_ptr {
    #[inline]
    pub unsafe fn new_Symbol_ptr_0(__v: *mut Symbol) -> Self {
        Self { base: __optional_move_assign_base_Symbol_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn new_TypeDeclaration_ptr_ref_0(__v: *mut TypeDeclaration) -> Self {
        Self { base: __optional_move_assign_base_TypeDeclaration_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn new_TypeExpression_ptr_0(__v: *mut TypeExpression) -> Self {
        Self { base: __optional_move_assign_base_TypeExpression_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn new_VarDeclarationStatement_ptr_0(__v: *mut VarDeclarationStatement) -> Self {
        Self { base: __optional_move_assign_base_VarDeclarationStatement_ptr_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_const_Callable_ptr {
    // LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn ctor_Callable_ptr_0(this: *mut Self, __v: *mut optional_Callable_ptr) {
        let made_1 = __optional_move_assign_base_const_Callable_ptr_1::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 9usize);
        __optional_storage_base_const_Callable_ptr::__construct_from_optional_Callable_ptr(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_e8149(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __optional_destruct_base_string_0::__Cr_reset_9fbd7(&raw mut (*this).base.base.base.base.base.base);
        this
    }
}

impl optional_CfgAssembler {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __optional_destruct_base_CfgAssembler_0::reset(this as *mut __optional_destruct_base_CfgAssembler_0);
        this
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __optional_destruct_base_VisitResult_0::reset(this as *mut __optional_destruct_base_VisitResult_0);
        this
    }
}

impl optional_pair_i32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_pair_i32_i32_0::op_assign(
            this as *mut __optional_move_assign_base_pair_i32_i32_0,
            p1 as *const __optional_move_assign_base_pair_i32_i32_0,
        );
        this
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_956fb(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_27b28(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *const __optional_move_assign_base_string_0,
        );
        this
    }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_Binding_LocalLabel_ptr_1::op_assign(
            this as *mut __optional_move_assign_base_Binding_LocalLabel_ptr_1,
            p1 as *const __optional_move_assign_base_Binding_LocalLabel_ptr_1,
        );
        this
    }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_Binding_LocalValue_ptr_1::op_assign(
            this as *mut __optional_move_assign_base_Binding_LocalValue_ptr_1,
            p1 as *const __optional_move_assign_base_Binding_LocalValue_ptr_1,
        );
        this
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_const_Type_ptr_1::op_assign(
            this as *mut __optional_move_assign_base_const_Type_ptr_1,
            p1 as *mut __optional_move_assign_base_const_Type_ptr_1,
        );
        this
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_dc68f(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_81c86(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
        this
    }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_vector_const_Type_ptr_0::op_assign(
            this as *mut __optional_move_assign_base_vector_const_Type_ptr_0,
            p1 as *mut __optional_move_assign_base_vector_const_Type_ptr_0,
        );
        this
    }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_BitField_0::op_assign(
            this as *mut __optional_move_assign_base_BitField_0,
            p1 as *mut __optional_move_assign_base_BitField_0,
        );
        this
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_Stack_string_0::op_assign(
            this as *mut __optional_move_assign_base_Stack_string_0,
            p1 as *mut __optional_move_assign_base_Stack_string_0,
        );
        this
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_assign_optional_VisitResult_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_VisitResult_0::op_assign(
            this as *mut __optional_move_assign_base_VisitResult_0,
            p1 as *mut __optional_move_assign_base_VisitResult_0,
        );
        this
    }
}

impl optional_string {
    // LWG2756
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_0_string_ref_444_24273(this: *mut Self, __v: *const string) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base) {
            string::__Cr_op_assign_string_ref_d0e05(
                __optional_storage_base_string::__Cr___get_ec85f(&raw mut (*this).base.base.base.base.base),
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
    pub unsafe fn __Cr_op_assign_string_0_string_ref_444_2a0fe(this: *mut Self, __v: *mut string) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base) {
            string::__Cr_op_assign_string_ref_7549b(
                __optional_storage_base_string::__Cr___get_ec85f(&raw mut (*this).base.base.base.base.base),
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
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn op_assign_vector_const_Type_ptr_ref_0(this: *mut Self, __v: *mut vector_const_Type_ptr) -> *mut Self {
        if __optional_storage_base_vector_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base) {
            vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_1ab75(
                __optional_storage_base_vector_const_Type_ptr::__Cr___get_b0bf6(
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

impl optional_vector_TypeConstraint {
    #[inline]
    pub unsafe fn op_assign_vector_TypeConstraint_0(this: *mut Self, __v: *mut vector_TypeConstraint) -> *mut Self {
        if __optional_storage_base_vector_TypeConstraint::has_value(&raw const (*this).base.base.base.base.base) {
            vector_TypeConstraint::op_assign(
                __optional_storage_base_vector_TypeConstraint::__get(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_vector_TypeConstraint::__construct_vector_TypeConstraint(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn op_assign_BitField_0(this: *mut Self, __v: *mut BitField) -> *mut Self {
        if __optional_storage_base_BitField::has_value(this as *const __optional_storage_base_BitField) {
            BitField::torque_op_assign_BitField_ref_30d96(
                __optional_storage_base_BitField::__Cr___get_5ee87(this as *mut __optional_storage_base_BitField),
                __v,
            );
        } else {
            __optional_storage_base_BitField::__construct_BitField(this as *mut __optional_storage_base_BitField, __v);
        }
        this
    }
}

impl optional_CfgAssembler {
    #[inline]
    pub unsafe fn op_assign_CfgAssembler_0(this: *mut Self, __v: *mut CfgAssembler) -> *mut Self {
        if __optional_storage_base_CfgAssembler::has_value(this as *const __optional_storage_base_CfgAssembler) {
            CfgAssembler::op_assign(
                __optional_storage_base_CfgAssembler::__get(this as *mut __optional_storage_base_CfgAssembler),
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

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn op_assign_ClassFieldIndexInfo_0(this: *mut Self, __v: ClassFieldIndexInfo) -> *mut Self {
        if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*this).base.base.base.base.base) {
            *__optional_storage_base_ClassFieldIndexInfo::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_ClassFieldIndexInfo::__construct_ClassFieldIndexInfo(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn op_assign_ConditionalExpression_ptr_0(this: *mut Self, __v: *mut ConditionalExpression) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_Expression_ptr::__get(&raw mut (*this).base.base.base.base.base) =
                __v as *mut Expression;
        } else {
            __optional_storage_base_Expression_ptr::__construct_ConditionalExpression_ptr(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn op_assign_LocationReference_0(this: *mut Self, __v: *mut LocationReference) -> *mut Self {
        if __optional_storage_base_LocationReference::has_value(
            this as *const __optional_storage_base_LocationReference,
        ) {
            LocationReference::op_assign(
                __optional_storage_base_LocationReference::__Cr___get_bffe4(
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

impl optional_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(
        this: *mut Self,
        __v: *mut SourceFileMap,
    ) -> *mut Self {
        if __optional_storage_base_SourceFileMap::__Cr_has_value_const_13340(
            &raw const (*this).base.base.base.base.base,
        ) {
            SourceFileMap::op_assign(
                __optional_storage_base_SourceFileMap::__Cr___get_9f283(&raw mut (*this).base.base.base.base.base),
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

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn op_assign_SourcePosition_ref_0(this: *mut Self, __v: *mut SourcePosition) -> *mut Self {
        if __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base_SourcePosition::__Cr___get_28b1c(&raw mut (*this).base.base.base.base.base) = *__v;
        } else {
            __optional_storage_base_SourcePosition::__construct_SourcePosition_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_op_assign_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_444_83da0(
        this: *mut Self,
        __v: *const Stack_const_Type_ptr,
    ) -> *mut Self {
        if __optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base) {
            Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_7d576(
                __optional_storage_base_Stack_const_Type_ptr::__Cr___get_623ae(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_Stack_const_Type_ptr::__Cr___construct_Stack_const_Type_ptr_ref_Stack_const_Type_ptr_ref_163_bae8d(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_444_a2bce(
        this: *mut Self,
        __v: *mut Stack_const_Type_ptr,
    ) -> *mut Self {
        if __optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base) {
            Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_7d576(
                __optional_storage_base_Stack_const_Type_ptr::__Cr___get_623ae(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_Stack_const_Type_ptr::__Cr___construct_Stack_const_Type_ptr_ref_Stack_const_Type_ptr_ref_163_c4748(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn op_assign_Stack_string_0(this: *mut Self, __v: *mut Stack_string) -> *mut Self {
        if __optional_storage_base_Stack_string::has_value(&raw const (*this).base.base.base.base.base) {
            Stack_string::op_assign(
                __optional_storage_base_Stack_string::__Cr___get_2836f(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Stack_string::__construct_Stack_string(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn op_assign_Stack_DefinitionLocation_ref_0(
        this: *mut Self,
        __v: *const Stack_DefinitionLocation,
    ) -> *mut Self {
        if __optional_storage_base_Stack_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base) {
            Stack_DefinitionLocation::op_assign(
                __optional_storage_base_Stack_DefinitionLocation::__get(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Stack_DefinitionLocation::__construct_Stack_DefinitionLocation_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn op_assign_ExpressionStatement_ptr_0(this: *mut Self, __v: *mut ExpressionStatement) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_Statement_ptr::__get(&raw mut (*this).base.base.base.base.base) =
                __v as *mut Statement;
        } else {
            __optional_storage_base_Statement_ptr::__construct_ExpressionStatement_ptr(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_TorqueMessage {
    #[inline]
    pub unsafe fn op_assign_TorqueMessage_ref_0(this: *mut Self, __v: *mut TorqueMessage) -> *mut Self {
        if __optional_storage_base_TorqueMessage::__Cr_has_value_const_0aaf2(
            this as *const __optional_storage_base_TorqueMessage,
        ) {
            TorqueMessage::torque_op_assign_TorqueMessage_ref_60102(
                __optional_storage_base_TorqueMessage::__Cr___get_cd290(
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

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_assign_VisitResult_ref_0(this: *mut Self, __v: *mut VisitResult) -> *mut Self {
        if __optional_storage_base_VisitResult::has_value(this as *const __optional_storage_base_VisitResult) {
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                __optional_storage_base_VisitResult::__Cr___get_d86eb(this as *mut __optional_storage_base_VisitResult),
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
        if __optional_storage_base_VisitResult::has_value(this as *const __optional_storage_base_VisitResult) {
            VisitResult::torque_op_assign_VisitResult_ref_6850e(
                __optional_storage_base_VisitResult::__Cr___get_d86eb(this as *mut __optional_storage_base_VisitResult),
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

impl optional_Binding_LocalLabel {
    #[inline]
    pub unsafe fn emplace_e7db(
        this: *mut Self,
        __args: *mut *mut BindingsManager_LocalLabel,
        __args_2: *const *const i8,
        __args_3: *mut LocalLabel,
    ) -> *mut Binding_LocalLabel {
        __optional_destruct_base_Binding_LocalLabel_0::reset(
            this as *mut __optional_destruct_base_Binding_LocalLabel_0,
        );
        __optional_storage_base_Binding_LocalLabel::__construct_0d8c(
            this as *mut __optional_storage_base_Binding_LocalLabel,
            *__args,
            *__args_2,
            __args_3,
        );
        __optional_storage_base_Binding_LocalLabel::__get(this as *mut __optional_storage_base_Binding_LocalLabel)
    }
}

impl optional_IncludeGuardScope {
    #[inline]
    pub unsafe fn emplace_File_ptr_string_0(
        this: *mut Self,
        __args: *mut *mut File,
        __args_2: *mut string,
    ) -> *mut IncludeGuardScope {
        __optional_destruct_base_IncludeGuardScope_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_IncludeGuardScope::__construct_File_ptr_string(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_IncludeGuardScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __opt: *mut Self) {
        if (*this).base.base.base.base.base.has_value() == (*__opt).base.base.base.base.base.has_value() {
            if (*this).base.base.base.base.base.has_value() {
                swap_Binding_LocalLabel_ptr(
                    __optional_storage_base_Binding_LocalLabel_ptr::__get(&raw mut (*this).base.base.base.base.base),
                    __optional_storage_base_Binding_LocalLabel_ptr::__get(&raw mut (*__opt).base.base.base.base.base),
                );
            }
        } else if (*this).base.base.base.base.base.has_value() {
            __optional_storage_base_Binding_LocalLabel_ptr::__construct_Binding_LocalLabel_ptr(
                &raw mut (*__opt).base.base.base.base.base,
                *__optional_storage_base_Binding_LocalLabel_ptr::__get(&raw mut (*this).base.base.base.base.base),
            );
            __optional_destruct_base_Binding_LocalLabel_ptr_1::reset(&raw mut (*this).base.base.base.base.base.base);
        } else {
            __optional_storage_base_Binding_LocalLabel_ptr::__construct_Binding_LocalLabel_ptr(
                &raw mut (*this).base.base.base.base.base,
                *__optional_storage_base_Binding_LocalLabel_ptr::__get(&raw mut (*__opt).base.base.base.base.base),
            );
            __optional_destruct_base_Binding_LocalLabel_ptr_1::reset(&raw mut (*__opt).base.base.base.base.base.base);
        }
    }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __opt: *mut Self) {
        if (*this).base.base.base.base.base.has_value() == (*__opt).base.base.base.base.base.has_value() {
            if (*this).base.base.base.base.base.has_value() {
                swap_Binding_LocalValue_ptr(
                    __optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*this).base.base.base.base.base),
                    __optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*__opt).base.base.base.base.base),
                );
            }
        } else if (*this).base.base.base.base.base.has_value() {
            __optional_storage_base_Binding_LocalValue_ptr::__construct_Binding_LocalValue_ptr(
                &raw mut (*__opt).base.base.base.base.base,
                *__optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*this).base.base.base.base.base),
            );
            __optional_destruct_base_Binding_LocalValue_ptr_1::reset(&raw mut (*this).base.base.base.base.base.base);
        } else {
            __optional_storage_base_Binding_LocalValue_ptr::__construct_Binding_LocalValue_ptr(
                &raw mut (*this).base.base.base.base.base,
                *__optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*__opt).base.base.base.base.base),
            );
            __optional_destruct_base_Binding_LocalValue_ptr_1::reset(&raw mut (*__opt).base.base.base.base.base.base);
        }
    }
}

impl optional_const_StructType_ptr {
    // [optional.observe]
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const *const StructType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_StructType_ptr::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const *const Type {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_Type_ptr::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_12789(this: *const Self) -> *const i32 {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_a6d5d(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_i32::__Cr___get_const_fdc90(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_e516a(this: *const Self) -> *const string {
        rt::check!(__optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_string::__Cr___get_const_e4813(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_9e2d4(this: *const Self) -> *const usize {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_ae4cb(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_usize::__Cr___get_const_2af28(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_AnnotationParameter {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const AnnotationParameter {
        rt::check!(__optional_storage_base_AnnotationParameter::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_AnnotationParameter::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const BitField {
        rt::check!(__optional_storage_base_BitField::has_value(this as *const __optional_storage_base_BitField), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_BitField::__get_const(this as *const __optional_storage_base_BitField)
    }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const *mut Block {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Block_ptr::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const ClassFieldIndexInfo {
        rt::check!(__optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ClassFieldIndexInfo::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_DefinitionLocation {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const DefinitionLocation {
        rt::check!(__optional_storage_base_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_DefinitionLocation::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const SourcePosition {
        rt::check!(__optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SourcePosition::__Cr___get_const_29a79(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const Stack_const_Type_ptr {
        rt::check!(__optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_const_Type_ptr::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const Stack_string {
        rt::check!(__optional_storage_base_Stack_string::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_string::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Stack_DefinitionLocation {
        rt::check!(__optional_storage_base_Stack_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_DefinitionLocation::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_StackRange {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const StackRange {
        rt::check!(__optional_storage_base_StackRange::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_StackRange::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const *mut TypeExpression {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TypeExpression_ptr::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const VisitResult {
        rt::check!(__optional_storage_base_VisitResult::has_value(this as *const __optional_storage_base_VisitResult), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_VisitResult::__get_const(this as *const __optional_storage_base_VisitResult)
    }
}

impl optional_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *const AggregateType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_AggregateType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_Callable_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *const Callable {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_Callable_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_ClassType_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_db4b7(this: *mut Self) -> *mut *const ClassType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_ClassType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_3c68 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *const SpecializationDeclaration {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_0d08::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_StructType_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_6ef23(this: *mut Self) -> *mut *const StructType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_StructType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_e21cc(this: *mut Self) -> *mut *const Type {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_Type_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_op_deref_7b6ac(this: *mut Self) -> *mut i32 {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_a6d5d(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_i32::__Cr___get_f0ea8(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut __Cr_function_fn_c4f1c {
        rt::check!(__optional_storage_base_function_fn::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_function_fn::__Cr___get_b1e8f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_83742(this: *mut Self) -> *mut string {
        rt::check!(__optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_string::__Cr___get_ec85f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_e1566(this: *mut Self) -> *mut tuple_usize_string {
        rt::check!(__optional_storage_base_tuple_usize_string::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_tuple_usize_string::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut vector_const_Type_ptr {
        rt::check!(__optional_storage_base_vector_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_vector_const_Type_ptr::__Cr___get_b0bf6(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_vector_TypeConstraint {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut vector_TypeConstraint {
        rt::check!(__optional_storage_base_vector_TypeConstraint::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_vector_TypeConstraint::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_op_deref_9e926(this: *mut Self) -> *mut usize {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_ae4cb(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_usize::__Cr___get_c575f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_StorageCategory {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut StorageCategory {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_StorageCategory::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Binding_LocalLabel {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Binding_LocalLabel_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_42cbc(this: *mut Self) -> *mut *mut Binding_LocalValue {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_ed81f(this: *mut Self) -> *mut *mut Block {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Block_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Builtin_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Builtin {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Builtin_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Kind {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Builtin_Kind {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Kind::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Callable_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Callable {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Callable_ptr::__Cr___get_bb51c(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_CfgAssembler {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CfgAssembler {
        rt::check!(__optional_storage_base_CfgAssembler::has_value(this as *const __optional_storage_base_CfgAssembler), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_CfgAssembler::__get(this as *mut __optional_storage_base_CfgAssembler)
    }
}

impl optional_ClassBody_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut ClassBody {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ClassBody_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Expression {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Expression_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_GenericType_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut GenericType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_GenericType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Identifier_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Identifier {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Identifier_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut LocationReference {
        rt::check!(__optional_storage_base_LocationReference::has_value(this as *const __optional_storage_base_LocationReference), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_LocationReference::__Cr___get_bffe4(
            this as *mut __optional_storage_base_LocationReference,
        )
    }
}

impl optional_ObjectSlotKind {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ObjectSlotKind {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ObjectSlotKind::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn __Cr_op_deref_7f188(this: *mut Self) -> *mut ParseResult {
        rt::check!(__optional_storage_base_ParseResult::__Cr_has_value_const_a6605(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ParseResult::__Cr___get_3d2f6(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr_op_deref_e99a0(this: *mut Self) -> *mut SourceFileMap {
        rt::check!(__optional_storage_base_SourceFileMap::__Cr_has_value_const_13340(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SourceFileMap::__Cr___get_9f283(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_SourceId {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut SourceId {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SourceId::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_op_deref_2d8c7(this: *mut Self) -> *mut SourcePosition {
        rt::check!(__optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SourcePosition::__Cr___get_28b1c(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Stack_const_Type_ptr {
        rt::check!(__optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_const_Type_ptr::__Cr___get_623ae(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_d05dc(this: *mut Self) -> *mut Stack_string {
        rt::check!(__optional_storage_base_Stack_string::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_string::__Cr___get_2836f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_e0d32(this: *mut Self) -> *mut *mut Statement {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Statement_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Symbol_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Symbol {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Symbol_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TypeDeclaration_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut TypeDeclaration {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TypeDeclaration_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut TypeExpression {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TypeExpression_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut VarDeclarationStatement {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_VarDeclarationStatement_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VisitResult {
        rt::check!(__optional_storage_base_VisitResult::has_value(this as *const __optional_storage_base_VisitResult), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_VisitResult::__Cr___get_d86eb(this as *mut __optional_storage_base_VisitResult)
    }
}

impl optional_const_ClassType_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_406f0(this: *mut Self) -> *mut *const ClassType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_ClassType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_StructType_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_44bd5(this: *mut Self) -> *mut *const StructType {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_StructType_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_29aad(this: *mut Self) -> *mut *const Type {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_const_Type_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_320d1(this: *mut Self) -> *mut string {
        rt::check!(__optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_string::__Cr___get_ec85f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_273c6(this: *mut Self) -> *mut tuple_usize_string {
        rt::check!(__optional_storage_base_tuple_usize_string::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_tuple_usize_string::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_op_deref_7f3d7(this: *mut Self) -> *mut usize {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_ae4cb(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_usize::__Cr___get_c575f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_183cd(this: *mut Self) -> *mut *mut Binding_LocalValue {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Binding_LocalValue_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_b5300(this: *mut Self) -> *mut *mut Block {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Block_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_DefinitionLocation {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut DefinitionLocation {
        rt::check!(__optional_storage_base_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_DefinitionLocation::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn __Cr_op_deref_2d572(this: *mut Self) -> *mut ParseResult {
        rt::check!(__optional_storage_base_ParseResult::__Cr_has_value_const_a6605(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ParseResult::__Cr___get_3d2f6(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_749ba(this: *mut Self) -> *mut Stack_string {
        rt::check!(__optional_storage_base_Stack_string::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_string::__Cr___get_2836f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_4471d(this: *mut Self) -> *mut *mut Statement {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Statement_ptr::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_BitField {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const BitField {
        rt::check!(__optional_storage_base_BitField::has_value(this as *const __optional_storage_base_BitField), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_BitField::__get_const(this as *const __optional_storage_base_BitField)
    }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn op_arrow_const(this: *const Self) -> *const ClassFieldIndexInfo {
        rt::check!(__optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ClassFieldIndexInfo::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_15df7(this: *const Self) -> *const SourcePosition {
        rt::check!(__optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SourcePosition::__Cr___get_const_29a79(&raw const (*this).base.base.base.base.base)
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn op_arrow_const(this: *const Self) -> *const SpecializationKey_GenericType {
        rt::check!(__optional_storage_base_SpecializationKey_GenericType::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SpecializationKey_GenericType::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ClassFieldIndexInfo {
        rt::check!(__optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ClassFieldIndexInfo::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ImplicitParameters {
        rt::check!(__optional_storage_base_ImplicitParameters::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ImplicitParameters::__Cr___get_d55d0(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut LocationReference {
        rt::check!(__optional_storage_base_LocationReference::has_value(this as *const __optional_storage_base_LocationReference), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_LocationReference::__Cr___get_bffe4(
            this as *mut __optional_storage_base_LocationReference,
        )
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut SpecializationKey_GenericType {
        rt::check!(__optional_storage_base_SpecializationKey_GenericType::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SpecializationKey_GenericType::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Stack_const_Type_ptr {
        rt::check!(__optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_const_Type_ptr::__Cr___get_623ae(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Stack_DefinitionLocation {
        rt::check!(__optional_storage_base_Stack_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Stack_DefinitionLocation::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_StackRange {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut StackRange {
        rt::check!(__optional_storage_base_StackRange::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_StackRange::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_op_arrow_a50c7(this: *mut Self) -> *mut TorqueMessage {
        rt::check!(__optional_storage_base_TorqueMessage::__Cr_has_value_const_0aaf2(this as *const __optional_storage_base_TorqueMessage), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TorqueMessage::__Cr___get_cd290(this as *mut __optional_storage_base_TorqueMessage)
    }
}

impl optional_VisitResult {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut VisitResult {
        rt::check!(__optional_storage_base_VisitResult::has_value(this as *const __optional_storage_base_VisitResult), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_VisitResult::__Cr___get_d86eb(this as *mut __optional_storage_base_VisitResult)
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const SpecializationKey_GenericType {
        if !__optional_storage_base_SpecializationKey_GenericType::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_67af3();
        }
        __optional_storage_base_SpecializationKey_GenericType::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_value_585ec(this: *mut Self) -> *mut string {
        if !__optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base) {
            __Cr___throw_bad_optional_access_67af3();
        }
        __optional_storage_base_string::__Cr___get_ec85f(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_const_Callable_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_const_ClassType_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_3c68 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_const_StructType_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_2cee0(self) -> bool { self.base.base.base.base.base.__Cr_has_value_const_a6d5d() }
}

impl optional_function_fn {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_function_fn::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_pair_i32_i32 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_cd2ea(this: *const Self) -> bool {
        __optional_storage_base_string::__Cr_has_value_const_f8dab(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_tuple_usize_string {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_tuple_usize_string::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_vector_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_vector_TypeConstraint {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_vector_TypeConstraint::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_6818e(self) -> bool { self.base.base.base.base.base.__Cr_has_value_const_ae4cb() }
}

impl optional_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Binding_LocalValue_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Block_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Builtin_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Callable_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_ClassFieldIndexInfo {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Expression_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_GenericType_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Identifier_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_ImplicitParameters {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_ImplicitParameters::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_LocationReference {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_LocationReference::has_value(this as *const __optional_storage_base_LocationReference)
    }
}

impl optional_ObjectSlotKind {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_ParseResult {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_ParseResult::__Cr_has_value_const_a6605(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_SourceId {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_SourcePosition {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_85fa2(this: *const Self) -> bool {
        __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(&raw const (*this).base.base.base.base.base)
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_SpecializationKey_GenericType::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_Stack_const_Type_ptr::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_Stack_DefinitionLocation::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_StackRange {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_StackRange::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_Statement_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_Symbol_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_VarDeclarationStatement_ptr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_const_Type_ptr {
    #[inline]
    pub unsafe fn value_or_mutrtcvoid(this: *const Self, __v: *mut *mut rt::c_void) -> *const Type {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_const_Type_ptr::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            std::ptr::null::<Type>()
        }
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_value_or_i32_ref_i32_ref_const_557_3ad14(this: *const Self, __v: *mut i32) -> i32 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_a6d5d() {
            *__optional_storage_base_i32::__Cr___get_const_fdc90(&raw const (*this).base.base.base.base.base)
        } else {
            *__v
        }
    }
}

impl optional_TypeExpression_ptr {
    #[inline]
    pub unsafe fn value_or_TypeExpression_ptr_ref(
        this: *const Self,
        __v: *mut *mut TypeExpression,
    ) -> *mut TypeExpression {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TypeExpression_ptr::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v
        }
    }
}

impl optional_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn value_or_mutrtcvoid(this: *mut Self, __v: *mut *mut rt::c_void) -> *const AggregateType {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_const_AggregateType_ptr::__get(&raw mut (*this).base.base.base.base.base)
        } else {
            std::ptr::null::<AggregateType>()
        }
    }
}
