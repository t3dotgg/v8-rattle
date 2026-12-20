// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounds.h

use crate::src::ast::ast::AstNode_NodeType;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::reloc_info::RelocInfo_Mode;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind};
use crate::src::execution::frames::StackFrame_Type;
use crate::src::interpreter::bytecode_operands::OperandType;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::parsing::expression_scope::{
    ExpressionScope_ParserTypes_Parser_ScopeType, ExpressionScope_ParserTypes_PreParser_ScopeType,
};
use crate::src::parsing::keywords_gen::Enum;
use crate::src::parsing::parser_base::ParsePropertyKind;
use crate::src::parsing::preparser::PreParserIdentifier_Type;
use crate::src::parsing::scanner::Scanner_NumberKind;
use crate::src::parsing::token::Token_Value;
use crate::src::roots::roots::RootIndex;

// Checks if value is in range [lower_limit, higher_limit] using a single
// branch.
#[inline]
pub unsafe fn IsInRange_i8_i8(value: i8, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn IsInRange_i32_i8(value: i32, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_i32_i32(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_i32_Enum(value: i32, lower_limit: Enum, higher_limit: Enum) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_isize_isize(value: isize, lower_limit: isize, higher_limit: isize) -> bool {
    // Use static_cast to support enum classes.
    (value as usize).wrapping_sub(lower_limit as usize) <= (higher_limit as usize).wrapping_sub(lower_limit as usize)
}

#[inline]
pub unsafe fn IsInRange_u8_i8(value: u8, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn IsInRange_u8_u8(value: u8, lower_limit: u8, higher_limit: u8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_u32_i8(value: u32, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_u32_i32(value: u32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_u32_u32(value: u32, lower_limit: u32, higher_limit: u32) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_usize_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_u16_i8(value: u16, lower_limit: i8, higher_limit: i8) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u16) <= (higher_limit as u16).wrapping_sub(lower_limit as u16)
}

#[inline]
pub unsafe fn IsInRange_u16_u16(value: u16, lower_limit: u16, higher_limit: u16) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_NodeType_NodeType(
    value: AstNode_NodeType,
    lower_limit: AstNode_NodeType,
    higher_limit: AstNode_NodeType,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_Builtin_Builtin(value: Builtin, lower_limit: Builtin, higher_limit: Builtin) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInRange_CodeKind_CodeKind(value: CodeKind, lower_limit: CodeKind, higher_limit: CodeKind) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_ElementsKind_ElementsKind(
    value: ElementsKind,
    lower_limit: ElementsKind,
    higher_limit: ElementsKind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
    value: ExpressionScope_ParserTypes_Parser_ScopeType,
    lower_limit: ExpressionScope_ParserTypes_Parser_ScopeType,
    higher_limit: ExpressionScope_ParserTypes_Parser_ScopeType,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
    value: ExpressionScope_ParserTypes_PreParser_ScopeType,
    lower_limit: ExpressionScope_ParserTypes_PreParser_ScopeType,
    higher_limit: ExpressionScope_ParserTypes_PreParser_ScopeType,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_FunctionKind_FunctionKind(
    value: FunctionKind,
    lower_limit: FunctionKind,
    higher_limit: FunctionKind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_InstanceType_InstanceType(
    value: InstanceType,
    lower_limit: InstanceType,
    higher_limit: InstanceType,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_ae2a(
    value: ParsePropertyKind,
    lower_limit: ParsePropertyKind,
    higher_limit: ParsePropertyKind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_Type_Type_Type_Type_Type_20_697a9(
    value: PreParserIdentifier_Type,
    lower_limit: PreParserIdentifier_Type,
    higher_limit: PreParserIdentifier_Type,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_Mode_Mode(
    value: RelocInfo_Mode,
    lower_limit: RelocInfo_Mode,
    higher_limit: RelocInfo_Mode,
) -> bool {
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn IsInRange_RootIndex_RootIndex(value: RootIndex, lower_limit: RootIndex, higher_limit: RootIndex) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_NumberKind_NumberKind(
    value: Scanner_NumberKind,
    lower_limit: Scanner_NumberKind,
    higher_limit: Scanner_NumberKind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_Type_Type_Type_Type_Type_20_a3e36(
    value: StackFrame_Type,
    lower_limit: StackFrame_Type,
    higher_limit: StackFrame_Type,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_Value_Value(value: Token_Value, lower_limit: Token_Value, higher_limit: Token_Value) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_Kind_Kind_Kind_Kind_Kind_20_d1e08(
    value: Simd128BinopOp_Kind,
    lower_limit: Simd128BinopOp_Kind,
    higher_limit: Simd128BinopOp_Kind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn base_IsInRange_Kind_Kind_Kind_Kind_Kind_20_609c2(
    value: Simd128UnaryOp_Kind,
    lower_limit: Simd128UnaryOp_Kind,
    higher_limit: Simd128UnaryOp_Kind,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInRange_OperandType_OperandType(
    value: OperandType,
    lower_limit: OperandType,
    higher_limit: OperandType,
) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

// Overload IsInRange for pointers. This can't be constexpr because of
// reinterpret_cast.
#[inline]
pub unsafe fn IsInRange(value: *mut rt::c_void, lower_limit: *mut rt::c_void, higher_limit: *mut rt::c_void) -> bool {
    IsInRange_usize_usize(value as usize, lower_limit as usize, higher_limit as usize)
}

// Like IsInRange but for the half-open range [lower_limit, higher_limit).
#[inline]
pub unsafe fn IsInHalfOpenRange_i32_i32(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) < (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn IsInHalfOpenRange_i32_u32(value: i32, lower_limit: u32, higher_limit: u32) -> bool {
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn IsInHalfOpenRange_usize_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

// Checks if [index, index+length) is in range [0, max). Note that this check
// works even if {index+length} would wrap around.
#[inline]
pub unsafe fn IsInBounds_u32(index: u32, length: u32, max: u32) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}

#[inline]
pub unsafe fn IsInBounds_usize(index: usize, length: usize, max: usize) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}
