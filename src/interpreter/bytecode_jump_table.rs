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
    pub constant_pool_index: usize,
    pub switch_bytecode_offset: usize,
    pub switch_bytecode_operand_scale: OperandScale,
    pub size: i32,
    pub case_value_base: i32,
}

impl BytecodeJumpTable {
    /// Constructs a new BytecodeJumpTable starting at |constant_pool_index|, with
    /// the given |size|, where the case values of the table start at
    /// |case_value_base|.
    #[inline]
    pub unsafe fn new(constant_pool_index: usize, size: i32, case_value_base: i32, zone: *mut Zone) -> Self {
        Self {
            constant_pool_index,
            switch_bytecode_offset: Self::INVALID_OFFSET,
            switch_bytecode_operand_scale: operand_scale::SINGLE,
            size,
            case_value_base,
        }
    }

    #[inline]
    pub unsafe fn constant_pool_index(this: *const Self) -> usize { (*this).constant_pool_index }

    #[inline]
    // DCHECK_NE(switch_bytecode_offset, INVALID_OFFSET);
    pub unsafe fn switch_bytecode_offset(this: *const Self) -> usize { (*this).switch_bytecode_offset }

    #[inline]
    pub unsafe fn switch_bytecode_operand_scale(this: *const Self) -> OperandScale {
        (*this).switch_bytecode_operand_scale
    }

    #[inline]
    pub unsafe fn case_value_base(this: *const Self) -> i32 { (*this).case_value_base }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size }

    #[inline]
    // DCHECK_GE(case_value, case_value_base);
    pub unsafe fn constant_pool_entry_for(this: *mut Self, case_value: i32) -> usize {
        (*this).constant_pool_index.wrapping_add(case_value as usize).wrapping_sub((*this).case_value_base as usize)
    }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: i32) { (*this).size = size; }

    pub const INVALID_OFFSET: usize = usize::MAX;

    #[inline]
    pub unsafe fn set_switch_bytecode_offset(this: *mut Self, offset: usize, scale: OperandScale) {
        rt::dcheck!((*this).switch_bytecode_offset == Self::INVALID_OFFSET);
        (*this).switch_bytecode_offset = offset;
        (*this).switch_bytecode_operand_scale = scale;
    }
}
