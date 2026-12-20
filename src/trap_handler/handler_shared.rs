// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-shared.cc

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__atomic::atomic_flag::atomic_flag;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::src::trap_handler::trap_handler_internal::{
    CodeProtectionInfoListEntry, CoveredMemoryRecord, CoveredMemoryRecordsLock, MetadataLock, SandboxRecord,
    SandboxRecordsLock, TrapHandlerGuard,
};

rt::thread_local! { pub static TrapHandlerGuard_is_active_: bool; }

pub static gNumCodeObjects: rt::Global<usize> = rt::Global::new(0);

pub static gCodeObjects: rt::Global<*mut CodeProtectionInfoListEntry> =
    rt::Global::new(std::ptr::null_mut::<CodeProtectionInfoListEntry>());

pub static gSandboxRecordsHead: rt::Global<*mut SandboxRecord> = rt::Global::new(std::ptr::null_mut::<SandboxRecord>());

pub static gCoveredMemoryRecordsHead: rt::Global<*mut CoveredMemoryRecord> =
    rt::Global::new(std::ptr::null_mut::<CoveredMemoryRecord>());

pub static gRecoveredTrapCount: rt::Global<__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>> =
    rt::Global::zeroed();

pub static gLandingPad: rt::Global<__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>> = rt::Global::zeroed();

pub static MetadataLock_spinlock_: rt::Global<atomic_flag> = rt::Global::zeroed();

pub static SandboxRecordsLock_spinlock_: rt::Global<atomic_flag> = rt::Global::zeroed();

pub static CoveredMemoryRecordsLock_spinlock_: rt::Global<atomic_flag> = rt::Global::zeroed();

impl MetadataLock {
    pub unsafe fn ctor(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            MetadataLock_ctor_Lambda::call(&MetadataLock_ctor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(MetadataLock_spinlock_.p(), memory_order_acquire) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetadataLock_ctor_Lambda {
    pub _empty: u8,
}

impl MetadataLock_ctor_Lambda {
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
    pub unsafe fn dtor(this: *mut Self) {
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            MetadataLock_dtor_Lambda::call(&MetadataLock_dtor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(MetadataLock_spinlock_.p(), memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetadataLock_dtor_Lambda {
    pub _empty: u8,
}

impl MetadataLock_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl SandboxRecordsLock {
    pub unsafe fn ctor(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            SandboxRecordsLock_ctor_Lambda::call(&SandboxRecordsLock_ctor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(SandboxRecordsLock_spinlock_.p(), memory_order_acquire) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecordsLock_ctor_Lambda {
    pub _empty: u8,
}

impl SandboxRecordsLock_ctor_Lambda {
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
    pub unsafe fn dtor(this: *mut Self) {
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            SandboxRecordsLock_dtor_Lambda::call(&SandboxRecordsLock_dtor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(SandboxRecordsLock_spinlock_.p(), memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxRecordsLock_dtor_Lambda {
    pub _empty: u8,
}

impl SandboxRecordsLock_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl CoveredMemoryRecordsLock {
    pub unsafe fn ctor(this: *mut Self) {
        // This lock is taken from inside the trap handler. As such, we must only
        // take this lock if the trap handler guard is active on this thread. This
        // way, we avoid a deadlock in case we cause a fault while holding the lock.
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            CoveredMemoryRecordsLock_ctor_Lambda::call(&CoveredMemoryRecordsLock_ctor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        while atomic_flag::test_and_set(CoveredMemoryRecordsLock_spinlock_.p(), memory_order_acquire) {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecordsLock_ctor_Lambda {
    pub _empty: u8,
}

impl CoveredMemoryRecordsLock_ctor_Lambda {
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
    pub unsafe fn dtor(this: *mut Self) {
        if !TrapHandlerGuard::IsActiveOnCurrentThread() {
            CoveredMemoryRecordsLock_dtor_Lambda::call(&CoveredMemoryRecordsLock_dtor_Lambda { _empty: 0 });
            rt::unreachable();
        }
        atomic_flag::clear(CoveredMemoryRecordsLock_spinlock_.p(), memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoveredMemoryRecordsLock_dtor_Lambda {
    pub _empty: u8,
}

impl CoveredMemoryRecordsLock_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}
