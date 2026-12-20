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

use crate::experimental::redline::fast::scope;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::internal::cordz_info::CordzInfo;
use crate::lib::memory::IsSufficientlyAligned;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::NumberRangeFormatterImpl;
use crate::src::base::enum_set;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::signature::Signature;
use crate::src::sandbox::segmented_table::FreelistHead;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{ForceState, HashtablezInfo};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer;
#[cfg(feature = "unittests")]
use crate::lib::absl::flags::internal::flag::MaskedPointer;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::{DFASearchFailure, DFAStateCacheReset};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::persistent_node::PersistentNode;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::{IsolatePriority, MemoryPressureLevel};
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorMemoryRange;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::JobState;
#[cfg(feature = "v8")]
use crate::src::copies::lib::atomic::{
    __cxx_atomic_fetch_add_isize, __cxx_atomic_fetch_add_u32, __cxx_atomic_fetch_and_isize, __cxx_atomic_fetch_and_u32,
    __cxx_atomic_fetch_and_u8, __cxx_atomic_fetch_or_isize, __cxx_atomic_fetch_or_u32, __cxx_atomic_fetch_or_u8,
    __cxx_atomic_fetch_sub_isize, __cxx_atomic_fetch_sub_u32,
};
#[cfg(feature = "v8")]
use crate::src::d8::d8::WorkerState;
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::CoverageMode;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{EntryStackItem, Isolate};
#[cfg(feature = "v8")]
use crate::src::heap::array_buffer_sweeper::SweepingStateStatus;
#[cfg(feature = "v8")]
use crate::src::heap::base_space::BaseSpace;
#[cfg(feature = "v8")]
use crate::src::heap::heap::HeapState;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::ConcurrentSweepingState;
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
use crate::src::objects::string_forwarding_table::BlockVector;
#[cfg(feature = "v8")]
use crate::src::objects::string_table::StringTableData;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfoFlags;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, CppHeapPointerTablePayloadTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, ExternalPointerTablePayloadTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::tagged_payload::TaggedPayload;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTableEntry, TrustedPointerTaggingScheme};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::CancelableStatus;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalType, CanonicalTypeVectorSegment};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobDataUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::WasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base<_Tp, T> {
    pub __a: __cxx_atomic_impl<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type AtomicBaseForceState = __atomic_base<ForceState, __cxx_atomic_base_impl<ForceState>>;

pub type AtomicBasePerThreadSynchState = __atomic_base<u32, __cxx_atomic_base_impl<u32>>;

pub type AtomicBaseWaitState = __atomic_base<u8, __cxx_atomic_base_impl<u8>>;

pub type AtomicBaseHashtablezInfo = __atomic_base<*mut HashtablezInfo, __cxx_atomic_base_impl<*mut HashtablezInfo>>;

pub type AtomicBaseCordzInfo = __atomic_base<*mut CordzInfo, __cxx_atomic_base_impl<*mut CordzInfo>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseMaskedPointer = __atomic_base<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>;

pub type AtomicBaseBool = __atomic_base<bool, __cxx_atomic_base_impl<bool>>;

#[cfg(feature = "redline")]
pub type AtomicBaseFeatureWeights = __atomic_base<*const FeatureWeights, __cxx_atomic_base_impl<*const FeatureWeights>>;

pub type AtomicBaseStr = __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>;

#[cfg(feature = "v8")]
pub type AtomicBaseMachineSignature =
    __atomic_base<*const Signature<MachineType>, __cxx_atomic_base_impl<*const Signature<MachineType>>>;

#[cfg(feature = "v8")]
pub type AtomicBaseCanonicalType = __atomic_base<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>;

pub type AtomicBaseVoid = __atomic_base<*const rt::c_void, __cxx_atomic_base_impl<*const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseCompressedPointer = __atomic_base<CompressedPointer, __cxx_atomic_base_impl<CompressedPointer>>;

#[cfg(feature = "v8")]
pub type AtomicBasePersistentNode = __atomic_base<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseRawPointer = __atomic_base<RawPointer, __cxx_atomic_base_impl<RawPointer>>;

pub type AtomicBaseF64 = __atomic_base<f64, __cxx_atomic_base_impl<f64>>;

pub type AtomicBaseF32 = __atomic_base<f32, __cxx_atomic_base_impl<f32>>;

pub type AtomicBaseNumberRangeFormatterImpl =
    __atomic_base<*mut NumberRangeFormatterImpl, __cxx_atomic_base_impl<*mut NumberRangeFormatterImpl>>;

pub type AtomicBaseI32 = __atomic_base<i32, __cxx_atomic_base_impl<i32>>;

pub type AtomicBaseIsize = __atomic_base<isize, __cxx_atomic_base_impl<isize>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseDFAState = __atomic_base<*mut DFAState, __cxx_atomic_base_impl<*mut DFAState>>;

#[cfg(feature = "redline")]
pub type AtomicBaseFuzzer = __atomic_base<*mut Fuzzer, __cxx_atomic_base_impl<*mut Fuzzer>>;

pub type AtomicBaseI16 = __atomic_base<i16, __cxx_atomic_base_impl<i16>>;

pub type AtomicBaseI8 = __atomic_base<i8, __cxx_atomic_base_impl<i8>>;

pub type AtomicBaseI32AtomicPtr = __atomic_base<*mut AtomicI32, __cxx_atomic_base_impl<*mut AtomicI32>>;

pub type AtomicBaseFn = __atomic_base<
    Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>,
    CxxAtomicBaseImplFn,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseMemoryRangeVectorPtr =
    __atomic_base<*mut VectorMemoryRange, __cxx_atomic_base_impl<*mut VectorMemoryRange>>;

pub type AtomicBaseU8 = __atomic_base<*mut u8, __cxx_atomic_base_impl<*mut u8>>;

pub type AtomicBaseUsizePtr = __atomic_base<*mut usize, __cxx_atomic_base_impl<*mut usize>>;

pub type AtomicBaseUsize = __atomic_base<usize, __cxx_atomic_base_impl<usize>>;

pub type AtomicBaseU16 = __atomic_base<u16, __cxx_atomic_base_impl<u16>>;

#[cfg(feature = "v8")]
pub type AtomicBaseIsolatePriority = __atomic_base<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>;

#[cfg(feature = "v8")]
pub type AtomicBaseMemoryPressureLevel =
    __atomic_base<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseMemoryRangePtr = __atomic_base<*mut MemoryRange, __cxx_atomic_base_impl<*mut MemoryRange>>;

#[cfg(feature = "shell")]
pub type AtomicBaseWorkerState = __atomic_base<WorkerState, __cxx_atomic_base_impl<WorkerState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseBackingStoreFlag = __atomic_base<EnumSet<BackingStoreFlag, u16>, CxxAtomicBaseImplBackingStoreFlag>;

pub type AtomicBaseThreadId = __atomic_base<ThreadId, __cxx_atomic_base_impl<ThreadId>>;

pub type AtomicBaseTimeTicks = __atomic_base<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>;

#[cfg(feature = "v8")]
pub type AtomicBaseCoverageMode = __atomic_base<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>;

#[cfg(feature = "v8")]
pub type AtomicBaseV8StartupState = __atomic_base<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseGcState = __atomic_base<GcState, __cxx_atomic_base_impl<GcState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseSweepingStateStatus =
    __atomic_base<SweepingStateStatus, __cxx_atomic_base_impl<SweepingStateStatus>>;

#[cfg(feature = "v8")]
pub type AtomicBaseBaseSpace = __atomic_base<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>;

#[cfg(feature = "v8")]
pub type AtomicBaseCancelableStatus = __atomic_base<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>;

#[cfg(feature = "v8")]
pub type AtomicBaseContextCellState = __atomic_base<ContextCellState, __cxx_atomic_base_impl<ContextCellState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseDescriptorArrayFlags =
    __atomic_base<DescriptorArrayFlags, __cxx_atomic_base_impl<DescriptorArrayFlags>>;

#[cfg(feature = "v8")]
pub type AtomicBaseBitsEx = __atomic_base<BitsEx, __cxx_atomic_base_impl<BitsEx>>;

#[cfg(feature = "v8")]
pub type AtomicBaseFunctionTemplateInfoFlags =
    __atomic_base<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>;

#[cfg(feature = "v8")]
pub type AtomicBaseHeapState = __atomic_base<HeapState, __cxx_atomic_base_impl<HeapState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseIsolate = __atomic_base<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type AtomicBaseEntryStackItem = __atomic_base<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>;

#[cfg(feature = "v8")]
pub type AtomicBaseJSArrayBufferBits = __atomic_base<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>;

#[cfg(feature = "v8")]
pub type AtomicBaseJSArrayBufferViewBits =
    __atomic_base<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>;

#[cfg(feature = "v8")]
pub type AtomicBaseJobState = __atomic_base<JobState, __cxx_atomic_base_impl<JobState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseMapBits1 = __atomic_base<MapBits1, __cxx_atomic_base_impl<MapBits1>>;

#[cfg(feature = "v8")]
pub type AtomicBaseMapBits3 = __atomic_base<MapBits3, __cxx_atomic_base_impl<MapBits3>>;

#[cfg(feature = "v8")]
pub type AtomicBaseConcurrentSweepingState =
    __atomic_base<ConcurrentSweepingState, __cxx_atomic_base_impl<ConcurrentSweepingState>>;

#[cfg(feature = "v8")]
pub type AtomicBaseNameHash = __atomic_base<NameHash, __cxx_atomic_base_impl<NameHash>>;

#[cfg(feature = "v8")]
pub type AtomicBaseScopeInfoFlags = __atomic_base<ScopeInfoFlags, __cxx_atomic_base_impl<ScopeInfoFlags>>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead =
    __atomic_base<FreelistHead<CppHeapPointerTableEntry, 536870912>, CxxAtomicBaseImplFreelistHead_2>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_2 =
    __atomic_base<FreelistHead<ExternalPointerTableEntry, 536870912>, CxxAtomicBaseImplFreelistHead_3>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_3 =
    __atomic_base<FreelistHead<JSDispatchEntry, 536870912>, CxxAtomicBaseImplFreelistHead_4>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_4 =
    __atomic_base<FreelistHead<TrustedPointerTableEntry, 67108864>, CxxAtomicBaseImplFreelistHead_5>;

#[cfg(feature = "v8")]
pub type AtomicBaseFreelistHead_5 =
    __atomic_base<FreelistHead<WasmCodePointerTableEntry, 134217728>, CxxAtomicBaseImplFreelistHead_6>;

#[cfg(feature = "v8")]
pub type AtomicBaseSharedFunctionInfoFlags =
    __atomic_base<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>;

#[cfg(feature = "v8")]
pub type AtomicBaseBlockVector = __atomic_base<*mut BlockVector, __cxx_atomic_base_impl<*mut BlockVector>>;

#[cfg(feature = "v8")]
pub type AtomicBaseStringTableData = __atomic_base<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>;

#[cfg(feature = "v8")]
pub type AtomicBaseCppHeapPointerTablePayloadTaggingScheme = __atomic_base<
    TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseExternalPointerTablePayloadTaggingScheme = __atomic_base<
    TaggedPayload<ExternalPointerTablePayloadTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<ExternalPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseTrustedPointerTaggingScheme = __atomic_base<
    TaggedPayload<TrustedPointerTaggingScheme>,
    __cxx_atomic_base_impl<TaggedPayload<TrustedPointerTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseCanonicalTypeVectorSegment =
    __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>;

#[cfg(feature = "v8")]
pub type AtomicBaseValidateFunctionsStreamingJobDataUnit = __atomic_base<
    *mut ValidateFunctionsStreamingJobDataUnit,
    __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
>;

#[cfg(feature = "v8")]
pub type AtomicBaseWasmCode = __atomic_base<*mut WasmCode, __cxx_atomic_base_impl<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type AtomicBaseWasmDetectedFeatures =
    __atomic_base<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>;

#[cfg(feature = "v8")]
pub type AtomicBaseWellKnownImport = __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>;

pub type AtomicBaseFn_2 = __atomic_base<Option<unsafe fn()>, __cxx_atomic_base_impl<Option<unsafe fn()>>>;

pub type AtomicBaseFn_3 =
    __atomic_base<Option<unsafe fn(LogSeverity, *const i8, i32, *const basic_string<i8>)>, CxxAtomicBaseImplFn_2>;

pub type AtomicBaseFn_4 = __atomic_base<
    Option<unsafe fn(*const HashtablezInfo)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const HashtablezInfo)>>,
>;

pub type AtomicBaseFn_5 =
    __atomic_base<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

#[cfg(feature = "unittests")]
pub type AtomicBaseFn_6 = __atomic_base<
    Option<unsafe fn(*const DFASearchFailure)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const DFASearchFailure)>>,
>;

#[cfg(feature = "unittests")]
pub type AtomicBaseFn_7 = __atomic_base<
    Option<unsafe fn(*const DFAStateCacheReset)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const DFAStateCacheReset)>>,
>;

pub type AtomicBaseVoid_2 = __atomic_base<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>;

impl<_Tp: Copy, T: Copy> __atomic_base<_Tp, T> {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: _Tp, __m: memory_order)
    where
        *mut T: CxxAtomicStore<_Tp>,
    {
        <*mut T as CxxAtomicStore<_Tp>>::__cxx_atomic_store(&raw mut (*this).__a as *mut T, __d, __m);
    }

    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> _Tp
    where
        *const T: CxxAtomicLoad<_Tp>,
    {
        <*const T as CxxAtomicLoad<_Tp>>::__cxx_atomic_load(&raw mut (*(this as *mut Self)).__a as *const T, __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut _Tp, __d: _Tp, __m: memory_order) -> bool
    where
        CxxAtomicCompareExchangeStrongClosure<_Tp, T>: Call<_Tp>,
    {
        __cxx_atomic_compare_exchange_strong::<T, _Tp>(&raw mut (*this).__a as *mut T, __e, __d, __m, __m)
    }

    #[inline]
    pub unsafe fn from_d(__d: _Tp) -> Self
    where
        T: New_2<_Tp>,
    {
        Self { __a: __cxx_atomic_impl::<_Tp, T>::new(__d), _of: std::marker::PhantomData }
    }
}

impl AtomicBaseI32 {
    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 { Self::load(this, MEMORY_ORDER_SEQ_CST) }
}

impl<_Tp: Copy> __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: _Tp, __m: memory_order) -> _Tp {
        __cxx_atomic_exchange::<_Tp>(&raw mut (*this).__a as *mut __cxx_atomic_base_impl<_Tp>, __d, __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_weak_with_f(
        this: *mut Self,
        __e: *mut _Tp,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak::<_Tp>(
            &raw mut (*this).__a as *mut __cxx_atomic_base_impl<_Tp>,
            __e,
            __d,
            __s,
            __f,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_strong_with_f(
        this: *mut Self,
        __e: *mut _Tp,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong::<__cxx_atomic_base_impl<_Tp>, _Tp>(
            &raw mut (*this).__a as *mut __cxx_atomic_base_impl<_Tp>,
            __e,
            __d,
            __s,
            __f,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut _Tp, __d: _Tp, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak::<_Tp>(
            &raw mut (*this).__a as *mut __cxx_atomic_base_impl<_Tp>,
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn new_3() -> Self
    where
        _Tp: enum_set::New,
    {
        Self {
            __a: __cxx_atomic_impl::<_Tp, __cxx_atomic_base_impl<_Tp>>::new(<_Tp as enum_set::New>::new()),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __atomic_base<*const T, __cxx_atomic_base_impl<*const T>> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __a: __cxx_atomic_impl::<*const T, __cxx_atomic_base_impl<*const T>>::new(std::ptr::null::<T>()),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __atomic_base<*mut T, __cxx_atomic_base_impl<*mut T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __a: __cxx_atomic_impl::<*mut T, __cxx_atomic_base_impl<*mut T>>::new(std::ptr::null_mut::<T>()),
            _of: std::marker::PhantomData,
        }
    }
}

impl AtomicBaseUsize {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { __a: CxxAtomicImplUsize::new(0), _of: std::marker::PhantomData } }
}

pub trait New_4: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy> New_4 for __atomic_base<*const T, __cxx_atomic_base_impl<*const T>> {
    #[inline(always)]
    unsafe fn new() -> Self { __atomic_base::<*const T, __cxx_atomic_base_impl<*const T>>::new_2() }
}

impl<T: Copy> New_4 for __atomic_base<*mut T, __cxx_atomic_base_impl<*mut T>> {
    #[inline(always)]
    unsafe fn new() -> Self { __atomic_base::<*mut T, __cxx_atomic_base_impl<*mut T>>::new() }
}

#[cfg(feature = "v8")]
impl New for AtomicBaseI32 {
    #[inline(always)]
    unsafe fn new() -> Self { AtomicBaseI32::new_i32() }
}

#[cfg(feature = "v8")]
impl New for AtomicBaseWaitState {
    #[inline(always)]
    unsafe fn new() -> Self { AtomicBaseWaitState::new_u8() }
}

#[cfg(feature = "v8")]
impl New for AtomicBasePerThreadSynchState {
    #[inline(always)]
    unsafe fn new() -> Self { AtomicBasePerThreadSynchState::new_u32() }
}

impl New for AtomicBaseUsize {
    #[inline(always)]
    unsafe fn new() -> Self { AtomicBaseUsize::new_usize() }
}

impl<_Tp: Copy> New_3 for __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>
where
    _Tp: enum_set::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::new_3() }
}

pub trait New_5<_Tp>: Sized {
    unsafe fn new(__d: _Tp) -> Self;
}

impl<_Tp: Copy, T: Copy> New_5<_Tp> for __atomic_base<_Tp, T>
where
    T: New_2<_Tp>,
{
    #[inline(always)]
    unsafe fn new(__d: _Tp) -> Self { __atomic_base::<_Tp, T>::from_d(__d) }
}

// atomic<Integral>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBaseTrue<_Tp> {
    pub base: __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

impl<_Tp: Copy> AtomicBaseTrue<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>: New,
    {
        Self { base: <__atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>> as New>::new() }
    }

    #[inline]
    pub unsafe fn from_d(__d: _Tp) -> Self {
        Self { base: __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::from_d(__d) }
    }

    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: _Tp, __m: memory_order) -> _Tp
    where
        *mut __cxx_atomic_base_impl<_Tp>: CxxAtomicFetchAdd<_Tp>,
    {
        <*mut __cxx_atomic_base_impl<_Tp> as CxxAtomicFetchAdd<_Tp>>::__cxx_atomic_fetch_add(
            &raw mut (*this).base.__a as *mut __cxx_atomic_base_impl<_Tp>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: _Tp, __m: memory_order) -> _Tp
    where
        *mut __cxx_atomic_base_impl<_Tp>: CxxAtomicFetchSub<_Tp>,
    {
        <*mut __cxx_atomic_base_impl<_Tp> as CxxAtomicFetchSub<_Tp>>::__cxx_atomic_fetch_sub(
            &raw mut (*this).base.__a as *mut __cxx_atomic_base_impl<_Tp>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: _Tp, __m: memory_order) -> _Tp
    where
        *mut __cxx_atomic_base_impl<_Tp>: CxxAtomicFetchAnd<_Tp>,
    {
        <*mut __cxx_atomic_base_impl<_Tp> as CxxAtomicFetchAnd<_Tp>>::__cxx_atomic_fetch_and(
            &raw mut (*this).base.__a as *mut __cxx_atomic_base_impl<_Tp>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: _Tp, __m: memory_order) -> _Tp
    where
        *mut __cxx_atomic_base_impl<_Tp>: CxxAtomicFetchOr<_Tp>,
    {
        <*mut __cxx_atomic_base_impl<_Tp> as CxxAtomicFetchOr<_Tp>>::__cxx_atomic_fetch_or(
            &raw mut (*this).base.__a as *mut __cxx_atomic_base_impl<_Tp>,
            __op,
            __m,
        )
    }
}

impl<_Tp: Copy> New_3 for AtomicBaseTrue<_Tp>
where
    __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { AtomicBaseTrue::<_Tp>::new() }
}

impl<_Tp: Copy> New_5<_Tp> for AtomicBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new(__d: _Tp) -> Self { AtomicBaseTrue::<_Tp>::from_d(__d) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type AtomicI32 = atomic<i32, AtomicBaseTrue<i32>>;

pub type AtomicIsize = atomic<isize, AtomicBaseTrue<isize>>;

pub type AtomicI16 = atomic<i16, AtomicBaseTrue<i16>>;

pub type AtomicI8 = atomic<i8, AtomicBaseTrue<i8>>;

pub type AtomicU8 = atomic<u8, AtomicBaseTrue<u8>>;

pub type AtomicU32 = atomic<u32, AtomicBaseTrue<u32>>;

pub type AtomicUsize = atomic<usize, AtomicBaseTrue<usize>>;

pub type AtomicU16 = atomic<u16, AtomicBaseTrue<u16>>;

#[cfg(feature = "v8")]
pub type AtomicBackingStoreFlag = atomic<EnumSet<BackingStoreFlag, u16>, AtomicBaseBackingStoreFlag>;

#[cfg(feature = "v8")]
pub type AtomicFreelistHead = atomic<FreelistHead<CppHeapPointerTableEntry, 536870912>, AtomicBaseFreelistHead>;

#[cfg(feature = "v8")]
pub type AtomicFreelistHead_2 = atomic<FreelistHead<ExternalPointerTableEntry, 536870912>, AtomicBaseFreelistHead_2>;

#[cfg(feature = "v8")]
pub type AtomicFreelistHead_3 = atomic<FreelistHead<JSDispatchEntry, 536870912>, AtomicBaseFreelistHead_3>;

#[cfg(feature = "v8")]
pub type AtomicFreelistHead_4 = atomic<FreelistHead<TrustedPointerTableEntry, 67108864>, AtomicBaseFreelistHead_4>;

#[cfg(feature = "v8")]
pub type AtomicFreelistHead_5 = atomic<FreelistHead<WasmCodePointerTableEntry, 134217728>, AtomicBaseFreelistHead_5>;

#[cfg(feature = "v8")]
pub type AtomicCppHeapPointerTablePayloadTaggingScheme =
    atomic<TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>, AtomicBaseCppHeapPointerTablePayloadTaggingScheme>;

#[cfg(feature = "v8")]
pub type AtomicExternalPointerTablePayloadTaggingScheme =
    atomic<TaggedPayload<ExternalPointerTablePayloadTaggingScheme>, AtomicBaseExternalPointerTablePayloadTaggingScheme>;

#[cfg(feature = "v8")]
pub type AtomicTrustedPointerTaggingScheme =
    atomic<TaggedPayload<TrustedPointerTaggingScheme>, AtomicBaseTrustedPointerTaggingScheme>;

impl<_Tp: Copy, T: Copy> atomic<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_3,
    {
        Self { base: <T as New_3>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_d(__d: _Tp) -> Self
    where
        T: New_5<_Tp>,
    {
        Self { base: <T as New_5<_Tp>>::new(__d), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __d: _Tp) -> _Tp {
        __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::store(
            this as *mut __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
            __d,
            MEMORY_ORDER_SEQ_CST,
        );
        __d
    }
}

impl<_Tp: Copy, T: Copy> scope::New for atomic<_Tp, T>
where
    T: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { atomic::<_Tp, T>::new() }
}

// atomic<T*>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicPtr<_Tp> {
    pub base: __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

pub type AtomicFn =
    AtomicPtr<Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>>;

pub type AtomicFn_2 = AtomicPtr<Option<unsafe fn(LogSeverity, *const i8, i32, *const basic_string<i8>)>>;

impl<_Tp: Copy> AtomicPtr<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>: New_4,
    {
        Self { base: <__atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>> as New_4>::new() }
    }

    #[inline]
    pub unsafe fn from_d(__d: _Tp) -> Self {
        Self { base: __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::from_d(__d) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __d: _Tp) -> _Tp {
        __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::store(
            this as *mut __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
            __d,
            MEMORY_ORDER_SEQ_CST,
        );
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_2<_Tp> {
    pub base: __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_flag {
    pub __a: CxxAtomicImplBool,
}

impl atomic_flag {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn test_and_set(this: *mut Self, __m: memory_order) -> bool {
        __cxx_atomic_exchange::<bool>(&raw mut (*this).__a as *mut __cxx_atomic_base_impl<bool>, true, __m)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, __m: memory_order) {
        __cxx_atomic_store::<bool>(&raw mut (*this).__a as *mut __cxx_atomic_base_impl<bool>, false, __m);
    }

    /// EXTENSION
    #[inline]
    pub unsafe fn new(__b: bool) -> Self { Self { __a: CxxAtomicImplBool::new(__b) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_ref_base<_Tp> {
    pub __ptr: *mut _Tp,
}

impl<_Tp: Copy> __atomic_ref_base<_Tp> {
    #[inline]
    pub unsafe fn __clear_padding(__val: *mut _Tp) -> *mut _Tp {
        let ptr = __val;
        ptr
    }

    #[inline]
    pub unsafe fn new(__obj: *mut _Tp) -> Self { Self { __ptr: __obj } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ref<_Tp> {
    pub base: __atomic_ref_base<_Tp>,
}

impl<_Tp: Copy> atomic_ref<_Tp> {
    #[inline]
    pub unsafe fn new<const N: usize>(__obj: *mut _Tp) -> Self
    where
        *mut _Tp: IsSufficientlyAligned<N>,
    {
        let this = Self { base: __atomic_ref_base::<_Tp>::new(__obj) };
        rt::check!(<*mut _Tp as IsSufficientlyAligned<N>>::__is_sufficiently_aligned(__obj), __libcpp_verbose_abort(c"%s".as_ptr(), c"atomic_ref.h:281: libc++ Hardening assertion std::__is_sufficiently_aligned<__base::required_alignment>(std::addressof(__obj)) failed: atomic_ref ctor: referenced object must be aligned to required_alignment\n".as_ptr()));
        this
    }
}

/// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding<_Tp: Copy, _CasFunc: Copy>(
    __expected: *mut _Tp,
    __value: _Tp,
    __cas_func: *mut _CasFunc,
) -> bool
where
    _CasFunc: Call<_Tp>,
{
    <_CasFunc as Call<_Tp>>::call(__cas_func, __expected, __value)
}

#[inline]
pub unsafe fn atomic_thread_fence(__m: memory_order) { __cxx_atomic_thread_fence(__m); }

#[inline]
pub unsafe fn atomic_signal_fence(__m: memory_order) { __cxx_atomic_signal_fence(__m); }

pub type memory_order = u32;
pub mod memory_order_ {
    pub const RELAXED: u32 = 0;
    pub const CONSUME: u32 = 1;
    pub const ACQUIRE: u32 = 2;
    pub const RELEASE: u32 = 3;
    pub const ACQ_REL: u32 = 4;
    pub const SEQ_CST: u32 = 5;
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
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type CxxAtomicImplForceState = __cxx_atomic_impl<ForceState, __cxx_atomic_base_impl<ForceState>>;

pub type CxxAtomicImplPerThreadSynchState = __cxx_atomic_impl<u32, __cxx_atomic_base_impl<u32>>;

pub type CxxAtomicImplWaitState = __cxx_atomic_impl<u8, __cxx_atomic_base_impl<u8>>;

pub type CxxAtomicImplHashtablezInfo =
    __cxx_atomic_impl<*mut HashtablezInfo, __cxx_atomic_base_impl<*mut HashtablezInfo>>;

pub type CxxAtomicImplCordzInfo = __cxx_atomic_impl<*mut CordzInfo, __cxx_atomic_base_impl<*mut CordzInfo>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplMaskedPointer = __cxx_atomic_impl<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>;

pub type CxxAtomicImplBool = __cxx_atomic_impl<bool, __cxx_atomic_base_impl<bool>>;

#[cfg(feature = "redline")]
pub type CxxAtomicImplFeatureWeights =
    __cxx_atomic_impl<*const FeatureWeights, __cxx_atomic_base_impl<*const FeatureWeights>>;

pub type CxxAtomicImplStr = __cxx_atomic_impl<*const u8, __cxx_atomic_base_impl<*const u8>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMachineSignature =
    __cxx_atomic_impl<*const Signature<MachineType>, __cxx_atomic_base_impl<*const Signature<MachineType>>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplCanonicalType =
    __cxx_atomic_impl<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>;

pub type CxxAtomicImplVoid = __cxx_atomic_impl<*const rt::c_void, __cxx_atomic_base_impl<*const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplCompressedPointer =
    __cxx_atomic_impl<CompressedPointer, __cxx_atomic_base_impl<CompressedPointer>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplPersistentNode =
    __cxx_atomic_impl<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplRawPointer = __cxx_atomic_impl<RawPointer, __cxx_atomic_base_impl<RawPointer>>;

pub type CxxAtomicImplF64 = __cxx_atomic_impl<f64, __cxx_atomic_base_impl<f64>>;

pub type CxxAtomicImplF32 = __cxx_atomic_impl<f32, __cxx_atomic_base_impl<f32>>;

pub type CxxAtomicImplNumberRangeFormatterImpl =
    __cxx_atomic_impl<*mut NumberRangeFormatterImpl, __cxx_atomic_base_impl<*mut NumberRangeFormatterImpl>>;

pub type CxxAtomicImplI32 = __cxx_atomic_impl<i32, __cxx_atomic_base_impl<i32>>;

pub type CxxAtomicImplIsize = __cxx_atomic_impl<isize, __cxx_atomic_base_impl<isize>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplDFAState = __cxx_atomic_impl<*mut DFAState, __cxx_atomic_base_impl<*mut DFAState>>;

#[cfg(feature = "redline")]
pub type CxxAtomicImplFuzzer = __cxx_atomic_impl<*mut Fuzzer, __cxx_atomic_base_impl<*mut Fuzzer>>;

pub type CxxAtomicImplI16 = __cxx_atomic_impl<i16, __cxx_atomic_base_impl<i16>>;

pub type CxxAtomicImplI8 = __cxx_atomic_impl<i8, __cxx_atomic_base_impl<i8>>;

pub type CxxAtomicImplI32AtomicPtr = __cxx_atomic_impl<*mut AtomicI32, __cxx_atomic_base_impl<*mut AtomicI32>>;

pub type CxxAtomicImplFn = __cxx_atomic_impl<
    Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>,
    CxxAtomicBaseImplFn,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMemoryRangeVectorPtr =
    __cxx_atomic_impl<*mut VectorMemoryRange, __cxx_atomic_base_impl<*mut VectorMemoryRange>>;

pub type CxxAtomicImplU8 = __cxx_atomic_impl<*mut u8, __cxx_atomic_base_impl<*mut u8>>;

pub type CxxAtomicImplUsizePtr = __cxx_atomic_impl<*mut usize, __cxx_atomic_base_impl<*mut usize>>;

pub type CxxAtomicImplUsize = __cxx_atomic_impl<usize, __cxx_atomic_base_impl<usize>>;

pub type CxxAtomicImplU16 = __cxx_atomic_impl<u16, __cxx_atomic_base_impl<u16>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplIsolatePriority = __cxx_atomic_impl<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMemoryPressureLevel =
    __cxx_atomic_impl<MemoryPressureLevel, __cxx_atomic_base_impl<MemoryPressureLevel>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplMemoryRangePtr = __cxx_atomic_impl<*mut MemoryRange, __cxx_atomic_base_impl<*mut MemoryRange>>;

#[cfg(feature = "shell")]
pub type CxxAtomicImplWorkerState = __cxx_atomic_impl<WorkerState, __cxx_atomic_base_impl<WorkerState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplBackingStoreFlag =
    __cxx_atomic_impl<EnumSet<BackingStoreFlag, u16>, CxxAtomicBaseImplBackingStoreFlag>;

pub type CxxAtomicImplThreadId = __cxx_atomic_impl<ThreadId, __cxx_atomic_base_impl<ThreadId>>;

pub type CxxAtomicImplTimeTicks = __cxx_atomic_impl<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplCoverageMode = __cxx_atomic_impl<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplV8StartupState = __cxx_atomic_impl<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplGcState = __cxx_atomic_impl<GcState, __cxx_atomic_base_impl<GcState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplSweepingStateStatus =
    __cxx_atomic_impl<SweepingStateStatus, __cxx_atomic_base_impl<SweepingStateStatus>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplBaseSpace = __cxx_atomic_impl<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplCancelableStatus = __cxx_atomic_impl<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplContextCellState = __cxx_atomic_impl<ContextCellState, __cxx_atomic_base_impl<ContextCellState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplDescriptorArrayFlags =
    __cxx_atomic_impl<DescriptorArrayFlags, __cxx_atomic_base_impl<DescriptorArrayFlags>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplBitsEx = __cxx_atomic_impl<BitsEx, __cxx_atomic_base_impl<BitsEx>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFunctionTemplateInfoFlags =
    __cxx_atomic_impl<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplHeapState = __cxx_atomic_impl<HeapState, __cxx_atomic_base_impl<HeapState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplIsolate = __cxx_atomic_impl<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplEntryStackItem =
    __cxx_atomic_impl<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplJSArrayBufferBits =
    __cxx_atomic_impl<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplJSArrayBufferViewBits =
    __cxx_atomic_impl<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplJobState = __cxx_atomic_impl<JobState, __cxx_atomic_base_impl<JobState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMapBits1 = __cxx_atomic_impl<MapBits1, __cxx_atomic_base_impl<MapBits1>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplMapBits3 = __cxx_atomic_impl<MapBits3, __cxx_atomic_base_impl<MapBits3>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplConcurrentSweepingState =
    __cxx_atomic_impl<ConcurrentSweepingState, __cxx_atomic_base_impl<ConcurrentSweepingState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplNameHash = __cxx_atomic_impl<NameHash, __cxx_atomic_base_impl<NameHash>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplScopeInfoFlags = __cxx_atomic_impl<ScopeInfoFlags, __cxx_atomic_base_impl<ScopeInfoFlags>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead =
    __cxx_atomic_impl<FreelistHead<CppHeapPointerTableEntry, 536870912>, CxxAtomicBaseImplFreelistHead_2>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_2 =
    __cxx_atomic_impl<FreelistHead<ExternalPointerTableEntry, 536870912>, CxxAtomicBaseImplFreelistHead_3>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_3 =
    __cxx_atomic_impl<FreelistHead<JSDispatchEntry, 536870912>, CxxAtomicBaseImplFreelistHead_4>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_4 =
    __cxx_atomic_impl<FreelistHead<TrustedPointerTableEntry, 67108864>, CxxAtomicBaseImplFreelistHead_5>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplFreelistHead_5 =
    __cxx_atomic_impl<FreelistHead<WasmCodePointerTableEntry, 134217728>, CxxAtomicBaseImplFreelistHead_6>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplSharedFunctionInfoFlags =
    __cxx_atomic_impl<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplBlockVector = __cxx_atomic_impl<*mut BlockVector, __cxx_atomic_base_impl<*mut BlockVector>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplStringTableData =
    __cxx_atomic_impl<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>;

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

#[cfg(feature = "v8")]
pub type CxxAtomicImplCanonicalTypeVectorSegment =
    __cxx_atomic_impl<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplValidateFunctionsStreamingJobDataUnit = __cxx_atomic_impl<
    *mut ValidateFunctionsStreamingJobDataUnit,
    __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplWasmCode = __cxx_atomic_impl<*mut WasmCode, __cxx_atomic_base_impl<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplWasmDetectedFeatures =
    __cxx_atomic_impl<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>;

#[cfg(feature = "v8")]
pub type CxxAtomicImplWellKnownImport = __cxx_atomic_impl<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>;

pub type CxxAtomicImplFn_2 = __cxx_atomic_impl<Option<unsafe fn()>, __cxx_atomic_base_impl<Option<unsafe fn()>>>;

pub type CxxAtomicImplFn_3 =
    __cxx_atomic_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const basic_string<i8>)>, CxxAtomicBaseImplFn_2>;

pub type CxxAtomicImplFn_4 = __cxx_atomic_impl<
    Option<unsafe fn(*const HashtablezInfo)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const HashtablezInfo)>>,
>;

pub type CxxAtomicImplFn_5 =
    __cxx_atomic_impl<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplFn_6 = __cxx_atomic_impl<
    Option<unsafe fn(*const DFASearchFailure)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const DFASearchFailure)>>,
>;

#[cfg(feature = "unittests")]
pub type CxxAtomicImplFn_7 = __cxx_atomic_impl<
    Option<unsafe fn(*const DFAStateCacheReset)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*const DFAStateCacheReset)>>,
>;

pub type CxxAtomicImplVoid_2 = __cxx_atomic_impl<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>;

impl<_Tp: Copy, _Base: Copy> __cxx_atomic_impl<_Tp, _Base> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self
    where
        _Base: New_2<_Tp>,
    {
        Self { base: <_Base as New_2<_Tp>>::new(__value), _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl<_Tp> {
    pub __a_value: _Tp,
}

pub type CxxAtomicBaseImplFn = __cxx_atomic_base_impl<
    Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplBackingStoreFlag = __cxx_atomic_base_impl<EnumSet<BackingStoreFlag, u16>>;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct CxxAtomicBaseImplFreelistHead<_Tp> {
    pub __a_value: _Tp,
}

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplFreelistHead_2 =
    CxxAtomicBaseImplFreelistHead<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplFreelistHead_3 =
    CxxAtomicBaseImplFreelistHead<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplFreelistHead_4 = CxxAtomicBaseImplFreelistHead<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplFreelistHead_5 =
    CxxAtomicBaseImplFreelistHead<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type CxxAtomicBaseImplFreelistHead_6 =
    CxxAtomicBaseImplFreelistHead<FreelistHead<WasmCodePointerTableEntry, 134217728>>;

pub type CxxAtomicBaseImplFn_2 =
    __cxx_atomic_base_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const basic_string<i8>)>>;

impl<_Tp: Copy> __cxx_atomic_base_impl<_Tp> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self { Self { __a_value: __value } }
}

impl<T: Copy, const N: usize> CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>> {
    #[inline]
    pub unsafe fn new(__value: FreelistHead<T, N>) -> Self { Self { __a_value: __value } }
}

pub trait New_2<_Tp>: Sized {
    unsafe fn new(__value: _Tp) -> Self;
}

impl<_Tp: Copy> New_2<_Tp> for __cxx_atomic_base_impl<_Tp> {
    #[inline(always)]
    unsafe fn new(__value: _Tp) -> Self { __cxx_atomic_base_impl::<_Tp>::new(__value) }
}

impl<T: Copy, const N: usize> New_2<FreelistHead<T, N>> for CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>> {
    #[inline(always)]
    unsafe fn new(__value: FreelistHead<T, N>) -> Self {
        CxxAtomicBaseImplFreelistHead::<FreelistHead<T, N>>::new(__value)
    }
}

#[inline]
pub unsafe fn __cxx_atomic_thread_fence(__order: memory_order) { rt::atomic_thread_fence(__order as i32); }

#[inline]
pub unsafe fn __cxx_atomic_signal_fence(__order: memory_order) { rt::atomic_signal_fence(__order as i32); }

pub unsafe fn __cxx_atomic_store<_Tp: Copy>(__a: *mut __cxx_atomic_base_impl<_Tp>, __val: _Tp, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub trait CxxAtomicStore<_Tp>: Sized {
    unsafe fn __cxx_atomic_store(__a: Self, __val: _Tp, __order: memory_order);
}

pub unsafe fn __cxx_atomic_store_freelist_head<T: Copy, const N: usize>(
    __a: *mut CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>,
    __val: FreelistHead<T, N>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

impl<_Tp: Copy> CxxAtomicStore<_Tp> for *mut __cxx_atomic_base_impl<_Tp> {
    #[inline(always)]
    unsafe fn __cxx_atomic_store(__a: Self, __val: _Tp, __order: memory_order) {
        __cxx_atomic_store::<_Tp>(__a, __val, __order)
    }
}

impl<T: Copy, const N: usize> CxxAtomicStore<FreelistHead<T, N>>
    for *mut CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>
{
    #[inline(always)]
    unsafe fn __cxx_atomic_store(__a: Self, __val: FreelistHead<T, N>, __order: memory_order) {
        __cxx_atomic_store_freelist_head::<T, N>(__a, __val, __order)
    }
}

pub unsafe fn __cxx_atomic_load<_Tp: Copy>(__a: *const __cxx_atomic_base_impl<_Tp>, __order: memory_order) -> _Tp {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub trait CxxAtomicLoad<_Tp>: Sized {
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> _Tp;
}

pub unsafe fn __cxx_atomic_load_freelist_head<T: Copy, const N: usize>(
    __a: *const CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>,
    __order: memory_order,
) -> FreelistHead<T, N> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

impl<_Tp: Copy> CxxAtomicLoad<_Tp> for *const __cxx_atomic_base_impl<_Tp> {
    #[inline(always)]
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> _Tp { __cxx_atomic_load::<_Tp>(__a, __order) }
}

impl<T: Copy, const N: usize> CxxAtomicLoad<FreelistHead<T, N>>
    for *const CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>
{
    #[inline(always)]
    unsafe fn __cxx_atomic_load(__a: Self, __order: memory_order) -> FreelistHead<T, N> {
        __cxx_atomic_load_freelist_head::<T, N>(__a, __order)
    }
}

pub unsafe fn __cxx_atomic_exchange<_Tp: Copy>(
    __a: *mut __cxx_atomic_base_impl<_Tp>,
    __value: _Tp,
    __order: memory_order,
) -> _Tp {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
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

pub unsafe fn __cxx_atomic_compare_exchange_strong<T: Copy, _Tp: Copy>(
    __a: *mut T,
    __expected: *mut _Tp,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool
where
    CxxAtomicCompareExchangeStrongClosure<_Tp, T>: Call<_Tp>,
{
    __atomic_cas_with_clear_padding::<_Tp, CxxAtomicCompareExchangeStrongClosure<_Tp, T>>(
        __expected,
        __value,
        &mut CxxAtomicCompareExchangeStrongClosure::<_Tp, T> {
            __a,
            __success,
            __failure,
            _of: std::marker::PhantomData,
        },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAtomicCompareExchangeStrongClosure<_Tp, T = __cxx_atomic_base_impl<_Tp>> {
    pub __a: *mut T,
    pub __success: memory_order,
    pub __failure: memory_order,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> CxxAtomicCompareExchangeStrongClosure<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl<T: Copy, const N: usize>
    CxxAtomicCompareExchangeStrongClosure<FreelistHead<T, N>, CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>
{
    #[inline(always)]
    pub unsafe fn call_freelist_head(
        this: *const Self,
        __expected_or_copy: *mut FreelistHead<T, N>,
        __value_maybe_padding_cleared: FreelistHead<T, N>,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub type CxxAtomicCompareExchangeStrongClosureFn = CxxAtomicCompareExchangeStrongClosure<
    Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureFreelistHead_3 =
    CxxAtomicCompareExchangeStrongClosure<FreelistHead<JSDispatchEntry, 536870912>, CxxAtomicBaseImplFreelistHead_4>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureV8StartupState =
    CxxAtomicCompareExchangeStrongClosure<V8StartupState, __cxx_atomic_base_impl<V8StartupState>>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureFreelistHead_2 = CxxAtomicCompareExchangeStrongClosure<
    FreelistHead<TrustedPointerTableEntry, 67108864>,
    CxxAtomicBaseImplFreelistHead_5,
>;

#[cfg(feature = "shell")]
pub type CxxAtomicCompareExchangeStrongClosureWorkerState =
    CxxAtomicCompareExchangeStrongClosure<WorkerState, __cxx_atomic_base_impl<WorkerState>>;

pub type CxxAtomicCompareExchangeStrongClosureU16 =
    CxxAtomicCompareExchangeStrongClosure<u16, __cxx_atomic_base_impl<u16>>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureExternalPointerTablePayloadTaggingScheme =
    CxxAtomicCompareExchangeStrongClosure<
        TaggedPayload<ExternalPointerTablePayloadTaggingScheme>,
        __cxx_atomic_base_impl<TaggedPayload<ExternalPointerTablePayloadTaggingScheme>>,
    >;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureNameHash =
    CxxAtomicCompareExchangeStrongClosure<NameHash, __cxx_atomic_base_impl<NameHash>>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureFreelistHead = CxxAtomicCompareExchangeStrongClosure<
    FreelistHead<ExternalPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead_3,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureFreelistHead_4 = CxxAtomicCompareExchangeStrongClosure<
    FreelistHead<CppHeapPointerTableEntry, 536870912>,
    CxxAtomicBaseImplFreelistHead_2,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureFreelistHead_5 = CxxAtomicCompareExchangeStrongClosure<
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
    CxxAtomicBaseImplFreelistHead_6,
>;

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeStrongClosureCancelableStatus =
    CxxAtomicCompareExchangeStrongClosure<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>;

pub trait Call<_Tp>: Sized {
    unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool;
}

impl<_Tp: Copy> Call<_Tp> for CxxAtomicCompareExchangeStrongClosure<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        CxxAtomicCompareExchangeStrongClosure::<_Tp, __cxx_atomic_base_impl<_Tp>>::call(
            this,
            __expected_or_copy,
            __value_maybe_padding_cleared,
        )
    }
}

impl<T: Copy, const N: usize> Call<FreelistHead<T, N>>
    for CxxAtomicCompareExchangeStrongClosure<FreelistHead<T, N>, CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut FreelistHead<T, N>,
        __value_maybe_padding_cleared: FreelistHead<T, N>,
    ) -> bool {
        CxxAtomicCompareExchangeStrongClosure::<FreelistHead<T, N>, CxxAtomicBaseImplFreelistHead<FreelistHead<T, N>>>::call_freelist_head(this, __expected_or_copy, __value_maybe_padding_cleared)
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_weak<_Tp: Copy>(
    __a: *mut __cxx_atomic_base_impl<_Tp>,
    __expected: *mut _Tp,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding::<_Tp, CxxAtomicCompareExchangeWeakClosure<_Tp>>(
        __expected,
        __value,
        &mut CxxAtomicCompareExchangeWeakClosure::<_Tp> { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAtomicCompareExchangeWeakClosure<_Tp> {
    pub __a: *mut __cxx_atomic_base_impl<_Tp>,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl<_Tp: Copy> CxxAtomicCompareExchangeWeakClosure<_Tp> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

#[cfg(feature = "v8")]
pub type CxxAtomicCompareExchangeWeakClosureBackingStoreFlag =
    CxxAtomicCompareExchangeWeakClosure<EnumSet<BackingStoreFlag, u16>>;

impl<_Tp: Copy> Call<_Tp> for CxxAtomicCompareExchangeWeakClosure<_Tp> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        CxxAtomicCompareExchangeWeakClosure::<_Tp>::call(this, __expected_or_copy, __value_maybe_padding_cleared)
    }
}

pub trait CxxAtomicFetchAdd<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: _Tp, __order: memory_order) -> _Tp;
}

pub unsafe fn __cxx_atomic_fetch_add_i32(
    __a: *mut __cxx_atomic_base_impl<i32>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_usize(
    __a: *mut __cxx_atomic_base_impl<usize>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

impl CxxAtomicFetchAdd<i32> for *mut __cxx_atomic_base_impl<i32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: i32, __order: memory_order) -> i32 {
        __cxx_atomic_fetch_add_i32(__a, __delta, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchAdd<isize> for *mut __cxx_atomic_base_impl<isize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: isize, __order: memory_order) -> isize {
        __cxx_atomic_fetch_add_isize(__a, __delta, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchAdd<u32> for *mut __cxx_atomic_base_impl<u32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: u32, __order: memory_order) -> u32 {
        __cxx_atomic_fetch_add_u32(__a, __delta, __order)
    }
}

impl CxxAtomicFetchAdd<usize> for *mut __cxx_atomic_base_impl<usize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_add(__a: Self, __delta: usize, __order: memory_order) -> usize {
        __cxx_atomic_fetch_add_usize(__a, __delta, __order)
    }
}

pub trait CxxAtomicFetchSub<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: _Tp, __order: memory_order) -> _Tp;
}

pub unsafe fn __cxx_atomic_fetch_sub_i32(
    __a: *mut __cxx_atomic_base_impl<i32>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_usize(
    __a: *mut __cxx_atomic_base_impl<usize>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

impl CxxAtomicFetchSub<i32> for *mut __cxx_atomic_base_impl<i32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: i32, __order: memory_order) -> i32 {
        __cxx_atomic_fetch_sub_i32(__a, __delta, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchSub<isize> for *mut __cxx_atomic_base_impl<isize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: isize, __order: memory_order) -> isize {
        __cxx_atomic_fetch_sub_isize(__a, __delta, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchSub<u32> for *mut __cxx_atomic_base_impl<u32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: u32, __order: memory_order) -> u32 {
        __cxx_atomic_fetch_sub_u32(__a, __delta, __order)
    }
}

impl CxxAtomicFetchSub<usize> for *mut __cxx_atomic_base_impl<usize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_sub(__a: Self, __delta: usize, __order: memory_order) -> usize {
        __cxx_atomic_fetch_sub_usize(__a, __delta, __order)
    }
}

pub trait CxxAtomicFetchAnd<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: _Tp, __order: memory_order) -> _Tp;
}

pub unsafe fn __cxx_atomic_fetch_and(
    __a: *mut __cxx_atomic_base_impl<usize>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchAnd<isize> for *mut __cxx_atomic_base_impl<isize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: isize, __order: memory_order) -> isize {
        __cxx_atomic_fetch_and_isize(__a, __pattern, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchAnd<u8> for *mut __cxx_atomic_base_impl<u8> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: u8, __order: memory_order) -> u8 {
        __cxx_atomic_fetch_and_u8(__a, __pattern, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchAnd<u32> for *mut __cxx_atomic_base_impl<u32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: u32, __order: memory_order) -> u32 {
        __cxx_atomic_fetch_and_u32(__a, __pattern, __order)
    }
}

impl CxxAtomicFetchAnd<usize> for *mut __cxx_atomic_base_impl<usize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_and(__a: Self, __pattern: usize, __order: memory_order) -> usize {
        __cxx_atomic_fetch_and(__a, __pattern, __order)
    }
}

pub trait CxxAtomicFetchOr<_Tp>: Sized {
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: _Tp, __order: memory_order) -> _Tp;
}

pub unsafe fn __cxx_atomic_fetch_or(
    __a: *mut __cxx_atomic_base_impl<usize>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchOr<isize> for *mut __cxx_atomic_base_impl<isize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: isize, __order: memory_order) -> isize {
        __cxx_atomic_fetch_or_isize(__a, __pattern, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchOr<u8> for *mut __cxx_atomic_base_impl<u8> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: u8, __order: memory_order) -> u8 {
        __cxx_atomic_fetch_or_u8(__a, __pattern, __order)
    }
}

#[cfg(feature = "v8")]
impl CxxAtomicFetchOr<u32> for *mut __cxx_atomic_base_impl<u32> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: u32, __order: memory_order) -> u32 {
        __cxx_atomic_fetch_or_u32(__a, __pattern, __order)
    }
}

impl CxxAtomicFetchOr<usize> for *mut __cxx_atomic_base_impl<usize> {
    #[inline(always)]
    unsafe fn __cxx_atomic_fetch_or(__a: Self, __pattern: usize, __order: memory_order) -> usize {
        __cxx_atomic_fetch_or(__a, __pattern, __order)
    }
}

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
