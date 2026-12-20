// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-source-info.cc, src/interpreter/bytecode-source-info.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, ostream};

pub unsafe fn op_shl(os: *mut ostream, info: *const BytecodeSourceInfo) -> *mut ostream {
    if BytecodeSourceInfo::is_valid(info) {
        let description: i8 = if BytecodeSourceInfo::is_statement(info) { b'S' as i8 } else { b'E' as i8 };
        op_shl_char_traits_i8(
            op_shl_char_traits_i8(
                op_shl_char_traits_i8(ostream::op_shl_i32(os, BytecodeSourceInfo::source_position(info)), b' ' as i8),
                description,
            ),
            b'>' as i8,
        );
    }
    os
}

/// Source code position information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfo {
    pub position_type_: BytecodeSourceInfo_PositionType,
    pub source_position_: i32,
    pub is_breakable_: bool,
}

impl BytecodeSourceInfo {
    pub const kUninitializedPosition: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            position_type_: bytecode_source_info_position_type::kNone,
            source_position_: Self::kUninitializedPosition,
            is_breakable_: true,
        }
    }

    #[inline]
    pub unsafe fn new_i32(source_position: i32, is_statement: bool, is_breakable: bool) -> Self {
        Self {
            position_type_: if is_statement {
                bytecode_source_info_position_type::kStatement
            } else {
                bytecode_source_info_position_type::kExpression
            },
            source_position_: source_position,
            is_breakable_: is_breakable,
        }
    }

    /// Makes instance into a statement position.
    #[inline]
    pub unsafe fn MakeStatementPosition(this: *mut Self, source_position: i32, is_breakable: bool) {
        // Statement positions can be replaced by other statement
        // positions. For example , "for (x = 0; x < 3; ++x) 7;" has a
        // statement position associated with 7 but no bytecode associated
        // with it. Then Next is emitted after the body and has
        // statement position and overrides the existing one.
        (*this).position_type_ = bytecode_source_info_position_type::kStatement;
        (*this).source_position_ = source_position;
        (*this).is_breakable_ = is_breakable;
    }

    /// Makes instance into an expression position. Instance should not
    /// be a statement position otherwise it could be lost and impair the
    /// debugging experience.
    #[inline]
    pub unsafe fn MakeExpressionPosition(this: *mut Self, source_position: i32) {
        (*this).position_type_ = bytecode_source_info_position_type::kExpression;
        (*this).source_position_ = source_position;
        (*this).is_breakable_ = true;
    }

    /// Forces an instance into an expression position.
    #[inline]
    pub unsafe fn ForceExpressionPosition(this: *mut Self, source_position: i32) {
        (*this).position_type_ = bytecode_source_info_position_type::kExpression;
        (*this).source_position_ = source_position;
    }

    #[inline]
    pub unsafe fn source_position(this: *const Self) -> i32 { (*this).source_position_ }

    #[inline]
    pub unsafe fn is_statement(this: *const Self) -> bool {
        (*this).position_type_ == bytecode_source_info_position_type::kStatement
    }

    #[inline]
    pub unsafe fn is_expression(this: *const Self) -> bool {
        (*this).position_type_ == bytecode_source_info_position_type::kExpression
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        (*this).position_type_ != bytecode_source_info_position_type::kNone
    }

    #[inline]
    pub unsafe fn set_invalid(this: *mut Self) {
        (*this).position_type_ = bytecode_source_info_position_type::kNone;
        (*this).source_position_ = Self::kUninitializedPosition;
    }

    #[inline]
    pub unsafe fn is_breakable(this: *const Self) -> bool { (*this).is_breakable_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).position_type_ == (*other).position_type_ && (*this).source_position_ == (*other).source_position_
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        (*this).position_type_ != (*other).position_type_ || (*this).source_position_ != (*other).source_position_
    }
}

pub type BytecodeSourceInfo_PositionType = u8;
pub mod bytecode_source_info_position_type {
    pub const kNone: u8 = 0;
    pub const kExpression: u8 = 1;
    pub const kStatement: u8 = 2;
}
