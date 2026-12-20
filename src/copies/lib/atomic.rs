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
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/atomic_ref.h, third_party/libc++/src/include/__atomic/clear_padding.h, third_party/libc++/src/include/__atomic/support/c11.h

use std::marker::PhantomData;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, AtomicWellKnownImport, MEMORY_ORDER_SEQ_CST, __atomic_base, __atomic_ref_base,
    __cxx_atomic_base_impl, __cxx_atomic_impl, __cxx_atomic_load, __to_gcc_failure_order, __to_gcc_order, atomic,
    atomic_2, atomic_ref, memory_order,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::init::v8::V8StartupState;
use crate::src::objects::backing_store::BackingStoreFlag;
use crate::src::objects::name::NameHash;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, CppHeapPointerTablePayloadTaggingScheme};
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::FreelistHead;
use crate::src::sandbox::tagged_payload::TaggedPayload;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTableEntry, TrustedPointerTaggingScheme};
use crate::src::tasks::cancelable_task::CancelableStatus;
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobDataUnit;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::well_known_imports::WellKnownImport;

impl __atomic_base<V8StartupState, __cxx_atomic_base_impl<V8StartupState>> {
    #[inline]
    pub unsafe fn load_v8_startup_state(this: *const Self, __m: memory_order) -> V8StartupState {
        __cxx_atomic_load(&raw mut (*(this as *mut Self)).__a as *const __cxx_atomic_base_impl<V8StartupState>, __m)
    }

    #[inline]
    pub unsafe fn to_v8_startup_state(this: *const Self) -> V8StartupState {
        Self::load_v8_startup_state(this, MEMORY_ORDER_SEQ_CST)
    }
}

impl __atomic_base<usize, __cxx_atomic_base_impl<usize>> {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { Self::load_usize(this, MEMORY_ORDER_SEQ_CST) }
}

impl __atomic_base<bool, __cxx_atomic_base_impl<bool>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a: __cxx_atomic_impl::new(false), _of: PhantomData } }
}

impl __atomic_base<i32, __cxx_atomic_base_impl<i32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl __atomic_base<u8, __cxx_atomic_base_impl<u8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl __atomic_base<u32, __cxx_atomic_base_impl<u32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __a: __cxx_atomic_impl::new(WellKnownImport::Uninstantiated), _of: PhantomData }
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

impl AtomicBool {
    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::new(), _of: PhantomData }
    }
}

impl AtomicWellKnownImport {
    #[inline]
    pub unsafe fn new_well_known_import() -> Self {
        Self {
            base: __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::new(),
            _of: PhantomData,
        }
    }
}

impl atomic_2<f64> {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { base: __atomic_base::from_value(__d) } }
}

pub unsafe fn atomic_store(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __d: isize) {
    __atomic_base::store(&raw mut (*__o).base.base, __d, MEMORY_ORDER_SEQ_CST);
}

pub unsafe fn atomic_load(__o: *const atomic<isize, AtomicBaseTrue<isize>>) -> isize {
    __atomic_base::load(&raw const (*__o).base.base, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_load_explicit(__o: *const atomic<usize, AtomicBaseTrue<usize>>, __m: memory_order) -> usize {
    __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(&raw const (*__o).base.base, __m)
}

pub unsafe fn atomic_exchange(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __d: isize) -> isize {
    __atomic_base::exchange(&raw mut (*__o).base.base, __d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_compare_exchange_strong(
    __o: *mut atomic<usize, AtomicBaseTrue<usize>>,
    __e: *mut usize,
    __d: usize,
) -> bool {
    __atomic_base::compare_exchange_strong(&raw mut (*__o).base.base, __e, __d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_add(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __op: isize) -> isize {
    AtomicBaseTrue::fetch_add(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_sub(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __op: isize) -> isize {
    AtomicBaseTrue::fetch_sub(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_and(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __op: isize) -> isize {
    AtomicBaseTrue::fetch_and(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_or(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __op: isize) -> isize {
    AtomicBaseTrue::fetch_or(__o as *mut AtomicBaseTrue<isize>, __op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_xor(__o: *mut atomic<isize, AtomicBaseTrue<isize>>, __op: isize) -> isize {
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

/// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_bool(
    __expected: *mut bool,
    __value: bool,
    __cas_func: impl Fn(*mut bool, bool) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_f64(
    __expected: *mut f64,
    __value: f64,
    __cas_func: impl Fn(*mut f64, f64) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_isize(
    __expected: *mut isize,
    __value: isize,
    __cas_func: impl Fn(*mut isize, isize) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u16(
    __expected: *mut u16,
    __value: u16,
    __cas_func: impl Fn(*mut u16, u16) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_backing_store_flag(
    __expected: *mut EnumSet<BackingStoreFlag, u16>,
    __value: EnumSet<BackingStoreFlag, u16>,
    __cas_func: impl Fn(*mut EnumSet<BackingStoreFlag, u16>, EnumSet<BackingStoreFlag, u16>) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_v8_startup_state(
    __expected: *mut V8StartupState,
    __value: V8StartupState,
    __cas_func: impl Fn(*mut V8StartupState, V8StartupState) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_cancelable_status(
    __expected: *mut CancelableStatus,
    __value: CancelableStatus,
    __cas_func: impl Fn(*mut CancelableStatus, CancelableStatus) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_name_hash(
    __expected: *mut NameHash,
    __value: NameHash,
    __cas_func: impl Fn(*mut NameHash, NameHash) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_freelist_head(
    __expected: *mut FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __value: FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __cas_func: impl Fn(
        *mut FreelistHead<CppHeapPointerTableEntry, 536870912>,
        FreelistHead<CppHeapPointerTableEntry, 536870912>,
    ) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_freelist_head_2(
    __expected: *mut FreelistHead<ExternalPointerTableEntry, 536870912>,
    __value: FreelistHead<ExternalPointerTableEntry, 536870912>,
    __cas_func: impl Fn(
        *mut FreelistHead<ExternalPointerTableEntry, 536870912>,
        FreelistHead<ExternalPointerTableEntry, 536870912>,
    ) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_freelist_head_3(
    __expected: *mut FreelistHead<JSDispatchEntry, 536870912>,
    __value: FreelistHead<JSDispatchEntry, 536870912>,
    __cas_func: impl Fn(*mut FreelistHead<JSDispatchEntry, 536870912>, FreelistHead<JSDispatchEntry, 536870912>) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_freelist_head_4(
    __expected: *mut FreelistHead<TrustedPointerTableEntry, 67108864>,
    __value: FreelistHead<TrustedPointerTableEntry, 67108864>,
    __cas_func: impl Fn(
        *mut FreelistHead<TrustedPointerTableEntry, 67108864>,
        FreelistHead<TrustedPointerTableEntry, 67108864>,
    ) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_freelist_head_5(
    __expected: *mut FreelistHead<WasmCodePointerTableEntry, 134217728>,
    __value: FreelistHead<WasmCodePointerTableEntry, 134217728>,
    __cas_func: impl Fn(
        *mut FreelistHead<WasmCodePointerTableEntry, 134217728>,
        FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_cpp_heap_pointer_table_payload_tagging_scheme(
    __expected: *mut TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    __value: TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    __cas_func: impl Fn(
        *mut TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
        TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    ) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_trusted_pointer_tagging_scheme(
    __expected: *mut TaggedPayload<TrustedPointerTaggingScheme>,
    __value: TaggedPayload<TrustedPointerTaggingScheme>,
    __cas_func: impl Fn(*mut TaggedPayload<TrustedPointerTaggingScheme>, TaggedPayload<TrustedPointerTaggingScheme>) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_validate_functions_streaming_job_data_unit(
    __expected: *mut *mut ValidateFunctionsStreamingJobDataUnit,
    __value: *mut ValidateFunctionsStreamingJobDataUnit,
    __cas_func: impl Fn(*mut *mut ValidateFunctionsStreamingJobDataUnit, *mut ValidateFunctionsStreamingJobDataUnit) -> bool
    + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_wasm_detected_features(
    __expected: *mut WasmDetectedFeatures,
    __value: WasmDetectedFeatures,
    __cas_func: impl Fn(*mut WasmDetectedFeatures, WasmDetectedFeatures) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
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
