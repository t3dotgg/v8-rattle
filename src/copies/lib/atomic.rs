//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//                        Kokkos v. 4.0
//       Copyright (2022) National Technology & Engineering
//               Solutions of Sandia, LLC (NTESS).
//
// Under the terms of Contract DE-NA0003525 with NTESS,
// the U.S. Government retains certain rights in this software.
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/atomic_ref.h, third_party/libc++/src/include/__atomic/support/c11.h

use crate::include::v8_isolate::IsolatePriority;
use crate::lib::atomic::{
    AtomicBaseBaseSpace, AtomicBaseBool, AtomicBaseConcurrentSweepingState, AtomicBaseEntryStackItem, AtomicBaseF64,
    AtomicBaseI32, AtomicBaseIsize, AtomicBaseIsolatePriority, AtomicBaseJobState, AtomicBaseMachineSignature,
    AtomicBasePerThreadSynchState, AtomicBaseStringTableData, AtomicBaseTrue, AtomicBaseUsize,
    AtomicBaseV8StartupState, AtomicBaseVoid_2, AtomicBaseWaitState, AtomicBaseWellKnownImport, AtomicIsize,
    AtomicUsize, CxxAtomicImplBool, CxxAtomicImplI32, CxxAtomicImplPerThreadSynchState, CxxAtomicImplWaitState,
    CxxAtomicImplWellKnownImport, MEMORY_ORDER_SEQ_CST, __atomic_ref_base, __cxx_atomic_base_impl,
    __to_gcc_failure_order, __to_gcc_order, atomic, atomic_2, atomic_ref, memory_order,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
use crate::src::execution::isolate::EntryStackItem;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::mutable_page::ConcurrentSweepingState;
use crate::src::init::v8::V8StartupState;
use crate::src::objects::string_table::StringTableData;
use crate::src::wasm::well_known_imports::WellKnownImport;

impl AtomicBaseBool {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::load(this, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __a: CxxAtomicImplBool::new(false), _of: std::marker::PhantomData } }
}

impl AtomicBaseMachineSignature {
    #[inline]
    pub unsafe fn to_machine_signature_ptr(this: *const Self) -> *const Signature<MachineType> {
        Self::load(this, MEMORY_ORDER_SEQ_CST)
    }
}

impl AtomicBaseIsize {
    #[inline]
    pub unsafe fn to_isize(this: *const Self) -> isize { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseWaitState {
    #[inline]
    pub unsafe fn to_u8(this: *const Self) -> u8 { Self::load(this, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn new_u8() -> Self { Self { __a: CxxAtomicImplWaitState::new(0), _of: std::marker::PhantomData } }
}

impl AtomicBasePerThreadSynchState {
    #[inline]
    pub unsafe fn to_u32(this: *const Self) -> u32 { Self::load(this, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn new_u32() -> Self {
        Self { __a: CxxAtomicImplPerThreadSynchState::new(0), _of: std::marker::PhantomData }
    }
}

impl AtomicBaseUsize {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseIsolatePriority {
    #[inline]
    pub unsafe fn to_isolate_priority(this: *const Self) -> IsolatePriority { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseV8StartupState {
    #[inline]
    pub unsafe fn to_v8_startup_state(this: *const Self) -> V8StartupState { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseBaseSpace {
    #[inline]
    pub unsafe fn to_base_space_ptr(this: *const Self) -> *mut BaseSpace { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseEntryStackItem {
    #[inline]
    pub unsafe fn to_entry_stack_item_ptr(this: *const Self) -> *mut EntryStackItem {
        Self::load(this, MEMORY_ORDER_SEQ_CST)
    }
}

impl AtomicBaseJobState {
    #[inline]
    pub unsafe fn to_job_state(this: *const Self) -> JobState { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseConcurrentSweepingState {
    #[inline]
    pub unsafe fn to_concurrent_sweeping_state(this: *const Self) -> ConcurrentSweepingState {
        Self::load(this, MEMORY_ORDER_SEQ_CST)
    }
}

impl AtomicBaseStringTableData {
    #[inline]
    pub unsafe fn to_string_table_data_ptr(this: *const Self) -> *mut StringTableData {
        Self::load(this, MEMORY_ORDER_SEQ_CST)
    }
}

impl AtomicBaseVoid_2 {
    #[inline]
    pub unsafe fn to_void_ptr(this: *const Self) -> *mut rt::c_void { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl AtomicBaseI32 {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { __a: CxxAtomicImplI32::new(0), _of: std::marker::PhantomData } }
}

impl AtomicBaseWellKnownImport {
    #[inline]
    pub unsafe fn new_well_known_import() -> Self {
        Self { __a: CxxAtomicImplWellKnownImport::new(WellKnownImport::Uninstantiated), _of: std::marker::PhantomData }
    }
}

impl AtomicBaseTrue<isize> {
    #[inline]
    pub unsafe fn fetch_xor(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_xor(&raw mut (*this).base.__a as *mut __cxx_atomic_base_impl<isize>, __op, __m)
    }
}

impl AtomicBaseTrue<i32> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> i32 { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> i32 { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> i32 { Self::fetch_sub(this, 1, MEMORY_ORDER_SEQ_CST).wrapping_sub(1) }
}

impl AtomicBaseTrue<u32> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> u32 { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> u32 { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }
}

impl AtomicBaseTrue<usize> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> usize { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn post_dec(this: *mut Self, p1: i32) -> usize { Self::fetch_sub(this, 1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> usize { Self::fetch_add(this, 1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> usize { Self::fetch_sub(this, 1, MEMORY_ORDER_SEQ_CST).wrapping_sub(1) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_add(this, __op, MEMORY_ORDER_SEQ_CST).wrapping_add(__op)
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_sub(this, __op, MEMORY_ORDER_SEQ_CST).wrapping_sub(__op)
    }
}

impl AtomicBaseTrue<u8> {
    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_and(this, __op, MEMORY_ORDER_SEQ_CST) & __op
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_or(this, __op, MEMORY_ORDER_SEQ_CST) | __op
    }
}

impl atomic<bool, AtomicBaseBool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: AtomicBaseBool::new_bool(), _of: std::marker::PhantomData } }
}

impl atomic<WellKnownImport, AtomicBaseWellKnownImport> {
    #[inline]
    pub unsafe fn new_well_known_import() -> Self {
        Self { base: AtomicBaseWellKnownImport::new_well_known_import(), _of: std::marker::PhantomData }
    }
}

impl atomic_2<f64> {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { base: AtomicBaseF64::from_d(__d) } }
}

pub unsafe fn atomic_store(__o: *mut AtomicIsize, __d: isize) {
    AtomicBaseIsize::store(&raw mut (*__o).base.base, __d, MEMORY_ORDER_SEQ_CST);
}

pub unsafe fn atomic_load(__o: *const AtomicIsize) -> isize {
    AtomicBaseIsize::load(&raw const (*__o).base.base, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_load_explicit(__o: *const AtomicUsize, __m: memory_order) -> usize {
    AtomicBaseUsize::load(&raw const (*__o).base.base, __m)
}

pub unsafe fn atomic_exchange(__o: *mut AtomicIsize, __d: isize) -> isize {
    AtomicBaseIsize::exchange(&raw mut (*__o).base.base, __d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_compare_exchange_strong(__o: *mut AtomicUsize, __e: *mut usize, __d: usize) -> bool {
    AtomicBaseUsize::compare_exchange_strong(&raw mut (*__o).base.base, __e, __d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_add(__o: *mut AtomicIsize, __op: isize) -> isize {
    AtomicBaseTrue::<isize>::fetch_add(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_sub(__o: *mut AtomicIsize, __op: isize) -> isize {
    AtomicBaseTrue::<isize>::fetch_sub(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_and(__o: *mut AtomicIsize, __op: isize) -> isize {
    AtomicBaseTrue::<isize>::fetch_and(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_or(__o: *mut AtomicIsize, __op: isize) -> isize {
    AtomicBaseTrue::<isize>::fetch_or(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_xor(__o: *mut AtomicIsize, __op: isize) -> isize {
    AtomicBaseTrue::<isize>::fetch_xor(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

impl __atomic_ref_base<u16> {
    #[inline]
    pub unsafe fn __compare_exchange(
        __ptr: *mut u16,
        __expected: *mut u16,
        __desired: *mut u16,
        __is_weak: bool,
        __success: i32,
        __failure: i32,
    ) -> bool {
        // NOLINT(readability-simplify-boolean-expr)
        rt::atomic_compare_exchange_strong(__ptr, __expected, *__desired, __success, __failure)
    }

    #[inline(always)]
    pub unsafe fn store(self, __desired: u16, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order)) }
    }

    #[inline(always)]
    pub unsafe fn load(self, __order: memory_order) -> u16 {
        let this = self;
        { rt::atomic_load(this.__ptr, __to_gcc_order(__order)) }
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        self,
        __expected: *mut u16,
        mut __desired: u16,
        __order: memory_order,
    ) -> bool {
        Self::__compare_exchange(
            self.__ptr,
            __expected,
            &raw mut __desired,
            false,
            __to_gcc_order(__order),
            __to_gcc_failure_order(__order),
        )
    }
}

impl __atomic_ref_base<u8> {
    #[inline(always)]
    pub unsafe fn store(self, __desired: u8, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order)) }
    }

    #[inline(always)]
    pub unsafe fn load(self, __order: memory_order) -> u8 {
        let this = self;
        { rt::atomic_load(this.__ptr, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base<u32> {
    #[inline(always)]
    pub unsafe fn store(self, __desired: u32, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order)) }
    }
}

impl __atomic_ref_base<usize> {
    #[inline(always)]
    pub unsafe fn store(self, __desired: usize, __order: memory_order) {
        let this = self;
        { rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order)) }
    }
}

impl atomic_ref<i32> {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: i32, __order: memory_order) -> i32 {
        rt::atomic_fetch_add(self.base.__ptr, __arg, __to_gcc_order(__order))
    }
}

impl atomic_ref<isize> {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_add(self.base.__ptr, __arg, __to_gcc_order(__order))
    }

    #[inline]
    pub unsafe fn fetch_or(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_or(self.base.__ptr, __arg, __to_gcc_order(__order))
    }
}

pub unsafe fn __cxx_atomic_fetch_add_isize(
    __a: *mut __cxx_atomic_base_impl<isize>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_u32(
    __a: *mut __cxx_atomic_base_impl<u32>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_isize(
    __a: *mut __cxx_atomic_base_impl<isize>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_u32(
    __a: *mut __cxx_atomic_base_impl<u32>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_isize(
    __a: *mut __cxx_atomic_base_impl<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u8(
    __a: *mut __cxx_atomic_base_impl<u8>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u32(
    __a: *mut __cxx_atomic_base_impl<u32>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_isize(
    __a: *mut __cxx_atomic_base_impl<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u8(
    __a: *mut __cxx_atomic_base_impl<u8>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u32(
    __a: *mut __cxx_atomic_base_impl<u32>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_xor(
    __a: *mut __cxx_atomic_base_impl<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_xor(&raw mut (*__a).__a_value, __pattern, __order as i32)
}
