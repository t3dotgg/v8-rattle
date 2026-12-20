//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_impl___wrap_iter_const_string_ptr_1, __unwrap_iter_impl___wrap_iter_string_ptr_1,
    __unwrap_iter_impl_const_i8_ptr_ptr_1, __unwrap_iter_impl_const_pair_string_string_ptr_1,
    __unwrap_iter_impl_const_string_ptr_1, __unwrap_iter_impl_pair_string_string_ptr_1,
    __unwrap_iter_impl_string_ptr_1, __unwrap_iter_impl_string_ptr_ptr_1,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::pointer_traits::{__to_address_pair_string_string, __to_address_string};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    ClassFieldExpression, ConditionalAnnotation, Declaration, Expression, GenericParameter, Identifier, Statement,
    TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_ExternMacro_ptr_ptr, reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_ObjectSlotKind_ptr, __wrap_iter_TypeChecker_ptr, __wrap_iter_Type_ptr_ptr, __wrap_iter_VisitResult_ptr,
    __wrap_iter_const_Field_ptr, __wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_1c37a,
    __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6,
    __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_8d973, __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69,
    __to_address_2869, __to_address_52c8, __to_address_8dfa, __to_address_Binding_LocalLabel_ptr,
    __to_address_Block_ptr, __to_address_Block_ptr_ptr, __to_address_ClassFieldExpression,
    __to_address_ConditionalAnnotation, __to_address_Declarable_ptr, __to_address_Declaration_ptr,
    __to_address_DefinitionLocation, __to_address_Expression_ptr, __to_address_Field, __to_address_GenericParameter,
    __to_address_Identifier_ptr, __to_address_Instruction, __to_address_LabelDeclaration, __to_address_SourceId,
    __to_address_Statement_ptr, __to_address_Symbol_ptr, __to_address_TemplateParameter, __to_address_TypeChecker,
    __to_address_TypeExpression_ptr, __to_address_VisitResult, __to_address___wrap_iter_Instruction_ptr_0,
    __to_address___wrap_iter_ObjectSlotKind_ptr_0, __to_address___wrap_iter_TypeChecker_ptr_0,
    __to_address___wrap_iter_Type_ptr_ptr_0, __to_address___wrap_iter_VisitResult_ptr_0,
    __to_address___wrap_iter_const_Field_ptr_0, __to_address___wrap_iter_const_Type_ptr_ptr_0,
    __to_address___wrap_iter_const_string_ptr_0, __to_address___wrap_iter_string_ptr_0,
    __to_address_const_Binding_LocalLabel_ptr, __to_address_const_Block_ptr, __to_address_const_ClassFieldExpression,
    __to_address_const_ConditionalAnnotation, __to_address_const_Declarable_ptr, __to_address_const_Declaration_ptr,
    __to_address_const_DefinitionLocation, __to_address_const_Expression_ptr, __to_address_const_ExternMacro_ptr,
    __to_address_const_GenericParameter, __to_address_const_Identifier_ptr, __to_address_const_LabelDeclaration,
    __to_address_const_SourceId, __to_address_const_Statement_ptr, __to_address_const_Symbol_ptr,
    __to_address_const_TemplateParameter, __to_address_const_TypeChecker, __to_address_const_TypeExpression_ptr,
    __to_address_const_VisitResult, __to_address_const_i8_ptr, __to_address_const_pair_string_string,
    __to_address_const_string, __to_address_pair_GenericCallable_ptr_string, __to_address_string_ptr,
};
use crate::src::torque::copies::lib::__tree::__tree_const_iterator_const_Type_ptr_01d5;
use crate::src::torque::copies::lib::__utility::pair::pair_GenericCallable_ptr_string;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::cpp_builder::TemplateParameter;
use crate::src::torque::declarable::{Declarable, ExternMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, LabelDeclaration, ObjectSlotKind, Type, TypeChecker, VisitResult};

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f8a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_066b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_747a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8f30 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_066b {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_ExternMacro_ptr_ptr,
        __iter: reverse_iterator_ExternMacro_ptr_ptr,
    ) -> reverse_iterator_ExternMacro_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_747a {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
        __iter: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
    ) -> reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_8f30 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_string_ptr,
        __iter: reverse_iterator___wrap_iter_string_ptr,
    ) -> reverse_iterator___wrap_iter_string_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_f8a6 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __tree_const_iterator_const_Type_ptr_01d5,
    ) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __i
    }
}

impl __unwrap_iter_impl_066b {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_ExternMacro_ptr_ptr) -> reverse_iterator_ExternMacro_ptr_ptr { __i }
}

impl __unwrap_iter_impl_747a {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
    ) -> reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
        __i
    }
}

impl __unwrap_iter_impl_8f30 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator___wrap_iter_string_ptr) -> reverse_iterator___wrap_iter_string_ptr {
        __i
    }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_JsonObject_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_JsonObject_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5db8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ClassFieldExpression_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8be4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_DefinitionLocation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ExternMacro_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_GenericParameter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_LabelDeclaration_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SourceId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Type_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Type_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TypeChecker_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_VisitResult_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TemplateParameter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7b7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_Field_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Type_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_Type_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4c8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Instruction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_ObjectSlotKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_TypeChecker_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_VisitResult_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_17c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Binding_LocalLabel_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_170d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Block_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Block_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Block_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ClassFieldExpression_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ConditionalAnnotation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Declarable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Declarable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Declaration_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Declaration_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DefinitionLocation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Expression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Field_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_GenericParameter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Identifier_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Identifier_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Instruction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LabelDeclaration_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SourceId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Symbol_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Symbol_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TypeChecker_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TypeExpression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TypeExpression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_VisitResult_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TemplateParameter_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_ptr_i8_ptr_ptr_cef2e(
        __orig_iter: *const *const i8,
        __unwrapped_iter: *const *const i8,
    ) -> *const *const i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_JsonObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const JsonObject,
        __unwrapped_iter: *mut *const JsonObject,
    ) -> *mut *const JsonObject {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_JsonObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *const JsonObject,
        __unwrapped_iter: *const *const JsonObject,
    ) -> *const *const JsonObject {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_1c37a(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_string_ptr_c3812(
        __orig_iter: *const string,
        __unwrapped_iter: *const string,
    ) -> *const string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ClassFieldExpression_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ClassFieldExpression,
        __unwrapped_iter: *const ClassFieldExpression,
    ) -> *const ClassFieldExpression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ClassFieldExpression(__orig_iter)))
    }
}

impl __unwrap_iter_impl_8be4 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ConditionalAnnotation,
        __unwrapped_iter: *const ConditionalAnnotation,
    ) -> *const ConditionalAnnotation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ConditionalAnnotation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_DefinitionLocation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DefinitionLocation,
        __unwrapped_iter: *const DefinitionLocation,
    ) -> *const DefinitionLocation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_DefinitionLocation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ExternMacro_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const ExternMacro,
        __unwrapped_iter: *mut *const ExternMacro,
    ) -> *mut *const ExternMacro {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ExternMacro_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_GenericParameter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const GenericParameter,
        __unwrapped_iter: *const GenericParameter,
    ) -> *const GenericParameter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_GenericParameter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SourceId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const SourceId, __unwrapped_iter: *const SourceId) -> *const SourceId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SourceId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *const Type, __unwrapped_iter: *mut *const Type) -> *mut *const Type {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *const Type,
        __unwrapped_iter: *const *const Type,
    ) -> *const *const Type {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_8d973(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_7b7e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_ExternMacro_ptr_ptr,
        __unwrapped_iter: *mut *const ExternMacro,
    ) -> __wrap_iter_ExternMacro_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_2869(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_Field_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_Field_ptr,
        __unwrapped_iter: *const Field,
    ) -> __wrap_iter_const_Field_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_Field_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Type_ptr_ptr,
        __unwrapped_iter: *mut *const Type,
    ) -> __wrap_iter_Type_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Type_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_4c8d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Declaration_ptr_ptr,
        __unwrapped_iter: *mut *mut Declaration,
    ) -> __wrap_iter_Declaration_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_52c8(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Instruction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Instruction_ptr,
        __unwrapped_iter: *mut Instruction,
    ) -> __wrap_iter_Instruction_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Instruction_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_TypeChecker_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_TypeChecker_ptr,
        __unwrapped_iter: *mut TypeChecker,
    ) -> __wrap_iter_TypeChecker_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_TypeChecker_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_VisitResult_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_VisitResult_ptr,
        __unwrapped_iter: *mut VisitResult,
    ) -> __wrap_iter_VisitResult_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_VisitResult_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_pair_string_string_ptr_pair_string_string_ptr_6d1d6(
        __orig_iter: *mut pair_string_string,
        __unwrapped_iter: *mut pair_string_string,
    ) -> *mut pair_string_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_17c2 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_GenericCallable_ptr_string,
        __unwrapped_iter: *mut pair_GenericCallable_ptr_string,
    ) -> *mut pair_GenericCallable_ptr_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_GenericCallable_ptr_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_string_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_ptr_string_ptr_ptr_e8c65(
        __orig_iter: *mut *mut string,
        __unwrapped_iter: *mut *mut string,
    ) -> *mut *mut string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_string_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_string_ptr_ee7a7(
        __orig_iter: *mut string,
        __unwrapped_iter: *mut string,
    ) -> *mut string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Binding_LocalLabel_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Binding_LocalLabel,
        __unwrapped_iter: *mut *mut Binding_LocalLabel,
    ) -> *mut *mut Binding_LocalLabel {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Binding_LocalLabel_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_170d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Binding_LocalLabel,
        __unwrapped_iter: *const *mut Binding_LocalLabel,
    ) -> *const *mut Binding_LocalLabel {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Binding_LocalLabel_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Block_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut Block,
        __unwrapped_iter: *mut *mut *mut Block,
    ) -> *mut *mut *mut Block {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Block_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Block_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Block, __unwrapped_iter: *mut *mut Block) -> *mut *mut Block {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Block_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Block_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const *mut Block, __unwrapped_iter: *const *mut Block) -> *const *mut Block {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Block_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ClassFieldExpression_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ClassFieldExpression,
        __unwrapped_iter: *mut ClassFieldExpression,
    ) -> *mut ClassFieldExpression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ClassFieldExpression(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ConditionalAnnotation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ConditionalAnnotation,
        __unwrapped_iter: *mut ConditionalAnnotation,
    ) -> *mut ConditionalAnnotation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ConditionalAnnotation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Declarable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Declarable,
        __unwrapped_iter: *mut *mut Declarable,
    ) -> *mut *mut Declarable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Declarable_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Declarable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Declarable,
        __unwrapped_iter: *const *mut Declarable,
    ) -> *const *mut Declarable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Declarable_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Declaration_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Declaration,
        __unwrapped_iter: *mut *mut Declaration,
    ) -> *mut *mut Declaration {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Declaration_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Declaration_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Declaration,
        __unwrapped_iter: *const *mut Declaration,
    ) -> *const *mut Declaration {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Declaration_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DefinitionLocation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DefinitionLocation,
        __unwrapped_iter: *mut DefinitionLocation,
    ) -> *mut DefinitionLocation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DefinitionLocation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Expression,
        __unwrapped_iter: *mut *mut Expression,
    ) -> *mut *mut Expression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Expression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Expression,
        __unwrapped_iter: *const *mut Expression,
    ) -> *const *mut Expression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Expression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Field_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Field, __unwrapped_iter: *mut Field) -> *mut Field {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Field(__orig_iter)))
    }
}

impl __unwrap_iter_impl_GenericParameter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut GenericParameter,
        __unwrapped_iter: *mut GenericParameter,
    ) -> *mut GenericParameter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_GenericParameter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Identifier,
        __unwrapped_iter: *mut *mut Identifier,
    ) -> *mut *mut Identifier {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Identifier_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Identifier,
        __unwrapped_iter: *const *mut Identifier,
    ) -> *const *mut Identifier {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Identifier_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Instruction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Instruction, __unwrapped_iter: *mut Instruction) -> *mut Instruction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Instruction(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LabelDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut LabelDeclaration,
        __unwrapped_iter: *mut LabelDeclaration,
    ) -> *mut LabelDeclaration {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LabelDeclaration(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SourceId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut SourceId, __unwrapped_iter: *mut SourceId) -> *mut SourceId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SourceId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Statement,
        __unwrapped_iter: *mut *mut Statement,
    ) -> *mut *mut Statement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Statement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Statement,
        __unwrapped_iter: *const *mut Statement,
    ) -> *const *mut Statement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Statement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_c916c(
        __orig_iter: *mut *mut Symbol,
        __unwrapped_iter: *mut *mut Symbol,
    ) -> *mut *mut Symbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Symbol_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_361e2(
        __orig_iter: *const *mut Symbol,
        __unwrapped_iter: *const *mut Symbol,
    ) -> *const *mut Symbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Symbol_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TypeChecker_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut TypeChecker, __unwrapped_iter: *mut TypeChecker) -> *mut TypeChecker {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TypeChecker(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TypeExpression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TypeExpression,
        __unwrapped_iter: *mut *mut TypeExpression,
    ) -> *mut *mut TypeExpression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TypeExpression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_TypeExpression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut TypeExpression,
        __unwrapped_iter: *const *mut TypeExpression,
    ) -> *const *mut TypeExpression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_TypeExpression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_VisitResult_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut VisitResult, __unwrapped_iter: *mut VisitResult) -> *mut VisitResult {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_VisitResult(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TemplateParameter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut TemplateParameter,
        __unwrapped_iter: *mut TemplateParameter,
    ) -> *mut TemplateParameter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TemplateParameter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_ptr_2c7e0(__i: *const *const i8) -> *const *const i8 {
        __to_address_const_i8_ptr(__i)
    }
}

impl __unwrap_iter_impl_JsonObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const JsonObject) -> *mut *const JsonObject {
        __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__i)
    }
}

impl __unwrap_iter_impl_const_JsonObject_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *const JsonObject) -> *const *const JsonObject {
        __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_1c37a(__i)
    }
}

impl __unwrap_iter_impl_const_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_pair_string_string_ptr_8cf9b(
        __i: *const pair_string_string,
    ) -> *const pair_string_string {
        __to_address_const_pair_string_string(__i)
    }
}

impl __unwrap_iter_impl_5db8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_GenericCallable_ptr_string) -> *const pair_GenericCallable_ptr_string {
        __to_address_8dfa(__i)
    }
}

impl __unwrap_iter_impl_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_1bc23(__i: *const string) -> *const string { __to_address_const_string(__i) }
}

impl __unwrap_iter_impl_const_ClassFieldExpression_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ClassFieldExpression) -> *const ClassFieldExpression {
        __to_address_const_ClassFieldExpression(__i)
    }
}

impl __unwrap_iter_impl_8be4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ConditionalAnnotation) -> *const ConditionalAnnotation {
        __to_address_const_ConditionalAnnotation(__i)
    }
}

impl __unwrap_iter_impl_const_DefinitionLocation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DefinitionLocation) -> *const DefinitionLocation {
        __to_address_const_DefinitionLocation(__i)
    }
}

impl __unwrap_iter_impl_ExternMacro_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const ExternMacro) -> *mut *const ExternMacro {
        __to_address_const_ExternMacro_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_GenericParameter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const GenericParameter) -> *const GenericParameter {
        __to_address_const_GenericParameter(__i)
    }
}

impl __unwrap_iter_impl_const_LabelDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const LabelDeclaration) -> *const LabelDeclaration {
        __to_address_const_LabelDeclaration(__i)
    }
}

impl __unwrap_iter_impl_const_SourceId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SourceId) -> *const SourceId { __to_address_const_SourceId(__i) }
}

impl __unwrap_iter_impl_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const Type) -> *mut *const Type {
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__i)
    }
}

impl __unwrap_iter_impl_const_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *const Type) -> *const *const Type {
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_8d973(__i)
    }
}

impl __unwrap_iter_impl_const_TypeChecker_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const TypeChecker) -> *const TypeChecker { __to_address_const_TypeChecker(__i) }
}

impl __unwrap_iter_impl_const_VisitResult_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const VisitResult) -> *const VisitResult { __to_address_const_VisitResult(__i) }
}

impl __unwrap_iter_impl_const_TemplateParameter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const TemplateParameter) -> *const TemplateParameter {
        __to_address_const_TemplateParameter(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap___wrap_iter_const_string_ptr_325b9(__i: __wrap_iter_const_string_ptr) -> *const string {
        __to_address___wrap_iter_const_string_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_7b7e {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_ExternMacro_ptr_ptr) -> *mut *const ExternMacro { __to_address_2869(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_Field_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Field_ptr) -> *const Field {
        __to_address___wrap_iter_const_Field_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Type_ptr_ptr) -> *mut *const Type {
        __to_address___wrap_iter_Type_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_Type_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Type_ptr_ptr) -> *const *const Type {
        __to_address___wrap_iter_const_Type_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap___wrap_iter_string_ptr_eaa57(__i: __wrap_iter_string_ptr) -> *mut string {
        __to_address___wrap_iter_string_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_4c8d {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Declaration_ptr_ptr) -> *mut *mut Declaration { __to_address_52c8(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Instruction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Instruction_ptr) -> *mut Instruction {
        __to_address___wrap_iter_Instruction_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_ObjectSlotKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_ObjectSlotKind_ptr) -> *mut ObjectSlotKind {
        __to_address___wrap_iter_ObjectSlotKind_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_TypeChecker_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_TypeChecker_ptr) -> *mut TypeChecker {
        __to_address___wrap_iter_TypeChecker_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_VisitResult_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_VisitResult_ptr) -> *mut VisitResult {
        __to_address___wrap_iter_VisitResult_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_pair_string_string_ptr_9544f(__i: *mut pair_string_string) -> *mut pair_string_string {
        __to_address_pair_string_string(__i)
    }
}

impl __unwrap_iter_impl_17c2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_GenericCallable_ptr_string) -> *mut pair_GenericCallable_ptr_string {
        __to_address_pair_GenericCallable_ptr_string(__i)
    }
}

impl __unwrap_iter_impl_string_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_ptr_b534d(__i: *mut *mut string) -> *mut *mut string {
        __to_address_string_ptr(__i)
    }
}

impl __unwrap_iter_impl_string_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_39104(__i: *mut string) -> *mut string { __to_address_string(__i) }
}

impl __unwrap_iter_impl_Binding_LocalLabel_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Binding_LocalLabel) -> *mut *mut Binding_LocalLabel {
        __to_address_Binding_LocalLabel_ptr(__i)
    }
}

impl __unwrap_iter_impl_170d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Binding_LocalLabel) -> *const *mut Binding_LocalLabel {
        __to_address_const_Binding_LocalLabel_ptr(__i)
    }
}

impl __unwrap_iter_impl_Block_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut Block) -> *mut *mut *mut Block { __to_address_Block_ptr_ptr(__i) }
}

impl __unwrap_iter_impl_Block_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Block) -> *mut *mut Block { __to_address_Block_ptr(__i) }
}

impl __unwrap_iter_impl_const_Block_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Block) -> *const *mut Block { __to_address_const_Block_ptr(__i) }
}

impl __unwrap_iter_impl_ClassFieldExpression_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ClassFieldExpression) -> *mut ClassFieldExpression {
        __to_address_ClassFieldExpression(__i)
    }
}

impl __unwrap_iter_impl_ConditionalAnnotation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ConditionalAnnotation) -> *mut ConditionalAnnotation {
        __to_address_ConditionalAnnotation(__i)
    }
}

impl __unwrap_iter_impl_Declarable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Declarable) -> *mut *mut Declarable { __to_address_Declarable_ptr(__i) }
}

impl __unwrap_iter_impl_const_Declarable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Declarable) -> *const *mut Declarable {
        __to_address_const_Declarable_ptr(__i)
    }
}

impl __unwrap_iter_impl_Declaration_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Declaration) -> *mut *mut Declaration { __to_address_Declaration_ptr(__i) }
}

impl __unwrap_iter_impl_const_Declaration_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Declaration) -> *const *mut Declaration {
        __to_address_const_Declaration_ptr(__i)
    }
}

impl __unwrap_iter_impl_DefinitionLocation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DefinitionLocation) -> *mut DefinitionLocation {
        __to_address_DefinitionLocation(__i)
    }
}

impl __unwrap_iter_impl_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Expression) -> *mut *mut Expression { __to_address_Expression_ptr(__i) }
}

impl __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Expression) -> *const *mut Expression {
        __to_address_const_Expression_ptr(__i)
    }
}

impl __unwrap_iter_impl_Field_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Field) -> *mut Field { __to_address_Field(__i) }
}

impl __unwrap_iter_impl_GenericParameter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut GenericParameter) -> *mut GenericParameter { __to_address_GenericParameter(__i) }
}

impl __unwrap_iter_impl_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Identifier) -> *mut *mut Identifier { __to_address_Identifier_ptr(__i) }
}

impl __unwrap_iter_impl_const_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Identifier) -> *const *mut Identifier {
        __to_address_const_Identifier_ptr(__i)
    }
}

impl __unwrap_iter_impl_Instruction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Instruction) -> *mut Instruction { __to_address_Instruction(__i) }
}

impl __unwrap_iter_impl_LabelDeclaration_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LabelDeclaration) -> *mut LabelDeclaration { __to_address_LabelDeclaration(__i) }
}

impl __unwrap_iter_impl_SourceId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SourceId) -> *mut SourceId { __to_address_SourceId(__i) }
}

impl __unwrap_iter_impl_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Statement) -> *mut *mut Statement { __to_address_Statement_ptr(__i) }
}

impl __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Statement) -> *const *mut Statement {
        __to_address_const_Statement_ptr(__i)
    }
}

impl __unwrap_iter_impl_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_Symbol_ptr_ptr_3f3cc(__i: *mut *mut Symbol) -> *mut *mut Symbol {
        __to_address_Symbol_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_Symbol_ptr_ptr_a9234(__i: *const *mut Symbol) -> *const *mut Symbol {
        __to_address_const_Symbol_ptr(__i)
    }
}

impl __unwrap_iter_impl_TypeChecker_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut TypeChecker) -> *mut TypeChecker { __to_address_TypeChecker(__i) }
}

impl __unwrap_iter_impl_TypeExpression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TypeExpression) -> *mut *mut TypeExpression {
        __to_address_TypeExpression_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_TypeExpression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut TypeExpression) -> *const *mut TypeExpression {
        __to_address_const_TypeExpression_ptr(__i)
    }
}

impl __unwrap_iter_impl_VisitResult_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut VisitResult) -> *mut VisitResult { __to_address_VisitResult(__i) }
}

impl __unwrap_iter_impl_TemplateParameter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut TemplateParameter) -> *mut TemplateParameter {
        __to_address_TemplateParameter(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_const_i8_ptr_ptr_5734(__i: *const *const i8) -> *const *const i8 {
    __unwrap_iter_impl_const_i8_ptr_ptr_1::__Cr___unwrap_i8_ptr_ptr_2c7e0(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f1db(__i: *mut *const JsonObject) -> *mut *const JsonObject {
    __unwrap_iter_impl_JsonObject_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2325(__i: *const *const JsonObject) -> *const *const JsonObject {
    __unwrap_iter_impl_const_JsonObject_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c302(__i: *const pair_string_string) -> *const pair_string_string {
    __unwrap_iter_impl_const_pair_string_string_ptr_1::__Cr___unwrap_pair_string_string_ptr_8cf9b(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7e5a(
    __i: *const pair_GenericCallable_ptr_string,
) -> *const pair_GenericCallable_ptr_string {
    __unwrap_iter_impl_5db8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_string_ptr_da07(__i: *const string) -> *const string {
    __unwrap_iter_impl_const_string_ptr_1::__Cr___unwrap_string_ptr_1bc23(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5ae2(__i: *const ClassFieldExpression) -> *const ClassFieldExpression {
    __unwrap_iter_impl_const_ClassFieldExpression_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_21f0(__i: *const ConditionalAnnotation) -> *const ConditionalAnnotation {
    __unwrap_iter_impl_8be4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6fde(__i: *const DefinitionLocation) -> *const DefinitionLocation {
    __unwrap_iter_impl_const_DefinitionLocation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2338(__i: *mut *const ExternMacro) -> *mut *const ExternMacro {
    __unwrap_iter_impl_ExternMacro_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8a55(__i: *const GenericParameter) -> *const GenericParameter {
    __unwrap_iter_impl_const_GenericParameter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_63e4(__i: *const LabelDeclaration) -> *const LabelDeclaration {
    __unwrap_iter_impl_const_LabelDeclaration_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3cb0(__i: *const SourceId) -> *const SourceId {
    __unwrap_iter_impl_const_SourceId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Type_ptr_ptr_396e(__i: *mut *const Type) -> *mut *const Type {
    __unwrap_iter_impl_Type_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ec27(__i: *const *const Type) -> *const *const Type {
    __unwrap_iter_impl_const_Type_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8e9f(__i: *const TypeChecker) -> *const TypeChecker {
    __unwrap_iter_impl_const_TypeChecker_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_db18(__i: *const VisitResult) -> *const VisitResult {
    __unwrap_iter_impl_const_VisitResult_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0146(__i: *const TemplateParameter) -> *const TemplateParameter {
    __unwrap_iter_impl_const_TemplateParameter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_afa1(
    __i: __tree_const_iterator_const_Type_ptr_01d5,
) -> __tree_const_iterator_const_Type_ptr_01d5 {
    __unwrap_iter_impl_f8a6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ba1(__i: __wrap_iter_const_string_ptr) -> *const string {
    __unwrap_iter_impl___wrap_iter_const_string_ptr_1::__Cr___unwrap___wrap_iter_const_string_ptr_325b9(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_816f(__i: __wrap_iter_ExternMacro_ptr_ptr) -> *mut *const ExternMacro {
    __unwrap_iter_impl_7b7e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ee49(__i: __wrap_iter_const_Field_ptr) -> *const Field {
    __unwrap_iter_impl___wrap_iter_const_Field_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_68ea(__i: __wrap_iter_Type_ptr_ptr) -> *mut *const Type {
    __unwrap_iter_impl___wrap_iter_Type_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ad54(__i: __wrap_iter_const_Type_ptr_ptr) -> *const *const Type {
    __unwrap_iter_impl___wrap_iter_const_Type_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_15f7(__i: __wrap_iter_string_ptr) -> *mut string {
    __unwrap_iter_impl___wrap_iter_string_ptr_1::__Cr___unwrap___wrap_iter_string_ptr_eaa57(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d297(__i: __wrap_iter_Declaration_ptr_ptr) -> *mut *mut Declaration {
    __unwrap_iter_impl_4c8d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a41b(__i: __wrap_iter_Instruction_ptr) -> *mut Instruction {
    __unwrap_iter_impl___wrap_iter_Instruction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_859b(__i: __wrap_iter_ObjectSlotKind_ptr) -> *mut ObjectSlotKind {
    __unwrap_iter_impl___wrap_iter_ObjectSlotKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b11d(__i: __wrap_iter_TypeChecker_ptr) -> *mut TypeChecker {
    __unwrap_iter_impl___wrap_iter_TypeChecker_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9c93(__i: __wrap_iter_VisitResult_ptr) -> *mut VisitResult {
    __unwrap_iter_impl___wrap_iter_VisitResult_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_50f1(__i: *mut pair_string_string) -> *mut pair_string_string {
    __unwrap_iter_impl_pair_string_string_ptr_1::__Cr___unwrap_pair_string_string_ptr_9544f(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_42fb(__i: *mut pair_GenericCallable_ptr_string) -> *mut pair_GenericCallable_ptr_string {
    __unwrap_iter_impl_17c2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3652(__i: reverse_iterator_ExternMacro_ptr_ptr) -> reverse_iterator_ExternMacro_ptr_ptr {
    __unwrap_iter_impl_066b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9f41(
    __i: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
) -> reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    __unwrap_iter_impl_747a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_655d(
    __i: reverse_iterator___wrap_iter_string_ptr,
) -> reverse_iterator___wrap_iter_string_ptr {
    __unwrap_iter_impl_8f30::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_string_ptr_ptr_9ad2(__i: *mut *mut string) -> *mut *mut string {
    __unwrap_iter_impl_string_ptr_ptr_1::__Cr___unwrap_string_ptr_ptr_b534d(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_string_ptr_8fdb(__i: *mut string) -> *mut string {
    __unwrap_iter_impl_string_ptr_1::__Cr___unwrap_string_ptr_39104(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_39b1(__i: *mut *mut Binding_LocalLabel) -> *mut *mut Binding_LocalLabel {
    __unwrap_iter_impl_Binding_LocalLabel_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_42d1(__i: *const *mut Binding_LocalLabel) -> *const *mut Binding_LocalLabel {
    __unwrap_iter_impl_170d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4cc3(__i: *mut *mut *mut Block) -> *mut *mut *mut Block {
    __unwrap_iter_impl_Block_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Block_ptr_ptr_26c3(__i: *mut *mut Block) -> *mut *mut Block {
    __unwrap_iter_impl_Block_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fc41(__i: *const *mut Block) -> *const *mut Block {
    __unwrap_iter_impl_const_Block_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7c48(__i: *mut ClassFieldExpression) -> *mut ClassFieldExpression {
    __unwrap_iter_impl_ClassFieldExpression_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6ecf(__i: *mut ConditionalAnnotation) -> *mut ConditionalAnnotation {
    __unwrap_iter_impl_ConditionalAnnotation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5a94(__i: *mut *mut Declarable) -> *mut *mut Declarable {
    __unwrap_iter_impl_Declarable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6b9d(__i: *const *mut Declarable) -> *const *mut Declarable {
    __unwrap_iter_impl_const_Declarable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eac9(__i: *mut *mut Declaration) -> *mut *mut Declaration {
    __unwrap_iter_impl_Declaration_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0bce(__i: *const *mut Declaration) -> *const *mut Declaration {
    __unwrap_iter_impl_const_Declaration_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_adcb(__i: *mut DefinitionLocation) -> *mut DefinitionLocation {
    __unwrap_iter_impl_DefinitionLocation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_dae5(__i: *mut *mut Expression) -> *mut *mut Expression {
    __unwrap_iter_impl_Expression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5e6b(__i: *const *mut Expression) -> *const *mut Expression {
    __unwrap_iter_impl_const_Expression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Field_ptr_44fe(__i: *mut Field) -> *mut Field {
    __unwrap_iter_impl_Field_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_565a(__i: *mut GenericParameter) -> *mut GenericParameter {
    __unwrap_iter_impl_GenericParameter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5050(__i: *mut *mut Identifier) -> *mut *mut Identifier {
    __unwrap_iter_impl_Identifier_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_feb9(__i: *const *mut Identifier) -> *const *mut Identifier {
    __unwrap_iter_impl_const_Identifier_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Instruction_ptr_c4c1(__i: *mut Instruction) -> *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9561(__i: *mut LabelDeclaration) -> *mut LabelDeclaration {
    __unwrap_iter_impl_LabelDeclaration_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_SourceId_ptr_b31f(__i: *mut SourceId) -> *mut SourceId {
    __unwrap_iter_impl_SourceId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e61f(__i: *mut *mut Statement) -> *mut *mut Statement {
    __unwrap_iter_impl_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ff39(__i: *const *mut Statement) -> *const *mut Statement {
    __unwrap_iter_impl_const_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Symbol_ptr_ptr_4467(__i: *mut *mut Symbol) -> *mut *mut Symbol {
    __unwrap_iter_impl_Symbol_ptr_ptr_1::__Cr___unwrap_Symbol_ptr_ptr_3f3cc(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1c0a(__i: *const *mut Symbol) -> *const *mut Symbol {
    __unwrap_iter_impl_const_Symbol_ptr_ptr_1::__Cr___unwrap_Symbol_ptr_ptr_a9234(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TypeChecker_ptr_e456(__i: *mut TypeChecker) -> *mut TypeChecker {
    __unwrap_iter_impl_TypeChecker_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0684(__i: *mut *mut TypeExpression) -> *mut *mut TypeExpression {
    __unwrap_iter_impl_TypeExpression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b6cf(__i: *const *mut TypeExpression) -> *const *mut TypeExpression {
    __unwrap_iter_impl_const_TypeExpression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_VisitResult_ptr_108b(__i: *mut VisitResult) -> *mut VisitResult {
    __unwrap_iter_impl_VisitResult_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1c3d(__i: *mut TemplateParameter) -> *mut TemplateParameter {
    __unwrap_iter_impl_TemplateParameter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i8_ptr_ptr_8184(
    __orig_iter: *const *const i8,
    __iter: *const *const i8,
) -> *const *const i8 {
    __unwrap_iter_impl_const_i8_ptr_ptr_1::__Cr___rewrap_i8_ptr_ptr_i8_ptr_ptr_cef2e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0dca(
    __orig_iter: *mut *const JsonObject,
    __iter: *mut *const JsonObject,
) -> *mut *const JsonObject {
    __unwrap_iter_impl_JsonObject_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c3ca(
    __orig_iter: *const *const JsonObject,
    __iter: *const *const JsonObject,
) -> *const *const JsonObject {
    __unwrap_iter_impl_const_JsonObject_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_string_ptr_9c5b(__orig_iter: *const string, __iter: *const string) -> *const string {
    __unwrap_iter_impl_const_string_ptr_1::__Cr___rewrap_string_ptr_string_ptr_c3812(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_33d2(
    __orig_iter: *const ClassFieldExpression,
    __iter: *const ClassFieldExpression,
) -> *const ClassFieldExpression {
    __unwrap_iter_impl_const_ClassFieldExpression_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bcb3(
    __orig_iter: *const ConditionalAnnotation,
    __iter: *const ConditionalAnnotation,
) -> *const ConditionalAnnotation {
    __unwrap_iter_impl_8be4::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_706f(
    __orig_iter: *const DefinitionLocation,
    __iter: *const DefinitionLocation,
) -> *const DefinitionLocation {
    __unwrap_iter_impl_const_DefinitionLocation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8c2a(
    __orig_iter: *mut *const ExternMacro,
    __iter: *mut *const ExternMacro,
) -> *mut *const ExternMacro {
    __unwrap_iter_impl_ExternMacro_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bca0(
    __orig_iter: *const GenericParameter,
    __iter: *const GenericParameter,
) -> *const GenericParameter {
    __unwrap_iter_impl_const_GenericParameter_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_af6c(__orig_iter: *const SourceId, __iter: *const SourceId) -> *const SourceId {
    __unwrap_iter_impl_const_SourceId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Type_ptr_ptr_4b5a(
    __orig_iter: *mut *const Type,
    __iter: *mut *const Type,
) -> *mut *const Type {
    __unwrap_iter_impl_Type_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0f3d(__orig_iter: *const *const Type, __iter: *const *const Type) -> *const *const Type {
    __unwrap_iter_impl_const_Type_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_141f(
    __orig_iter: __wrap_iter_ExternMacro_ptr_ptr,
    __iter: *mut *const ExternMacro,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    __unwrap_iter_impl_7b7e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3158(
    __orig_iter: __wrap_iter_const_Field_ptr,
    __iter: *const Field,
) -> __wrap_iter_const_Field_ptr {
    __unwrap_iter_impl___wrap_iter_const_Field_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5859(
    __orig_iter: __wrap_iter_Type_ptr_ptr,
    __iter: *mut *const Type,
) -> __wrap_iter_Type_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Type_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c170(
    __orig_iter: __wrap_iter_Declaration_ptr_ptr,
    __iter: *mut *mut Declaration,
) -> __wrap_iter_Declaration_ptr_ptr {
    __unwrap_iter_impl_4c8d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f87a(
    __orig_iter: __wrap_iter_Instruction_ptr,
    __iter: *mut Instruction,
) -> __wrap_iter_Instruction_ptr {
    __unwrap_iter_impl___wrap_iter_Instruction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_94b5(
    __orig_iter: __wrap_iter_TypeChecker_ptr,
    __iter: *mut TypeChecker,
) -> __wrap_iter_TypeChecker_ptr {
    __unwrap_iter_impl___wrap_iter_TypeChecker_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f37e(
    __orig_iter: __wrap_iter_VisitResult_ptr,
    __iter: *mut VisitResult,
) -> __wrap_iter_VisitResult_ptr {
    __unwrap_iter_impl___wrap_iter_VisitResult_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1d47(
    __orig_iter: *mut pair_string_string,
    __iter: *mut pair_string_string,
) -> *mut pair_string_string {
    __unwrap_iter_impl_pair_string_string_ptr_1::__Cr___rewrap_pair_string_string_ptr_pair_string_string_ptr_6d1d6(
        __orig_iter,
        __iter,
    )
}

#[inline]
pub unsafe fn __rewrap_iter_1f39(
    __orig_iter: *mut pair_GenericCallable_ptr_string,
    __iter: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    __unwrap_iter_impl_17c2::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0b1c(
    __orig_iter: reverse_iterator_ExternMacro_ptr_ptr,
    __iter: reverse_iterator_ExternMacro_ptr_ptr,
) -> reverse_iterator_ExternMacro_ptr_ptr {
    __unwrap_iter_impl_066b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b4d3(
    __orig_iter: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
    __iter: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
) -> reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    __unwrap_iter_impl_747a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c15f(
    __orig_iter: reverse_iterator___wrap_iter_string_ptr,
    __iter: reverse_iterator___wrap_iter_string_ptr,
) -> reverse_iterator___wrap_iter_string_ptr {
    __unwrap_iter_impl_8f30::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_string_ptr_ptr_3d28(
    __orig_iter: *mut *mut string,
    __iter: *mut *mut string,
) -> *mut *mut string {
    __unwrap_iter_impl_string_ptr_ptr_1::__Cr___rewrap_string_ptr_ptr_string_ptr_ptr_e8c65(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_string_ptr_e357(__orig_iter: *mut string, __iter: *mut string) -> *mut string {
    __unwrap_iter_impl_string_ptr_1::__Cr___rewrap_string_ptr_string_ptr_ee7a7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c71b(
    __orig_iter: *mut *mut Binding_LocalLabel,
    __iter: *mut *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    __unwrap_iter_impl_Binding_LocalLabel_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_92d3(
    __orig_iter: *const *mut Binding_LocalLabel,
    __iter: *const *mut Binding_LocalLabel,
) -> *const *mut Binding_LocalLabel {
    __unwrap_iter_impl_170d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_51a6(
    __orig_iter: *mut *mut *mut Block,
    __iter: *mut *mut *mut Block,
) -> *mut *mut *mut Block {
    __unwrap_iter_impl_Block_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Block_ptr_ptr_f1a4(
    __orig_iter: *mut *mut Block,
    __iter: *mut *mut Block,
) -> *mut *mut Block {
    __unwrap_iter_impl_Block_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a34a(__orig_iter: *const *mut Block, __iter: *const *mut Block) -> *const *mut Block {
    __unwrap_iter_impl_const_Block_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cbd2(
    __orig_iter: *mut ClassFieldExpression,
    __iter: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    __unwrap_iter_impl_ClassFieldExpression_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cfcd(
    __orig_iter: *mut ConditionalAnnotation,
    __iter: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    __unwrap_iter_impl_ConditionalAnnotation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_59bd(
    __orig_iter: *mut *mut Declarable,
    __iter: *mut *mut Declarable,
) -> *mut *mut Declarable {
    __unwrap_iter_impl_Declarable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9b60(
    __orig_iter: *const *mut Declarable,
    __iter: *const *mut Declarable,
) -> *const *mut Declarable {
    __unwrap_iter_impl_const_Declarable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4007(
    __orig_iter: *mut *mut Declaration,
    __iter: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __unwrap_iter_impl_Declaration_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3813(
    __orig_iter: *const *mut Declaration,
    __iter: *const *mut Declaration,
) -> *const *mut Declaration {
    __unwrap_iter_impl_const_Declaration_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d52a(
    __orig_iter: *mut DefinitionLocation,
    __iter: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    __unwrap_iter_impl_DefinitionLocation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9859(
    __orig_iter: *mut *mut Expression,
    __iter: *mut *mut Expression,
) -> *mut *mut Expression {
    __unwrap_iter_impl_Expression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dd2f(
    __orig_iter: *const *mut Expression,
    __iter: *const *mut Expression,
) -> *const *mut Expression {
    __unwrap_iter_impl_const_Expression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Field_ptr_1311(__orig_iter: *mut Field, __iter: *mut Field) -> *mut Field {
    __unwrap_iter_impl_Field_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a3d1(
    __orig_iter: *mut GenericParameter,
    __iter: *mut GenericParameter,
) -> *mut GenericParameter {
    __unwrap_iter_impl_GenericParameter_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3f03(
    __orig_iter: *mut *mut Identifier,
    __iter: *mut *mut Identifier,
) -> *mut *mut Identifier {
    __unwrap_iter_impl_Identifier_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_61fa(
    __orig_iter: *const *mut Identifier,
    __iter: *const *mut Identifier,
) -> *const *mut Identifier {
    __unwrap_iter_impl_const_Identifier_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Instruction_ptr_91d3(
    __orig_iter: *mut Instruction,
    __iter: *mut Instruction,
) -> *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7c9e(
    __orig_iter: *mut LabelDeclaration,
    __iter: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    __unwrap_iter_impl_LabelDeclaration_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_SourceId_ptr_db97(__orig_iter: *mut SourceId, __iter: *mut SourceId) -> *mut SourceId {
    __unwrap_iter_impl_SourceId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3976(__orig_iter: *mut *mut Statement, __iter: *mut *mut Statement) -> *mut *mut Statement {
    __unwrap_iter_impl_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a376(
    __orig_iter: *const *mut Statement,
    __iter: *const *mut Statement,
) -> *const *mut Statement {
    __unwrap_iter_impl_const_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Symbol_ptr_ptr_19ac(
    __orig_iter: *mut *mut Symbol,
    __iter: *mut *mut Symbol,
) -> *mut *mut Symbol {
    __unwrap_iter_impl_Symbol_ptr_ptr_1::__Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_c916c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3d07(__orig_iter: *const *mut Symbol, __iter: *const *mut Symbol) -> *const *mut Symbol {
    __unwrap_iter_impl_const_Symbol_ptr_ptr_1::__Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_361e2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TypeChecker_ptr_79cc(
    __orig_iter: *mut TypeChecker,
    __iter: *mut TypeChecker,
) -> *mut TypeChecker {
    __unwrap_iter_impl_TypeChecker_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_78a2(
    __orig_iter: *mut *mut TypeExpression,
    __iter: *mut *mut TypeExpression,
) -> *mut *mut TypeExpression {
    __unwrap_iter_impl_TypeExpression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3e13(
    __orig_iter: *const *mut TypeExpression,
    __iter: *const *mut TypeExpression,
) -> *const *mut TypeExpression {
    __unwrap_iter_impl_const_TypeExpression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_VisitResult_ptr_5113(
    __orig_iter: *mut VisitResult,
    __iter: *mut VisitResult,
) -> *mut VisitResult {
    __unwrap_iter_impl_VisitResult_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8105(
    __orig_iter: *mut TemplateParameter,
    __iter: *mut TemplateParameter,
) -> *mut TemplateParameter {
    __unwrap_iter_impl_TemplateParameter_ptr_1::__rewrap(__orig_iter, __iter)
}
