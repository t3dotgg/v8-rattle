//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_5ff8, __hash_node_9506, __hash_node_base_5e66, __hash_node_base_9383,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
};
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_d9a6f;
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_node_0053, __hash_node_0906, __hash_node_0dda, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1,
    __hash_node_3120, __hash_node_57fd, __hash_node_8139, __hash_node_8859, __hash_node_Block_ptr_void_ptr,
    __hash_node_BuiltinPointerType_void_ptr, __hash_node_UnionType_void_ptr, __hash_node_base_0385,
    __hash_node_base_1db0, __hash_node_base_3f9f, __hash_node_base_57c6, __hash_node_base_5ed9, __hash_node_base_6e6e,
    __hash_node_base_889a, __hash_node_base_8b6f, __hash_node_base_92e5, __hash_node_base_9947, __hash_node_base_afdb,
    __hash_node_base_b6af, __hash_node_base_c57a, __hash_node_base_d0b8, __hash_node_base_d60a, __hash_node_base_deba,
    __hash_node_base_e817, __hash_node_base_f157, __hash_node_const_ClassType_ptr_void_ptr,
    __hash_node_const_Macro_ptr_void_ptr, __hash_node_d4ca, __hash_node_ed6e, __hash_node_f7c6,
};
use crate::src::torque::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_ca6a;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__tree::{
    __tree_node_0463, __tree_node_087f, __tree_node_0a9b, __tree_node_154f, __tree_node_327a, __tree_node_4225,
    __tree_node_5506, __tree_node_626b, __tree_node_6fc0, __tree_node_81d5, __tree_node_9539,
    __tree_node_CppInclude_void_ptr, __tree_node_SourceId_void_ptr, __tree_node_SourcePosition_void_ptr,
    __tree_node___value_type_fn_Symbol_void_ptr, __tree_node_a8af, __tree_node_c194, __tree_node_c5c5,
    __tree_node_c7d7, __tree_node_const_Item_ptr_void_ptr, __tree_node_const_Type_ptr_void_ptr, __tree_node_d861,
    __tree_node_dac4, __tree_node_db3d, __tree_node_e12c, __tree_node_e233, __tree_node_ebfa, __tree_node_ef39,
    __tree_node_f607,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_61bd, pair_GenericCallable_ptr_string, pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId,
    pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
use crate::src::torque::copies::lib::list::__list_node_Block_void_ptr;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

#[inline]
pub unsafe fn __libcpp_allocate_const_JsonObject_ptr(__n: __element_count, __align: usize) -> *mut *const JsonObject {
    let size: usize = __n.wrapping_mul(size_of::<*const JsonObject>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const JsonObject;
    }
    rt::operator_new(size) as *mut *const JsonObject
}

#[inline]
pub unsafe fn __libcpp_allocate_const_AggregateType_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const AggregateType {
    let size: usize = __n.wrapping_mul(size_of::<*const AggregateType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const AggregateType;
    }
    rt::operator_new(size) as *mut *const AggregateType
}

#[inline]
pub unsafe fn __libcpp_allocate_const_BuiltinPointerType_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const BuiltinPointerType {
    let size: usize = __n.wrapping_mul(size_of::<*const BuiltinPointerType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const BuiltinPointerType;
    }
    rt::operator_new(size) as *mut *const BuiltinPointerType
}

#[inline]
pub unsafe fn __libcpp_allocate_const_ClassType_ptr(__n: __element_count, __align: usize) -> *mut *const ClassType {
    let size: usize = __n.wrapping_mul(size_of::<*const ClassType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const ClassType;
    }
    rt::operator_new(size) as *mut *const ClassType
}

#[inline]
pub unsafe fn __libcpp_allocate_const_ExternMacro_ptr(__n: __element_count, __align: usize) -> *mut *const ExternMacro {
    let size: usize = __n.wrapping_mul(size_of::<*const ExternMacro>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const ExternMacro;
    }
    rt::operator_new(size) as *mut *const ExternMacro
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Item_ptr(__n: __element_count, __align: usize) -> *mut *const Item {
    let size: usize = __n.wrapping_mul(size_of::<*const Item>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Item;
    }
    rt::operator_new(size) as *mut *const Item
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Type_ptr(__n: __element_count, __align: usize) -> *mut *const Type {
    let size: usize = __n.wrapping_mul(size_of::<*const Type>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Type;
    }
    rt::operator_new(size) as *mut *const Type
}

#[inline]
pub unsafe fn __libcpp_allocate_99a4(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_ClassType_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_ClassType_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_ClassType_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_50bc(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_Macro_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Macro_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_Macro_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_Macro_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e358(__n: __element_count, __align: usize) -> *mut __hash_node_2dd3 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2dd3>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2dd3;
    }
    rt::operator_new(size) as *mut __hash_node_2dd3
}

#[inline]
pub unsafe fn __libcpp_allocate_33c5(__n: __element_count, __align: usize) -> *mut __hash_node_3120 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3120>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_3120;
    }
    rt::operator_new(size) as *mut __hash_node_3120
}

#[inline]
pub unsafe fn __libcpp_allocate_8205(__n: __element_count, __align: usize) -> *mut __hash_node_f7c6 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f7c6>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_f7c6;
    }
    rt::operator_new(size) as *mut __hash_node_f7c6
}

#[inline]
pub unsafe fn __libcpp_allocate_625d(__n: __element_count, __align: usize) -> *mut __hash_node_0053 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0053>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0053;
    }
    rt::operator_new(size) as *mut __hash_node_0053
}

#[inline]
pub unsafe fn __libcpp_allocate_d8cf(__n: __element_count, __align: usize) -> *mut __hash_node_0f90 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0f90>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0f90;
    }
    rt::operator_new(size) as *mut __hash_node_0f90
}

#[inline]
pub unsafe fn __libcpp_allocate_96c0(__n: __element_count, __align: usize) -> *mut __hash_node_0dda {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0dda>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0dda;
    }
    rt::operator_new(size) as *mut __hash_node_0dda
}

#[inline]
pub unsafe fn __libcpp_allocate_e442(__n: __element_count, __align: usize) -> *mut __hash_node_8859 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8859>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_8859;
    }
    rt::operator_new(size) as *mut __hash_node_8859
}

#[inline]
pub unsafe fn __libcpp_allocate_65bf(__n: __element_count, __align: usize) -> *mut __hash_node_8139 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8139>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_8139;
    }
    rt::operator_new(size) as *mut __hash_node_8139
}

#[inline]
pub unsafe fn __libcpp_allocate_dcb0(__n: __element_count, __align: usize) -> *mut __hash_node_459f {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_459f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_459f;
    }
    rt::operator_new(size) as *mut __hash_node_459f
}

#[inline]
pub unsafe fn __libcpp_allocate_5d57(__n: __element_count, __align: usize) -> *mut __hash_node_d4ca {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d4ca>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_d4ca;
    }
    rt::operator_new(size) as *mut __hash_node_d4ca
}

#[inline]
pub unsafe fn __libcpp_allocate_c74f(__n: __element_count, __align: usize) -> *mut __hash_node_5ff8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5ff8>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5ff8;
    }
    rt::operator_new(size) as *mut __hash_node_5ff8
}

#[inline]
pub unsafe fn __libcpp_allocate_dabb(__n: __element_count, __align: usize) -> *mut __hash_node_57fd {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_57fd>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_57fd;
    }
    rt::operator_new(size) as *mut __hash_node_57fd
}

#[inline]
pub unsafe fn __libcpp_allocate_4a53(__n: __element_count, __align: usize) -> *mut __hash_node_0906 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0906>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0906;
    }
    rt::operator_new(size) as *mut __hash_node_0906
}

#[inline]
pub unsafe fn __libcpp_allocate_58d1(__n: __element_count, __align: usize) -> *mut __hash_node_9506 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9506>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9506;
    }
    rt::operator_new(size) as *mut __hash_node_9506
}

#[inline]
pub unsafe fn __libcpp_allocate_9e36(__n: __element_count, __align: usize) -> *mut __hash_node_30c1 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_30c1>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_30c1;
    }
    rt::operator_new(size) as *mut __hash_node_30c1
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_string_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_string_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_Block_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_Block_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Block_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Block_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Block_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_bf15(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_BuiltinPointerType_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_BuiltinPointerType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_BuiltinPointerType_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_BuiltinPointerType_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_UnionType_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_UnionType_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_UnionType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_UnionType_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_UnionType_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_65be(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_e817 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e817>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_e817;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_e817
}

#[inline]
pub unsafe fn __libcpp_allocate_cc3f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_6e6e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6e6e>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_6e6e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_6e6e
}

#[inline]
pub unsafe fn __libcpp_allocate_0109(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_deba {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_deba>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_deba;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_deba
}

#[inline]
pub unsafe fn __libcpp_allocate_4f2a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_afdb {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_afdb>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_afdb;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_afdb
}

#[inline]
pub unsafe fn __libcpp_allocate_5097(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_3f9f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f9f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_3f9f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_3f9f
}

#[inline]
pub unsafe fn __libcpp_allocate_20a3(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_92e5 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_92e5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_92e5;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_92e5
}

#[inline]
pub unsafe fn __libcpp_allocate_9f91(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8b6f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8b6f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8b6f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8b6f
}

#[inline]
pub unsafe fn __libcpp_allocate_29ae(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5ed9 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5ed9>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5ed9;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5ed9
}

#[inline]
pub unsafe fn __libcpp_allocate_d49a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0385 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0385>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0385;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0385
}

#[inline]
pub unsafe fn __libcpp_allocate_7720(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_57c6 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_57c6>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_57c6;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_57c6
}

#[inline]
pub unsafe fn __libcpp_allocate_a487(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_db03 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_db03>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_db03;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_db03
}

#[inline]
pub unsafe fn __libcpp_allocate_6ef5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1db0 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1db0>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1db0;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1db0
}

#[inline]
pub unsafe fn __libcpp_allocate_8f93(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5e66 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e66>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5e66;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5e66
}

#[inline]
pub unsafe fn __libcpp_allocate_7bf0(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b6af {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b6af>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b6af;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b6af
}

#[inline]
pub unsafe fn __libcpp_allocate_6ab2(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_c57a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c57a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_c57a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_c57a
}

#[inline]
pub unsafe fn __libcpp_allocate_21aa(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9383 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9383>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9383;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9383
}

#[inline]
pub unsafe fn __libcpp_allocate_3e42(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_f157 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f157>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_f157;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_f157
}

#[inline]
pub unsafe fn __libcpp_allocate_3eca(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_97b6(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9947 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9947>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9947;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9947
}

#[inline]
pub unsafe fn __libcpp_allocate_4ff9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_889a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_889a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_889a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_889a
}

#[inline]
pub unsafe fn __libcpp_allocate_9217(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d60a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d60a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d60a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d60a
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_Block_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_Block_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_Block_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_Block_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_Block_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_f9b4(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_ca6a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ca6a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_ca6a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_ca6a
}

#[inline]
pub unsafe fn __libcpp_allocate_bc28(__n: __element_count, __align: usize) -> *mut __tree_node_const_Item_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_Item_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_const_Item_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_const_Item_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_2ceb(__n: __element_count, __align: usize) -> *mut __tree_node_const_Type_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_Type_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_const_Type_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_const_Type_ptr_void_ptr
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_ed19___element_count_usize_35_fed19(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_fn_Symbol_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_fn_Symbol_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_fn_Symbol_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_524d(__n: __element_count, __align: usize) -> *mut __tree_node_626b {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_626b>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_626b;
    }
    rt::operator_new(size) as *mut __tree_node_626b
}

#[inline]
pub unsafe fn __libcpp_allocate_a68b(__n: __element_count, __align: usize) -> *mut __tree_node_f607 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f607>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f607;
    }
    rt::operator_new(size) as *mut __tree_node_f607
}

#[inline]
pub unsafe fn __libcpp_allocate_ccff(__n: __element_count, __align: usize) -> *mut __tree_node_dac4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dac4>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_dac4;
    }
    rt::operator_new(size) as *mut __tree_node_dac4
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_ed19___element_count_usize_35_3ed19(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_e233 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e233>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e233;
    }
    rt::operator_new(size) as *mut __tree_node_e233
}

#[inline]
pub unsafe fn __libcpp_allocate_adf7(__n: __element_count, __align: usize) -> *mut __tree_node_9539 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9539>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_9539;
    }
    rt::operator_new(size) as *mut __tree_node_9539
}

#[inline]
pub unsafe fn __libcpp_allocate_c1ff(__n: __element_count, __align: usize) -> *mut __tree_node_e12c {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e12c>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e12c;
    }
    rt::operator_new(size) as *mut __tree_node_e12c
}

#[inline]
pub unsafe fn __libcpp_allocate_0be9(__n: __element_count, __align: usize) -> *mut __tree_node_ef39 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ef39>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_ef39;
    }
    rt::operator_new(size) as *mut __tree_node_ef39
}

#[inline]
pub unsafe fn __libcpp_allocate_70c5(__n: __element_count, __align: usize) -> *mut __tree_node_7f6d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7f6d>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_7f6d;
    }
    rt::operator_new(size) as *mut __tree_node_7f6d
}

#[inline]
pub unsafe fn __libcpp_allocate_bd1e(__n: __element_count, __align: usize) -> *mut __tree_node_0a9b {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0a9b>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0a9b;
    }
    rt::operator_new(size) as *mut __tree_node_0a9b
}

#[inline]
pub unsafe fn __libcpp_allocate_0ec0(__n: __element_count, __align: usize) -> *mut __tree_node_2ade {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2ade>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2ade;
    }
    rt::operator_new(size) as *mut __tree_node_2ade
}

#[inline]
pub unsafe fn __libcpp_allocate_5145(__n: __element_count, __align: usize) -> *mut __tree_node_5506 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5506>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_5506;
    }
    rt::operator_new(size) as *mut __tree_node_5506
}

#[inline]
pub unsafe fn __libcpp_allocate_fe28(__n: __element_count, __align: usize) -> *mut __tree_node_c194 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c194>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c194;
    }
    rt::operator_new(size) as *mut __tree_node_c194
}

#[inline]
pub unsafe fn __libcpp_allocate_292d(__n: __element_count, __align: usize) -> *mut __tree_node_0463 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0463>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0463;
    }
    rt::operator_new(size) as *mut __tree_node_0463
}

#[inline]
pub unsafe fn __libcpp_allocate_9812(__n: __element_count, __align: usize) -> *mut __tree_node_6fc0 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6fc0>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6fc0;
    }
    rt::operator_new(size) as *mut __tree_node_6fc0
}

#[inline]
pub unsafe fn __libcpp_allocate_8a8b(__n: __element_count, __align: usize) -> *mut __tree_node_a8af {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a8af>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_a8af;
    }
    rt::operator_new(size) as *mut __tree_node_a8af
}

#[inline]
pub unsafe fn __libcpp_allocate_af5e(__n: __element_count, __align: usize) -> *mut __tree_node_d861 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d861>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d861;
    }
    rt::operator_new(size) as *mut __tree_node_d861
}

#[inline]
pub unsafe fn __libcpp_allocate_76d1(__n: __element_count, __align: usize) -> *mut __tree_node_c7d7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c7d7>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c7d7;
    }
    rt::operator_new(size) as *mut __tree_node_c7d7
}

#[inline]
pub unsafe fn __libcpp_allocate_998f(__n: __element_count, __align: usize) -> *mut __tree_node_087f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_087f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_087f;
    }
    rt::operator_new(size) as *mut __tree_node_087f
}

#[inline]
pub unsafe fn __libcpp_allocate_659f(__n: __element_count, __align: usize) -> *mut __tree_node_154f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_154f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_154f;
    }
    rt::operator_new(size) as *mut __tree_node_154f
}

#[inline]
pub unsafe fn __libcpp_allocate_dbad(__n: __element_count, __align: usize) -> *mut __tree_node_ebfa {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ebfa>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_ebfa;
    }
    rt::operator_new(size) as *mut __tree_node_ebfa
}

#[inline]
pub unsafe fn __libcpp_allocate_664f(__n: __element_count, __align: usize) -> *mut __tree_node_db3d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_db3d>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_db3d;
    }
    rt::operator_new(size) as *mut __tree_node_db3d
}

#[inline]
pub unsafe fn __libcpp_allocate_ca02(__n: __element_count, __align: usize) -> *mut __tree_node_81d5 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_81d5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_81d5;
    }
    rt::operator_new(size) as *mut __tree_node_81d5
}

#[inline]
pub unsafe fn __libcpp_allocate_a9cd(__n: __element_count, __align: usize) -> *mut __tree_node_327a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_327a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_327a;
    }
    rt::operator_new(size) as *mut __tree_node_327a
}

#[inline]
pub unsafe fn __libcpp_allocate_ac3e(__n: __element_count, __align: usize) -> *mut __tree_node_4225 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4225>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_4225;
    }
    rt::operator_new(size) as *mut __tree_node_4225
}

#[inline]
pub unsafe fn __libcpp_allocate_30b1(__n: __element_count, __align: usize) -> *mut __tree_node_c5c5 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c5c5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c5c5;
    }
    rt::operator_new(size) as *mut __tree_node_c5c5
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_string_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_string_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_CppInclude_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_CppInclude_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_CppInclude_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_CppInclude_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_CppInclude_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_SourceId_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_SourceId_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_SourceId_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_SourceId_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_SourceId_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_optional_const_Type_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut optional_const_Type_ptr {
    let size: usize = __n.wrapping_mul(size_of::<optional_const_Type_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut optional_const_Type_ptr;
    }
    rt::operator_new(size) as *mut optional_const_Type_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_64f8(__n: __element_count, __align: usize) -> *mut pair_61bd {
    let size: usize = __n.wrapping_mul(size_of::<pair_61bd>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_61bd;
    }
    rt::operator_new(size) as *mut pair_61bd
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_string(__n: __element_count, __align: usize) -> *mut pair_string_string {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_string;
    }
    rt::operator_new(size) as *mut pair_string_string
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_JsonValue(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_JsonValue {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_JsonValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_JsonValue;
    }
    rt::operator_new(size) as *mut pair_string_JsonValue
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_GenericCallable_ptr_string(
    __n: __element_count,
    __align: usize,
) -> *mut pair_GenericCallable_ptr_string {
    let size: usize = __n.wrapping_mul(size_of::<pair_GenericCallable_ptr_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_GenericCallable_ptr_string;
    }
    rt::operator_new(size) as *mut pair_GenericCallable_ptr_string
}

#[inline]
pub unsafe fn __libcpp_allocate_a63c(__n: __element_count, __align: usize) -> *mut pair_SourcePosition_SourcePosition {
    let size: usize = __n.wrapping_mul(size_of::<pair_SourcePosition_SourcePosition>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_SourcePosition_SourcePosition;
    }
    rt::operator_new(size) as *mut pair_SourcePosition_SourcePosition
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_TorqueMacro_ptr_SourceId(
    __n: __element_count,
    __align: usize,
) -> *mut pair_TorqueMacro_ptr_SourceId {
    let size: usize = __n.wrapping_mul(size_of::<pair_TorqueMacro_ptr_SourceId>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_TorqueMacro_ptr_SourceId;
    }
    rt::operator_new(size) as *mut pair_TorqueMacro_ptr_SourceId
}

#[inline]
pub unsafe fn __libcpp_allocate_string_ptr(__n: __element_count, __align: usize) -> *mut *mut string {
    let size: usize = __n.wrapping_mul(size_of::<*mut string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut string;
    }
    rt::operator_new(size) as *mut *mut string
}

#[inline]
pub unsafe fn __libcpp_allocate_string(__n: __element_count, __align: usize) -> *mut string {
    let size: usize = __n.wrapping_mul(size_of::<string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut string;
    }
    rt::operator_new(size) as *mut string
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_InstanceTypeTree(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_InstanceTypeTree {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InstanceTypeTree>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_InstanceTypeTree;
    }
    rt::operator_new(size) as *mut unique_ptr_InstanceTypeTree
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_AggregateType(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_AggregateType {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AggregateType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_AggregateType;
    }
    rt::operator_new(size) as *mut unique_ptr_AggregateType
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_AstNode(__n: __element_count, __align: usize) -> *mut unique_ptr_AstNode {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AstNode>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_AstNode;
    }
    rt::operator_new(size) as *mut unique_ptr_AstNode
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Binding_LocalLabel(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Binding_LocalLabel {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Binding_LocalLabel>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Binding_LocalLabel;
    }
    rt::operator_new(size) as *mut unique_ptr_Binding_LocalLabel
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Binding_LocalValue(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Binding_LocalValue {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Binding_LocalValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Binding_LocalValue;
    }
    rt::operator_new(size) as *mut unique_ptr_Binding_LocalValue
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_BitFieldStructType(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_BitFieldStructType {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BitFieldStructType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_BitFieldStructType;
    }
    rt::operator_new(size) as *mut unique_ptr_BitFieldStructType
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Declarable(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Declarable {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Declarable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Declarable;
    }
    rt::operator_new(size) as *mut unique_ptr_Declarable
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Namespace(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Namespace {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Namespace>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Namespace;
    }
    rt::operator_new(size) as *mut unique_ptr_Namespace
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Rule(__n: __element_count, __align: usize) -> *mut unique_ptr_Rule {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Rule>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Rule;
    }
    rt::operator_new(size) as *mut unique_ptr_Rule
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Symbol(__n: __element_count, __align: usize) -> *mut unique_ptr_Symbol {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Symbol>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Symbol;
    }
    rt::operator_new(size) as *mut unique_ptr_Symbol
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Type(__n: __element_count, __align: usize) -> *mut unique_ptr_Type {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Type>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Type;
    }
    rt::operator_new(size) as *mut unique_ptr_Type
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_string(__n: __element_count, __align: usize) -> *mut vector_string {
    let size: usize = __n.wrapping_mul(size_of::<vector_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_string;
    }
    rt::operator_new(size) as *mut vector_string
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Declaration_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut vector_Declaration_ptr {
    let size: usize = __n.wrapping_mul(size_of::<vector_Declaration_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_Declaration_ptr;
    }
    rt::operator_new(size) as *mut vector_Declaration_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_usize(__n: __element_count, __align: usize) -> *mut usize {
    let size: usize = __n.wrapping_mul(size_of::<usize>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut usize;
    }
    rt::operator_new(size) as *mut usize
}

#[inline]
pub unsafe fn __libcpp_allocate_Annotation(__n: __element_count, __align: usize) -> *mut Annotation {
    let size: usize = __n.wrapping_mul(size_of::<Annotation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Annotation;
    }
    rt::operator_new(size) as *mut Annotation
}

#[inline]
pub unsafe fn __libcpp_allocate_Binding_LocalLabel_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut Binding_LocalLabel {
    let size: usize = __n.wrapping_mul(size_of::<*mut Binding_LocalLabel>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Binding_LocalLabel;
    }
    rt::operator_new(size) as *mut *mut Binding_LocalLabel
}

#[inline]
pub unsafe fn __libcpp_allocate_BitField(__n: __element_count, __align: usize) -> *mut BitField {
    let size: usize = __n.wrapping_mul(size_of::<BitField>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BitField;
    }
    rt::operator_new(size) as *mut BitField
}

#[inline]
pub unsafe fn __libcpp_allocate_BitFieldDeclaration(__n: __element_count, __align: usize) -> *mut BitFieldDeclaration {
    let size: usize = __n.wrapping_mul(size_of::<BitFieldDeclaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BitFieldDeclaration;
    }
    rt::operator_new(size) as *mut BitFieldDeclaration
}

#[inline]
pub unsafe fn __libcpp_allocate_Block_ptr_ptr(__n: __element_count, __align: usize) -> *mut *mut *mut Block {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Block>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut Block;
    }
    rt::operator_new(size) as *mut *mut *mut Block
}

#[inline]
pub unsafe fn __libcpp_allocate_Block_ptr(__n: __element_count, __align: usize) -> *mut *mut Block {
    let size: usize = __n.wrapping_mul(size_of::<*mut Block>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Block;
    }
    rt::operator_new(size) as *mut *mut Block
}

#[inline]
pub unsafe fn __libcpp_allocate_Builtin_ptr(__n: __element_count, __align: usize) -> *mut *mut Builtin {
    let size: usize = __n.wrapping_mul(size_of::<*mut Builtin>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Builtin;
    }
    rt::operator_new(size) as *mut *mut Builtin
}

#[inline]
pub unsafe fn __libcpp_allocate_ClassFieldExpression(
    __n: __element_count,
    __align: usize,
) -> *mut ClassFieldExpression {
    let size: usize = __n.wrapping_mul(size_of::<ClassFieldExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ClassFieldExpression;
    }
    rt::operator_new(size) as *mut ClassFieldExpression
}

#[inline]
pub unsafe fn __libcpp_allocate_ConditionalAnnotation(
    __n: __element_count,
    __align: usize,
) -> *mut ConditionalAnnotation {
    let size: usize = __n.wrapping_mul(size_of::<ConditionalAnnotation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ConditionalAnnotation;
    }
    rt::operator_new(size) as *mut ConditionalAnnotation
}

#[inline]
pub unsafe fn __libcpp_allocate_Declarable_ptr(__n: __element_count, __align: usize) -> *mut *mut Declarable {
    let size: usize = __n.wrapping_mul(size_of::<*mut Declarable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Declarable;
    }
    rt::operator_new(size) as *mut *mut Declarable
}

#[inline]
pub unsafe fn __libcpp_allocate_Declaration_ptr(__n: __element_count, __align: usize) -> *mut *mut Declaration {
    let size: usize = __n.wrapping_mul(size_of::<*mut Declaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Declaration;
    }
    rt::operator_new(size) as *mut *mut Declaration
}

#[inline]
pub unsafe fn __libcpp_allocate_DefinitionLocation(__n: __element_count, __align: usize) -> *mut DefinitionLocation {
    let size: usize = __n.wrapping_mul(size_of::<DefinitionLocation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DefinitionLocation;
    }
    rt::operator_new(size) as *mut DefinitionLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_Entry(__n: __element_count, __align: usize) -> *mut EnumDescription_Entry {
    let size: usize = __n.wrapping_mul(size_of::<EnumDescription_Entry>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EnumDescription_Entry;
    }
    rt::operator_new(size) as *mut EnumDescription_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_EnumDescription(__n: __element_count, __align: usize) -> *mut EnumDescription {
    let size: usize = __n.wrapping_mul(size_of::<EnumDescription>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EnumDescription;
    }
    rt::operator_new(size) as *mut EnumDescription
}

#[inline]
pub unsafe fn __libcpp_allocate_EnumEntry(__n: __element_count, __align: usize) -> *mut EnumEntry {
    let size: usize = __n.wrapping_mul(size_of::<EnumEntry>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EnumEntry;
    }
    rt::operator_new(size) as *mut EnumEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_Expression_ptr(__n: __element_count, __align: usize) -> *mut *mut Expression {
    let size: usize = __n.wrapping_mul(size_of::<*mut Expression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Expression;
    }
    rt::operator_new(size) as *mut *mut Expression
}

#[inline]
pub unsafe fn __libcpp_allocate_Field(__n: __element_count, __align: usize) -> *mut Field {
    let size: usize = __n.wrapping_mul(size_of::<Field>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Field;
    }
    rt::operator_new(size) as *mut Field
}

#[inline]
pub unsafe fn __libcpp_allocate_GenericCallable_ptr(__n: __element_count, __align: usize) -> *mut *mut GenericCallable {
    let size: usize = __n.wrapping_mul(size_of::<*mut GenericCallable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut GenericCallable;
    }
    rt::operator_new(size) as *mut *mut GenericCallable
}

#[inline]
pub unsafe fn __libcpp_allocate_GenericParameter(__n: __element_count, __align: usize) -> *mut GenericParameter {
    let size: usize = __n.wrapping_mul(size_of::<GenericParameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GenericParameter;
    }
    rt::operator_new(size) as *mut GenericParameter
}

#[inline]
pub unsafe fn __libcpp_allocate_GenericType_ptr(__n: __element_count, __align: usize) -> *mut *mut GenericType {
    let size: usize = __n.wrapping_mul(size_of::<*mut GenericType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut GenericType;
    }
    rt::operator_new(size) as *mut *mut GenericType
}

#[inline]
pub unsafe fn __libcpp_allocate_KytheInlineMetadata(
    __n: __element_count,
    __align: usize,
) -> *mut GlobalContext_KytheInlineMetadata {
    let size: usize = __n.wrapping_mul(size_of::<GlobalContext_KytheInlineMetadata>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GlobalContext_KytheInlineMetadata;
    }
    rt::operator_new(size) as *mut GlobalContext_KytheInlineMetadata
}

#[inline]
pub unsafe fn __libcpp_allocate_Identifier_ptr(__n: __element_count, __align: usize) -> *mut *mut Identifier {
    let size: usize = __n.wrapping_mul(size_of::<*mut Identifier>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Identifier;
    }
    rt::operator_new(size) as *mut *mut Identifier
}

#[inline]
pub unsafe fn __libcpp_allocate_Instruction(__n: __element_count, __align: usize) -> *mut Instruction {
    let size: usize = __n.wrapping_mul(size_of::<Instruction>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Instruction;
    }
    rt::operator_new(size) as *mut Instruction
}

#[inline]
pub unsafe fn __libcpp_allocate_Item(__n: __element_count, __align: usize) -> *mut Item {
    let size: usize = __n.wrapping_mul(size_of::<Item>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Item;
    }
    rt::operator_new(size) as *mut Item
}

#[inline]
pub unsafe fn __libcpp_allocate_LabelAndTypes(__n: __element_count, __align: usize) -> *mut LabelAndTypes {
    let size: usize = __n.wrapping_mul(size_of::<LabelAndTypes>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LabelAndTypes;
    }
    rt::operator_new(size) as *mut LabelAndTypes
}

#[inline]
pub unsafe fn __libcpp_allocate_LabelDeclaration(__n: __element_count, __align: usize) -> *mut LabelDeclaration {
    let size: usize = __n.wrapping_mul(size_of::<LabelDeclaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LabelDeclaration;
    }
    rt::operator_new(size) as *mut LabelDeclaration
}

#[inline]
pub unsafe fn __libcpp_allocate_Macro_ptr(__n: __element_count, __align: usize) -> *mut *mut Macro {
    let size: usize = __n.wrapping_mul(size_of::<*mut Macro>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Macro;
    }
    rt::operator_new(size) as *mut *mut Macro
}

#[inline]
pub unsafe fn __libcpp_allocate_MatchedInput(__n: __element_count, __align: usize) -> *mut MatchedInput {
    let size: usize = __n.wrapping_mul(size_of::<MatchedInput>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MatchedInput;
    }
    rt::operator_new(size) as *mut MatchedInput
}

#[inline]
pub unsafe fn __libcpp_allocate_Method_ptr(__n: __element_count, __align: usize) -> *mut *mut Method {
    let size: usize = __n.wrapping_mul(size_of::<*mut Method>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Method;
    }
    rt::operator_new(size) as *mut *mut Method
}

#[inline]
pub unsafe fn __libcpp_allocate_NameAndExpression(__n: __element_count, __align: usize) -> *mut NameAndExpression {
    let size: usize = __n.wrapping_mul(size_of::<NameAndExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NameAndExpression;
    }
    rt::operator_new(size) as *mut NameAndExpression
}

#[inline]
pub unsafe fn __libcpp_allocate_NameAndTypeExpression(
    __n: __element_count,
    __align: usize,
) -> *mut NameAndTypeExpression {
    let size: usize = __n.wrapping_mul(size_of::<NameAndTypeExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NameAndTypeExpression;
    }
    rt::operator_new(size) as *mut NameAndTypeExpression
}

#[inline]
pub unsafe fn __libcpp_allocate_Namespace_ptr(__n: __element_count, __align: usize) -> *mut *mut Namespace {
    let size: usize = __n.wrapping_mul(size_of::<*mut Namespace>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Namespace;
    }
    rt::operator_new(size) as *mut *mut Namespace
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectSlotKind(__n: __element_count, __align: usize) -> *mut ObjectSlotKind {
    let size: usize = __n.wrapping_mul(size_of::<ObjectSlotKind>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ObjectSlotKind;
    }
    rt::operator_new(size) as *mut ObjectSlotKind
}

#[inline]
pub unsafe fn __libcpp_allocate_ParseResult(__n: __element_count, __align: usize) -> *mut ParseResult {
    let size: usize = __n.wrapping_mul(size_of::<ParseResult>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParseResult;
    }
    rt::operator_new(size) as *mut ParseResult
}

#[inline]
pub unsafe fn __libcpp_allocate_RuntimeFunction_ptr(__n: __element_count, __align: usize) -> *mut *mut RuntimeFunction {
    let size: usize = __n.wrapping_mul(size_of::<*mut RuntimeFunction>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut RuntimeFunction;
    }
    rt::operator_new(size) as *mut *mut RuntimeFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_Signature(__n: __element_count, __align: usize) -> *mut Signature {
    let size: usize = __n.wrapping_mul(size_of::<Signature>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Signature;
    }
    rt::operator_new(size) as *mut Signature
}

#[inline]
pub unsafe fn __libcpp_allocate_SourceId(__n: __element_count, __align: usize) -> *mut SourceId {
    let size: usize = __n.wrapping_mul(size_of::<SourceId>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourceId;
    }
    rt::operator_new(size) as *mut SourceId
}

#[inline]
pub unsafe fn __libcpp_allocate_SourcePosition(__n: __element_count, __align: usize) -> *mut SourcePosition {
    let size: usize = __n.wrapping_mul(size_of::<SourcePosition>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourcePosition;
    }
    rt::operator_new(size) as *mut SourcePosition
}

#[inline]
pub unsafe fn __libcpp_allocate_Statement_ptr(__n: __element_count, __align: usize) -> *mut *mut Statement {
    let size: usize = __n.wrapping_mul(size_of::<*mut Statement>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Statement;
    }
    rt::operator_new(size) as *mut *mut Statement
}

#[inline]
pub unsafe fn __libcpp_allocate_StructFieldExpression(
    __n: __element_count,
    __align: usize,
) -> *mut StructFieldExpression {
    let size: usize = __n.wrapping_mul(size_of::<StructFieldExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StructFieldExpression;
    }
    rt::operator_new(size) as *mut StructFieldExpression
}

#[inline]
pub unsafe fn __libcpp_allocate_Symbol_ptr(__n: __element_count, __align: usize) -> *mut *mut Symbol {
    let size: usize = __n.wrapping_mul(size_of::<*mut Symbol>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Symbol;
    }
    rt::operator_new(size) as *mut *mut Symbol
}

#[inline]
pub unsafe fn __libcpp_allocate_TorqueMessage(__n: __element_count, __align: usize) -> *mut TorqueMessage {
    let size: usize = __n.wrapping_mul(size_of::<TorqueMessage>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TorqueMessage;
    }
    rt::operator_new(size) as *mut TorqueMessage
}

#[inline]
pub unsafe fn __libcpp_allocate_TryHandler_ptr(__n: __element_count, __align: usize) -> *mut *mut TryHandler {
    let size: usize = __n.wrapping_mul(size_of::<*mut TryHandler>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TryHandler;
    }
    rt::operator_new(size) as *mut *mut TryHandler
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeAlias_ptr(__n: __element_count, __align: usize) -> *mut *mut TypeAlias {
    let size: usize = __n.wrapping_mul(size_of::<*mut TypeAlias>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TypeAlias;
    }
    rt::operator_new(size) as *mut *mut TypeAlias
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeChecker(__n: __element_count, __align: usize) -> *mut TypeChecker {
    let size: usize = __n.wrapping_mul(size_of::<TypeChecker>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypeChecker;
    }
    rt::operator_new(size) as *mut TypeChecker
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeConstraint(__n: __element_count, __align: usize) -> *mut TypeConstraint {
    let size: usize = __n.wrapping_mul(size_of::<TypeConstraint>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypeConstraint;
    }
    rt::operator_new(size) as *mut TypeConstraint
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeExpression_ptr(__n: __element_count, __align: usize) -> *mut *mut TypeExpression {
    let size: usize = __n.wrapping_mul(size_of::<*mut TypeExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TypeExpression;
    }
    rt::operator_new(size) as *mut *mut TypeExpression
}

#[inline]
pub unsafe fn __libcpp_allocate_TypeswitchCase(__n: __element_count, __align: usize) -> *mut TypeswitchCase {
    let size: usize = __n.wrapping_mul(size_of::<TypeswitchCase>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypeswitchCase;
    }
    rt::operator_new(size) as *mut TypeswitchCase
}

#[inline]
pub unsafe fn __libcpp_allocate_Value_ptr(__n: __element_count, __align: usize) -> *mut *mut Value {
    let size: usize = __n.wrapping_mul(size_of::<*mut Value>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Value;
    }
    rt::operator_new(size) as *mut *mut Value
}

#[inline]
pub unsafe fn __libcpp_allocate_VisitResult(__n: __element_count, __align: usize) -> *mut VisitResult {
    let size: usize = __n.wrapping_mul(size_of::<VisitResult>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut VisitResult;
    }
    rt::operator_new(size) as *mut VisitResult
}

#[inline]
pub unsafe fn __libcpp_allocate_Parameter(__n: __element_count, __align: usize) -> *mut Function_Parameter {
    let size: usize = __n.wrapping_mul(size_of::<Function_Parameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Function_Parameter;
    }
    rt::operator_new(size) as *mut Function_Parameter
}

#[inline]
pub unsafe fn __libcpp_allocate_TemplateParameter(__n: __element_count, __align: usize) -> *mut TemplateParameter {
    let size: usize = __n.wrapping_mul(size_of::<TemplateParameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TemplateParameter;
    }
    rt::operator_new(size) as *mut TemplateParameter
}

#[inline]
pub unsafe fn __libcpp_allocate_JsonValue(__n: __element_count, __align: usize) -> *mut JsonValue {
    let size: usize = __n.wrapping_mul(size_of::<JsonValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsonValue;
    }
    rt::operator_new(size) as *mut JsonValue
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_JsonObject_ptr(
    __ptr: *mut *const JsonObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const JsonObject>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_AggregateType_ptr(
    __ptr: *mut *const AggregateType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const AggregateType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_BuiltinPointerType_ptr(
    __ptr: *mut *const BuiltinPointerType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const BuiltinPointerType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_ClassType_ptr(
    __ptr: *mut *const ClassType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const ClassType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_ExternMacro_ptr(
    __ptr: *mut *const ExternMacro,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const ExternMacro>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Item_ptr(__ptr: *mut *const Item, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const Item>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Type_ptr(__ptr: *mut *const Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const Type>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d797(
    __ptr: *mut __hash_node_const_ClassType_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_ClassType_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c4ca(
    __ptr: *mut __hash_node_const_Macro_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Macro_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3205(__ptr: *mut __hash_node_2dd3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2dd3>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_32d4(__ptr: *mut __hash_node_3120, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3120>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4343(__ptr: *mut __hash_node_f7c6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f7c6>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3e84(__ptr: *mut __hash_node_ed6e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_ed6e>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ec0d(__ptr: *mut __hash_node_0053, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0053>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ae49(__ptr: *mut __hash_node_0f90, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0f90>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4825(__ptr: *mut __hash_node_0dda, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0dda>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_93f7(__ptr: *mut __hash_node_8859, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8859>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c89d(__ptr: *mut __hash_node_8139, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_8139>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_967a(__ptr: *mut __hash_node_d4ca, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_d4ca>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7485(__ptr: *mut __hash_node_5ff8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5ff8>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_10c4(__ptr: *mut __hash_node_57fd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_57fd>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4b7d(__ptr: *mut __hash_node_0906, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0906>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4502(__ptr: *mut __hash_node_30c1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_30c1>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_Block_ptr_void_ptr(
    __ptr: *mut __hash_node_Block_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Block_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f87e(
    __ptr: *mut __hash_node_BuiltinPointerType_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_BuiltinPointerType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_UnionType_void_ptr(
    __ptr: *mut __hash_node_UnionType_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_UnionType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ffa(__ptr: *mut *mut __hash_node_base_e817, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_e817>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1ea9(__ptr: *mut *mut __hash_node_base_6e6e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6e6e>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_749b(__ptr: *mut *mut __hash_node_base_deba, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_deba>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3c58(__ptr: *mut *mut __hash_node_base_afdb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_afdb>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7fd2(__ptr: *mut *mut __hash_node_base_3f9f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_3f9f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_115d(__ptr: *mut *mut __hash_node_base_d0b8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d0b8>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_105b(__ptr: *mut *mut __hash_node_base_92e5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_92e5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7d70(__ptr: *mut *mut __hash_node_base_8b6f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8b6f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_827b(__ptr: *mut *mut __hash_node_base_5ed9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5ed9>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c832(__ptr: *mut *mut __hash_node_base_0385, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0385>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_35c6(__ptr: *mut *mut __hash_node_base_57c6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_57c6>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_993d(__ptr: *mut *mut __hash_node_base_1db0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1db0>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_91af(__ptr: *mut *mut __hash_node_base_5e66, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e66>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3222(__ptr: *mut *mut __hash_node_base_b6af, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b6af>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bce8(__ptr: *mut *mut __hash_node_base_c57a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_c57a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_75c8(__ptr: *mut *mut __hash_node_base_f157, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f157>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ce72(__ptr: *mut *mut __hash_node_base_9947, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9947>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_da1c(__ptr: *mut *mut __hash_node_base_889a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_889a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9e89(__ptr: *mut *mut __hash_node_base_d60a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d60a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_Block_void_ptr(
    __ptr: *mut __list_node_Block_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_Block_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca40(__ptr: *mut __shared_ptr_emplace_ca6a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ca6a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2cba(
    __ptr: *mut __tree_node_const_Item_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_Item_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1ff5(
    __ptr: *mut __tree_node_const_Type_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_Type_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7636(
    __ptr: *mut __tree_node___value_type_fn_Symbol_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_fn_Symbol_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_86ca(__ptr: *mut __tree_node_626b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_626b>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e965(__ptr: *mut __tree_node_f607, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f607>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a0df(__ptr: *mut __tree_node_dac4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dac4>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c07e(__ptr: *mut __tree_node_e233, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e233>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7321(__ptr: *mut __tree_node_9539, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_9539>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cfc5(__ptr: *mut __tree_node_e12c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e12c>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2f86(__ptr: *mut __tree_node_ef39, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ef39>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc62(__ptr: *mut __tree_node_0a9b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0a9b>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_36d3(__ptr: *mut __tree_node_5506, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5506>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e879(__ptr: *mut __tree_node_c194, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c194>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2f20(__ptr: *mut __tree_node_0463, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0463>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c6c1(__ptr: *mut __tree_node_6fc0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6fc0>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b81c(__ptr: *mut __tree_node_a8af, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a8af>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c4e5(__ptr: *mut __tree_node_d861, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d861>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ba82(__ptr: *mut __tree_node_c7d7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c7d7>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3b7b(__ptr: *mut __tree_node_087f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_087f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3275(__ptr: *mut __tree_node_154f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_154f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9868(__ptr: *mut __tree_node_ebfa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ebfa>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2800(__ptr: *mut __tree_node_db3d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_db3d>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_22f2(__ptr: *mut __tree_node_81d5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_81d5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3d7c(__ptr: *mut __tree_node_327a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_327a>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6e9a(__ptr: *mut __tree_node_4225, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4225>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d73d(__ptr: *mut __tree_node_c5c5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c5c5>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_CppInclude_void_ptr(
    __ptr: *mut __tree_node_CppInclude_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_CppInclude_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_SourceId_void_ptr(
    __ptr: *mut __tree_node_SourceId_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_SourceId_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_44ea(
    __ptr: *mut __tree_node_SourcePosition_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_SourcePosition_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_optional_const_Type_ptr(
    __ptr: *mut optional_const_Type_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<optional_const_Type_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_31cd(__ptr: *mut pair_61bd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_61bd>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_JsonValue(
    __ptr: *mut pair_string_JsonValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_JsonValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_GenericCallable_ptr_string(
    __ptr: *mut pair_GenericCallable_ptr_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_GenericCallable_ptr_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e2b4(
    __ptr: *mut pair_SourcePosition_SourcePosition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_SourcePosition_SourcePosition>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_TorqueMacro_ptr_SourceId(
    __ptr: *mut pair_TorqueMacro_ptr_SourceId,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_TorqueMacro_ptr_SourceId>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_InstanceTypeTree(
    __ptr: *mut unique_ptr_InstanceTypeTree,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InstanceTypeTree>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_AggregateType(
    __ptr: *mut unique_ptr_AggregateType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AggregateType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_AstNode(
    __ptr: *mut unique_ptr_AstNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_AstNode>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Binding_LocalLabel(
    __ptr: *mut unique_ptr_Binding_LocalLabel,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Binding_LocalLabel>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Binding_LocalValue(
    __ptr: *mut unique_ptr_Binding_LocalValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Binding_LocalValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_BitFieldStructType(
    __ptr: *mut unique_ptr_BitFieldStructType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_BitFieldStructType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Declarable(
    __ptr: *mut unique_ptr_Declarable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Declarable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Namespace(
    __ptr: *mut unique_ptr_Namespace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Namespace>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Rule(__ptr: *mut unique_ptr_Rule, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Rule>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Symbol(
    __ptr: *mut unique_ptr_Symbol,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Symbol>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Type(__ptr: *mut unique_ptr_Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Type>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_string(__ptr: *mut vector_string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Declaration_ptr(
    __ptr: *mut vector_Declaration_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Declaration_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Annotation(__ptr: *mut Annotation, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Annotation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Binding_LocalLabel_ptr(
    __ptr: *mut *mut Binding_LocalLabel,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Binding_LocalLabel>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BitField(__ptr: *mut BitField, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BitField>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BitFieldDeclaration(
    __ptr: *mut BitFieldDeclaration,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BitFieldDeclaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Block_ptr_ptr(__ptr: *mut *mut *mut Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Block>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Block_ptr(__ptr: *mut *mut Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Block>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Builtin_ptr(__ptr: *mut *mut Builtin, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Builtin>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ClassFieldExpression(
    __ptr: *mut ClassFieldExpression,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ClassFieldExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ConditionalAnnotation(
    __ptr: *mut ConditionalAnnotation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ConditionalAnnotation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Declarable_ptr(__ptr: *mut *mut Declarable, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Declarable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Declaration_ptr(__ptr: *mut *mut Declaration, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Declaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DefinitionLocation(
    __ptr: *mut DefinitionLocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DefinitionLocation>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Entry(__ptr: *mut EnumDescription_Entry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EnumDescription_Entry>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EnumDescription(__ptr: *mut EnumDescription, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EnumDescription>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EnumEntry(__ptr: *mut EnumEntry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EnumEntry>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Expression_ptr(__ptr: *mut *mut Expression, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Expression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Field(__ptr: *mut Field, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Field>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenericCallable_ptr(
    __ptr: *mut *mut GenericCallable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut GenericCallable>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenericParameter(__ptr: *mut GenericParameter, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<GenericParameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenericType_ptr(__ptr: *mut *mut GenericType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut GenericType>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_KytheInlineMetadata(
    __ptr: *mut GlobalContext_KytheInlineMetadata,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GlobalContext_KytheInlineMetadata>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Identifier_ptr(__ptr: *mut *mut Identifier, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Identifier>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Instruction(__ptr: *mut Instruction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Instruction>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Item(__ptr: *mut Item, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Item>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LabelAndTypes(__ptr: *mut LabelAndTypes, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LabelAndTypes>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LabelDeclaration(__ptr: *mut LabelDeclaration, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LabelDeclaration>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Macro_ptr(__ptr: *mut *mut Macro, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Macro>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MatchedInput(__ptr: *mut MatchedInput, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MatchedInput>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Method_ptr(__ptr: *mut *mut Method, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Method>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NameAndExpression(
    __ptr: *mut NameAndExpression,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<NameAndExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NameAndTypeExpression(
    __ptr: *mut NameAndTypeExpression,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<NameAndTypeExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Namespace_ptr(__ptr: *mut *mut Namespace, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Namespace>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectSlotKind(__ptr: *mut ObjectSlotKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ObjectSlotKind>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ParseResult(__ptr: *mut ParseResult, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ParseResult>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RuntimeFunction_ptr(
    __ptr: *mut *mut RuntimeFunction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut RuntimeFunction>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Signature(__ptr: *mut Signature, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Signature>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourceId(__ptr: *mut SourceId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourceId>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourcePosition(__ptr: *mut SourcePosition, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourcePosition>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Statement_ptr(__ptr: *mut *mut Statement, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Statement>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StructFieldExpression(
    __ptr: *mut StructFieldExpression,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<StructFieldExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Symbol_ptr(__ptr: *mut *mut Symbol, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Symbol>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TorqueMessage(__ptr: *mut TorqueMessage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TorqueMessage>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TryHandler_ptr(__ptr: *mut *mut TryHandler, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TryHandler>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeAlias_ptr(__ptr: *mut *mut TypeAlias, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TypeAlias>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeChecker(__ptr: *mut TypeChecker, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypeChecker>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeConstraint(__ptr: *mut TypeConstraint, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypeConstraint>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeExpression_ptr(
    __ptr: *mut *mut TypeExpression,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TypeExpression>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypeswitchCase(__ptr: *mut TypeswitchCase, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypeswitchCase>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Value_ptr(__ptr: *mut *mut Value, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Value>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_VisitResult(__ptr: *mut VisitResult, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<VisitResult>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Parameter(__ptr: *mut Function_Parameter, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Function_Parameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TemplateParameter(
    __ptr: *mut TemplateParameter,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TemplateParameter>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JsonValue(__ptr: *mut JsonValue, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<JsonValue>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_const_ExternMacro_ptr(__ptr: *mut *const ExternMacro, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
