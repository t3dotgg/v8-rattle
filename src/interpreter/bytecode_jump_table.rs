// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-jump-table.h

use crate::src::interpreter::bytecode_operands::{OperandScale, operand_scale};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new(constant_pool_index: usize, size: i32, case_value_base: i32, zone: Ptr<Zone>) -> Self {
        Self {
            constant_pool_index,
            switch_bytecode_offset: Self::INVALID_OFFSET,
            switch_bytecode_operand_scale: operand_scale::SINGLE,
            size,
            case_value_base,
        }
    }

    #[inline]
    pub unsafe fn constant_pool_index(&self) -> usize { self.constant_pool_index }

    #[inline]
    // DCHECK_NE(switch_bytecode_offset, INVALID_OFFSET);
    pub unsafe fn switch_bytecode_offset(&self) -> usize { self.switch_bytecode_offset }

    #[inline]
    pub unsafe fn switch_bytecode_operand_scale(&self) -> OperandScale { self.switch_bytecode_operand_scale }

    #[inline]
    pub unsafe fn case_value_base(&self) -> i32 { self.case_value_base }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size }

    #[inline]
    // DCHECK_GE(case_value, case_value_base);
    pub unsafe fn constant_pool_entry_for(&self, case_value: i32) -> usize {
        self.constant_pool_index.wrapping_add(case_value as usize).wrapping_sub(self.case_value_base as usize)
    }

    #[inline]
    pub unsafe fn set_size(&self, size: i32) { self.m().size = size; }

    pub const INVALID_OFFSET: usize = usize::MAX;

    #[inline]
    pub unsafe fn set_switch_bytecode_offset(&self, offset: usize, scale: OperandScale) {
        rt::dcheck!(self.switch_bytecode_offset == Self::INVALID_OFFSET);
        self.m().switch_bytecode_offset = offset;
        self.m().switch_bytecode_operand_scale = scale;
    }
}
