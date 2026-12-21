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
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/atomic_flag.h, third_party/libc++/src/include/__atomic/atomic_ref.h, third_party/libc++/src/include/__atomic/clear_padding.h, third_party/libc++/src/include/__atomic/fence.h, third_party/libc++/src/include/__atomic/memory_order.h, third_party/libc++/src/include/__atomic/support.h, third_party/libc++/src/include/__atomic/support/c11.h, third_party/libc++/src/include/__atomic/to_gcc_order.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe;
use crate::lib::absl::base::internal::thread_identity::{PerThreadSynchState, WaitState};
use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::ForceState;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "shell")]
use crate::src::d8::d8::WorkerState;
#[cfg(feature = "unittests")]
use crate::lib::absl::flags::internal::flag::MaskedPointer;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::{IsolatePriority, MemoryPressureLevel};
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::src::base::enum_set::EnumSet;
#[cfg(feature = "v8")]
use crate::src::base::memcopy::Store;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
#[cfg(feature = "v8")]
use crate::src::copies::lib::atomic::{
    __cxx_atomic_fetch_add_isize, __cxx_atomic_fetch_add_u32, __cxx_atomic_fetch_and_isize, __cxx_atomic_fetch_and_u32,
    __cxx_atomic_fetch_and_u8, __cxx_atomic_fetch_or_isize, __cxx_atomic_fetch_or_u32, __cxx_atomic_fetch_or_u8,
    __cxx_atomic_fetch_sub_isize, __cxx_atomic_fetch_sub_u32,
};
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::CoverageMode;
#[cfg(feature = "v8")]
use crate::src::heap::array_buffer_sweeper::SweepingStateStatus;
#[cfg(feature = "v8")]
use crate::src::heap::heap::HeapState;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::ConcurrentSweepingState;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::MainThreadState;
#[cfg(feature = "v8")]
use crate::src::init::v8::V8StartupState;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStoreFlag;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::ContextCellState;
#[cfg(feature = "v8")]
use crate::src::objects::descriptor_array::DescriptorArrayFlags;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::{GcState, JSArrayBufferBits, JSArrayBufferViewBits};
#[cfg(feature = "v8")]
use crate::src::objects::map::{BitsEx, MapBits1, MapBits3};
#[cfg(feature = "v8")]
use crate::src::objects::name::NameHash;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfoFlags;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfoFlags;
#[cfg(feature = "v8")]
use crate::src::parsing::parallel_preparser::PreparsedFunctionState;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, CppHeapPointerTablePayloadTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, ExternalPointerTablePayloadTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::FreelistHead;
#[cfg(feature = "v8")]
use crate::src::sandbox::tagged_payload::TaggedPayload;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTableEntry, TrustedPointerTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::CancelableStatus;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::atomicops::Exchange;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBaseFalse<_Tp, T> {
    pub __a: __cxx_atomic_impl<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

pub type AtomicBaseI32 =
    AtomicBaseFalse<Ptr<atomic<i32, __atomic_base<i32>>>, __cxx_atomic_base_impl<Ptr<atomic<i32, __atomic_base<i32>>>>>;

pub type AtomicBaseFn = AtomicBaseFalse<
    Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseMemoryRange = AtomicBaseFalse<
    Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    __cxx_atomic_base_impl<Ptr<vector<MemoryRange, allocator<MemoryRange>>>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseBackingStoreFlag =
    AtomicBaseFalse<EnumSet<BackingStoreFlag, u16>, __cxx_atomic_base_impl<EnumSet<BackingStoreFlag, u16>>>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead = AtomicBaseFalse<
    FreelistHead<CppHeapPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_2 = AtomicBaseFalse<
    FreelistHead<ExternalPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_3 = AtomicBaseFalse<
    FreelistHead<JSDispatchEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_4 = AtomicBaseFalse<
    FreelistHead<TrustedPointerTableEntry, 67108864>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_5 = AtomicBaseFalse<
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<WasmCodePointerTableEntry, 134217728>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseCppHeapPointerTablePayloadTaggingScheme = AtomicBaseFalse<
    TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseExternalPointerTablePayloadTaggingScheme = AtomicBaseFalse<
    TaggedPayload<ExternalPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<ExternalPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseTrustedPointerTaggingScheme = AtomicBaseFalse<
    TaggedPayload<TrustedPointerTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<TrustedPointerTaggingScheme>>,
>;

pub type AtomicBaseFn_2 = AtomicBaseFalse<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __cxx_atomic_base_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>,
>;

pub type AtomicBaseFn_3 =
    AtomicBaseFalse<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

impl<_Tp: Copy, T: Copy> AtomicBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn store(&self, __d: _Tp, __m: memory_order)
    where
        Ptr<T>: CxxAtomicStore<_Tp>,
    {
        <Ptr<T> as CxxAtomicStore<_Tp>>::__cxx_atomic_store(self.__a.p().cast(), __d, __m);
    }

    #[inline]
    pub unsafe fn load(&self, __m: memory_order) -> _Tp
    where
        Ptr<T>: CxxAtomicLoad<_Tp>,
    {
        <Ptr<T> as CxxAtomicLoad<_Tp>>::__cxx_atomic_load(self.__a.p().cast(), __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(&self, __e: Ptr<_Tp>, __d: _Tp, __m: memory_order) -> bool
    where
        Ptr<T>: CxxAtomicCompareExchangeStrong<_Tp>,
    {
        <Ptr<T> as CxxAtomicCompareExchangeStrong<_Tp>>::__cxx_atomic_compare_exchange_strong(
            self.__a.p().cast(),
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn from_value(__d: _Tp) -> Self
    where
        T: NewWithValue<_Tp>,
    {
        Self { __a: __cxx_atomic_impl::<_Tp, T>::new(__d), _of: PhantomData }
    }
}

impl<_Tp: Copy> AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline]
    pub unsafe fn to_value(&self) -> _Tp { self.load(MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn exchange(&self, __d: _Tp, __m: memory_order) -> _Tp {
        __cxx_atomic_exchange(self.__a.p().cast(), __d, __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_weak_with_memory_order(
        &self,
        __e: Ptr<_Tp>,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak(self.__a.p().cast(), __e, __d, __s, __f)
    }

    #[inline]
    pub unsafe fn compare_exchange_strong_with_memory_order(
        &self,
        __e: Ptr<_Tp>,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong::<_Tp>(self.__a.p().cast(), __e, __d, __s, __f)
    }

    #[inline]
    pub unsafe fn compare_exchange_weak(&self, __e: Ptr<_Tp>, __d: _Tp, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak(self.__a.p().cast(), __e, __d, __m, __m)
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _Tp: New_3,
    {
        Self { __a: __cxx_atomic_impl::new(<_Tp as New_3>::new()), _of: PhantomData }
    }
}

impl<T: Copy> AtomicBaseFalse<Ptr<T>, __cxx_atomic_base_impl<Ptr<T>>> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { __a: __cxx_atomic_impl::<Ptr<T>, __cxx_atomic_base_impl<Ptr<T>>>::new(Ptr::null()), _of: PhantomData }
    }
}

impl AtomicBaseFalse<usize, __cxx_atomic_base_impl<usize>> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

pub trait CxxAtomicStore<_Tp>: Sized {
    unsafe fn __cxx_atomic_store(__a: Self, __val: _Tp, __order: memory_order);
}

pub trait CxxAtomicLoad<_Tp>: Sized {
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> _Tp;
}

pub trait CxxAtomicCompareExchangeStrong<_Tp>: Sized {
    unsafe fn __cxx_atomic_compare_exchange_strong(
        __a: Self,
        __expected: Ptr<_Tp>,
        __value: _Tp,
        __success: memory_order,
        __failure: memory_order,
    ) -> bool;
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<bool, __cxx_atomic_base_impl<bool>> as New: new() -> Self = Self::new_bool);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<i32, __cxx_atomic_base_impl<i32>> as New_2: new() -> Self = Self::new_i32);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<u8, __cxx_atomic_base_impl<u8>> as New_2: new() -> Self = Self::new_u8);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<u32, __cxx_atomic_base_impl<u32>> as New_2: new() -> Self = Self::new_u32);
rt::forward!(AtomicBaseFalse<usize, __cxx_atomic_base_impl<usize>> as New_2: new() -> Self = Self::new_usize);
#[cfg(feature = "shell")]
rt::forward!(AtomicBaseFalse<WorkerState, __cxx_atomic_base_impl<WorkerState>> as New: new() -> Self = Self::new_worker_state);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseBackingStoreFlag as New: new() -> Self = Self::new);
rt::forward!(AtomicBaseFalse<TimeTicks, __cxx_atomic_base_impl<TimeTicks>> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(AtomicBaseFalse<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>> as New: new() -> Self = Self::new_well_known_import);

impl<_Tp: Copy, T: Copy> NewWithHashtablezInfo<_Tp> for AtomicBaseFalse<_Tp, T>
where
    T: NewWithValue<_Tp>,
{
    #[inline(always)]
    unsafe fn new(__d: _Tp) -> Self { AtomicBaseFalse::<_Tp, T>::from_value(__d) }
}

// atomic<Integral>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base<_Tp> {
    pub base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

rt::derives!([_Tp: Copy] __atomic_base<_Tp>, base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>);

impl<_Tp: Copy> __atomic_base<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>: New_2,
    {
        Self { base: <AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>> as New_2>::new() }
    }

    #[inline]
    pub unsafe fn from_value(__d: _Tp) -> Self { Self { base: AtomicBaseFalse::from_value(__d) } }

    #[inline]
    pub unsafe fn fetch_add(&self, __op: _Tp, __m: memory_order) -> _Tp
    where
        Ptr<__cxx_atomic_base_impl<_Tp>>: CxxAtomicFetchAdd<_Tp>,
    {
        <Ptr<__cxx_atomic_base_impl<_Tp>> as CxxAtomicFetchAdd<_Tp>>::__cxx_atomic_fetch_add(
            self.__a.p().cast(),
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_sub(&self, __op: _Tp, __m: memory_order) -> _Tp
    where
        Ptr<__cxx_atomic_base_impl<_Tp>>: CxxAtomicFetchSub<_Tp>,
    {
        <Ptr<__cxx_atomic_base_impl<_Tp>> as CxxAtomicFetchSub<_Tp>>::__cxx_atomic_fetch_sub(
            self.__a.p().cast(),
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_and(&self, __op: _Tp, __m: memory_order) -> _Tp
    where
        Ptr<__cxx_atomic_base_impl<_Tp>>: CxxAtomicFetchAnd<_Tp>,
    {
        <Ptr<__cxx_atomic_base_impl<_Tp>> as CxxAtomicFetchAnd<_Tp>>::__cxx_atomic_fetch_and(
            self.__a.p().cast(),
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_or(&self, __op: _Tp, __m: memory_order) -> _Tp
    where
        Ptr<__cxx_atomic_base_impl<_Tp>>: CxxAtomicFetchOr<_Tp>,
    {
        <Ptr<__cxx_atomic_base_impl<_Tp>> as CxxAtomicFetchOr<_Tp>>::__cxx_atomic_fetch_or(
            self.__a.p().cast(),
            __op,
            __m,
        )
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

impl<_Tp: Copy> New for __atomic_base<_Tp>
where
    AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { __atomic_base::<_Tp>::new() }
}

impl<_Tp: Copy> NewWithHashtablezInfo<_Tp> for __atomic_base<_Tp> {
    #[inline(always)]
    unsafe fn new(__d: _Tp) -> Self { __atomic_base::<_Tp>::from_value(__d) }
}

pub trait CxxAtomicFetchAdd<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: _Tp, __order: memory_order) -> _Tp;
}

pub trait CxxAtomicFetchSub<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: _Tp, __order: memory_order) -> _Tp;
}

pub trait CxxAtomicFetchAnd<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: _Tp, __order: memory_order) -> _Tp;
}

pub trait CxxAtomicFetchOr<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: _Tp, __order: memory_order) -> _Tp;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] atomic<_Tp, T>, base: T);

pub type AtomicForceState = atomic<ForceState, AtomicBaseFalse<ForceState, __cxx_atomic_base_impl<ForceState>>>;

pub type AtomicPerThreadSynchState = atomic<PerThreadSynchState, AtomicBaseFalse<u32, __cxx_atomic_base_impl<u32>>>;

pub type AtomicWaitState = atomic<WaitState, AtomicBaseFalse<u8, __cxx_atomic_base_impl<u8>>>;

#[cfg(feature = "unittests")]
pub type AtomicMaskedPointer =
    atomic<MaskedPointer, AtomicBaseFalse<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>>;

pub type AtomicBool = atomic<bool, AtomicBaseFalse<bool, __cxx_atomic_base_impl<bool>>>;

#[cfg(feature = "v8")]
pub type AtomicIsolatePriority =
    atomic<IsolatePriority, AtomicBaseFalse<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>>;

#[cfg(feature = "v8")]
pub type AtomicMemoryPressureLevel =
    atomic<MemoryPressureLevel, AtomicBaseFalse<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>>;

#[cfg(feature = "shell")]
pub type AtomicWorkerState = atomic<WorkerState, AtomicBaseFalse<WorkerState, __cxx_atomic_base_impl<WorkerState>>>;

pub type AtomicThreadId = atomic<ThreadId, AtomicBaseFalse<ThreadId, __cxx_atomic_base_impl<ThreadId>>>;

pub type AtomicTimeTicks = atomic<TimeTicks, AtomicBaseFalse<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>>;

#[cfg(feature = "v8")]
pub type AtomicCoverageMode = atomic<CoverageMode, AtomicBaseFalse<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>>;

#[cfg(feature = "v8")]
pub type AtomicV8StartupState =
    atomic<V8StartupState, AtomicBaseFalse<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>>;

#[cfg(feature = "v8")]
pub type AtomicGcState = atomic<GcState, AtomicBaseFalse<GcState, __cxx_atomic_base_impl<GcState>>>;

#[cfg(feature = "v8")]
pub type AtomicSweepingStateStatus =
    atomic<SweepingStateStatus, AtomicBaseFalse<SweepingStateStatus, __cxx_atomic_base_impl<SweepingStateStatus>>>;

#[cfg(feature = "v8")]
pub type AtomicCancelableStatus =
    atomic<CancelableStatus, AtomicBaseFalse<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>>;

#[cfg(feature = "v8")]
pub type AtomicContextCellState =
    atomic<ContextCellState, AtomicBaseFalse<ContextCellState, __cxx_atomic_base_impl<ContextCellState>>>;

#[cfg(feature = "v8")]
pub type AtomicDescriptorArrayFlags =
    atomic<DescriptorArrayFlags, AtomicBaseFalse<DescriptorArrayFlags, __cxx_atomic_base_impl<DescriptorArrayFlags>>>;

#[cfg(feature = "v8")]
pub type AtomicBitsEx = atomic<BitsEx, AtomicBaseFalse<BitsEx, __cxx_atomic_base_impl<BitsEx>>>;

#[cfg(feature = "v8")]
pub type AtomicFunctionTemplateInfoFlags = atomic<
    FunctionTemplateInfoFlags,
    AtomicBaseFalse<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>,
>;

#[cfg(feature = "v8")]
pub type AtomicHeapState = atomic<HeapState, AtomicBaseFalse<HeapState, __cxx_atomic_base_impl<HeapState>>>;

#[cfg(feature = "v8")]
pub type AtomicJSArrayBufferBits =
    atomic<JSArrayBufferBits, AtomicBaseFalse<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>>;

#[cfg(feature = "v8")]
pub type AtomicJSArrayBufferViewBits = atomic<
    JSArrayBufferViewBits,
    AtomicBaseFalse<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>,
>;

#[cfg(feature = "v8")]
pub type AtomicJobState = atomic<JobState, AtomicBaseFalse<JobState, __cxx_atomic_base_impl<JobState>>>;

#[cfg(feature = "v8")]
pub type AtomicMapBits1 = atomic<MapBits1, AtomicBaseFalse<MapBits1, __cxx_atomic_base_impl<MapBits1>>>;

#[cfg(feature = "v8")]
pub type AtomicMapBits3 = atomic<MapBits3, AtomicBaseFalse<MapBits3, __cxx_atomic_base_impl<MapBits3>>>;

#[cfg(feature = "v8")]
pub type AtomicConcurrentSweepingState = atomic<
    ConcurrentSweepingState,
    AtomicBaseFalse<ConcurrentSweepingState, __cxx_atomic_base_impl<ConcurrentSweepingState>>,
>;

#[cfg(feature = "v8")]
pub type AtomicNameHash = atomic<NameHash, AtomicBaseFalse<NameHash, __cxx_atomic_base_impl<NameHash>>>;

#[cfg(feature = "v8")]
pub type AtomicPreparsedFunctionState = atomic<
    PreparsedFunctionState,
    AtomicBaseFalse<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>,
>;

#[cfg(feature = "v8")]
pub type AtomicMainThreadState =
    atomic<MainThreadState, AtomicBaseFalse<MainThreadState, __cxx_atomic_base_impl<MainThreadState>>>;

#[cfg(feature = "v8")]
pub type AtomicScopeInfoFlags =
    atomic<ScopeInfoFlags, AtomicBaseFalse<ScopeInfoFlags, __cxx_atomic_base_impl<ScopeInfoFlags>>>;

#[cfg(feature = "v8")]
pub type AtomicSharedFunctionInfoFlags = atomic<
    SharedFunctionInfoFlags,
    AtomicBaseFalse<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>,
>;

#[cfg(feature = "v8")]
pub type AtomicWasmDetectedFeatures =
    atomic<WasmDetectedFeatures, AtomicBaseFalse<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>>;

#[cfg(feature = "v8")]
pub type AtomicWellKnownImport =
    atomic<WellKnownImport, AtomicBaseFalse<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>>;

impl<_Tp: Copy, T: Copy> atomic<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: <T as New>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value(__d: _Tp) -> Self
    where
        T: NewWithHashtablezInfo<_Tp>,
    {
        Self { base: <T as NewWithHashtablezInfo<_Tp>>::new(__d), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign(&self, __d: _Tp) -> _Tp {
        self.p().cast::<AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>>().store(__d, MEMORY_ORDER_SEQ_CST);
        __d
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<_Tp: Copy, T: Copy> v8_maybe::New for atomic<_Tp, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { atomic::<_Tp, T>::new() }
}

pub trait NewWithHashtablezInfo<_Tp>: Sized {
    unsafe fn new(__d: _Tp) -> Self;
}

// atomic<T*>

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicPtr<_Tp> {
    pub base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

#[cfg(not(feature = "libv8.so"))]
rt::derives!([_Tp: Copy] AtomicPtr<_Tp>, base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> AtomicPtr<Ptr<T>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: AtomicBaseFalse::new_2() } }

    #[inline]
    pub unsafe fn assign(&self, __d: Ptr<T>) -> Ptr<T> {
        self.store(__d, MEMORY_ORDER_SEQ_CST);
        __d
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy> AtomicPtr<_Tp> {
    #[inline]
    pub unsafe fn from_value(__d: _Tp) -> Self {
        Self { base: AtomicBaseFalse::<_Tp, __cxx_atomic_base_impl<_Tp>>::from_value(__d) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_2<_Tp> {
    pub base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

rt::derives!([_Tp: Copy] atomic_2<_Tp>, base: AtomicBaseFalse<_Tp, __cxx_atomic_base_impl<_Tp>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_flag {
    pub __a: __cxx_atomic_impl<bool, __cxx_atomic_base_impl<bool>>,
}

impl atomic_flag {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn test_and_set(&self, __m: memory_order) -> bool {
        __cxx_atomic_exchange(self.__a.p().cast(), true, __m)
    }

    #[inline]
    pub unsafe fn clear(&self, __m: memory_order) { __cxx_atomic_store(self.__a.p().cast(), false, __m); }

    /// EXTENSION
    #[inline]
    pub unsafe fn new(__b: bool) -> Self { Self { __a: __cxx_atomic_impl::new(__b) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base<_Tp> {
    pub __ptr: Ptr<_Tp>,
}

impl<_Tp: Copy> __atomic_ref_base<_Tp> {
    #[inline]
    pub unsafe fn __clear_padding(__val: Ptr<_Tp>) -> Ptr<_Tp> {
        let ptr = __val;
        ptr
    }

    #[inline]
    pub unsafe fn new(__obj: Ptr<_Tp>) -> Self { Self { __ptr: __obj } }
}

#[cfg(feature = "unittests")]
rt::forward!(__atomic_ref_base<i32> as Store<i32>: store(this: Self, __desired: i32, __order: memory_order) = Self::store);
#[cfg(feature = "unittests")]
rt::forward!(__atomic_ref_base<i8> as Store<i8>: store(this: Self, __desired: i8, __order: memory_order) = Self::store);
#[cfg(feature = "v8")]
rt::forward!(__atomic_ref_base<u8> as Store<u8>: store(this: Self, __desired: u8, __order: memory_order) = Self::store);
#[cfg(feature = "v8")]
rt::forward!(__atomic_ref_base<u32> as Store<u32>: store(this: Self, __desired: u32, __order: memory_order) = Self::store);
#[cfg(feature = "v8")]
rt::forward!(__atomic_ref_base<u16> as Store<u16>: store(this: Self, __desired: u16, __order: memory_order) = Self::store);
#[cfg(feature = "unittests")]
rt::forward!(__atomic_ref_base<i32> as Exchange<i32>: exchange(self, __desired: i32, __order: memory_order) -> i32 = Self::exchange);
#[cfg(feature = "unittests")]
rt::forward!(__atomic_ref_base<isize> as Exchange<isize>: exchange(self, __desired: isize, __order: memory_order) -> isize = Self::exchange);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref<_Tp> {
    pub base: __atomic_ref_base<_Tp>,
}

rt::derives!([_Tp: Copy] atomic_ref<_Tp>, base: __atomic_ref_base<_Tp>);

impl<_Tp: Copy> atomic_ref<_Tp> {
    #[inline]
    pub unsafe fn new<const N: usize>(__obj: Ptr<_Tp>) -> Self
    where
        *mut _Tp: IsSufficientlyAligned<N>,
    {
        let this = Self { base: __atomic_ref_base::new(__obj) };
        rt::check!(<*mut _Tp as IsSufficientlyAligned<N>>::__is_sufficiently_aligned(__obj.raw()), __libcpp_verbose_abort(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr() as *mut i8));
        this
    }
}

pub trait IsSufficientlyAligned<const ALIGNMENT: usize>: Sized {
    unsafe fn __is_sufficiently_aligned(__ptr: Self) -> bool;
}

/// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding<_Tp: Copy>(
    __expected: Ptr<_Tp>,
    __value: _Tp,
    __cas_func: impl Fn(Ptr<_Tp>, _Tp) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}

#[inline]
pub unsafe fn atomic_thread_fence(__m: memory_order) { __cxx_atomic_thread_fence(__m); }

#[inline]
pub unsafe fn atomic_signal_fence(__m: memory_order) { __cxx_atomic_signal_fence(__m); }

/// Figure out what the underlying type for `memory_order` would be if it were
/// declared as an unscoped enum (accounting for -fshort-enums). Use this result
/// to pin the underlying type in C++20.
pub type __legacy_memory_order = u32;
pub const MO_RELAXED: __legacy_memory_order = 0;
pub const MO_CONSUME: __legacy_memory_order = 1;
pub const MO_ACQUIRE: __legacy_memory_order = 2;
pub const MO_RELEASE: __legacy_memory_order = 3;
pub const MO_ACQ_REL: __legacy_memory_order = 4;
pub const MO_SEQ_CST: __legacy_memory_order = 5;

pub type memory_order = u32;
pub mod memory_order_ {
    pub const RELAXED: u32 = super::MO_RELAXED;
    pub const CONSUME: u32 = super::MO_CONSUME;
    pub const ACQUIRE: u32 = super::MO_ACQUIRE;
    pub const RELEASE: u32 = super::MO_RELEASE;
    pub const ACQ_REL: u32 = super::MO_ACQ_REL;
    pub const SEQ_CST: u32 = super::MO_SEQ_CST;
}

pub const MEMORY_ORDER_RELAXED: memory_order = memory_order_::RELAXED;

pub const MEMORY_ORDER_ACQUIRE: memory_order = memory_order_::ACQUIRE;

pub const MEMORY_ORDER_RELEASE: memory_order = memory_order_::RELEASE;

pub const MEMORY_ORDER_ACQ_REL: memory_order = memory_order_::ACQ_REL;

pub const MEMORY_ORDER_SEQ_CST: memory_order = memory_order_::SEQ_CST;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl<_Tp, _Base> {
    pub base: _Base,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, _Base: Copy] __cxx_atomic_impl<_Tp, _Base>, base: _Base);

pub type CxxAtomicImplI32 = __cxx_atomic_impl<
    Ptr<atomic<i32, __atomic_base<i32>>>,
    __cxx_atomic_base_impl<Ptr<atomic<i32, __atomic_base<i32>>>>,
>;

pub type CxxAtomicImplFn = __cxx_atomic_impl<
    Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMemoryRange = __cxx_atomic_impl<
    Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    __cxx_atomic_base_impl<Ptr<vector<MemoryRange, allocator<MemoryRange>>>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplBackingStoreFlag =
    __cxx_atomic_impl<EnumSet<BackingStoreFlag, u16>, __cxx_atomic_base_impl<EnumSet<BackingStoreFlag, u16>>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead = __cxx_atomic_impl<
    FreelistHead<CppHeapPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_2 = __cxx_atomic_impl<
    FreelistHead<ExternalPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_3 = __cxx_atomic_impl<
    FreelistHead<JSDispatchEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_4 = __cxx_atomic_impl<
    FreelistHead<TrustedPointerTableEntry, 67108864>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_5 = __cxx_atomic_impl<
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
    CxxAtomicBaseImplFreelistHead<FreelistHead<WasmCodePointerTableEntry, 134217728>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplCppHeapPointerTablePayloadTaggingScheme = __cxx_atomic_impl<
    TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplExternalPointerTablePayloadTaggingScheme = __cxx_atomic_impl<
    TaggedPayload<ExternalPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<ExternalPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplTrustedPointerTaggingScheme = __cxx_atomic_impl<
    TaggedPayload<TrustedPointerTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<TrustedPointerTaggingScheme>>,
>;

pub type CxxAtomicImplFn_2 = __cxx_atomic_impl<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __cxx_atomic_base_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>,
>;

pub type CxxAtomicImplFn_3 =
    __cxx_atomic_impl<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

impl<_Tp: Copy, _Base: Copy> __cxx_atomic_impl<_Tp, _Base> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self
    where
        _Base: NewWithValue<_Tp>,
    {
        Self { base: <_Base as NewWithValue<_Tp>>::new(__value), _of: PhantomData }
    }
}

pub trait NewWithValue<_Tp>: Sized {
    unsafe fn new(__value: _Tp) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl<_Tp> {
    pub __a_value: _Tp,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct CxxAtomicBaseImplFreelistHead<_Tp> {
    pub __a_value: _Tp,
}

impl<_Tp: Copy> __cxx_atomic_base_impl<_Tp> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self { Self { __a_value: __value } }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>> {
    #[inline]
    pub unsafe fn new(__value: FreelistHead<T, N>) -> Self { Self { __a_value: __value } }
}

impl<_Tp: Copy> NewWithValue<_Tp> for __cxx_atomic_base_impl<_Tp> {
    #[inline(always)]
    unsafe fn new(__value: _Tp) -> Self { __cxx_atomic_base_impl::<_Tp>::new(__value) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> NewWithValue<FreelistHead<T, N>> for CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>> {
    #[inline(always)]
    unsafe fn new(__value: FreelistHead<T, N>) -> Self {
        CxxAtomicBaseImplFreelistHead::<FreelistHead<T, N>>::new(__value)
    }
}

#[inline]
pub unsafe fn __cxx_atomic_thread_fence(__order: memory_order) { rt::atomic_thread_fence(__order as i32); }

#[inline]
pub unsafe fn __cxx_atomic_signal_fence(__order: memory_order) { rt::atomic_signal_fence(__order as i32); }

pub unsafe fn __cxx_atomic_store<_Tp: Copy>(__a: Ptr<__cxx_atomic_base_impl<_Tp>>, __val: _Tp, __order: memory_order) {
    rt::atomic_store(__a.__a_value.p(), __val, __order as i32);
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_store_freelist_head<T: Copy, const N: usize>(
    __a: Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>,
    __val: FreelistHead<T, N>,
    __order: memory_order,
) {
    rt::atomic_store(__a.__a_value.p(), __val, __order as i32);
}

impl<_Tp: Copy> CxxAtomicStore<_Tp> for Ptr<__cxx_atomic_base_impl<_Tp>> {
    #[inline(always)]
    unsafe fn __cxx_atomic_store(__a: Self, __val: _Tp, __order: memory_order) {
        __cxx_atomic_store::<_Tp>(__a, __val, __order)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> CxxAtomicStore<FreelistHead<T, N>>
    for Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>
{
    #[inline(always)]
    unsafe fn __cxx_atomic_store(__a: Self, __val: FreelistHead<T, N>, __order: memory_order) {
        __cxx_atomic_store_freelist_head::<T, N>(__a, __val, __order)
    }
}

pub unsafe fn __cxx_atomic_load<_Tp: Copy>(__a: Ptr<__cxx_atomic_base_impl<_Tp>>, __order: memory_order) -> _Tp {
    rt::atomic_load(__a.__a_value.p(), __order as i32)
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_load_freelist_head<T: Copy, const N: usize>(
    __a: Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>,
    __order: memory_order,
) -> FreelistHead<T, N> {
    rt::atomic_load(__a.__a_value.p(), __order as i32)
}

impl<_Tp: Copy> CxxAtomicLoad<_Tp> for Ptr<__cxx_atomic_base_impl<_Tp>> {
    #[inline(always)]
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> _Tp { __cxx_atomic_load::<_Tp>(__a, __order) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> CxxAtomicLoad<FreelistHead<T, N>>
    for Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>
{
    #[inline(always)]
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> FreelistHead<T, N> {
        __cxx_atomic_load_freelist_head::<T, N>(__a, __order)
    }
}

pub unsafe fn __cxx_atomic_exchange<_Tp: Copy>(
    __a: Ptr<__cxx_atomic_base_impl<_Tp>>,
    __value: _Tp,
    __order: memory_order,
) -> _Tp {
    rt::atomic_exchange(__a.__a_value.p(), __value, __order as i32)
}

#[inline]
pub unsafe fn __to_failure_order(__order: memory_order) -> memory_order {
    // Avoid switch statement to make this a constexpr.
    if __order == MEMORY_ORDER_RELEASE {
        MEMORY_ORDER_RELAXED
    } else if __order == MEMORY_ORDER_ACQ_REL {
        MEMORY_ORDER_ACQUIRE
    } else {
        __order
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_strong<_Tp: Copy>(
    __a: Ptr<__cxx_atomic_base_impl<_Tp>>,
    __expected: Ptr<_Tp>,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding::<_Tp>(
        __expected,
        __value,
        move |__expected_or_copy: Ptr<_Tp>, __value_maybe_padding_cleared: _Tp| {
            rt::atomic_compare_exchange_strong(
                __a.__a_value.p(),
                __expected_or_copy,
                __value_maybe_padding_cleared,
                __success as i32,
                __to_failure_order(__failure) as i32,
            )
        },
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_compare_exchange_strong_freelist_head<T: Copy, const N: usize>(
    __a: Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>,
    __expected: Ptr<FreelistHead<T, N>>,
    __value: FreelistHead<T, N>,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding(
        __expected,
        __value,
        move |__expected_or_copy: Ptr<FreelistHead<T, N>>, __value_maybe_padding_cleared: FreelistHead<T, N>| {
            rt::atomic_compare_exchange_strong(
                __a.__a_value.p(),
                __expected_or_copy,
                __value_maybe_padding_cleared,
                __success as i32,
                __to_failure_order(__failure) as i32,
            )
        },
    )
}

impl<_Tp: Copy> CxxAtomicCompareExchangeStrong<_Tp> for Ptr<__cxx_atomic_base_impl<_Tp>> {
    #[inline(always)]
    unsafe fn __cxx_atomic_compare_exchange_strong(
        __a: Self,
        __expected: Ptr<_Tp>,
        __value: _Tp,
        __success: memory_order,
        __failure: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong::<_Tp>(__a, __expected, __value, __success, __failure)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> CxxAtomicCompareExchangeStrong<FreelistHead<T, N>>
    for Ptr<CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>
{
    #[inline(always)]
    unsafe fn __cxx_atomic_compare_exchange_strong(
        __a: Self,
        __expected: Ptr<FreelistHead<T, N>>,
        __value: FreelistHead<T, N>,
        __success: memory_order,
        __failure: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_freelist_head::<T, N>(__a, __expected, __value, __success, __failure)
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_weak<_Tp: Copy>(
    __a: Ptr<__cxx_atomic_base_impl<_Tp>>,
    __expected: Ptr<_Tp>,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding(
        __expected,
        __value,
        move |__expected_or_copy: Ptr<_Tp>, __value_maybe_padding_cleared: _Tp| {
            rt::atomic_compare_exchange_weak(
                __a.__a_value.p(),
                __expected_or_copy,
                __value_maybe_padding_cleared,
                __success as i32,
                __to_failure_order(__failure) as i32,
            )
        },
    )
}

pub unsafe fn __cxx_atomic_fetch_add_i32(
    __a: Ptr<__cxx_atomic_base_impl<i32>>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_add(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_usize(
    __a: Ptr<__cxx_atomic_base_impl<usize>>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_add(__a.__a_value.p(), __delta, __order as i32)
}

rt::forward!(Ptr<__cxx_atomic_base_impl<i32>> as CxxAtomicFetchAdd<i32>: __cxx_atomic_fetch_add(__a: Self, __delta: i32, __order: memory_order) -> i32 = __cxx_atomic_fetch_add_i32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<isize>> as CxxAtomicFetchAdd<isize>: __cxx_atomic_fetch_add(__a: Self, __delta: isize, __order: memory_order) -> isize = __cxx_atomic_fetch_add_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u32>> as CxxAtomicFetchAdd<u32>: __cxx_atomic_fetch_add(__a: Self, __delta: u32, __order: memory_order) -> u32 = __cxx_atomic_fetch_add_u32);
rt::forward!(Ptr<__cxx_atomic_base_impl<usize>> as CxxAtomicFetchAdd<usize>: __cxx_atomic_fetch_add(__a: Self, __delta: usize, __order: memory_order) -> usize = __cxx_atomic_fetch_add_usize);

pub unsafe fn __cxx_atomic_fetch_sub_i32(
    __a: Ptr<__cxx_atomic_base_impl<i32>>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_sub(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_usize(
    __a: Ptr<__cxx_atomic_base_impl<usize>>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_sub(__a.__a_value.p(), __delta, __order as i32)
}

rt::forward!(Ptr<__cxx_atomic_base_impl<i32>> as CxxAtomicFetchSub<i32>: __cxx_atomic_fetch_sub(__a: Self, __delta: i32, __order: memory_order) -> i32 = __cxx_atomic_fetch_sub_i32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<isize>> as CxxAtomicFetchSub<isize>: __cxx_atomic_fetch_sub(__a: Self, __delta: isize, __order: memory_order) -> isize = __cxx_atomic_fetch_sub_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u32>> as CxxAtomicFetchSub<u32>: __cxx_atomic_fetch_sub(__a: Self, __delta: u32, __order: memory_order) -> u32 = __cxx_atomic_fetch_sub_u32);
rt::forward!(Ptr<__cxx_atomic_base_impl<usize>> as CxxAtomicFetchSub<usize>: __cxx_atomic_fetch_sub(__a: Self, __delta: usize, __order: memory_order) -> usize = __cxx_atomic_fetch_sub_usize);

pub unsafe fn __cxx_atomic_fetch_and(
    __a: Ptr<__cxx_atomic_base_impl<usize>>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_and(__a.__a_value.p(), __pattern, __order as i32)
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<isize>> as CxxAtomicFetchAnd<isize>: __cxx_atomic_fetch_and(__a: Self, __pattern: isize, __order: memory_order) -> isize = __cxx_atomic_fetch_and_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u8>> as CxxAtomicFetchAnd<u8>: __cxx_atomic_fetch_and(__a: Self, __pattern: u8, __order: memory_order) -> u8 = __cxx_atomic_fetch_and_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u32>> as CxxAtomicFetchAnd<u32>: __cxx_atomic_fetch_and(__a: Self, __pattern: u32, __order: memory_order) -> u32 = __cxx_atomic_fetch_and_u32);
rt::forward!(Ptr<__cxx_atomic_base_impl<usize>> as CxxAtomicFetchAnd<usize>: __cxx_atomic_fetch_and(__a: Self, __pattern: usize, __order: memory_order) -> usize = __cxx_atomic_fetch_and);

pub unsafe fn __cxx_atomic_fetch_or(
    __a: Ptr<__cxx_atomic_base_impl<usize>>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_or(__a.__a_value.p(), __pattern, __order as i32)
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<isize>> as CxxAtomicFetchOr<isize>: __cxx_atomic_fetch_or(__a: Self, __pattern: isize, __order: memory_order) -> isize = __cxx_atomic_fetch_or_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u8>> as CxxAtomicFetchOr<u8>: __cxx_atomic_fetch_or(__a: Self, __pattern: u8, __order: memory_order) -> u8 = __cxx_atomic_fetch_or_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<__cxx_atomic_base_impl<u32>> as CxxAtomicFetchOr<u32>: __cxx_atomic_fetch_or(__a: Self, __pattern: u32, __order: memory_order) -> u32 = __cxx_atomic_fetch_or_u32);
rt::forward!(Ptr<__cxx_atomic_base_impl<usize>> as CxxAtomicFetchOr<usize>: __cxx_atomic_fetch_or(__a: Self, __pattern: usize, __order: memory_order) -> usize = __cxx_atomic_fetch_or);

#[inline]
pub unsafe fn __to_gcc_order(__order: memory_order) -> i32 {
    // Avoid switch statement to make this a constexpr.
    if __order == MEMORY_ORDER_RELAXED {
        0
    } else if __order == MEMORY_ORDER_ACQUIRE {
        2
    } else if __order == MEMORY_ORDER_RELEASE {
        3
    } else if __order == MEMORY_ORDER_SEQ_CST {
        5
    } else if __order == MEMORY_ORDER_ACQ_REL {
        4
    } else {
        1
    }
}

#[inline]
pub unsafe fn __to_gcc_failure_order(__order: memory_order) -> i32 {
    // Avoid switch statement to make this a constexpr.
    if __order == MEMORY_ORDER_RELAXED {
        0
    } else if __order == MEMORY_ORDER_ACQUIRE {
        2
    } else if __order == MEMORY_ORDER_RELEASE {
        0
    } else if __order == MEMORY_ORDER_SEQ_CST {
        5
    } else if __order == MEMORY_ORDER_ACQ_REL {
        2
    } else {
        1
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/atomic.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
