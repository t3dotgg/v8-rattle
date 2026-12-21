// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-outside.cc

use std::marker::PhantomData;
use crate::imports::abort;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl, __cxx_atomic_impl,
};
use crate::src::trap_handler::handler_outside_posix::register_default_trap_handler;
use crate::src::trap_handler::handler_shared::{
    G_CODE_OBJECTS, G_COVERED_MEMORY_RECORDS_HEAD, G_LANDING_PAD, G_NUM_CODE_OBJECTS, G_RECOVERED_TRAP_COUNT,
    G_SANDBOX_RECORDS_HEAD,
};
use crate::src::trap_handler::trap_handler::{INVALID_INDEX, TrappingInstructionData};
use crate::src::trap_handler::trap_handler_internal::{
    CodeProtectionInfo, CodeProtectionInfoListEntry, CoveredMemoryRecord, CoveredMemoryRecordsLock, MetadataLock,
    SandboxRecord, SandboxRecordsLock, TrapHandlerGuard,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// PLEASE READ BEFORE CHANGING THIS FILE!
//
// This file implements the support code for the out of bounds trap handler.
// Nothing in here actually runs in the trap handler, but the code here
// manipulates data structures used by the trap handler so we still need to be
// careful. In order to minimize this risk, here are some rules to follow.
//
// 1. Avoid introducing new external dependencies. The files in src/trap-handler
//    should be as self-contained as possible to make it easy to audit the code.
//
// 2. Any changes must be reviewed by someone from the crash reporting
//    or security team. See OWNERS for suggested reviewers.
//
// For more information, see:
// https://docs.google.com/document/d/17y4kxuHFrVxAiuCP_FFtFA2HP5sNPsCD10KEx17Hz6M
//
// For the code that runs in the trap handler itself, see handler-inside.cc.

pub static G_NEXT_CODE_OBJECT: rt::Global<usize> = rt::Global::new(0);

pub const INITIAL_CODE_OBJECT_SIZE: usize = 1024;

pub const CODE_OBJECT_GROWTH_FACTOR: usize = 2;

#[inline]
pub unsafe fn handler_data_size(num_trapping_instructions: usize) -> usize {
    offset_of!(CodeProtectionInfo, instructions)
        .wrapping_add(num_trapping_instructions.wrapping_mul(size_of::<TrappingInstructionData>()))
}

pub unsafe fn create_handler_data(
    base: usize,
    size: usize,
    num_trapping_instructions: usize,
    trapping_instructions: Ptr<TrappingInstructionData>,
) -> Ptr<CodeProtectionInfo> {
    let alloc_size = handler_data_size(num_trapping_instructions);
    let data = rt::malloc(alloc_size).cast::<CodeProtectionInfo>();
    if data.is_null() {
        return Ptr::null();
    }
    data.m().base = base;
    data.m().size = size;
    data.m().num_trapping_instructions = num_trapping_instructions;
    if num_trapping_instructions > 0 {
        rt::memcpy(
            data.instructions.p().cast::<rt::c_void>(),
            trapping_instructions.cast::<rt::c_void>(),
            num_trapping_instructions.wrapping_mul(size_of::<TrappingInstructionData>()),
        );
    }
    data
}

/// Adds the handler data to the place where the trap handler will find it.
///
/// This returns a number that can be used to identify the handler data to
/// release_handler_data, or -1 on failure.
pub unsafe fn register_handler_data(
    base: usize,
    size: usize,
    num_trapping_instructions: usize,
    trapping_instructions: Ptr<TrappingInstructionData>,
) -> i32 {
    let data = create_handler_data(base, size, num_trapping_instructions, trapping_instructions);
    if data.is_null() {
        abort();
    }
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    rt::object!(lock = MetadataLock::construct());
    let i = *G_NEXT_CODE_OBJECT.p();
    // Explicitly convert std::numeric_limits<int>::max() to unsigned to avoid
    // compiler warnings about signed/unsigned comparisons. We aren't worried
    // about sign extension because we know std::numeric_limits<int>::max() is
    // positive.
    let int_max = i32::MAX as usize;
    // We didn't find an opening in the available space, so grow.
    if i == *G_NUM_CODE_OBJECTS.p() {
        let mut new_size: usize = if *G_NUM_CODE_OBJECTS.p() > 0 {
            (*G_NUM_CODE_OBJECTS.p()).wrapping_mul(CODE_OBJECT_GROWTH_FACTOR)
        } else {
            INITIAL_CODE_OBJECT_SIZE
        };
        // Because we must return an int, there is no point in allocating space for
        // more objects than can fit in an int.
        if new_size > int_max {
            new_size = int_max;
        }
        if new_size == *G_NUM_CODE_OBJECTS.p() {
            rt::free(data.cast::<rt::c_void>());
            return INVALID_INDEX;
        }
        // Now that we know our new size is valid, we can go ahead and realloc the
        // array.
        *G_CODE_OBJECTS.p().m() = rt::realloc(
            (*G_CODE_OBJECTS.p()).cast::<rt::c_void>(),
            size_of::<CodeProtectionInfoListEntry>().wrapping_mul(new_size),
        )
        .cast();
        if (*G_CODE_OBJECTS.p()).is_null() {
            abort();
        }
        rt::memset(
            (*G_CODE_OBJECTS.p()).add(*G_NUM_CODE_OBJECTS.p()).cast::<rt::c_void>(),
            0i32,
            size_of::<CodeProtectionInfoListEntry>().wrapping_mul(new_size.wrapping_sub(*G_NUM_CODE_OBJECTS.p())),
        );
        for j in *G_NUM_CODE_OBJECTS.p()..new_size {
            (*G_CODE_OBJECTS.p()).add(j).m().next_free = j + 1;
        }
        *G_NUM_CODE_OBJECTS.p().m() = new_size;
    }
    // Find out where the next entry should go.
    *G_NEXT_CODE_OBJECT.p().m() = (*G_CODE_OBJECTS.p()).add(i).next_free;
    if i <= int_max {
        (*G_CODE_OBJECTS.p()).add(i).m().code_info = data;
        i as i32
    } else {
        rt::free(data.cast::<rt::c_void>());
        INVALID_INDEX
    }
}

/// Removes the data from the master list and frees any memory, if necessary.
/// TODO(mtrofin): We can switch to using size_t for index and not need
/// kInvalidIndex.
pub unsafe fn release_handler_data(index: i32) {
    if index == INVALID_INDEX {
        return;
    }
    // Remove the data from the global list if it's there.
    let data: Ptr<CodeProtectionInfo>;
    {
        let _active_guard = rt::scoped(TrapHandlerGuard::new());
        rt::object!(lock = MetadataLock::construct());
        data = (*G_CODE_OBJECTS.p()).offset(index as isize).code_info;
        (*G_CODE_OBJECTS.p()).offset(index as isize).m().code_info = Ptr::null();
        (*G_CODE_OBJECTS.p()).offset(index as isize).m().next_free = *G_NEXT_CODE_OBJECT.p();
        *G_NEXT_CODE_OBJECT.p().m() = index as usize;
    }
    // TODO(eholk): on debug builds, ensure there are no more copies in
    // the list.
    rt::free(data.cast::<rt::c_void>());
}

/// Registers the base and size of the V8 sandbox region into list
/// of sandboxes records. If successful, these will be used
/// by the trap handler: only faulting accesses to memory inside the V8
/// sandboxes should be handled by the trap handler since all Wasm memory
/// objects are located inside the sandboxes.
pub unsafe fn register_v8_sandbox(base: usize, size: usize) -> bool {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    rt::object!(lock = SandboxRecordsLock::construct());
    let new_record = rt::malloc(size_of::<SandboxRecord>()).cast::<SandboxRecord>();
    if new_record.is_null() {
        return false;
    }
    new_record.m().base = base;
    new_record.m().size = size;
    new_record.m().next = *G_SANDBOX_RECORDS_HEAD.p();
    *G_SANDBOX_RECORDS_HEAD.p().m() = new_record;
    true
}

/// Unregisters the base and size of the V8 sandbox region decribed by base and
/// size.
pub unsafe fn unregister_v8_sandbox(base: usize, size: usize) {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    rt::object!(lock = SandboxRecordsLock::construct());
    let mut current = *G_SANDBOX_RECORDS_HEAD.p();
    let mut previous: Ptr<SandboxRecord> = Ptr::null();
    while !current.is_null() {
        if current.base == base {
            break;
        }
        previous = current;
        current = current.next;
    }
    if !!current.is_null() {
        UnregisterV8SandboxClosure { _empty: 0 }.call();
        rt::unreachable();
    }
    if !(current.size == size) {
        UnregisterV8SandboxClosure_2 { _empty: 0 }.call();
        rt::unreachable();
    }
    if !previous.is_null() {
        previous.m().next = current.next;
    } else {
        *G_SANDBOX_RECORDS_HEAD.p().m() = current.next;
    }
    rt::free(current.cast::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterV8SandboxClosure {
    pub _empty: u8,
}

impl UnregisterV8SandboxClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterV8SandboxClosure_2 {
    pub _empty: u8,
}

impl UnregisterV8SandboxClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

/// Registers a memory region that should be covered by the trap handler.
/// This currently includes Wasm memories (including guard regions) and the
/// inaccessible WasmNull payload.
pub unsafe fn register_covered_memory(base: usize, reserved_size: usize) -> bool {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    if !(base.wrapping_add(reserved_size) > base) {
        RegisterCoveredMemoryClosure { _empty: 0 }.call();
        rt::unreachable();
    }
    // First validity check: the memory must be within the sandbox (if enabled).
    {
        rt::object!(sandbox_lock = SandboxRecordsLock::construct());
        if !(*G_SANDBOX_RECORDS_HEAD.p()).is_null() {
            let mut within_sandbox = false;
            let mut s = *G_SANDBOX_RECORDS_HEAD.p();
            while !s.is_null() && !within_sandbox {
                within_sandbox = base >= s.base && base.wrapping_add(reserved_size) <= s.base.wrapping_add(s.size);
                s = s.next;
            }
            if !within_sandbox {
                RegisterCoveredMemoryClosure_2 { _empty: 0 }.call();
                rt::unreachable();
            }
        }
    }
    rt::object!(lock = CoveredMemoryRecordsLock::construct());
    // Second validity check: the memory must not overlap with any existing
    // memory.
    let mut current = *G_COVERED_MEMORY_RECORDS_HEAD.p();
    while !current.is_null() {
        let disjoint =
            base >= current.base.wrapping_add(current.size) || base.wrapping_add(reserved_size) <= current.base;
        if !disjoint {
            RegisterCoveredMemoryClosure_3 { _empty: 0 }.call();
            rt::unreachable();
        }
        current = current.next;
    }
    // Now allocate and register the new record.
    let new_record = rt::malloc(size_of::<CoveredMemoryRecord>()).cast::<CoveredMemoryRecord>();
    if new_record.is_null() {
        return false;
    }
    new_record.m().base = base;
    new_record.m().size = reserved_size;
    new_record.m().next = *G_COVERED_MEMORY_RECORDS_HEAD.p();
    *G_COVERED_MEMORY_RECORDS_HEAD.p().m() = new_record;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemoryClosure {
    pub _empty: u8,
}

impl RegisterCoveredMemoryClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemoryClosure_2 {
    pub _empty: u8,
}

impl RegisterCoveredMemoryClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterCoveredMemoryClosure_3 {
    pub _empty: u8,
}

impl RegisterCoveredMemoryClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

/// Unregisters a memory region.
pub unsafe fn unregister_covered_memory(base: usize, reserved_size: usize) {
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    rt::object!(lock = CoveredMemoryRecordsLock::construct());
    let mut current = *G_COVERED_MEMORY_RECORDS_HEAD.p();
    let mut previous: Ptr<CoveredMemoryRecord> = Ptr::null();
    while !current.is_null() && current.base != base {
        previous = current;
        current = current.next;
    }
    // The unregistered memory must match an existing record exactly.
    if !!current.is_null() {
        UnregisterCoveredMemoryClosure { _empty: 0 }.call();
        rt::unreachable();
    }
    if !(current.size == reserved_size) {
        UnregisterCoveredMemoryClosure_2 { _empty: 0 }.call();
        rt::unreachable();
    }
    if !previous.is_null() {
        previous.m().next = current.next;
    } else {
        *G_COVERED_MEMORY_RECORDS_HEAD.p().m() = current.next;
    }
    rt::free(current.cast::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterCoveredMemoryClosure {
    pub _empty: u8,
}

impl UnregisterCoveredMemoryClosure {
    /// The unregistered memory must match an existing record exactly.
    #[inline]
    pub unsafe fn call(&self) {
        // The unregistered memory must match an existing record exactly.
        rt::debug_break();
        rt::trap();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnregisterCoveredMemoryClosure_2 {
    pub _empty: u8,
}

impl UnregisterCoveredMemoryClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn get_recovered_trap_count() -> usize { G_RECOVERED_TRAP_COUNT.p().load(MEMORY_ORDER_RELAXED) }

pub static G_IS_TRAP_HANDLER_ENABLED: rt::Global<bool> = rt::Global::new(false);

pub static G_CAN_ENABLE_TRAP_HANDLER: rt::Global<AtomicBool> = rt::Global::new(AtomicBool {
    base: AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>> {
        __a: __cxx_atomic_impl::<bool, __cxx_atomic_base_impl<bool>> {
            base: __cxx_atomic_base_impl::<bool> { __a_value: true },
            _of: PhantomData,
        },
        _of: PhantomData,
    },
    _of: PhantomData,
});

pub unsafe fn enable_trap_handler(use_v8_handler: bool) -> bool {
    // We should only enable the trap handler once, and before any call to
    // {is_trap_handler_enabled}. Enabling the trap handler late can lead to problems
    // because code or objects might have been generated under the assumption that
    // trap handlers are disabled.
    let can_enable = AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
        &*G_CAN_ENABLE_TRAP_HANDLER.p(),
        false,
        MEMORY_ORDER_RELAXED,
    );
    // enable_trap_handler called twice, or after is_trap_handler_enabled.
    if !can_enable {
        EnableTrapHandlerClosure { _empty: 0 }.call();
        rt::unreachable();
    }
    if !true {
        return false;
    }
    // "Warm-up" the TrapHandlerGuard mechanism to ensure that if any
    // initialization is required for its thread-local storage, it is done now
    // and not inside the signal handler. We're being extra cautious here, it's
    // unclear if this is really necessary.
    let _active_guard = rt::scoped(TrapHandlerGuard::new());
    if use_v8_handler {
        *G_IS_TRAP_HANDLER_ENABLED.p().m() = register_default_trap_handler();
        return *G_IS_TRAP_HANDLER_ENABLED.p();
    }
    *G_IS_TRAP_HANDLER_ENABLED.p().m() = true;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableTrapHandlerClosure {
    pub _empty: u8,
}

impl EnableTrapHandlerClosure {
    /// enable_trap_handler called twice, or after is_trap_handler_enabled.
    #[inline]
    pub unsafe fn call(&self) {
        // enable_trap_handler called twice, or after is_trap_handler_enabled.
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn set_landing_pad(landing_pad: usize) { G_LANDING_PAD.p().store(landing_pad, MEMORY_ORDER_SEQ_CST); }
