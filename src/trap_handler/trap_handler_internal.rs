// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/trap-handler-internal.h

use crate::src::trap_handler::handler_shared::IS_ACTIVE;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use rt::{Place as _, Ptr, Text as _};

// This file should not be included (even transitively) by files outside of
// src/trap-handler.

// On Windows, asan installs its own exception handler which maps shadow memory.
// Since our exception handler may be executed before the asan exception
// handler, we have to make sure that asan shadow memory is not accessed in
// various helper functions in this file.

/// Mechanism to guard against nested faults and deadlocks in the trap handler.
///
/// When we enter the trap handler or take a lock required by it, we use these
/// scope objects to set a thread-local global flag, indicating that it is not
/// safe to run the trap handler on the current thread. When that flag is set,
/// we bail out early from the trap handler and thereby avoid handling nested
/// faults (e.g. in case of corrupted trap handler data structures) or causing
/// deadlocks (if a lock needed by the trap handler is held on the same thread).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerGuard {
    pub _empty: u8,
}

impl TrapHandlerGuard {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        if !!*IS_ACTIVE.p() {
            TrapHandlerGuardClosure { _empty: 0 }.call();
            rt::unreachable();
        }
        *IS_ACTIVE.p().m() = true;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerGuardClosure {
    pub _empty: u8,
}

impl TrapHandlerGuardClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

impl TrapHandlerGuard {
    #[inline]
    pub unsafe fn destroy(&self) { *IS_ACTIVE.p().m() = false; }

    #[inline]
    pub unsafe fn is_active_on_current_thread() -> bool { *IS_ACTIVE.p() }
}

impl rt::Destroy for TrapHandlerGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrapHandlerGuard) { TrapHandlerGuard::destroy(&*this) }
}

/// This describes a chunk of code that the trap handler will be able to handle
/// faults in. {base} points to the beginning of the chunk, and {size} is the
/// number of bytes in the code chunk. The remainder of the struct is a list of
/// protected memory access instructions and an offset to a landing pad to handle
/// faults on that instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeProtectionInfo {
    pub base: usize,
    pub size: usize,
    pub num_trapping_instructions: usize,
    pub instructions: [TrappingInstructionData; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetadataLock {
    pub _empty: u8,
}

impl rt::Destroy for MetadataLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MetadataLock) { MetadataLock::destroy(&*this) }
}

/// To enable constant time registration of handler data, we keep a free list of
/// entries in the gCodeObjects table. Each entry contains a {next_free} field,
/// which can be used to figure out where the next entry should be inserted.
/// In order to avoid having to initialize all the links to start with, we use
/// 0 to indicate that this is a fresh, never-used list entry and that therefore
/// the next entry is known to be free. If {next_entry} is greater than zero,
/// then {next_entry - 1} is the index that we should insert into next.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeProtectionInfoListEntry {
    pub code_info: Ptr<CodeProtectionInfo>,
    pub next_free: usize,
}

/// This list describes sandboxes as bases and sizes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecord {
    pub base: usize,
    pub size: usize,
    pub next: Ptr<SandboxRecord>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecord {
    pub base: usize,
    pub size: usize,
    pub next: Ptr<CoveredMemoryRecord>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecordsLock {
    pub _empty: u8,
}

impl rt::Destroy for SandboxRecordsLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SandboxRecordsLock) { SandboxRecordsLock::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecordsLock {
    pub _empty: u8,
}

impl rt::Destroy for CoveredMemoryRecordsLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoveredMemoryRecordsLock) { CoveredMemoryRecordsLock::destroy(&*this) }
}
