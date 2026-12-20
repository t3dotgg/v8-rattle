// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/macro-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::execution::frames::{StackFrame, StackFrame_Type};

/// Helper types to make boolean flag easier to read at call-site.
pub type InvokeType = i32;
pub mod invoke_type {
    pub const kCall: i32 = 0;
    pub const kJump: i32 = 1;
}

pub type JumpMode = i32;
pub mod jump_mode {
    /// Does a direct jump to the given address
    pub const kJump: i32 = 0;
    /// Pushes the given address as the current return address and
    /// does a return
    pub const kPushAndReturn: i32 = 1;
}

pub type SmiCheck = i32;
pub mod smi_check {
    pub const kOmit: i32 = 0;
    pub const kInline: i32 = 1;
}

pub type ReadOnlyCheck = i32;
pub mod read_only_check {
    pub const kOmit: i32 = 0;
    pub const kInline: i32 = 1;
}

pub type ComparisonMode = i32;
pub mod comparison_mode {
    /// The default compare mode will use a 32-bit comparison when pointer
    /// compression is enabled and the root is a tagged value.
    pub const kDefault: i32 = 0;
    /// This mode can be used when the value to compare may not be located inside
    /// the main pointer compression cage.
    pub const kFullPointer: i32 = 1;
    /// The caller only tests the result for equality, so the comparison may
    /// leave every flag other than Z undefined.
    pub const kEqualityOnly: i32 = 2;
}

pub type SetIsolateDataSlots = i32;
pub mod set_isolate_data_slots {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

pub type ArgumentAdaptionMode = i32;
pub mod argument_adaption_mode {
    pub const kAdapt: i32 = 0;
    pub const kDontAdapt: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameScope {
    pub masm_: *mut MacroAssembler,
    pub type_: StackFrame_Type,
    pub old_has_frame_: bool,
}

impl rt::Destroy for FrameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameScope) { FrameScope::dtor(this) }
}

impl FrameScope {
    #[inline]
    pub unsafe fn new(masm: *mut MacroAssembler, type_: StackFrame_Type, loc: SourceLocation) -> Self {
        let this = Self {
            masm_: masm,
            type_,
            old_has_frame_: MacroAssemblerBase::has_frame(masm as *const MacroAssemblerBase),
        };
        MacroAssemblerBase::set_has_frame(masm as *mut MacroAssemblerBase, true);
        if type_ != StackFrame::MANUAL && this.type_ != StackFrame::NO_FRAME_TYPE {
            MacroAssembler::EnterFrame(masm, type_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).type_ != StackFrame::MANUAL && (*this).type_ != StackFrame::NO_FRAME_TYPE {
            MacroAssembler::LeaveFrame((*this).masm_, (*this).type_);
        }
        MacroAssemblerBase::set_has_frame((*this).masm_ as *mut MacroAssemblerBase, (*this).old_has_frame_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowExternalCallThatCantCauseGC {
    pub base: FrameScope,
}

impl rt::Destroy for AllowExternalCallThatCantCauseGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowExternalCallThatCantCauseGC) { AllowExternalCallThatCantCauseGC::dtor(this) }
}

impl AllowExternalCallThatCantCauseGC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameScope::dtor(this as *mut FrameScope); }

    #[inline]
    pub unsafe fn new(masm: *mut MacroAssembler) -> Self {
        Self { base: FrameScope::new(masm, StackFrame::NO_FRAME_TYPE, SourceLocation::new()) }
    }
}

/// Prevent the use of the RootArray during the lifetime of this
/// scope object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoRootArrayScope {
    pub masm_: *mut MacroAssembler,
    pub old_value_: bool,
}

impl rt::Destroy for NoRootArrayScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoRootArrayScope) { NoRootArrayScope::dtor(this) }
}

impl NoRootArrayScope {
    #[inline]
    pub unsafe fn new(masm: *mut MacroAssembler) -> Self {
        let this = Self {
            masm_: masm,
            old_value_: MacroAssemblerBase::root_array_available(masm as *const MacroAssemblerBase),
        };
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MacroAssemblerBase::set_root_array_available((*this).masm_ as *mut MacroAssemblerBase, (*this).old_value_);
    }
}
