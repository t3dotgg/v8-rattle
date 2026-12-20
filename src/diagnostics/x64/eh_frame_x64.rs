// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/eh-frame-x64.cc

use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::codegen::x64::register_x64::{Register, RegisterCode, kRegCode_rax, kRegCode_rbp, kRegCode_rsp, rsp};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::diagnostics::eh_frame::EhFrameWriter;

pub const kRaxDwarfCode: i32 = 0;

pub const kRbpDwarfCode: i32 = 6;

pub const kRspDwarfCode: i32 = 7;

pub const kRipDwarfCode: i32 = 16;

pub static EhFrameConstants_kCodeAlignmentFactor: rt::Const<i32> = rt::Const::new(1);

pub static EhFrameConstants_kDataAlignmentFactor: rt::Const<i32> = rt::Const::new(-8);

impl EhFrameWriter {
    /// Write the return address (pseudo) register code.
    pub unsafe fn WriteReturnAddressRegisterCode(this: *mut Self) { Self::WriteULeb128(this, kRipDwarfCode as u32); }

    /// Write directives to build the initial state in the CIE.
    pub unsafe fn WriteInitialStateInCie(this: *mut Self) {
        Self::SetBaseAddressRegisterAndOffset(this, rsp, kSystemPointerSize);
        // x64 rip (r16) has no Register instance associated.
        Self::RecordRegisterSavedToStack(this, kRipDwarfCode, -kSystemPointerSize);
    }

    // Platform specific functions implemented in eh-frame-<arch>.cc

    pub unsafe fn RegisterToDwarfCode(name: Register) -> i32 {
        match name.base.code() as RegisterCode {
            kRegCode_rbp => kRbpDwarfCode,
            kRegCode_rsp => kRspDwarfCode,
            kRegCode_rax => kRaxDwarfCode,
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }
}
