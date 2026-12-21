// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/trap-handler.h

use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::src::trap_handler::handler_outside::{G_CAN_ENABLE_TRAP_HANDLER, G_IS_TRAP_HANDLER_ENABLED};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrappingInstructionData {
    /// The offset of this instruction from the start of its code object.
    /// Wasm code never grows larger than 2GB, so uint32_t is sufficient.
    pub instr_offset: u32,
}

pub const INVALID_INDEX: i32 = -1;

#[inline]
pub unsafe fn is_trap_handler_enabled() -> bool {
    // Disallow enabling the trap handler after retrieving the current value.
    // Re-enabling them late can produce issues because code or objects might have
    // been generated under the assumption that trap handlers are disabled.
    // Note: We test before setting to avoid contention by an unconditional write.
    if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
        &*G_CAN_ENABLE_TRAP_HANDLER.p(),
        MEMORY_ORDER_RELAXED,
    ) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*G_CAN_ENABLE_TRAP_HANDLER.p(),
            false,
            MEMORY_ORDER_RELAXED,
        );
    }
    *G_IS_TRAP_HANDLER_ENABLED.p()
}
