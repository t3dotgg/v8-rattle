// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bounds.h

use crate::src::ast::ast::AstNodeNodeType;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOpKind, Simd128UnaryOpKind};
use crate::src::interpreter::bytecode_operands::OperandType;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::parsing::expression_scope::ExpressionScopeScopeType;
use crate::src::parsing::keywords_gen::Enum;
use crate::src::parsing::parser_base::ParsePropertyKind;
use crate::src::parsing::preparser::PreParserIdentifierType;
use crate::src::parsing::scanner::NumberKind;
use crate::src::parsing::token::TokenValue;
use crate::src::roots::roots::RootIndex;
use crate::src::strings::char_predicates::IsInRange;
use rt::{Place as _, Ptr, Text as _};

/// Checks if value is in range [lower_limit, higher_limit] using a single
/// branch.
#[inline]
pub unsafe fn is_in_range_i8(value: i8, lower_limit: i8, higher_limit: i8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_i32_i8(value: i32, lower_limit: i8, higher_limit: i8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_range(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_range_i32_enum(value: i32, lower_limit: Enum, higher_limit: Enum) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_range_isize(value: isize, lower_limit: isize, higher_limit: isize) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as usize).wrapping_sub(lower_limit as usize) <= (higher_limit as usize).wrapping_sub(lower_limit as usize)
}

#[inline]
pub unsafe fn is_in_range_u8_i8(value: u8, lower_limit: i8, higher_limit: i8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_u8_u8(value: u8, lower_limit: u8, higher_limit: u8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_range_u32_i8(value: u32, lower_limit: i8, higher_limit: i8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_range_u32_i32(value: u32, lower_limit: i32, higher_limit: i32) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_range_3(value: u32, lower_limit: u32, higher_limit: u32) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_range_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_range_u16(value: u16, lower_limit: i8, higher_limit: i8) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit as u16) <= (higher_limit as u16).wrapping_sub(lower_limit as u16)
}

#[inline]
pub unsafe fn is_in_range_2(value: u16, lower_limit: u16, higher_limit: u16) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) <= higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_range_node_type(
    value: AstNodeNodeType,
    lower_limit: AstNodeNodeType,
    higher_limit: AstNodeNodeType,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_code_kind(value: CodeKind, lower_limit: CodeKind, higher_limit: CodeKind) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_elements_kind(
    value: ElementsKind,
    lower_limit: ElementsKind,
    higher_limit: ElementsKind,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_scope_type(
    value: ExpressionScopeScopeType,
    lower_limit: ExpressionScopeScopeType,
    higher_limit: ExpressionScopeScopeType,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_function_kind(
    value: FunctionKind,
    lower_limit: FunctionKind,
    higher_limit: FunctionKind,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_parse_property_kind(
    value: ParsePropertyKind,
    lower_limit: ParsePropertyKind,
    higher_limit: ParsePropertyKind,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_pre_parser_identifier_type(
    value: PreParserIdentifierType,
    lower_limit: PreParserIdentifierType,
    higher_limit: PreParserIdentifierType,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_reloc_info_mode(
    value: RelocInfoMode,
    lower_limit: RelocInfoMode,
    higher_limit: RelocInfoMode,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_root_index(value: RootIndex, lower_limit: RootIndex, higher_limit: RootIndex) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u16).wrapping_sub(lower_limit as u16) <= (higher_limit as u16).wrapping_sub(lower_limit as u16)
}

#[inline]
pub unsafe fn is_in_range_number_kind(value: NumberKind, lower_limit: NumberKind, higher_limit: NumberKind) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) <= (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_range_token_value(value: TokenValue, lower_limit: TokenValue, higher_limit: TokenValue) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_simd128_binop_op_kind(
    value: Simd128BinopOpKind,
    lower_limit: Simd128BinopOpKind,
    higher_limit: Simd128BinopOpKind,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_simd128_unary_op_kind(
    value: Simd128UnaryOpKind,
    lower_limit: Simd128UnaryOpKind,
    higher_limit: Simd128UnaryOpKind,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

#[inline]
pub unsafe fn is_in_range_operand_type(
    value: OperandType,
    lower_limit: OperandType,
    higher_limit: OperandType,
) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u8).wrapping_sub(lower_limit as u8) <= (higher_limit as u8).wrapping_sub(lower_limit as u8)
}

rt::forward!(i8 as IsInRange: is_in_range(value: Self, lower_limit: Self, higher_limit: Self) -> bool = is_in_range_i8);
rt::forward!(u8 as IsInRange: is_in_range(value: Self, lower_limit: i8, higher_limit: i8) -> bool = is_in_range_u8_i8);
rt::forward!(u32 as IsInRange: is_in_range(value: Self, lower_limit: i8, higher_limit: i8) -> bool = is_in_range_u32_i8);
rt::forward!(u16 as IsInRange: is_in_range(value: Self, lower_limit: i8, higher_limit: i8) -> bool = is_in_range_u16);

/// Overload IsInRange for pointers. This can't be constexpr because of
/// reinterpret_cast.
#[inline]
// DCHECK_LE(lower_limit, higher_limit);
pub unsafe fn is_in_range_void(
    value: Ptr<rt::c_void>,
    lower_limit: Ptr<rt::c_void>,
    higher_limit: Ptr<rt::c_void>,
) -> bool {
    is_in_range_usize(value.raw() as usize, lower_limit.raw() as usize, higher_limit.raw() as usize)
}

/// Like IsInRange but for the half-open range [lower_limit, higher_limit).
#[inline]
pub unsafe fn is_in_half_open_range_i32(value: i32, lower_limit: i32, higher_limit: i32) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit as u32) < (higher_limit as u32).wrapping_sub(lower_limit as u32)
}

#[inline]
pub unsafe fn is_in_half_open_range_u32(value: i32, lower_limit: u32, higher_limit: u32) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    (value as u32).wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

#[inline]
pub unsafe fn is_in_half_open_range_usize(value: usize, lower_limit: usize, higher_limit: usize) -> bool {
    // DCHECK_LE(lower_limit, higher_limit);
    // Use static_cast to support enum classes.
    value.wrapping_sub(lower_limit) < higher_limit.wrapping_sub(lower_limit)
}

/// Checks if [index, index+length) is in range [0, max). Note that this check
/// works even if {index+length} would wrap around.
#[inline]
pub unsafe fn is_in_bounds_u32(index: u32, length: u32, max: u32) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}

#[inline]
pub unsafe fn is_in_bounds_usize(index: usize, length: usize, max: usize) -> bool {
    length <= max && index <= max.wrapping_sub(length)
}
