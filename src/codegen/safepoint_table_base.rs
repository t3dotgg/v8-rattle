// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/safepoint-table-base.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Both Turbofan and Maglev safepoint tables store the stack slots as the first
/// data entry in the header.
pub const SAFEPOINT_TABLE_STACK_SLOTS_OFFSET: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointEntryBase {
    pub pc: i32,
    /// The default values are only used by the default constructor, which is
    /// only used for uninitialized entries. Allowing the compiler to zero out
    /// the entire memory range is more useful than initializing to {No...}.
    pub deopt_index: i32,
    pub trampoline_pc: i32,
}

impl SafepointEntryBase {
    pub const NO_DEOPT_INDEX: i32 = -1;

    pub const NO_TRAMPOLINE_PC: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self { Self { pc: 0, deopt_index: 0, trampoline_pc: 0 } }

    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn with_pc(pc: i32, deopt_index: i32, trampoline_pc: i32) -> Self {
        Self { pc, deopt_index, trampoline_pc }
    }

    #[inline]
    pub unsafe fn is_initialized(self) -> bool { self.pc != 0 }

    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn pc(self) -> i32 { self.pc }

    #[inline]
    pub unsafe fn trampoline_pc(self) -> i32 { self.trampoline_pc }

    #[inline]
    pub unsafe fn has_deoptimization_index(self) -> bool { self.deopt_index != Self::NO_DEOPT_INDEX }

    #[inline]
    // DCHECK(has_deoptimization_index());
    pub unsafe fn deoptimization_index(self) -> i32 { self.deopt_index }

    #[inline]
    pub unsafe fn reset(&self) { self.m().pc = 0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilderBase {
    pub safepoint_table_offset: i32,
}

impl SafepointTableBuilderBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { safepoint_table_offset: Self::NO_SAFEPOINT_TABLE_OFFSET } }

    #[inline]
    // DCHECK(emitted());
    pub unsafe fn safepoint_table_offset(self) -> i32 { self.safepoint_table_offset }

    #[inline]
    pub unsafe fn set_safepoint_table_offset(&self, offset: i32) {
        // DCHECK(!emitted());
        self.m().safepoint_table_offset = offset;
        // DCHECK(emitted());
    }

    pub const NO_SAFEPOINT_TABLE_OFFSET: i32 = -1;
}
