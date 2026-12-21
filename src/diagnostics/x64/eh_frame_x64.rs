// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/eh-frame-x64.cc

use crate::src::base::logging::unimplemented;
use crate::src::codegen::x64::register_x64::{RSP, Register, RegisterCode};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub const RAX_DWARF_CODE: i32 = 0;

pub const RBP_DWARF_CODE: i32 = 6;

pub const RSP_DWARF_CODE: i32 = 7;

pub const RIP_DWARF_CODE: i32 = 16;

pub static CODE_ALIGNMENT_FACTOR: rt::Const<i32> = rt::Const::new(1);

pub static DATA_ALIGNMENT_FACTOR: rt::Const<i32> = rt::Const::new(-8);

impl EhFrameWriter {
    /// Write the return address (pseudo) register code.
    pub unsafe fn write_return_address_register_code(&self) { self.write_u_leb128(RIP_DWARF_CODE as u32); }

    /// Write directives to build the initial state in the CIE.
    pub unsafe fn write_initial_state_in_cie(&self) {
        self.set_base_address_register_and_offset(RSP, SYSTEM_POINTER_SIZE);
        // x64 rip (r16) has no Register instance associated.
        self.record_register_saved_to_stack_i32(RIP_DWARF_CODE, -SYSTEM_POINTER_SIZE);
    }

    // Platform specific functions implemented in eh-frame-<arch>.cc

    pub unsafe fn register_to_dwarf_code(name: Register) -> i32 {
        match RegisterCode::try_from_raw(name.code() as u32) {
            Some(RegisterCode::RegCode_rbp) => RBP_DWARF_CODE,
            Some(RegisterCode::RegCode_rsp) => RSP_DWARF_CODE,
            Some(RegisterCode::RegCode_rax) => RAX_DWARF_CODE,
            _ => unimplemented!(),
        }
    }
}
