// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-shared.cc

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, atomic, atomic_flag};
use crate::src::trap_handler::trap_handler_internal::{
    CodeProtectionInfoListEntry, CoveredMemoryRecord, CoveredMemoryRecordsLock, MetadataLock, SandboxRecord,
    SandboxRecordsLock, TrapHandlerGuard,
};

rt::thread_local! { pub static IS_ACTIVE: bool; }

pub static G_NUM_CODE_OBJECTS: rt::Global<usize> = rt::Global::new(0);

pub static G_CODE_OBJECTS: rt::Global<*mut CodeProtectionInfoListEntry> =
    rt::Global::new(std::ptr::null_mut::<CodeProtectionInfoListEntry>());

pub static G_SANDBOX_RECORDS_HEAD: rt::Global<*mut SandboxRecord> =
    rt::Global::new(std::ptr::null_mut::<SandboxRecord>());

pub static G_COVERED_MEMORY_RECORDS_HEAD: rt::Global<*mut CoveredMemoryRecord> =
    rt::Global::new(std::ptr::null_mut::<CoveredMemoryRecord>());

pub static G_RECOVERED_TRAP_COUNT: rt::Global<atomic<usize, AtomicBaseTrue<usize>>> = rt::Global::zeroed();

pub static G_LANDING_PAD: rt::Global<atomic<usize, AtomicBaseTrue<usize>>> = rt::Global::zeroed();

pub static METADATA_LOCK_SPINLOCK: rt::Global<atomic_flag> = rt::Global::zeroed();

pub static SANDBOX_RECORDS_LOCK_SPINLOCK: rt::Global<atomic_flag> = rt::Global::zeroed();

pub static COVERED_MEMORY_RECORDS_LOCK_SPINLOCK: rt::Global<atomic_flag> = rt::Global::zeroed();

impl MetadataLock {
    pub unsafe fn construct(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::is_active_on_current_thread() {
            MetadataLockClosure::call(&MetadataLockClosure { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(METADATA_LOCK_SPINLOCK.p(), MEMORY_ORDER_ACQUIRE) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetadataLockClosure {
    pub _empty: u8,
}

impl MetadataLockClosure {
    /// This lock is taken from inside the trap handler. As such, we must only
    /// take this lock if the trap handler guard is active on this thread. This
    /// way, we avoid a deadlock in case we cause a fault while holding the lock.
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        rt::debug_break();
        rt::trap();
    }
}

impl MetadataLock {
    pub unsafe fn destroy(this: *mut Self) {
        if !TrapHandlerGuard::is_active_on_current_thread() {
            MetadataLockClosure_2::call(&MetadataLockClosure_2 { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(METADATA_LOCK_SPINLOCK.p(), MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetadataLockClosure_2 {
    pub _empty: u8,
}

impl MetadataLockClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl SandboxRecordsLock {
    pub unsafe fn construct(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::is_active_on_current_thread() {
            SandboxRecordsLockClosure::call(&SandboxRecordsLockClosure { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(SANDBOX_RECORDS_LOCK_SPINLOCK.p(), MEMORY_ORDER_ACQUIRE) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecordsLockClosure {
    pub _empty: u8,
}

impl SandboxRecordsLockClosure {
    /// This lock is taken from inside the trap handler. As such, we must only
    /// take this lock if the trap handler guard is active on this thread. This
    /// way, we avoid a deadlock in case we cause a fault while holding the lock.
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        rt::debug_break();
        rt::trap();
    }
}

impl SandboxRecordsLock {
    pub unsafe fn destroy(this: *mut Self) {
        if !TrapHandlerGuard::is_active_on_current_thread() {
            SandboxRecordsLockClosure_2::call(&SandboxRecordsLockClosure_2 { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(SANDBOX_RECORDS_LOCK_SPINLOCK.p(), MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecordsLockClosure_2 {
    pub _empty: u8,
}

impl SandboxRecordsLockClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl CoveredMemoryRecordsLock {
    pub unsafe fn construct(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::is_active_on_current_thread() {
            CoveredMemoryRecordsLockClosure::call(&CoveredMemoryRecordsLockClosure { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(COVERED_MEMORY_RECORDS_LOCK_SPINLOCK.p(), MEMORY_ORDER_ACQUIRE) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecordsLockClosure {
    pub _empty: u8,
}

impl CoveredMemoryRecordsLockClosure {
    /// This lock is taken from inside the trap handler. As such, we must only
    /// take this lock if the trap handler guard is active on this thread. This
    /// way, we avoid a deadlock in case we cause a fault while holding the lock.
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        rt::debug_break();
        rt::trap();
    }
}

impl CoveredMemoryRecordsLock {
    pub unsafe fn destroy(this: *mut Self) {
        if !TrapHandlerGuard::is_active_on_current_thread() {
            CoveredMemoryRecordsLockClosure_2::call(&CoveredMemoryRecordsLockClosure_2 { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(COVERED_MEMORY_RECORDS_LOCK_SPINLOCK.p(), MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecordsLockClosure_2 {
    pub _empty: u8,
}

impl CoveredMemoryRecordsLockClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}
