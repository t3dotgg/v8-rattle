// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/trap-handler.h

use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::trap_handler::handler_outside::{g_can_enable_trap_handler, g_is_trap_handler_enabled};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrappingInstructionData {
    /// The offset of this instruction from the start of its code object.
    /// Wasm code never grows larger than 2GB, so uint32_t is sufficient.
    pub instr_offset: u32,
}

pub const kInvalidIndex: i32 = -1;

#[inline]
pub unsafe fn IsTrapHandlerEnabled() -> bool {
    // Disallow enabling the trap handler after retrieving the current value.
    // Re-enabling them late can produce issues because code or objects might have
    // been generated under the assumption that trap handlers are disabled.
    // Note: We test before setting to avoid contention by an unconditional write.
    if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
        g_can_enable_trap_handler.p() as *const __Cr___atomic_base_65f19<bool>,
        memory_order_relaxed,
    ) {
        <__Cr___atomic_base_65f19<bool>>::store(
            g_can_enable_trap_handler.p() as *mut __Cr___atomic_base_65f19<bool>,
            false,
            memory_order_relaxed,
        );
    }
    *g_is_trap_handler_enabled.p()
}
