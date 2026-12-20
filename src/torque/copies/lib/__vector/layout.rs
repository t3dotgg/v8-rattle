//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__memory::allocator::{allocator_pair_string_string, allocator_string, allocator_usize};
use crate::lib::__split_buffer::{
    __split_buffer_511f, __split_buffer_size_layout_9e88, __split_buffer_size_layout_a64d,
    __split_buffer_size_layout_fe78, __split_buffer_string_a8b6, __split_buffer_usize_3b9e,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::layout::{
    __vector_layout_3c0c, __vector_layout_string_allocator_string, __vector_layout_usize_allocator_usize,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_6962, allocator_Annotation, allocator_Binding_LocalLabel_ptr, allocator_BitField,
    allocator_BitFieldDeclaration, allocator_Block_ptr, allocator_Builtin_ptr, allocator_ClassFieldExpression,
    allocator_ConditionalAnnotation, allocator_Declarable_ptr, allocator_Declaration_ptr, allocator_DefinitionLocation,
    allocator_Entry, allocator_EnumDescription, allocator_EnumEntry, allocator_Expression_ptr, allocator_Field,
    allocator_GenericCallable_ptr, allocator_GenericParameter, allocator_GenericType_ptr, allocator_Identifier_ptr,
    allocator_Instruction, allocator_Item, allocator_JsonValue, allocator_KytheInlineMetadata, allocator_LabelAndTypes,
    allocator_LabelDeclaration, allocator_Macro_ptr, allocator_MatchedInput, allocator_Method_ptr,
    allocator_NameAndExpression, allocator_NameAndTypeExpression, allocator_Namespace_ptr, allocator_ObjectSlotKind,
    allocator_Parameter, allocator_ParseResult, allocator_RuntimeFunction_ptr, allocator_Signature, allocator_SourceId,
    allocator_SourcePosition, allocator_Statement_ptr, allocator_StructFieldExpression, allocator_Symbol_ptr,
    allocator_TemplateParameter, allocator_TorqueMessage, allocator_TryHandler_ptr, allocator_TypeAlias_ptr,
    allocator_TypeChecker, allocator_TypeConstraint, allocator_TypeExpression_ptr, allocator_TypeswitchCase,
    allocator_Value_ptr, allocator_VisitResult, allocator_const_AggregateType_ptr,
    allocator_const_BuiltinPointerType_ptr, allocator_const_ClassType_ptr, allocator_const_ExternMacro_ptr,
    allocator_const_Item_ptr, allocator_const_JsonObject_ptr, allocator_const_Type_ptr,
    allocator_optional_const_Type_ptr, allocator_pair_GenericCallable_ptr_string,
    allocator_pair_TorqueMacro_ptr_SourceId, allocator_pair_string_JsonValue, allocator_unique_ptr_AggregateType,
    allocator_unique_ptr_AstNode, allocator_unique_ptr_Binding_LocalLabel, allocator_unique_ptr_Binding_LocalValue,
    allocator_unique_ptr_BitFieldStructType, allocator_unique_ptr_Declarable, allocator_unique_ptr_InstanceTypeTree,
    allocator_unique_ptr_Namespace, allocator_unique_ptr_Rule, allocator_unique_ptr_Symbol, allocator_unique_ptr_Type,
    allocator_vector_Declaration_ptr, allocator_vector_string,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__split_buffer::{
    __split_buffer_02ac, __split_buffer_1500, __split_buffer_27db, __split_buffer_3112, __split_buffer_3559,
    __split_buffer_470d, __split_buffer_50fb, __split_buffer_6307, __split_buffer_7504, __split_buffer_78ca,
    __split_buffer_7f59, __split_buffer_85da, __split_buffer_8d80, __split_buffer_8e8b, __split_buffer_90b6,
    __split_buffer_9e25, __split_buffer_9f83, __split_buffer_Annotation_5436, __split_buffer_BitField_3401,
    __split_buffer_Block_ptr_8f05, __split_buffer_Builtin_ptr_f921, __split_buffer_Declarable_ptr_3431,
    __split_buffer_Declaration_ptr_b1fd, __split_buffer_Entry_fb97, __split_buffer_EnumDescription_4f31,
    __split_buffer_EnumEntry_2e1e, __split_buffer_Expression_ptr_a4b1, __split_buffer_Field_3beb,
    __split_buffer_GenericParameter_8df6, __split_buffer_GenericType_ptr_136b, __split_buffer_Identifier_ptr_2308,
    __split_buffer_Instruction_d9f4, __split_buffer_Item_f332, __split_buffer_JsonValue_5bd3,
    __split_buffer_LabelAndTypes_4671, __split_buffer_LabelDeclaration_a540, __split_buffer_Macro_ptr_5070,
    __split_buffer_MatchedInput_27e1, __split_buffer_Method_ptr_7350, __split_buffer_Namespace_ptr_85ed,
    __split_buffer_ObjectSlotKind_dde7, __split_buffer_Parameter_b8e8, __split_buffer_ParseResult_637d,
    __split_buffer_Signature_f588, __split_buffer_SourceId_3837, __split_buffer_SourcePosition_145a,
    __split_buffer_Statement_ptr_c2fa, __split_buffer_Symbol_ptr_6ea3, __split_buffer_TorqueMessage_2cca,
    __split_buffer_TryHandler_ptr_aa26, __split_buffer_TypeAlias_ptr_2a6e, __split_buffer_TypeChecker_c211,
    __split_buffer_TypeConstraint_c88a, __split_buffer_TypeswitchCase_dc56, __split_buffer_Value_ptr_3d50,
    __split_buffer_VisitResult_f7bc, __split_buffer_b0dd, __split_buffer_b98a, __split_buffer_bcac,
    __split_buffer_c51d, __split_buffer_c685, __split_buffer_c98e, __split_buffer_cc5b, __split_buffer_cdc8,
    __split_buffer_const_Item_ptr_caea, __split_buffer_const_Type_ptr_ef15, __split_buffer_d41d, __split_buffer_d972,
    __split_buffer_e553, __split_buffer_ebfd, __split_buffer_f366, __split_buffer_f4a4, __split_buffer_fbd9,
    __split_buffer_size_layout_0254, __split_buffer_size_layout_05c1, __split_buffer_size_layout_0e43,
    __split_buffer_size_layout_0eff, __split_buffer_size_layout_0fa1, __split_buffer_size_layout_1092,
    __split_buffer_size_layout_1150, __split_buffer_size_layout_1c0f, __split_buffer_size_layout_2232,
    __split_buffer_size_layout_269e, __split_buffer_size_layout_2ffe, __split_buffer_size_layout_3066,
    __split_buffer_size_layout_3087, __split_buffer_size_layout_3733, __split_buffer_size_layout_39a3,
    __split_buffer_size_layout_39ae, __split_buffer_size_layout_3a46, __split_buffer_size_layout_3f83,
    __split_buffer_size_layout_465a, __split_buffer_size_layout_47fb, __split_buffer_size_layout_5661,
    __split_buffer_size_layout_56bd, __split_buffer_size_layout_5860, __split_buffer_size_layout_5929,
    __split_buffer_size_layout_5ad0, __split_buffer_size_layout_5e94, __split_buffer_size_layout_5f2e,
    __split_buffer_size_layout_6196, __split_buffer_size_layout_6238, __split_buffer_size_layout_662f,
    __split_buffer_size_layout_6971, __split_buffer_size_layout_6b53, __split_buffer_size_layout_726a,
    __split_buffer_size_layout_76cd, __split_buffer_size_layout_776f, __split_buffer_size_layout_78c4,
    __split_buffer_size_layout_794c, __split_buffer_size_layout_7aaa, __split_buffer_size_layout_7ae8,
    __split_buffer_size_layout_7b2c, __split_buffer_size_layout_7fc1, __split_buffer_size_layout_81de,
    __split_buffer_size_layout_839c, __split_buffer_size_layout_84d2, __split_buffer_size_layout_84e5,
    __split_buffer_size_layout_8e14, __split_buffer_size_layout_93f9, __split_buffer_size_layout_97b6,
    __split_buffer_size_layout_9b46, __split_buffer_size_layout_9fdb, __split_buffer_size_layout_a00d,
    __split_buffer_size_layout_a633, __split_buffer_size_layout_ac24, __split_buffer_size_layout_b18e,
    __split_buffer_size_layout_b8d1, __split_buffer_size_layout_b95a, __split_buffer_size_layout_b980,
    __split_buffer_size_layout_bb55, __split_buffer_size_layout_c008, __split_buffer_size_layout_c04d,
    __split_buffer_size_layout_c292, __split_buffer_size_layout_c901, __split_buffer_size_layout_cafb,
    __split_buffer_size_layout_caff, __split_buffer_size_layout_ce14, __split_buffer_size_layout_d14c,
    __split_buffer_size_layout_d7f5, __split_buffer_size_layout_de63, __split_buffer_size_layout_e019,
    __split_buffer_size_layout_e353, __split_buffer_size_layout_e357, __split_buffer_size_layout_eb8b,
    __split_buffer_size_layout_ec21, __split_buffer_size_layout_f30a, __split_buffer_size_layout_f3d5,
    __split_buffer_size_layout_f717, __split_buffer_unique_ptr_Rule_0b9b, __split_buffer_unique_ptr_Type_f3a3,
    __split_buffer_vector_string_4db7,
};
use crate::src::torque::copies::lib::__utility::exchange::{
    __exchange_047c, __exchange_2c4e, __exchange_3017, __exchange_32ba, __exchange_4025, __exchange_7685,
    __exchange_8999, __exchange_8e1a, __exchange_9c23, __exchange_9d4c, __exchange_Annotation_ptr_mutrtcvoid,
    __exchange_Block_ptr_ptr_mutrtcvoid, __exchange_Declaration_ptr_ptr_mutrtcvoid, __exchange_Entry_ptr_mutrtcvoid,
    __exchange_EnumDescription_ptr_mutrtcvoid, __exchange_EnumEntry_ptr_mutrtcvoid,
    __exchange_Expression_ptr_ptr_mutrtcvoid, __exchange_GenericParameter_ptr_mutrtcvoid,
    __exchange_Identifier_ptr_ptr_mutrtcvoid, __exchange_JsonValue_ptr_mutrtcvoid,
    __exchange_LabelAndTypes_ptr_mutrtcvoid, __exchange_LabelDeclaration_ptr_mutrtcvoid,
    __exchange_Method_ptr_ptr_mutrtcvoid, __exchange_NameAndExpression_ptr_mutrtcvoid,
    __exchange_ParseResult_ptr_mutrtcvoid, __exchange_Statement_ptr_ptr_mutrtcvoid,
    __exchange_Symbol_ptr_ptr_mutrtcvoid, __exchange_TemplateParameter_ptr_mutrtcvoid,
    __exchange_TorqueMessage_ptr_mutrtcvoid, __exchange_TryHandler_ptr_ptr_mutrtcvoid,
    __exchange_TypeConstraint_ptr_mutrtcvoid, __exchange_Type_ptr_ptr_mutrtcvoid,
    __exchange_TypeswitchCase_ptr_mutrtcvoid, __exchange_VisitResult_ptr_mutrtcvoid, __exchange_a86d, __exchange_adaa,
    __exchange_afed, __exchange_b94a, __exchange_bdf3, __exchange_e61a, __exchange_f0dd,
    __exchange_string_ptr_mutrtcvoid, __exchange_unique_ptr_Type_ptr_mutrtcvoid, __exchange_usize_i32,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_GenericCallable_ptr_string, pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId,
    pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__utility::swap::{swap_Item_ptr, swap_usize};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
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
use crate::src::torque::torque_compiler::TorqueCompilationUnit;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
// layout.
//
// `std::vector` can be represented in a variety of ways. Each representation strongly influences
// the codegen when calling vector operations, which can significantly impact runtime performance
// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
// one can be active for an entire binary:
//
//   * pointer-based layout (stable ABI default)
//   * size-based layout (unstable ABI alternative)
//
// We describe these layouts below. All vector representations have a pointer that points to where
// the memory is allocated (called `__begin_`).
//
// **Pointer-based layout**
//
// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
// use the pointer-based layout, by default, in order to maintain binary compatibility with
// existing software.
//
// The `__end_` pointer has three primary use-cases:
//   * to compute the size of the vector; and
//   * to construct the past-the-end iterator; and
//   * to indicate where the next element should be appended.
//
// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
// many elements can be added to the vector before a reallocation is necessary.
//
//    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
//                 0xE4FD0                             0xE4FF0           0xE5000
//                    v                                   v                 v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^                                   ^                 ^
//                __begin_                             __end_          __capacity_
//
//    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
//    four elements, with the capacity to store six. Boxes with numbers are valid elements within
//    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
//    now.
//
// This is the default layout for libc++.
//
// **Size-based layout**
//
// The size-based layout uses integers to track its size and capacity, and computes pointers to
// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
// the size-based layout have been measured to yield improved compute and memory performance over
// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
// recommend preferring the size-based layout in the absence of such ABI constraints.
//
//    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
//                 0xE4FD0
//                    v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^
//                __begin_
//
//    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
//    of the vector's allocated buffer.
//
// **Class design**
//
// __vector_layout was designed with the following goals:
//    1. to abstractly represent the buffer's boundaries; and
//    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
//    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
//
// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
// their vector's layout when libc++ is being configured, so there is no need to manage multiple
// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_251d {
    pub __begin_: *mut *const JsonObject,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_952e {
    pub __begin_: *mut *const AggregateType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_56dd {
    pub __begin_: *mut *const BuiltinPointerType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_bd6f {
    pub __begin_: *mut *const ClassType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_808d {
    pub __begin_: *mut *const ExternMacro,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_const_Item_ptr_b7bd {
    pub __begin_: *mut *const Item,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_const_Type_ptr_081d {
    pub __begin_: *mut *const Type,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_af7d {
    pub __begin_: *mut optional_const_Type_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_e20e {
    pub __begin_: *mut pair_string_JsonValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_9387 {
    pub __begin_: *mut pair_GenericCallable_ptr_string,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_3114 {
    pub __begin_: *mut pair_SourcePosition_SourcePosition,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_0be7 {
    pub __begin_: *mut pair_TorqueMacro_ptr_SourceId,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_cefe {
    pub __begin_: *mut unique_ptr_InstanceTypeTree,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_aea8 {
    pub __begin_: *mut unique_ptr_AggregateType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ff80 {
    pub __begin_: *mut unique_ptr_AstNode,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_dc1c {
    pub __begin_: *mut unique_ptr_Binding_LocalLabel,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_abed {
    pub __begin_: *mut unique_ptr_Binding_LocalValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_a736 {
    pub __begin_: *mut unique_ptr_BitFieldStructType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_7e5b {
    pub __begin_: *mut unique_ptr_Declarable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_1780 {
    pub __begin_: *mut unique_ptr_Namespace,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_unique_ptr_Rule_f1fb {
    pub __begin_: *mut unique_ptr_Rule,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_5157 {
    pub __begin_: *mut unique_ptr_Symbol,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_unique_ptr_Type_a47b {
    pub __begin_: *mut unique_ptr_Type,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_string_789a {
    pub __begin_: *mut vector_string,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_a7c9 {
    pub __begin_: *mut vector_Declaration_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Annotation_allocator_Annotation {
    pub __begin_: *mut Annotation,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_c905 {
    pub __begin_: *mut *mut Binding_LocalLabel,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BitField_allocator_BitField {
    pub __begin_: *mut BitField,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_a2f2 {
    pub __begin_: *mut BitFieldDeclaration,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Block_ptr_allocator_Block_ptr {
    pub __begin_: *mut *mut Block,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Builtin_ptr_c74d {
    pub __begin_: *mut *mut Builtin,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_cee8 {
    pub __begin_: *mut ClassFieldExpression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_f4ac {
    pub __begin_: *mut ConditionalAnnotation,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Declarable_ptr_84af {
    pub __begin_: *mut *mut Declarable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Declaration_ptr_888a {
    pub __begin_: *mut *mut Declaration,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_3f6a {
    pub __begin_: *mut DefinitionLocation,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_EnumDescription_4920 {
    pub __begin_: *mut EnumDescription,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Entry_allocator_Entry {
    pub __begin_: *mut EnumDescription_Entry,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_EnumEntry_allocator_EnumEntry {
    pub __begin_: *mut EnumEntry,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Expression_ptr_4f0a {
    pub __begin_: *mut *mut Expression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Field_allocator_Field {
    pub __begin_: *mut Field,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_bf04 {
    pub __begin_: *mut *mut GenericCallable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_GenericParameter_d0dc {
    pub __begin_: *mut GenericParameter,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_GenericType_ptr_bca7 {
    pub __begin_: *mut *mut GenericType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_52c1 {
    pub __begin_: *mut GlobalContext_KytheInlineMetadata,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Identifier_ptr_0b73 {
    pub __begin_: *mut *mut Identifier,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Instruction_cd50 {
    pub __begin_: *mut Instruction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Item_allocator_Item {
    pub __begin_: *mut Item,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_LabelAndTypes_b7e7 {
    pub __begin_: *mut LabelAndTypes,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_LabelDeclaration_7336 {
    pub __begin_: *mut LabelDeclaration,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Macro_ptr_allocator_Macro_ptr {
    pub __begin_: *mut *mut Macro,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_MatchedInput_8f2b {
    pub __begin_: *mut MatchedInput,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Method_ptr_allocator_Method_ptr {
    pub __begin_: *mut *mut Method,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_496e {
    pub __begin_: *mut NameAndExpression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_323d {
    pub __begin_: *mut NameAndTypeExpression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Namespace_ptr_3cd9 {
    pub __begin_: *mut *mut Namespace,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ObjectSlotKind_9279 {
    pub __begin_: *mut ObjectSlotKind,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ParseResult_6e89 {
    pub __begin_: *mut ParseResult,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ce57 {
    pub __begin_: *mut *mut RuntimeFunction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Signature_allocator_Signature {
    pub __begin_: *mut Signature,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_SourceId_allocator_SourceId {
    pub __begin_: *mut SourceId,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_SourcePosition_f78b {
    pub __begin_: *mut SourcePosition,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Statement_ptr_6a9b {
    pub __begin_: *mut *mut Statement,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_d928 {
    pub __begin_: *mut StructFieldExpression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    pub __begin_: *mut *mut Symbol,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_dc01 {
    pub __begin_: *mut TorqueCompilationUnit,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TorqueMessage_b263 {
    pub __begin_: *mut TorqueMessage,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TryHandler_ptr_c719 {
    pub __begin_: *mut *mut TryHandler,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TypeAlias_ptr_5e10 {
    pub __begin_: *mut *mut TypeAlias,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TypeChecker_8518 {
    pub __begin_: *mut TypeChecker,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TypeConstraint_fb73 {
    pub __begin_: *mut TypeConstraint,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_619a {
    pub __begin_: *mut *mut TypeExpression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TypeswitchCase_3a98 {
    pub __begin_: *mut TypeswitchCase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Value_ptr_allocator_Value_ptr {
    pub __begin_: *mut *mut Value,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_VisitResult_736a {
    pub __begin_: *mut VisitResult,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Parameter_allocator_Parameter {
    pub __begin_: *mut Function_Parameter,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_a871 {
    pub __begin_: *mut TemplateParameter,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_JsonValue_allocator_JsonValue {
    pub __begin_: *mut JsonValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const JsonObject>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const AggregateType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const BuiltinPointerType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const ClassType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const ExternMacro>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*const Item>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*const Type>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<optional_const_Type_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr_new_48182() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_JsonValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_GenericCallable_ptr_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_SourcePosition_SourcePosition>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_TorqueMacro_ptr_SourceId>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_new_39466() -> Self {
        Self { __begin_: std::ptr::null_mut::<string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_InstanceTypeTree>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_AggregateType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_AstNode>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Binding_LocalLabel>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Binding_LocalValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_BitFieldStructType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Declarable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Namespace>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Rule>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Symbol>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Type>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __Cr_new_5aa07() -> Self {
        Self { __begin_: std::ptr::null_mut::<vector_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<vector_Declaration_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_new_59449() -> Self {
        Self { __begin_: std::ptr::null_mut::<usize>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Annotation>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Binding_LocalLabel>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<BitField>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<BitFieldDeclaration>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Block>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Builtin>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ClassFieldExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ConditionalAnnotation>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Declarable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Declaration>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<DefinitionLocation>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<EnumDescription>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<EnumDescription_Entry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<EnumEntry>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Expression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Field>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut GenericCallable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<GenericParameter>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut GenericType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<GlobalContext_KytheInlineMetadata>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Identifier>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Instruction>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Item>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<LabelAndTypes>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<LabelDeclaration>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Macro>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<MatchedInput>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Method>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<NameAndExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<NameAndTypeExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Namespace>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ObjectSlotKind>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ParseResult>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut RuntimeFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Signature>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<SourceId>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<SourcePosition>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Statement>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<StructFieldExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr_new_f2455() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Symbol>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<TorqueMessage>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TryHandler>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TypeAlias>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<TypeChecker>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<TypeConstraint>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TypeExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<TypeswitchCase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Value>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<VisitResult>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Function_Parameter>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<TemplateParameter>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<JsonValue>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn new_allocator_const_Type_ptr_ref(__a: allocator_const_Type_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*const Type>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn new_allocator_pair_GenericCallable_ptr_string_ref(
        __a: allocator_pair_GenericCallable_ptr_string,
    ) -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_GenericCallable_ptr_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_05f7b(__a: allocator_string) -> Self {
        Self { __begin_: std::ptr::null_mut::<string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn new_allocator_Binding_LocalLabel_ptr_ref(__a: allocator_Binding_LocalLabel_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Binding_LocalLabel>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn new_allocator_Block_ptr_ref(__a: allocator_Block_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Block>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn new_allocator_ConditionalAnnotation_ref(__a: allocator_ConditionalAnnotation) -> Self {
        Self { __begin_: std::ptr::null_mut::<ConditionalAnnotation>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn new_allocator_Declarable_ptr_ref(__a: allocator_Declarable_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Declarable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn new_allocator_DefinitionLocation_ref(__a: allocator_DefinitionLocation) -> Self {
        Self { __begin_: std::ptr::null_mut::<DefinitionLocation>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn new_allocator_Expression_ptr_ref(__a: allocator_Expression_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Expression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn new_allocator_GenericParameter_ref(__a: allocator_GenericParameter) -> Self {
        Self { __begin_: std::ptr::null_mut::<GenericParameter>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn new_allocator_Identifier_ptr_ref(__a: allocator_Identifier_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Identifier>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn new_allocator_LabelDeclaration_ref(__a: allocator_LabelDeclaration) -> Self {
        Self { __begin_: std::ptr::null_mut::<LabelDeclaration>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn new_allocator_Symbol_ptr_ref(__a: allocator_Symbol_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Symbol>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn new_allocator_TypeExpression_ptr_ref(__a: allocator_TypeExpression_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TypeExpression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn new_allocator_VisitResult_ref(__a: allocator_VisitResult) -> Self {
        Self { __begin_: std::ptr::null_mut::<VisitResult>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn new_allocator_TemplateParameter_ref(__a: allocator_TemplateParameter) -> Self {
        Self { __begin_: std::ptr::null_mut::<TemplateParameter>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_251d {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_JsonObject_ptr {
        this as *mut allocator_const_JsonObject_ptr
    }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_AggregateType_ptr {
        this as *mut allocator_const_AggregateType_ptr
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_BuiltinPointerType_ptr {
        this as *mut allocator_const_BuiltinPointerType_ptr
    }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_ClassType_ptr {
        this as *mut allocator_const_ClassType_ptr
    }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_ExternMacro_ptr {
        this as *mut allocator_const_ExternMacro_ptr
    }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Item_ptr { this as *mut allocator_const_Item_ptr }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Type_ptr { this as *mut allocator_const_Type_ptr }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_optional_const_Type_ptr {
        this as *mut allocator_optional_const_Type_ptr
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_JsonValue {
        this as *mut allocator_pair_string_JsonValue
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_GenericCallable_ptr_string {
        this as *mut allocator_pair_GenericCallable_ptr_string
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_6962 { this as *mut allocator_6962 }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_TorqueMacro_ptr_SourceId {
        this as *mut allocator_pair_TorqueMacro_ptr_SourceId
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_InstanceTypeTree {
        this as *mut allocator_unique_ptr_InstanceTypeTree
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_AggregateType {
        this as *mut allocator_unique_ptr_AggregateType
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_AstNode {
        this as *mut allocator_unique_ptr_AstNode
    }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Binding_LocalLabel {
        this as *mut allocator_unique_ptr_Binding_LocalLabel
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Binding_LocalValue {
        this as *mut allocator_unique_ptr_Binding_LocalValue
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_BitFieldStructType {
        this as *mut allocator_unique_ptr_BitFieldStructType
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Declarable {
        this as *mut allocator_unique_ptr_Declarable
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Namespace {
        this as *mut allocator_unique_ptr_Namespace
    }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Rule { this as *mut allocator_unique_ptr_Rule }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Symbol {
        this as *mut allocator_unique_ptr_Symbol
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Type { this as *mut allocator_unique_ptr_Type }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __Cr___alloc_68c3c(this: *mut Self) -> *mut allocator_vector_string {
        this as *mut allocator_vector_string
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_Declaration_ptr {
        this as *mut allocator_vector_Declaration_ptr
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Annotation { this as *mut allocator_Annotation }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Binding_LocalLabel_ptr {
        this as *mut allocator_Binding_LocalLabel_ptr
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BitField { this as *mut allocator_BitField }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BitFieldDeclaration {
        this as *mut allocator_BitFieldDeclaration
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Block_ptr { this as *mut allocator_Block_ptr }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Builtin_ptr { this as *mut allocator_Builtin_ptr }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ClassFieldExpression {
        this as *mut allocator_ClassFieldExpression
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ConditionalAnnotation {
        this as *mut allocator_ConditionalAnnotation
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Declarable_ptr { this as *mut allocator_Declarable_ptr }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Declaration_ptr { this as *mut allocator_Declaration_ptr }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DefinitionLocation {
        this as *mut allocator_DefinitionLocation
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_EnumDescription { this as *mut allocator_EnumDescription }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_EnumEntry { this as *mut allocator_EnumEntry }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Expression_ptr { this as *mut allocator_Expression_ptr }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Field { this as *mut allocator_Field }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_GenericCallable_ptr {
        this as *mut allocator_GenericCallable_ptr
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_GenericParameter {
        this as *mut allocator_GenericParameter
    }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_GenericType_ptr { this as *mut allocator_GenericType_ptr }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_KytheInlineMetadata {
        this as *mut allocator_KytheInlineMetadata
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Identifier_ptr { this as *mut allocator_Identifier_ptr }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Instruction { this as *mut allocator_Instruction }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Item { this as *mut allocator_Item }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_LabelAndTypes { this as *mut allocator_LabelAndTypes }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_LabelDeclaration {
        this as *mut allocator_LabelDeclaration
    }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Macro_ptr { this as *mut allocator_Macro_ptr }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_MatchedInput { this as *mut allocator_MatchedInput }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Method_ptr { this as *mut allocator_Method_ptr }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_NameAndExpression {
        this as *mut allocator_NameAndExpression
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_NameAndTypeExpression {
        this as *mut allocator_NameAndTypeExpression
    }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Namespace_ptr { this as *mut allocator_Namespace_ptr }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ObjectSlotKind { this as *mut allocator_ObjectSlotKind }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ParseResult { this as *mut allocator_ParseResult }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_RuntimeFunction_ptr {
        this as *mut allocator_RuntimeFunction_ptr
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Signature { this as *mut allocator_Signature }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SourceId { this as *mut allocator_SourceId }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SourcePosition { this as *mut allocator_SourcePosition }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Statement_ptr { this as *mut allocator_Statement_ptr }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_StructFieldExpression {
        this as *mut allocator_StructFieldExpression
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr___alloc_4a274(this: *mut Self) -> *mut allocator_Symbol_ptr { this as *mut allocator_Symbol_ptr }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___alloc_ada66(this: *mut Self) -> *mut allocator_TorqueMessage {
        this as *mut allocator_TorqueMessage
    }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TryHandler_ptr { this as *mut allocator_TryHandler_ptr }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypeAlias_ptr { this as *mut allocator_TypeAlias_ptr }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypeChecker { this as *mut allocator_TypeChecker }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypeConstraint { this as *mut allocator_TypeConstraint }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypeExpression_ptr {
        this as *mut allocator_TypeExpression_ptr
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypeswitchCase { this as *mut allocator_TypeswitchCase }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Value_ptr { this as *mut allocator_Value_ptr }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_VisitResult { this as *mut allocator_VisitResult }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Parameter { this as *mut allocator_Parameter }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TemplateParameter {
        this as *mut allocator_TemplateParameter
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_JsonValue { this as *mut allocator_JsonValue }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_JsonObject_ptr {
        this as *const allocator_const_JsonObject_ptr
    }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_AggregateType_ptr {
        this as *const allocator_const_AggregateType_ptr
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_BuiltinPointerType_ptr {
        this as *const allocator_const_BuiltinPointerType_ptr
    }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_ClassType_ptr {
        this as *const allocator_const_ClassType_ptr
    }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_ExternMacro_ptr {
        this as *const allocator_const_ExternMacro_ptr
    }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Item_ptr {
        this as *const allocator_const_Item_ptr
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Type_ptr {
        this as *const allocator_const_Type_ptr
    }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_optional_const_Type_ptr {
        this as *const allocator_optional_const_Type_ptr
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___alloc_const_cc885(this: *const Self) -> *const allocator_pair_string_string {
        this as *const allocator_pair_string_string
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_JsonValue {
        this as *const allocator_pair_string_JsonValue
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_GenericCallable_ptr_string {
        this as *const allocator_pair_GenericCallable_ptr_string
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_6962 { this as *const allocator_6962 }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_TorqueMacro_ptr_SourceId {
        this as *const allocator_pair_TorqueMacro_ptr_SourceId
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___alloc_const_14fb5(this: *const Self) -> *const allocator_string {
        this as *const allocator_string
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_InstanceTypeTree {
        this as *const allocator_unique_ptr_InstanceTypeTree
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_AggregateType {
        this as *const allocator_unique_ptr_AggregateType
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_AstNode {
        this as *const allocator_unique_ptr_AstNode
    }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Binding_LocalLabel {
        this as *const allocator_unique_ptr_Binding_LocalLabel
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Binding_LocalValue {
        this as *const allocator_unique_ptr_Binding_LocalValue
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_BitFieldStructType {
        this as *const allocator_unique_ptr_BitFieldStructType
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Declarable {
        this as *const allocator_unique_ptr_Declarable
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Namespace {
        this as *const allocator_unique_ptr_Namespace
    }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Rule {
        this as *const allocator_unique_ptr_Rule
    }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Symbol {
        this as *const allocator_unique_ptr_Symbol
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Type {
        this as *const allocator_unique_ptr_Type
    }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __Cr___alloc_const_02f06(this: *const Self) -> *const allocator_vector_string {
        this as *const allocator_vector_string
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_Declaration_ptr {
        this as *const allocator_vector_Declaration_ptr
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___alloc_const_e58db(this: *const Self) -> *const allocator_usize {
        this as *const allocator_usize
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Annotation {
        this as *const allocator_Annotation
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Binding_LocalLabel_ptr {
        this as *const allocator_Binding_LocalLabel_ptr
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BitField { this as *const allocator_BitField }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BitFieldDeclaration {
        this as *const allocator_BitFieldDeclaration
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Block_ptr { this as *const allocator_Block_ptr }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Builtin_ptr {
        this as *const allocator_Builtin_ptr
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ClassFieldExpression {
        this as *const allocator_ClassFieldExpression
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ConditionalAnnotation {
        this as *const allocator_ConditionalAnnotation
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Declarable_ptr {
        this as *const allocator_Declarable_ptr
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Declaration_ptr {
        this as *const allocator_Declaration_ptr
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DefinitionLocation {
        this as *const allocator_DefinitionLocation
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_EnumDescription {
        this as *const allocator_EnumDescription
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Entry { this as *const allocator_Entry }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_EnumEntry { this as *const allocator_EnumEntry }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Expression_ptr {
        this as *const allocator_Expression_ptr
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Field { this as *const allocator_Field }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_GenericCallable_ptr {
        this as *const allocator_GenericCallable_ptr
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_GenericParameter {
        this as *const allocator_GenericParameter
    }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_GenericType_ptr {
        this as *const allocator_GenericType_ptr
    }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_KytheInlineMetadata {
        this as *const allocator_KytheInlineMetadata
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Identifier_ptr {
        this as *const allocator_Identifier_ptr
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Instruction {
        this as *const allocator_Instruction
    }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Item { this as *const allocator_Item }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_LabelAndTypes {
        this as *const allocator_LabelAndTypes
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_LabelDeclaration {
        this as *const allocator_LabelDeclaration
    }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Macro_ptr { this as *const allocator_Macro_ptr }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_MatchedInput {
        this as *const allocator_MatchedInput
    }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Method_ptr {
        this as *const allocator_Method_ptr
    }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_NameAndExpression {
        this as *const allocator_NameAndExpression
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_NameAndTypeExpression {
        this as *const allocator_NameAndTypeExpression
    }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Namespace_ptr {
        this as *const allocator_Namespace_ptr
    }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ObjectSlotKind {
        this as *const allocator_ObjectSlotKind
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ParseResult {
        this as *const allocator_ParseResult
    }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_RuntimeFunction_ptr {
        this as *const allocator_RuntimeFunction_ptr
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Signature { this as *const allocator_Signature }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_SourceId { this as *const allocator_SourceId }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_SourcePosition {
        this as *const allocator_SourcePosition
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Statement_ptr {
        this as *const allocator_Statement_ptr
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_StructFieldExpression {
        this as *const allocator_StructFieldExpression
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr___alloc_const_b638b(this: *const Self) -> *const allocator_Symbol_ptr {
        this as *const allocator_Symbol_ptr
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TorqueMessage {
        this as *const allocator_TorqueMessage
    }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TryHandler_ptr {
        this as *const allocator_TryHandler_ptr
    }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypeAlias_ptr {
        this as *const allocator_TypeAlias_ptr
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypeChecker {
        this as *const allocator_TypeChecker
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypeConstraint {
        this as *const allocator_TypeConstraint
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypeExpression_ptr {
        this as *const allocator_TypeExpression_ptr
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypeswitchCase {
        this as *const allocator_TypeswitchCase
    }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Value_ptr { this as *const allocator_Value_ptr }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_VisitResult {
        this as *const allocator_VisitResult
    }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Parameter { this as *const allocator_Parameter }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TemplateParameter {
        this as *const allocator_TemplateParameter
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_JsonValue { this as *const allocator_JsonValue }
}

impl __vector_layout_251d {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const JsonObject { (*this).__begin_ }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const AggregateType { (*this).__begin_ }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const BuiltinPointerType { (*this).__begin_ }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const ClassType { (*this).__begin_ }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const ExternMacro { (*this).__begin_ }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Item { (*this).__begin_ }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Type { (*this).__begin_ }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut optional_const_Type_ptr { (*this).__begin_ }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_ }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_GenericCallable_ptr_string { (*this).__begin_ }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_SourcePosition_SourcePosition { (*this).__begin_ }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId { (*this).__begin_ }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_InstanceTypeTree { (*this).__begin_ }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_AggregateType { (*this).__begin_ }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_AstNode { (*this).__begin_ }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Binding_LocalLabel { (*this).__begin_ }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Binding_LocalValue { (*this).__begin_ }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_BitFieldStructType { (*this).__begin_ }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Declarable { (*this).__begin_ }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Namespace { (*this).__begin_ }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Rule { (*this).__begin_ }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Symbol { (*this).__begin_ }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Type { (*this).__begin_ }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_string { (*this).__begin_ }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_Declaration_ptr { (*this).__begin_ }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Annotation { (*this).__begin_ }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Binding_LocalLabel { (*this).__begin_ }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BitField { (*this).__begin_ }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BitFieldDeclaration { (*this).__begin_ }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Block { (*this).__begin_ }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Builtin { (*this).__begin_ }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ClassFieldExpression { (*this).__begin_ }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ConditionalAnnotation { (*this).__begin_ }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Declarable { (*this).__begin_ }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Declaration { (*this).__begin_ }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DefinitionLocation { (*this).__begin_ }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut EnumDescription { (*this).__begin_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut EnumDescription_Entry { (*this).__begin_ }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut EnumEntry { (*this).__begin_ }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Expression { (*this).__begin_ }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Field { (*this).__begin_ }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut GenericCallable { (*this).__begin_ }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GenericParameter { (*this).__begin_ }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut GenericType { (*this).__begin_ }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GlobalContext_KytheInlineMetadata { (*this).__begin_ }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_ }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Instruction { (*this).__begin_ }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Item { (*this).__begin_ }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut LabelAndTypes { (*this).__begin_ }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut LabelDeclaration { (*this).__begin_ }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Macro { (*this).__begin_ }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut MatchedInput { (*this).__begin_ }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Method { (*this).__begin_ }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut NameAndExpression { (*this).__begin_ }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut NameAndTypeExpression { (*this).__begin_ }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Namespace { (*this).__begin_ }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ObjectSlotKind { (*this).__begin_ }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ParseResult { (*this).__begin_ }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut RuntimeFunction { (*this).__begin_ }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Signature { (*this).__begin_ }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut SourceId { (*this).__begin_ }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut SourcePosition { (*this).__begin_ }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Statement { (*this).__begin_ }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut StructFieldExpression { (*this).__begin_ }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Symbol { (*this).__begin_ }
}

impl __vector_layout_dc01 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TorqueCompilationUnit { (*this).__begin_ }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_0ff36(this: *mut Self) -> *mut TorqueMessage { (*this).__begin_ }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TryHandler { (*this).__begin_ }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TypeAlias { (*this).__begin_ }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TypeChecker { (*this).__begin_ }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TypeConstraint { (*this).__begin_ }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TypeExpression { (*this).__begin_ }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TypeswitchCase { (*this).__begin_ }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Value { (*this).__begin_ }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut VisitResult { (*this).__begin_ }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Function_Parameter { (*this).__begin_ }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TemplateParameter { (*this).__begin_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_c62cb(this: *mut Self) -> *mut JsonValue { (*this).__begin_ }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const JsonObject { (*this).__begin_ }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const BuiltinPointerType { (*this).__begin_ }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const Type { (*this).__begin_ }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const optional_const_Type_ptr { (*this).__begin_ }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_const_5eaba(this: *const Self) -> *const pair_string_string { (*this).__begin_ }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_GenericCallable_ptr_string { (*this).__begin_ }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_TorqueMacro_ptr_SourceId { (*this).__begin_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_const_6903f(this: *const Self) -> *const string { (*this).__begin_ }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_AggregateType { (*this).__begin_ }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_BitFieldStructType { (*this).__begin_ }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_Declarable { (*this).__begin_ }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_Rule { (*this).__begin_ }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Binding_LocalLabel { (*this).__begin_ }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BitField { (*this).__begin_ }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BitFieldDeclaration { (*this).__begin_ }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Block { (*this).__begin_ }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Builtin { (*this).__begin_ }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ClassFieldExpression { (*this).__begin_ }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ConditionalAnnotation { (*this).__begin_ }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Declarable { (*this).__begin_ }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Declaration { (*this).__begin_ }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const DefinitionLocation { (*this).__begin_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const EnumDescription_Entry { (*this).__begin_ }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Expression { (*this).__begin_ }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Field { (*this).__begin_ }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut GenericCallable { (*this).__begin_ }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const GenericParameter { (*this).__begin_ }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut GenericType { (*this).__begin_ }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const GlobalContext_KytheInlineMetadata { (*this).__begin_ }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Identifier { (*this).__begin_ }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Instruction { (*this).__begin_ }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const LabelAndTypes { (*this).__begin_ }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const LabelDeclaration { (*this).__begin_ }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const MatchedInput { (*this).__begin_ }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Method { (*this).__begin_ }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const NameAndExpression { (*this).__begin_ }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ObjectSlotKind { (*this).__begin_ }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Signature { (*this).__begin_ }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const SourcePosition { (*this).__begin_ }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Statement { (*this).__begin_ }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Symbol { (*this).__begin_ }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const TorqueMessage { (*this).__begin_ }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TypeAlias { (*this).__begin_ }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const TypeConstraint { (*this).__begin_ }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TypeExpression { (*this).__begin_ }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Value { (*this).__begin_ }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const VisitResult { (*this).__begin_ }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Function_Parameter { (*this).__begin_ }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const TemplateParameter { (*this).__begin_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_const_1e4bb(this: *const Self) -> *const JsonValue { (*this).__begin_ }
}

impl __vector_layout_const_Type_ptr_081d {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut *const Type { (*this).__begin_ }

    #[inline]
    pub unsafe fn __data_const(this: *const Self) -> *const *const Type { (*this).__begin_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___data_const_affa7(this: *const Self) -> *const string { (*this).__begin_ }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn new___vector_layout_56dd_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_047c(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn new___vector_layout_const_Type_ptr_081d_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Type_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn new___vector_layout_e20e_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_4025(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn new___vector_layout_0be7_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_3017(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_new___vector_layout_string_allocator_string_ref_34766(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_string_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn new___vector_layout_aea8_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_a86d(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn new___vector_layout_ff80_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_b94a(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn new___vector_layout_a736_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_afed(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn new___vector_layout_7e5b_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_adaa(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn new___vector_layout_1780_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_2c4e(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn new___vector_layout_unique_ptr_Type_a47b_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_unique_ptr_Type_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn new___vector_layout_a7c9_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_bdf3(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn new___vector_layout_Annotation_allocator_Annotation_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Annotation_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn new___vector_layout_c905_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_e61a(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn new___vector_layout_a2f2_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_7685(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn new___vector_layout_Block_ptr_allocator_Block_ptr_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Block_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn new___vector_layout_cee8_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_8999(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn new___vector_layout_f4ac_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_8e1a(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn new___vector_layout_Declaration_ptr_888a_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Declaration_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn new___vector_layout_EnumDescription_4920_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_EnumDescription_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn new___vector_layout_Entry_allocator_Entry_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Entry_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn new___vector_layout_EnumEntry_allocator_EnumEntry_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_EnumEntry_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn new___vector_layout_Expression_ptr_4f0a_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Expression_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn new___vector_layout_bf04_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_f0dd(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn new___vector_layout_GenericParameter_d0dc_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_GenericParameter_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn new___vector_layout_Identifier_ptr_0b73_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Identifier_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn new___vector_layout_LabelAndTypes_b7e7_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_LabelAndTypes_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn new___vector_layout_LabelDeclaration_7336_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_LabelDeclaration_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn new___vector_layout_Method_ptr_allocator_Method_ptr_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Method_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn new___vector_layout_496e_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_NameAndExpression_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn new___vector_layout_323d_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_32ba(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn new___vector_layout_ParseResult_6e89_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_ParseResult_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn new___vector_layout_Statement_ptr_6a9b_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Statement_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn new___vector_layout_d928_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_9d4c(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn new___vector_layout_Symbol_ptr_allocator_Symbol_ptr_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Symbol_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn new___vector_layout_TorqueMessage_b263_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TorqueMessage_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn new___vector_layout_TryHandler_ptr_c719_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TryHandler_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn new___vector_layout_TypeConstraint_fb73_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TypeConstraint_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn new___vector_layout_619a_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_9c23(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn new___vector_layout_TypeswitchCase_3a98_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TypeswitchCase_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn new___vector_layout_VisitResult_736a_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_VisitResult_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn new___vector_layout_a871_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TemplateParameter_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn new___vector_layout_JsonValue_allocator_JsonValue_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_JsonValue_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___remaining_capacity_const_c280e(this: *const Self) -> usize {
        (*this).__capacity_.wrapping_sub((*this).__size_)
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *const JsonObject,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *const Type,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut optional_const_Type_ptr,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___set_layout_pair_string_string_ptr_usize_usize_50092(
        this: *mut Self,
        __new_begin: *mut pair_string_string,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_GenericCallable_ptr_string,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___set_layout_string_ptr_usize_usize_c3f07(
        this: *mut Self,
        __new_begin: *mut string,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___set_layout_usize_ptr_usize_usize_edf20(
        this: *mut Self,
        __new_begin: *mut usize,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Binding_LocalLabel,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Block,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut ClassFieldExpression,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut ConditionalAnnotation,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Declarable,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Declaration,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut DefinitionLocation,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Expression,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut GenericParameter,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Identifier,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut LabelDeclaration,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut SourceId, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Statement,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr___set_layout_Symbol_ptr_ptr_usize_usize_6ea42(
        this: *mut Self,
        __new_begin: *mut *mut Symbol,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut TypeChecker,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut TypeExpression,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut VisitResult,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut TemplateParameter,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const JsonObject) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const AggregateType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const BuiltinPointerType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const ClassType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const ExternMacro) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Item) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Type) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut optional_const_Type_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_JsonValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_GenericCallable_ptr_string) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_SourcePosition_SourcePosition) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_TorqueMacro_ptr_SourceId) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_InstanceTypeTree) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_AggregateType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_AstNode) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Binding_LocalLabel) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Binding_LocalValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_BitFieldStructType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Declarable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Namespace) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Rule) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Symbol) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Type) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_string) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_Declaration_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Annotation) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Binding_LocalLabel) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BitField) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BitFieldDeclaration) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Block) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Builtin) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ClassFieldExpression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ConditionalAnnotation) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Declarable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Declaration) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DefinitionLocation) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut EnumDescription) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut EnumDescription_Entry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut EnumEntry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Expression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Field) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut GenericCallable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut GenericParameter) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut GenericType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut GlobalContext_KytheInlineMetadata) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Identifier) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Instruction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Item) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut LabelAndTypes) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut LabelDeclaration) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Macro) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut MatchedInput) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Method) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut NameAndExpression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut NameAndTypeExpression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Namespace) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ObjectSlotKind) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ParseResult) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut RuntimeFunction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Signature) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut SourceId) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut SourcePosition) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Statement) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut StructFieldExpression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Symbol) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___set_bound_using_pointer_TorqueMessage_ptr_c11b7(this: *mut Self, __ptr: *mut TorqueMessage) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TryHandler) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TypeAlias) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TypeChecker) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TypeConstraint) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TypeExpression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TypeswitchCase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Value) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut VisitResult) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Function_Parameter) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TemplateParameter) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut JsonValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*const Type>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___reset_without_allocator_c3a9e(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<string>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Binding_LocalLabel>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<BitFieldDeclaration>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Block>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<ClassFieldExpression>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<ConditionalAnnotation>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Declarable>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Declaration>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<DefinitionLocation>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<EnumEntry>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<Field>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<SourceId>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Statement>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<StructFieldExpression>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___reset_without_allocator_c87f8(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<TorqueMessage>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<TypeConstraint>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<TypeswitchCase>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<VisitResult>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_Item_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        swap_usize(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___move_assign_without_allocator___vector_layout_string_allocator_string_ref_4bb32(
        this: *mut Self,
        __other: *mut Self,
    ) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__Cr___reset_without_allocator_c3a9e(__other);
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___move_assign_without_allocator___vector_layout_TorqueMessage_b263_ref_a7fda(
        this: *mut Self,
        __other: *mut Self,
    ) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__Cr___reset_without_allocator_c87f8(__other);
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d41d) {
        __split_buffer_size_layout_465a::__relocate(
            __buffer as *mut __split_buffer_size_layout_465a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_27db) {
        __split_buffer_size_layout_3733::__relocate(
            __buffer as *mut __split_buffer_size_layout_3733,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b98a) {
        __split_buffer_size_layout_81de::__relocate(
            __buffer as *mut __split_buffer_size_layout_81de,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_f366) {
        __split_buffer_size_layout_78c4::__relocate(
            __buffer as *mut __split_buffer_size_layout_78c4,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_8d80) {
        __split_buffer_size_layout_269e::__relocate(
            __buffer as *mut __split_buffer_size_layout_269e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_const_Item_ptr_caea) {
        __split_buffer_size_layout_84e5::__relocate(
            __buffer as *mut __split_buffer_size_layout_84e5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_const_Type_ptr_ef15) {
        __split_buffer_size_layout_1c0f::__relocate(
            __buffer as *mut __split_buffer_size_layout_1c0f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_6307) {
        __split_buffer_size_layout_3066::__relocate(
            __buffer as *mut __split_buffer_size_layout_3066,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___relocate___split_buffer_511f_ref_e020e(this: *mut Self, __buffer: *mut __split_buffer_511f) {
        __split_buffer_size_layout_a64d::__Cr___relocate_pair_string_string_ptr_ref_usize_ref_usize_ref_07927(
            __buffer as *mut __split_buffer_size_layout_a64d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c98e) {
        __split_buffer_size_layout_2232::__relocate(
            __buffer as *mut __split_buffer_size_layout_2232,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_50fb) {
        __split_buffer_size_layout_5661::__relocate(
            __buffer as *mut __split_buffer_size_layout_5661,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c685) {
        __split_buffer_size_layout_47fb::__relocate(
            __buffer as *mut __split_buffer_size_layout_47fb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_3112) {
        __split_buffer_size_layout_bb55::__relocate(
            __buffer as *mut __split_buffer_size_layout_bb55,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___relocate___split_buffer_string_a8b6_ref_934f3(
        this: *mut Self,
        __buffer: *mut __split_buffer_string_a8b6,
    ) {
        __split_buffer_size_layout_fe78::__Cr___relocate_string_ptr_ref_usize_ref_usize_ref_e0915(
            __buffer as *mut __split_buffer_size_layout_fe78,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_470d) {
        __split_buffer_size_layout_6b53::__relocate(
            __buffer as *mut __split_buffer_size_layout_6b53,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_78ca) {
        __split_buffer_size_layout_84d2::__relocate(
            __buffer as *mut __split_buffer_size_layout_84d2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_8e8b) {
        __split_buffer_size_layout_d7f5::__relocate(
            __buffer as *mut __split_buffer_size_layout_d7f5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_1500) {
        __split_buffer_size_layout_0fa1::__relocate(
            __buffer as *mut __split_buffer_size_layout_0fa1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_e553) {
        __split_buffer_size_layout_e019::__relocate(
            __buffer as *mut __split_buffer_size_layout_e019,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_85da) {
        __split_buffer_size_layout_a633::__relocate(
            __buffer as *mut __split_buffer_size_layout_a633,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d972) {
        __split_buffer_size_layout_c04d::__relocate(
            __buffer as *mut __split_buffer_size_layout_c04d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_7f59) {
        __split_buffer_size_layout_c008::__relocate(
            __buffer as *mut __split_buffer_size_layout_c008,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_unique_ptr_Rule_0b9b) {
        __split_buffer_size_layout_ac24::__relocate(
            __buffer as *mut __split_buffer_size_layout_ac24,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ebfd) {
        __split_buffer_size_layout_0e43::__relocate(
            __buffer as *mut __split_buffer_size_layout_0e43,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_unique_ptr_Type_f3a3) {
        __split_buffer_size_layout_cafb::__relocate(
            __buffer as *mut __split_buffer_size_layout_cafb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_vector_string_4db7) {
        __split_buffer_size_layout_b95a::__relocate(
            __buffer as *mut __split_buffer_size_layout_b95a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_fbd9) {
        __split_buffer_size_layout_93f9::__relocate(
            __buffer as *mut __split_buffer_size_layout_93f9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___relocate___split_buffer_usize_3b9e_ref_6c180(
        this: *mut Self,
        __buffer: *mut __split_buffer_usize_3b9e,
    ) {
        __split_buffer_size_layout_9e88::__Cr___relocate_usize_ptr_ref_usize_ref_usize_ref_20eec(
            __buffer as *mut __split_buffer_size_layout_9e88,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Annotation_5436) {
        __split_buffer_size_layout_3f83::__relocate(
            __buffer as *mut __split_buffer_size_layout_3f83,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_3559) {
        __split_buffer_size_layout_eb8b::__relocate(
            __buffer as *mut __split_buffer_size_layout_eb8b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BitField_3401) {
        __split_buffer_size_layout_97b6::__relocate(
            __buffer as *mut __split_buffer_size_layout_97b6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_f4a4) {
        __split_buffer_size_layout_de63::__relocate(
            __buffer as *mut __split_buffer_size_layout_de63,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Block_ptr_8f05) {
        __split_buffer_size_layout_6196::__relocate(
            __buffer as *mut __split_buffer_size_layout_6196,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Builtin_ptr_f921) {
        __split_buffer_size_layout_3a46::__relocate(
            __buffer as *mut __split_buffer_size_layout_3a46,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_7504) {
        __split_buffer_size_layout_1150::__relocate(
            __buffer as *mut __split_buffer_size_layout_1150,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_02ac) {
        __split_buffer_size_layout_5929::__relocate(
            __buffer as *mut __split_buffer_size_layout_5929,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Declarable_ptr_3431) {
        __split_buffer_size_layout_39ae::__relocate(
            __buffer as *mut __split_buffer_size_layout_39ae,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Declaration_ptr_b1fd) {
        __split_buffer_size_layout_caff::__relocate(
            __buffer as *mut __split_buffer_size_layout_caff,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9e25) {
        __split_buffer_size_layout_1092::__relocate(
            __buffer as *mut __split_buffer_size_layout_1092,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_EnumDescription_4f31) {
        __split_buffer_size_layout_05c1::__relocate(
            __buffer as *mut __split_buffer_size_layout_05c1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Entry_fb97) {
        __split_buffer_size_layout_662f::__relocate(
            __buffer as *mut __split_buffer_size_layout_662f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_EnumEntry_2e1e) {
        __split_buffer_size_layout_56bd::__relocate(
            __buffer as *mut __split_buffer_size_layout_56bd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Expression_ptr_a4b1) {
        __split_buffer_size_layout_f717::__relocate(
            __buffer as *mut __split_buffer_size_layout_f717,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Field_3beb) {
        __split_buffer_size_layout_d14c::__relocate(
            __buffer as *mut __split_buffer_size_layout_d14c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b0dd) {
        __split_buffer_size_layout_5860::__relocate(
            __buffer as *mut __split_buffer_size_layout_5860,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_GenericParameter_8df6) {
        __split_buffer_size_layout_726a::__relocate(
            __buffer as *mut __split_buffer_size_layout_726a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_GenericType_ptr_136b) {
        __split_buffer_size_layout_0eff::__relocate(
            __buffer as *mut __split_buffer_size_layout_0eff,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_cdc8) {
        __split_buffer_size_layout_0254::__relocate(
            __buffer as *mut __split_buffer_size_layout_0254,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Identifier_ptr_2308) {
        __split_buffer_size_layout_e357::__relocate(
            __buffer as *mut __split_buffer_size_layout_e357,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Instruction_d9f4) {
        __split_buffer_size_layout_5ad0::__relocate(
            __buffer as *mut __split_buffer_size_layout_5ad0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Item_f332) {
        __split_buffer_size_layout_76cd::__relocate(
            __buffer as *mut __split_buffer_size_layout_76cd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_LabelAndTypes_4671) {
        __split_buffer_size_layout_7aaa::__relocate(
            __buffer as *mut __split_buffer_size_layout_7aaa,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_LabelDeclaration_a540) {
        __split_buffer_size_layout_2ffe::__relocate(
            __buffer as *mut __split_buffer_size_layout_2ffe,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Macro_ptr_5070) {
        __split_buffer_size_layout_39a3::__relocate(
            __buffer as *mut __split_buffer_size_layout_39a3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_MatchedInput_27e1) {
        __split_buffer_size_layout_794c::__relocate(
            __buffer as *mut __split_buffer_size_layout_794c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Method_ptr_7350) {
        __split_buffer_size_layout_c292::__relocate(
            __buffer as *mut __split_buffer_size_layout_c292,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_cc5b) {
        __split_buffer_size_layout_776f::__relocate(
            __buffer as *mut __split_buffer_size_layout_776f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c51d) {
        __split_buffer_size_layout_5e94::__relocate(
            __buffer as *mut __split_buffer_size_layout_5e94,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Namespace_ptr_85ed) {
        __split_buffer_size_layout_8e14::__relocate(
            __buffer as *mut __split_buffer_size_layout_8e14,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ObjectSlotKind_dde7) {
        __split_buffer_size_layout_e353::__relocate(
            __buffer as *mut __split_buffer_size_layout_e353,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ParseResult_637d) {
        __split_buffer_size_layout_7fc1::__relocate(
            __buffer as *mut __split_buffer_size_layout_7fc1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9f83) {
        __split_buffer_size_layout_f30a::__relocate(
            __buffer as *mut __split_buffer_size_layout_f30a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Signature_f588) {
        __split_buffer_size_layout_5f2e::__relocate(
            __buffer as *mut __split_buffer_size_layout_5f2e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_SourceId_3837) {
        __split_buffer_size_layout_b18e::__relocate(
            __buffer as *mut __split_buffer_size_layout_b18e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_SourcePosition_145a) {
        __split_buffer_size_layout_7ae8::__relocate(
            __buffer as *mut __split_buffer_size_layout_7ae8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Statement_ptr_c2fa) {
        __split_buffer_size_layout_6971::__relocate(
            __buffer as *mut __split_buffer_size_layout_6971,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_bcac) {
        __split_buffer_size_layout_ec21::__relocate(
            __buffer as *mut __split_buffer_size_layout_ec21,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Symbol_ptr_6ea3) {
        __split_buffer_size_layout_b8d1::__relocate(
            __buffer as *mut __split_buffer_size_layout_b8d1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TorqueMessage_2cca) {
        __split_buffer_size_layout_b980::__relocate(
            __buffer as *mut __split_buffer_size_layout_b980,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TryHandler_ptr_aa26) {
        __split_buffer_size_layout_7b2c::__relocate(
            __buffer as *mut __split_buffer_size_layout_7b2c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TypeAlias_ptr_2a6e) {
        __split_buffer_size_layout_9b46::__relocate(
            __buffer as *mut __split_buffer_size_layout_9b46,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TypeChecker_c211) {
        __split_buffer_size_layout_6238::__relocate(
            __buffer as *mut __split_buffer_size_layout_6238,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TypeConstraint_c88a) {
        __split_buffer_size_layout_9fdb::__relocate(
            __buffer as *mut __split_buffer_size_layout_9fdb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_90b6) {
        __split_buffer_size_layout_839c::__relocate(
            __buffer as *mut __split_buffer_size_layout_839c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TypeswitchCase_dc56) {
        __split_buffer_size_layout_3087::__relocate(
            __buffer as *mut __split_buffer_size_layout_3087,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Value_ptr_3d50) {
        __split_buffer_size_layout_c901::__relocate(
            __buffer as *mut __split_buffer_size_layout_c901,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_VisitResult_f7bc) {
        __split_buffer_size_layout_a00d::__relocate(
            __buffer as *mut __split_buffer_size_layout_a00d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Parameter_b8e8) {
        __split_buffer_size_layout_ce14::__relocate(
            __buffer as *mut __split_buffer_size_layout_ce14,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_JsonValue_5bd3) {
        __split_buffer_size_layout_f3d5::__relocate(
            __buffer as *mut __split_buffer_size_layout_f3d5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_d41d,
        __pivot: *mut *const JsonObject,
    ) -> *mut *const JsonObject {
        let result = __split_buffer_size_layout_465a::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_465a,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_const_Type_ptr_ef15,
        __pivot: *mut *const Type,
    ) -> *mut *const Type {
        let result = __split_buffer_size_layout_1c0f::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_1c0f,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot___split_buffer_string_a8b6_ref_string_ptr_abc2b(
        this: *mut Self,
        __buffer: *mut __split_buffer_string_a8b6,
        __pivot: *mut string,
    ) -> *mut string {
        let result = __split_buffer_size_layout_fe78::__Cr___relocate_with_pivot_string_ptr_string_ptr_ref_usize_ref_usize_ref_e460d(__buffer as *mut __split_buffer_size_layout_fe78, __pivot, &raw mut (*this).__begin_, &raw mut (*this).__size_, &raw mut (*this).__capacity_);
        result
    }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Declaration_ptr_b1fd,
        __pivot: *mut *mut Declaration,
    ) -> *mut *mut Declaration {
        let result = __split_buffer_size_layout_caff::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_caff,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Field_3beb,
        __pivot: *mut Field,
    ) -> *mut Field {
        let result = __split_buffer_size_layout_d14c::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_d14c,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Identifier_ptr_2308,
        __pivot: *mut *mut Identifier,
    ) -> *mut *mut Identifier {
        let result = __split_buffer_size_layout_e357::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_e357,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Instruction_d9f4,
        __pivot: *mut Instruction,
    ) -> *mut Instruction {
        let result = __split_buffer_size_layout_5ad0::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_5ad0,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_TypeChecker_c211,
        __pivot: *mut TypeChecker,
    ) -> *mut TypeChecker {
        let result = __split_buffer_size_layout_6238::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_6238,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_VisitResult_f7bc,
        __pivot: *mut VisitResult,
    ) -> *mut VisitResult {
        let result = __split_buffer_size_layout_a00d::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_a00d,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___size_const_96b1b(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___size_const_7225a(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___size_const_31e9e(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___size_const_477d8(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __Cr___size_const_90b22(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___capacity_const_6fa1e(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___empty_const_36ee0(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___empty_const_78e16(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___empty_const_f064d(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __Cr___empty_const_02878(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___empty_const_63a24(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const JsonObject { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_952e {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const AggregateType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const BuiltinPointerType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_bd6f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const ClassType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_808d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const ExternMacro { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_const_Item_ptr_b7bd {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Item { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Type { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut optional_const_Type_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_GenericCallable_ptr_string {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_3114 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_SourcePosition_SourcePosition {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_0be7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_cefe {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_InstanceTypeTree {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_AggregateType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ff80 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_AstNode { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_dc1c {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Binding_LocalLabel {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_abed {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Binding_LocalValue {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_BitFieldStructType {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Declarable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_1780 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Namespace { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_unique_ptr_Rule_f1fb {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Rule { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_5157 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Symbol { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_unique_ptr_Type_a47b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Type { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_vector_string_789a {
    #[inline]
    pub unsafe fn __Cr___end_ptr_edc62(this: *mut Self) -> *mut vector_string { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_a7c9 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_Declaration_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___end_ptr_7917f(this: *mut Self) -> *mut usize { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Annotation { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Binding_LocalLabel { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BitField { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_a2f2 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BitFieldDeclaration { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Block { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Builtin_ptr_c74d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Builtin { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ClassFieldExpression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ConditionalAnnotation { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Declarable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Declaration { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DefinitionLocation { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut EnumDescription { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut EnumDescription_Entry { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut EnumEntry { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Field { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_bf04 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut GenericCallable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut GenericParameter { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_GenericType_ptr_bca7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut GenericType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut GlobalContext_KytheInlineMetadata {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Instruction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Item_allocator_Item {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Item { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut LabelAndTypes { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut LabelDeclaration { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Macro_ptr_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Macro { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_MatchedInput_8f2b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut MatchedInput { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Method { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut NameAndExpression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_323d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut NameAndTypeExpression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Namespace_ptr_3cd9 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Namespace { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ObjectSlotKind_9279 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ObjectSlotKind { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ParseResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ce57 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut RuntimeFunction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Signature { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_SourceId_allocator_SourceId {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut SourceId { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_SourcePosition_f78b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut SourcePosition { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_d928 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut StructFieldExpression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr___end_ptr_c85f7(this: *mut Self) -> *mut *mut Symbol { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_dc01 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TorqueCompilationUnit { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __Cr___end_ptr_740b6(this: *mut Self) -> *mut TorqueMessage { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TryHandler_ptr_c719 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TryHandler { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypeAlias_ptr_5e10 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TypeAlias { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TypeChecker { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypeConstraint_fb73 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TypeConstraint { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TypeExpression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypeswitchCase_3a98 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TypeswitchCase { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Value_ptr_allocator_Value_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Value { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut VisitResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Function_Parameter { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TemplateParameter { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_251d {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *const JsonObject {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_56dd {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *const BuiltinPointerType {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_const_Type_ptr_081d {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *const Type { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_af7d {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const optional_const_Type_ptr {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___end_ptr_const_204e0(this: *const Self) -> *const pair_string_string {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_9387 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_GenericCallable_ptr_string {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___end_ptr_const_85849(this: *const Self) -> *const string {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_aea8 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_AggregateType {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_a736 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_BitFieldStructType {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_7e5b {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_Declarable {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_c905 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Binding_LocalLabel {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BitField { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Block_ptr_allocator_Block_ptr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Block { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ClassFieldExpression {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ConditionalAnnotation {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Declarable_ptr_84af {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Declarable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Declaration_ptr_888a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Declaration {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_3f6a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const DefinitionLocation {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const EnumDescription_Entry {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Expression_ptr_4f0a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Field { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_GenericParameter_d0dc {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const GenericParameter {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Identifier_ptr_0b73 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Instruction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const LabelAndTypes { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const LabelDeclaration {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Method_ptr_allocator_Method_ptr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Method { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_496e {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const NameAndExpression {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Signature { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Statement_ptr_6a9b {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Symbol_ptr_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Symbol { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const TorqueMessage { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_619a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut TypeExpression {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const VisitResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Function_Parameter {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_a871 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const TemplateParameter {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const JsonValue { (*this).__begin_.add((*this).__size_) }
}
