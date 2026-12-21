// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/macro-assembler.h

use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::execution::frames::{StackFrame, StackFrameType};
use rt::{Place as _, Ptr, Text as _};

/// Helper types to make boolean flag easier to read at call-site.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvokeType {
    Call,
    Jump,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JumpMode {
    /// Does a direct jump to the given address
    Jump,
    /// Pushes the given address as the current return address and
    /// does a return
    PushAndReturn,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmiCheck {
    Omit,
    Inline,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReadOnlyCheck {
    Omit,
    Inline,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComparisonMode {
    /// The default compare mode will use a 32-bit comparison when pointer
    /// compression is enabled and the root is a tagged value.
    Default,
    /// This mode can be used when the value to compare may not be located inside
    /// the main pointer compression cage.
    FullPointer,
    /// The caller only tests the result for equality, so the comparison may
    /// leave every flag other than Z undefined.
    EqualityOnly,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetIsolateDataSlots {
    No,
    Yes,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArgumentAdaptionMode {
    Adapt,
    DontAdapt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameScope {
    pub masm: Ptr<MacroAssembler>,
    pub type_: StackFrameType,
    pub old_has_frame: bool,
}

impl FrameScope {
    #[inline]
    pub unsafe fn new(masm: Ptr<MacroAssembler>, type_: StackFrameType) -> Self {
        let this = Self { masm, type_, old_has_frame: masm.has_frame() };
        masm.set_has_frame(true);
        if type_ != StackFrame::MANUAL && this.type_ != StackFrame::NO_FRAME_TYPE {
            masm.enter_frame(type_);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.type_ != StackFrame::MANUAL && self.type_ != StackFrame::NO_FRAME_TYPE {
            self.masm.leave_frame(self.type_);
        }
        self.masm.set_has_frame(self.old_has_frame);
    }
}

impl rt::Destroy for FrameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameScope) { FrameScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowExternalCallThatCantCauseGC {
    pub base: FrameScope,
}

rt::derives!(AllowExternalCallThatCantCauseGC, base: FrameScope);

impl AllowExternalCallThatCantCauseGC {
    #[inline]
    pub unsafe fn destroy(&self) { FrameScope::destroy(self); }

    #[inline]
    pub unsafe fn new(masm: Ptr<MacroAssembler>) -> Self {
        Self { base: FrameScope::new(masm, StackFrame::NO_FRAME_TYPE) }
    }
}

impl rt::Destroy for AllowExternalCallThatCantCauseGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowExternalCallThatCantCauseGC) { AllowExternalCallThatCantCauseGC::destroy(&*this) }
}

/// Prevent the use of the RootArray during the lifetime of this
/// scope object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoRootArrayScope {
    pub masm: Ptr<MacroAssembler>,
    pub old_value: bool,
}

impl NoRootArrayScope {
    #[inline]
    pub unsafe fn new(masm: Ptr<MacroAssembler>) -> Self {
        let this = Self { masm, old_value: masm.root_array_available() };
        masm.set_root_array_available(false);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.masm.set_root_array_available(self.old_value); }
}

impl rt::Destroy for NoRootArrayScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoRootArrayScope) { NoRootArrayScope::destroy(&*this) }
}
