// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/safepoint-table-base.h

/// Both Turbofan and Maglev safepoint tables store the stack slots as the first
/// data entry in the header.
pub const kSafepointTableStackSlotsOffset: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointEntryBase {
    pub pc_: i32,
    /// The default values are only used by the default constructor, which is
    /// only used for uninitialized entries. Allowing the compiler to zero out
    /// the entire memory range is more useful than initializing to {kNo...}.
    pub deopt_index_: i32,
    pub trampoline_pc_: i32,
}

impl SafepointEntryBase {
    pub const kNoDeoptIndex: i32 = -1;

    pub const kNoTrampolinePC: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self { Self { pc_: 0, deopt_index_: 0, trampoline_pc_: 0 } }

    #[inline]
    pub unsafe fn new_i32(pc: i32, deopt_index: i32, trampoline_pc: i32) -> Self {
        Self { pc_: pc, deopt_index_: deopt_index, trampoline_pc_: trampoline_pc }
    }

    #[inline]
    pub unsafe fn is_initialized(self) -> bool { self.pc_ != 0 }

    #[inline]
    pub unsafe fn pc(self) -> i32 { self.pc_ }

    #[inline]
    pub unsafe fn trampoline_pc(self) -> i32 { self.trampoline_pc_ }

    #[inline]
    pub unsafe fn has_deoptimization_index(self) -> bool { self.deopt_index_ != Self::kNoDeoptIndex }

    #[inline]
    pub unsafe fn deoptimization_index(self) -> i32 { self.deopt_index_ }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).pc_ = 0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilderBase {
    pub safepoint_table_offset_: i32,
}

impl SafepointTableBuilderBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { safepoint_table_offset_: Self::kNoSafepointTableOffset } }

    #[inline]
    pub unsafe fn safepoint_table_offset(self) -> i32 { self.safepoint_table_offset_ }

    #[inline]
    pub unsafe fn set_safepoint_table_offset(this: *mut Self, offset: i32) { (*this).safepoint_table_offset_ = offset; }

    pub const kNoSafepointTableOffset: i32 = -1;
}
