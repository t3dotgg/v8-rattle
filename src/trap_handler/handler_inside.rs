// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-inside.cc

use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::trap_handler::handler_shared::{
    gCodeObjects, gCoveredMemoryRecordsHead, gNumCodeObjects, gRecoveredTrapCount,
};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::trap_handler::trap_handler_internal::{CodeProtectionInfo, CoveredMemoryRecordsLock, MetadataLock};

// PLEASE READ BEFORE CHANGING THIS FILE!
//
// This file implements the out of bounds trap handler for
// WebAssembly. Trap handlers are notoriously difficult to get
// right, and getting it wrong can lead to security
// vulnerabilities. In order to minimize this risk, here are some
// rules to follow.
//
// 1. Do not introduce any new external dependencies. This file needs
//    to be self contained so it is easy to audit everything that a
//    trap handler might do.
//
// 2. Any changes must be reviewed by someone from the crash reporting
//    or security team. See OWNERS for suggested reviewers.
//
// For more information, see:
// https://docs.google.com/document/d/17y4kxuHFrVxAiuCP_FFtFA2HP5sNPsCD10KEx17Hz6M
//
// This file contains most of the code that actually runs in a trap handler
// context. Some additional code is used both inside and outside the trap
// handler. This code can be found in handler-shared.cc.

/// This function contains the platform independent portions of fault
/// classification.
pub unsafe fn IsFaultAddressCovered(fault_addr: usize) -> bool {
    // TODO(eholk): broad code range check

    // Taking locks in the trap handler is risky because a fault in the trap
    // handler itself could lead to a deadlock when attempting to acquire the
    // lock again. We guard against this with the TrapHandlerGuard: the lock may
    // only be taken when the guard is active on the current thread (the lock
    // constructor ensures this), in which case the trap handler will bail out
    // before trying to take the lock.
    rt::local!(lock_holder, MetadataLock);
    MetadataLock::ctor(lock_holder);
    let _lock_holder = rt::guard(lock_holder);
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
                // The offset must fit in 32 bit, see comment on
                // TrappingInstructionData::instr_offset.
                let mut j: u32 = 0;
                while (j as usize) < (*data).num_trapping_instructions {
                    if (*(&raw const (*data).instructions as *const TrappingInstructionData).offset(j as isize))
                        .instr_offset
                        == offset
                    {
                        // Hurray again, we found the actual instruction.
                        <__Cr___atomic_base_65f19<usize>>::store(
                            &raw mut (*gRecoveredTrapCount.p()).base.base,
                            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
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
    rt::local!(lock_holder, CoveredMemoryRecordsLock);
    CoveredMemoryRecordsLock::ctor(lock_holder);
    let _lock_holder = rt::guard(lock_holder);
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
