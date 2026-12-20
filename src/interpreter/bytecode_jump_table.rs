// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-jump-table.h

use crate::src::interpreter::bytecode_operands::{OperandScale, operand_scale};
use crate::src::zone::zone::Zone;

/// A jump table for a set of targets in a bytecode array. When an entry in the
/// table is bound, it represents a known position in the bytecode array. If no
/// entries match, the switch falls through.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeJumpTable {
    pub constant_pool_index_: usize,
    pub switch_bytecode_offset_: usize,
    pub switch_bytecode_operand_scale_: OperandScale,
    pub size_: i32,
    pub case_value_base_: i32,
}

impl BytecodeJumpTable {
    /// Constructs a new BytecodeJumpTable starting at |constant_pool_index|, with
    /// the given |size|, where the case values of the table start at
    /// |case_value_base|.
    #[inline]
    pub unsafe fn new(constant_pool_index: usize, size: i32, case_value_base: i32, zone: *mut Zone) -> Self {
        Self {
            constant_pool_index_: constant_pool_index,
            switch_bytecode_offset_: Self::kInvalidOffset,
            switch_bytecode_operand_scale_: operand_scale::kSingle,
            size_: size,
            case_value_base_: case_value_base,
        }
    }

    #[inline]
    pub unsafe fn constant_pool_index(this: *const Self) -> usize { (*this).constant_pool_index_ }

    #[inline]
    pub unsafe fn switch_bytecode_offset(this: *const Self) -> usize { (*this).switch_bytecode_offset_ }

    #[inline]
    pub unsafe fn switch_bytecode_operand_scale(this: *const Self) -> OperandScale {
        (*this).switch_bytecode_operand_scale_
    }

    #[inline]
    pub unsafe fn case_value_base(this: *const Self) -> i32 { (*this).case_value_base_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }

    #[inline]
    pub unsafe fn ConstantPoolEntryFor(this: *mut Self, case_value: i32) -> usize {
        (*this).constant_pool_index_.wrapping_add(case_value as usize).wrapping_sub((*this).case_value_base_ as usize)
    }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: i32) { (*this).size_ = size; }

    pub const kInvalidOffset: usize = usize::MAX;

    #[inline]
    pub unsafe fn set_switch_bytecode_offset(this: *mut Self, offset: usize, scale: OperandScale) {
        (*this).switch_bytecode_offset_ = offset;
        (*this).switch_bytecode_operand_scale_ = scale;
    }
}
