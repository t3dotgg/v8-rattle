// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-outside.cc

use crate::imports::abort;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, __atomic_base_usize_0, atomic_bool};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__atomic::support::__cxx_atomic_impl_bool;
use crate::lib::__atomic::support::c11::__cxx_atomic_base_impl_bool;
use crate::src::trap_handler::handler_outside_posix::RegisterDefaultTrapHandler;
use crate::src::trap_handler::handler_shared::{
    gCodeObjects, gCoveredMemoryRecordsHead, gLandingPad, gNumCodeObjects, gRecoveredTrapCount, gSandboxRecordsHead,
};
use crate::src::trap_handler::trap_handler::{TrappingInstructionData, kInvalidIndex};
use crate::src::trap_handler::trap_handler_internal::{
    CodeProtectionInfo, CodeProtectionInfoListEntry, CoveredMemoryRecord, CoveredMemoryRecordsLock, MetadataLock,
    SandboxRecord, SandboxRecordsLock, TrapHandlerGuard,
};
use std::mem::offset_of;

pub static gNextCodeObject: rt::Global<usize> = rt::Global::new(0);

pub const kEnableSlowChecks: bool = false;

pub const kInitialCodeObjectSize: usize = 1024;

pub const kCodeObjectGrowthFactor: usize = 2;

#[inline]
pub unsafe fn HandlerDataSize(num_trapping_instructions: usize) -> usize {
    offset_of!(CodeProtectionInfo, instructions)
        .wrapping_add(num_trapping_instructions.wrapping_mul(size_of::<TrappingInstructionData>()))
}

pub unsafe fn CreateHandlerData(
    base: usize,
    size: usize,
    num_trapping_instructions: usize,
    trapping_instructions: *const TrappingInstructionData,
) -> *mut CodeProtectionInfo {
    let alloc_size = HandlerDataSize(num_trapping_instructions);
    let data = rt::malloc(alloc_size) as *mut CodeProtectionInfo;
    if data.is_null() {
        return std::ptr::null_mut::<CodeProtectionInfo>();
    }
    (*data).base = base;
    (*data).size = size;
    (*data).num_trapping_instructions = num_trapping_instructions;
    if num_trapping_instructions > 0 {
        rt::memcpy(
            &raw mut (*data).instructions as *mut rt::c_void,
            trapping_instructions as *const rt::c_void,
            num_trapping_instructions.wrapping_mul(size_of::<TrappingInstructionData>()),
        );
    }
    data
}

pub unsafe fn RegisterHandlerData(
    base: usize,
    size: usize,
    num_trapping_instructions: usize,
    trapping_instructions: *const TrappingInstructionData,
) -> i32 {
    let data = CreateHandlerData(base, size, num_trapping_instructions, trapping_instructions);
    if data.is_null() {
        abort();
    }
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    let mut lock = rt::room!(MetadataLock);
    MetadataLock::ctor(&raw mut lock);
    let _lock = rt::guard(&raw mut lock);
    if kEnableSlowChecks {}
    let i = *gNextCodeObject.p();
    // Explicitly convert std::numeric_limits<int>::max() to unsigned to avoid
    // compiler warnings about signed/unsigned comparisons. We aren't worried
    // about sign extension because we know std::numeric_limits<int>::max() is
    // positive.
    let int_max = i32::MAX as usize;
    // We didn't find an opening in the available space, so grow.
    if i == *gNumCodeObjects.p() {
        let mut new_size: usize = if *gNumCodeObjects.p() > 0 {
            (*gNumCodeObjects.p()).wrapping_mul(kCodeObjectGrowthFactor)
        } else {
            kInitialCodeObjectSize
        };
        // Because we must return an int, there is no point in allocating space for
        // more objects than can fit in an int.
        if new_size > int_max {
            new_size = int_max;
        }
        if new_size == *gNumCodeObjects.p() {
            rt::free(data as *mut rt::c_void);
            return kInvalidIndex;
        }
        // Now that we know our new size is valid, we can go ahead and realloc the
        // array.
        *gCodeObjects.p() = rt::realloc(
            *gCodeObjects.p() as *mut rt::c_void,
            size_of::<CodeProtectionInfoListEntry>().wrapping_mul(new_size),
        ) as *mut CodeProtectionInfoListEntry;
        if (*gCodeObjects.p()).is_null() {
            abort();
        }
        rt::memset(
            (*gCodeObjects.p()).add(*gNumCodeObjects.p()) as *mut rt::c_void,
            0i32,
            size_of::<CodeProtectionInfoListEntry>().wrapping_mul(new_size.wrapping_sub(*gNumCodeObjects.p())),
        );
        for j in *gNumCodeObjects.p()..new_size {
            (*(*gCodeObjects.p()).add(j)).next_free = j.wrapping_add(1);
        }
        *gNumCodeObjects.p() = new_size;
    }
    // Find out where the next entry should go.
    *gNextCodeObject.p() = (*(*gCodeObjects.p()).add(i)).next_free;
    if i <= int_max {
        (*(*gCodeObjects.p()).add(i)).code_info = data;
        if kEnableSlowChecks {}
        i as i32
    } else {
        rt::free(data as *mut rt::c_void);
        kInvalidIndex
    }
}

pub unsafe fn ReleaseHandlerData(index: i32) {
    if index == kInvalidIndex {
        return;
    }
    // Remove the data from the global list if it's there.
    let mut data: *mut CodeProtectionInfo = std::ptr::null_mut::<CodeProtectionInfo>();
    {
        let _active_guard = rt::scoped(TrapHandlerGuard::new());
        let mut lock = rt::room!(MetadataLock);
        MetadataLock::ctor(&raw mut lock);
        let _lock = rt::guard(&raw mut lock);
        data = (*(*gCodeObjects.p()).offset(index as isize)).code_info;
        (*(*gCodeObjects.p()).offset(index as isize)).code_info = std::ptr::null_mut::<CodeProtectionInfo>();
        (*(*gCodeObjects.p()).offset(index as isize)).next_free = *gNextCodeObject.p();
        *gNextCodeObject.p() = index as usize;
        if kEnableSlowChecks {}
    }
    rt::free(data as *mut rt::c_void);
}

pub unsafe fn RegisterV8Sandbox(base: usize, size: usize) -> bool {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    let mut lock = rt::room!(SandboxRecordsLock);
    SandboxRecordsLock::ctor(&raw mut lock);
    let _lock = rt::guard(&raw mut lock);
    let new_record = rt::malloc(size_of::<SandboxRecord>()) as *mut SandboxRecord;
    if new_record.is_null() {
        return false;
    }
    (*new_record).base = base;
    (*new_record).size = size;
    (*new_record).next = *gSandboxRecordsHead.p();
    *gSandboxRecordsHead.p() = new_record;
    true
}

pub unsafe fn UnregisterV8Sandbox(base: usize, size: usize) {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    let mut lock = rt::room!(SandboxRecordsLock);
    SandboxRecordsLock::ctor(&raw mut lock);
    let _lock = rt::guard(&raw mut lock);
    let mut current = *gSandboxRecordsHead.p();
    let mut previous: *mut SandboxRecord = std::ptr::null_mut::<SandboxRecord>();
    while !current.is_null() {
        if (*current).base == base {
            break;
        }
        previous = current;
        current = (*current).next;
    }
    if current.is_null() {
        UnregisterV8Sandbox_Lambda_275::call(&UnregisterV8Sandbox_Lambda_275 { _empty: 0 });
        rt::unreachable();
    }
    if (*current).size != size {
        UnregisterV8Sandbox_Lambda_276::call(&UnregisterV8Sandbox_Lambda_276 { _empty: 0 });
        rt::unreachable();
    }
    if !previous.is_null() {
        (*previous).next = (*current).next;
    } else {
        *gSandboxRecordsHead.p() = (*current).next;
    }
    rt::free(current as *mut rt::c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterV8Sandbox_Lambda_275 {
    pub _empty: u8,
}

impl UnregisterV8Sandbox_Lambda_275 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterV8Sandbox_Lambda_276 {
    pub _empty: u8,
}

impl UnregisterV8Sandbox_Lambda_276 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn RegisterCoveredMemory(base: usize, reserved_size: usize) -> bool {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    if base.wrapping_add(reserved_size) <= base {
        RegisterCoveredMemory_Lambda_288::call(&RegisterCoveredMemory_Lambda_288 { _empty: 0 });
        rt::unreachable();
    }
    // First validity check: the memory must be within the sandbox (if enabled).
    {
        let mut sandbox_lock = rt::room!(SandboxRecordsLock);
        SandboxRecordsLock::ctor(&raw mut sandbox_lock);
        let _sandbox_lock = rt::guard(&raw mut sandbox_lock);
        if !(*gSandboxRecordsHead.p()).is_null() {
            let mut within_sandbox: bool = false;
            let mut s = *gSandboxRecordsHead.p() as *const SandboxRecord;
            while !s.is_null() && !within_sandbox {
                within_sandbox =
                    base >= (*s).base && base.wrapping_add(reserved_size) <= (*s).base.wrapping_add((*s).size);
                s = (*s).next;
            }
            if !within_sandbox {
                RegisterCoveredMemory_Lambda_300::call(&RegisterCoveredMemory_Lambda_300 { _empty: 0 });
                rt::unreachable();
            }
        }
    }
    let mut lock = rt::room!(CoveredMemoryRecordsLock);
    CoveredMemoryRecordsLock::ctor(&raw mut lock);
    let _lock = rt::guard(&raw mut lock);
    // Second validity check: the memory must not overlap with any existing
    // memory.
    let mut current = *gCoveredMemoryRecordsHead.p();
    while !current.is_null() {
        let disjoint: bool = base >= (*current).base.wrapping_add((*current).size)
            || base.wrapping_add(reserved_size) <= (*current).base;
        if !disjoint {
            RegisterCoveredMemory_Lambda_312::call(&RegisterCoveredMemory_Lambda_312 { _empty: 0 });
            rt::unreachable();
        }
        current = (*current).next;
    }
    // Now allocate and register the new record.
    let new_record = rt::malloc(size_of::<CoveredMemoryRecord>()) as *mut CoveredMemoryRecord;
    if new_record.is_null() {
        return false;
    }
    (*new_record).base = base;
    (*new_record).size = reserved_size;
    (*new_record).next = *gCoveredMemoryRecordsHead.p();
    *gCoveredMemoryRecordsHead.p() = new_record;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemory_Lambda_288 {
    pub _empty: u8,
}

impl RegisterCoveredMemory_Lambda_288 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemory_Lambda_300 {
    pub _empty: u8,
}

impl RegisterCoveredMemory_Lambda_300 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemory_Lambda_312 {
    pub _empty: u8,
}

impl RegisterCoveredMemory_Lambda_312 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn UnregisterCoveredMemory(base: usize, reserved_size: usize) {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    let mut lock = rt::room!(CoveredMemoryRecordsLock);
    CoveredMemoryRecordsLock::ctor(&raw mut lock);
    let _lock = rt::guard(&raw mut lock);
    let mut current = *gCoveredMemoryRecordsHead.p();
    let mut previous: *mut CoveredMemoryRecord = std::ptr::null_mut::<CoveredMemoryRecord>();
    while !current.is_null() && (*current).base != base {
        previous = current;
        current = (*current).next;
    }
    if current.is_null() {
        UnregisterCoveredMemory_Lambda_339::call(&UnregisterCoveredMemory_Lambda_339 { _empty: 0 });
        rt::unreachable();
    }
    if (*current).size != reserved_size {
        UnregisterCoveredMemory_Lambda_340::call(&UnregisterCoveredMemory_Lambda_340 { _empty: 0 });
        rt::unreachable();
    }
    if !previous.is_null() {
        (*previous).next = (*current).next;
    } else {
        *gCoveredMemoryRecordsHead.p() = (*current).next;
    }
    rt::free(current as *mut rt::c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterCoveredMemory_Lambda_339 {
    pub _empty: u8,
}

impl UnregisterCoveredMemory_Lambda_339 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterCoveredMemory_Lambda_340 {
    pub _empty: u8,
}

impl UnregisterCoveredMemory_Lambda_340 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn GetRecoveredTrapCount() -> usize {
    __atomic_base_usize_0::load(&raw const (*gRecoveredTrapCount.p()).base.base, memory_order_relaxed)
}

pub static g_is_trap_handler_enabled: rt::Global<bool> = rt::Global::new(false);

pub static g_can_enable_trap_handler: rt::Global<atomic_bool> = rt::Global::new(atomic_bool {
    base: __atomic_base_bool_0 {
        __a_: __cxx_atomic_impl_bool { base: __cxx_atomic_base_impl_bool { __a_value: true } },
    },
});

pub unsafe fn EnableTrapHandler(use_v8_handler: bool) -> bool {
    // We should only enable the trap handler once, and before any call to
    // {IsTrapHandlerEnabled}. Enabling the trap handler late can lead to problems
    // because code or objects might have been generated under the assumption that
    // trap handlers are disabled.
    let can_enable = __atomic_base_bool_0::exchange(
        g_can_enable_trap_handler.p() as *mut __atomic_base_bool_0,
        false,
        memory_order_relaxed,
    );
    if !can_enable {
        EnableTrapHandler_Lambda::call(&EnableTrapHandler_Lambda { _empty: 0 });
        rt::unreachable();
    }
    // "Warm-up" the TrapHandlerGuard mechanism to ensure that if any
    // initialization is required for its thread-local storage, it is done now
    // and not inside the signal handler. We're being extra cautious here, it's
    // unclear if this is really necessary.
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    if use_v8_handler {
        *g_is_trap_handler_enabled.p() = RegisterDefaultTrapHandler();
        return *g_is_trap_handler_enabled.p();
    }
    *g_is_trap_handler_enabled.p() = true;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableTrapHandler_Lambda {
    pub _empty: u8,
}

impl EnableTrapHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn SetLandingPad(landing_pad: usize) {
    __atomic_base_usize_0::store(&raw mut (*gLandingPad.p()).base.base, landing_pad, memory_order_seq_cst);
}
