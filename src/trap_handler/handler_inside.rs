// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-inside.cc

use crate::lib::__atomic::atomic::__atomic_base_usize_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::trap_handler::handler_shared::{
    gCodeObjects, gCoveredMemoryRecordsHead, gNumCodeObjects, gRecoveredTrapCount,
};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::trap_handler::trap_handler_internal::{CodeProtectionInfo, CoveredMemoryRecordsLock, MetadataLock};

// This function contains the platform independent portions of fault
// classification.
pub unsafe fn IsFaultAddressCovered(fault_addr: usize) -> bool {
    // Taking locks in the trap handler is risky because a fault in the trap
    // handler itself could lead to a deadlock when attempting to acquire the
    // lock again. We guard against this with the TrapHandlerGuard: the lock may
    // only be taken when the guard is active on the current thread (the lock
    // constructor ensures this), in which case the trap handler will bail out
    // before trying to take the lock.
    let mut lock_holder = rt::room!(MetadataLock);
    MetadataLock::ctor(&raw mut lock_holder);
    let _lock_holder = rt::guard(&raw mut lock_holder);
    let mut i: usize = 0;
    while i < *gNumCodeObjects.p() {
        'next: {
            let data = (*(*gCodeObjects.p()).add(i)).code_info as *const CodeProtectionInfo;
            if data.is_null() {
                break 'next;
            }
            let base = (*data).base;
            if fault_addr >= base && fault_addr < base.wrapping_add((*data).size) {
                // Hurray, we found the code object. Check for protected addresses.
                let offset = fault_addr.wrapping_sub(base) as u32;
                let mut j: u32 = 0;
                while (j as usize) < (*data).num_trapping_instructions {
                    if (*(&raw const (*data).instructions as *const TrappingInstructionData).offset(j as isize))
                        .instr_offset
                        == offset
                    {
                        // Hurray again, we found the actual instruction.
                        __atomic_base_usize_0::store(
                            &raw mut (*gRecoveredTrapCount.p()).base.base,
                            __atomic_base_usize_0::load(
                                &raw const (*gRecoveredTrapCount.p()).base.base,
                                memory_order_relaxed,
                            )
                            .wrapping_add(1),
                            memory_order_relaxed,
                        );
                        return true;
                    }
                    j = j.wrapping_add(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn IsAccessedMemoryCovered(addr: usize) -> bool {
    let mut lock_holder = rt::room!(CoveredMemoryRecordsLock);
    CoveredMemoryRecordsLock::ctor(&raw mut lock_holder);
    let _lock_holder = rt::guard(&raw mut lock_holder);
    // Check if the access is inside any registered memory (including its
    // guard regions).
    let mut current = *gCoveredMemoryRecordsHead.p();
    while !current.is_null() {
        if addr >= (*current).base && addr < (*current).base.wrapping_add((*current).size) {
            return true;
        }
        current = (*current).next;
    }
    false
}
