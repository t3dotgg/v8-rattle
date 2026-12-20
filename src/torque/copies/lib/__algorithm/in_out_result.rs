// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::string::string;
use crate::src::torque::ast::{
    ClassFieldExpression, ConditionalAnnotation, Declaration, Expression, GenericParameter, Identifier, Statement,
    TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_ClassFieldExpression, back_insert_iterator_vector_Method_ptr,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_ExternMacro_ptr_ptr, reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ClassFieldExpression_ptr, __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr,
    __wrap_iter_Instruction_ptr, __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
    __wrap_iter_const_Method_ptr_ptr,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::{Declarable, ExternMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, Type, TypeChecker, VisitResult};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_36e7 {
    pub __in_: *mut *const JsonObject,
    pub __out_: *mut *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_97f6 {
    pub __in_: *const *const JsonObject,
    pub __out_: *mut *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_269e {
    pub __in_: *const ClassFieldExpression,
    pub __out_: *mut ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2bd6 {
    pub __in_: *const ConditionalAnnotation,
    pub __out_: *mut ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_738f {
    pub __in_: *const DefinitionLocation,
    pub __out_: *mut DefinitionLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_43e5 {
    pub __in_: *mut *const ExternMacro,
    pub __out_: *mut *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6296 {
    pub __in_: *mut *const ExternMacro,
    pub __out_: __wrap_iter_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Field_ptr_Field_ptr {
    pub __in_: *const Field,
    pub __out_: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_881e {
    pub __in_: *const GenericParameter,
    pub __out_: *mut GenericParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_SourceId_ptr_SourceId_ptr {
    pub __in_: *const SourceId,
    pub __out_: *mut SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    pub __in_: *mut *const Type,
    pub __out_: *mut *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
    pub __in_: *const *const Type,
    pub __out_: *mut *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2c1a {
    pub __in_: __wrap_iter_i8_ptr,
    pub __out_: back_insert_iterator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ae76 {
    pub __in_: __wrap_iter_ExternMacro_ptr_ptr,
    pub __out_: __wrap_iter_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_39a3 {
    pub __in_: __wrap_iter_const_Field_ptr,
    pub __out_: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_344f {
    pub __in_: __wrap_iter_ClassFieldExpression_ptr,
    pub __out_: back_insert_iterator_vector_ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5d65 {
    pub __in_: __wrap_iter_Declaration_ptr_ptr,
    pub __out_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3c2d {
    pub __in_: __wrap_iter_Instruction_ptr,
    pub __out_: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b5da {
    pub __in_: __wrap_iter_const_Method_ptr_ptr,
    pub __out_: back_insert_iterator_vector_Method_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1878 {
    pub __in_: __wrap_iter_TypeChecker_ptr,
    pub __out_: *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0b41 {
    pub __in_: __wrap_iter_VisitResult_ptr,
    pub __out_: *mut VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ed49 {
    pub __in_: reverse_iterator_ExternMacro_ptr_ptr,
    pub __out_: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9bb8 {
    pub __in_: reverse_iterator___wrap_iter_string_ptr,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_07df {
    pub __in_: *const *mut Binding_LocalLabel,
    pub __out_: *mut *mut Binding_LocalLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b3b0 {
    pub __in_: *mut *mut *mut Block,
    pub __out_: *mut *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
    pub __in_: *mut *mut Block,
    pub __out_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ff85 {
    pub __in_: *const *mut Block,
    pub __out_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f133 {
    pub __in_: *const *mut Declarable,
    pub __out_: *mut *mut Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_72b7 {
    pub __in_: *mut *mut Declaration,
    pub __out_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4f6a {
    pub __in_: *const *mut Declaration,
    pub __out_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b4e3 {
    pub __in_: *const *mut Expression,
    pub __out_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Field_ptr_Field_ptr {
    pub __in_: *mut Field,
    pub __out_: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_49e8 {
    pub __in_: *mut *mut Identifier,
    pub __out_: *mut *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0052 {
    pub __in_: *const *mut Identifier,
    pub __out_: *mut *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Instruction_ptr_Instruction_ptr {
    pub __in_: *mut Instruction,
    pub __out_: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3e94 {
    pub __in_: *const *mut Statement,
    pub __out_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7536 {
    pub __in_: *const *mut Symbol,
    pub __out_: *mut *mut Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
    pub __in_: *mut TypeChecker,
    pub __out_: *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1368 {
    pub __in_: *const *mut TypeExpression,
    pub __out_: *mut *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_VisitResult_ptr_VisitResult_ptr {
    pub __in_: *mut VisitResult,
    pub __out_: *mut VisitResult,
}
