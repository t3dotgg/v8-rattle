// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-inside.cc

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::src::trap_handler::handler_shared::{
    G_CODE_OBJECTS, G_COVERED_MEMORY_RECORDS_HEAD, G_NUM_CODE_OBJECTS, G_RECOVERED_TRAP_COUNT,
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
pub unsafe fn is_fault_address_covered(fault_addr: usize) -> bool {
    // TODO(eholk): broad code range check

    // Taking locks in the trap handler is risky because a fault in the trap
    // handler itself could lead to a deadlock when attempting to acquire the
    // lock again. We guard against this with the TrapHandlerGuard: the lock may
    // only be taken when the guard is active on the current thread (the lock
    // constructor ensures this), in which case the trap handler will bail out
    // before trying to take the lock.
    rt::object!(lock_holder = MetadataLock::construct());
    let mut i: usize = 0;
    while i < *G_NUM_CODE_OBJECTS.p() {
        'next: {
            let data = (*(*G_CODE_OBJECTS.p()).add(i)).code_info as *const CodeProtectionInfo;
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
                        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                            &raw mut (*G_RECOVERED_TRAP_COUNT.p()).base.base,
                            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                                &raw const (*G_RECOVERED_TRAP_COUNT.p()).base.base,
                                MEMORY_ORDER_RELAXED,
                            )
                            .wrapping_add(1),
                            MEMORY_ORDER_RELAXED,
                        );
                        return true;
                    }
                    j = j.wrapping_add(1);
                }
            }
        }
        i += 1;
    }
    false
}

pub unsafe fn is_accessed_memory_covered(addr: usize) -> bool {
    rt::object!(lock_holder = CoveredMemoryRecordsLock::construct());
    // Check if the access is inside any registered memory (including its
    // guard regions).
    let mut current = *G_COVERED_MEMORY_RECORDS_HEAD.p();
    while !current.is_null() {
        if addr >= (*current).base && addr < (*current).base.wrapping_add((*current).size) {
            return true;
        }
        current = (*current).next;
    }
    false
}
