// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-source-info.cc, src/interpreter/bytecode-source-info.h

use crate::lib::ostream::{ostream, print_i8};

/// Source code position information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfo {
    pub position_type: BytecodeSourceInfoPositionType,
    pub source_position: i32,
    pub is_breakable: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeSourceInfoPositionType {
    None,
    Expression,
    Statement,
}

impl BytecodeSourceInfo {
    pub const UNINITIALIZED_POSITION: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            position_type: BytecodeSourceInfoPositionType::None,
            source_position: Self::UNINITIALIZED_POSITION,
            is_breakable: true,
        }
    }

    #[inline]
    pub unsafe fn with_source_position(source_position: i32, is_statement: bool, is_breakable: bool) -> Self {
        rt::dcheck!(source_position >= 0);
        Self {
            position_type: if is_statement {
                BytecodeSourceInfoPositionType::Statement
            } else {
                BytecodeSourceInfoPositionType::Expression
            },
            source_position,
            is_breakable,
        }
    }

    /// Makes instance into a statement position.
    #[inline]
    pub unsafe fn make_statement_position(this: *mut Self, source_position: i32, is_breakable: bool) {
        // Statement positions can be replaced by other statement
        // positions. For example , "for (x = 0; x < 3; ++x) 7;" has a
        // statement position associated with 7 but no bytecode associated
        // with it. Then Next is emitted after the body and has
        // statement position and overrides the existing one.
        (*this).position_type = BytecodeSourceInfoPositionType::Statement;
        (*this).source_position = source_position;
        (*this).is_breakable = is_breakable;
    }

    /// Makes instance into an expression position. Instance should not
    /// be a statement position otherwise it could be lost and impair the
    /// debugging experience.
    #[inline]
    pub unsafe fn make_expression_position(this: *mut Self, source_position: i32) {
        rt::dcheck!(!Self::is_statement(this));
        (*this).position_type = BytecodeSourceInfoPositionType::Expression;
        (*this).source_position = source_position;
        (*this).is_breakable = true;
    }

    /// Forces an instance into an expression position.
    #[inline]
    pub unsafe fn force_expression_position(this: *mut Self, source_position: i32) {
        (*this).position_type = BytecodeSourceInfoPositionType::Expression;
        (*this).source_position = source_position;
    }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn source_position(this: *const Self) -> i32 { (*this).source_position }

    #[inline]
    pub unsafe fn is_statement(this: *const Self) -> bool {
        matches!((*this).position_type, BytecodeSourceInfoPositionType::Statement)
    }

    #[inline]
    pub unsafe fn is_expression(this: *const Self) -> bool {
        matches!((*this).position_type, BytecodeSourceInfoPositionType::Expression)
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        !matches!((*this).position_type, BytecodeSourceInfoPositionType::None)
    }

    #[inline]
    pub unsafe fn set_invalid(this: *mut Self) {
        (*this).position_type = BytecodeSourceInfoPositionType::None;
        (*this).source_position = Self::UNINITIALIZED_POSITION;
    }

    #[inline]
    pub unsafe fn is_breakable(this: *const Self) -> bool { (*this).is_breakable }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).position_type == (*other).position_type && (*this).source_position == (*other).source_position
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        (*this).position_type != (*other).position_type || (*this).source_position != (*other).source_position
    }
}

pub unsafe fn print_bytecode_source_info(os: *mut ostream, info: *const BytecodeSourceInfo) -> *mut ostream {
    if BytecodeSourceInfo::is_valid(info) {
        let description: i8 = if BytecodeSourceInfo::is_statement(info) { b'S' as i8 } else { b'E' as i8 };
        print_i8(
            print_i8(
                print_i8(ostream::shl_i32(os, BytecodeSourceInfo::source_position(info)), b' ' as i8),
                description,
            ),
            b'>' as i8,
        );
    }
    os
}
