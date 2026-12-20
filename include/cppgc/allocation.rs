// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::internal::api_constants::{kFullyConstructedBitFieldOffsetFromPayload, kFullyConstructedBitMask};
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::v8_inspector::V8Inspector_Channel;
use crate::include::v8_internal::{ExternalPointerTag, ManagedTypeId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_release};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::inspector::v8_inspector_impl::{ChannelWrapper, V8InspectorImpl};
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::{WasmMemoryMapDescriptor, WasmMemoryMapDescriptor_FdOwnership};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray, InConstructionWithYoungRef, MinorGCTest, SimpleGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithMultipleMember;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal {
    #[inline]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        // See api_constants for an explanation of the constants.
        let atomic_mutable_bitfield = atomic_ref::<u16>::new_u16_ref(
            (payload as *const u8).offset((kFullyConstructedBitFieldOffsetFromPayload as isize).wrapping_neg())
                as *mut u16,
        );
        // It's safe to split use load+store here (instead of a read-modify-write
        // operation), since it's guaranteed that this 16-bit bitfield is only
        // modified by a single thread. This is cheaper in terms of code bloat (on
        // ARM) and performance.
        let mut value = atomic_mutable_bitfield.base.__Cr_load_memory_order_const_f28b1(memory_order_relaxed);
        value |= kFullyConstructedBitMask;
        atomic_mutable_bitfield.base.store_u16(value, memory_order_release);
    }
}

/// Fast path for regular allocations for the default space with
/// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCInfoType, const CONTAIN_MIXINS: i32>
{
    pub _empty: u8,
    pub _of: std::marker::PhantomData<GCInfoType>,
}

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CompactableHolder<10, 10>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CompactableHolder<1, 1>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CompactableHolder<3, 3>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Finalizable<131072>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Finalizable<32>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<128>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<131072>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<1>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<32>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<64>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed<8>, 0>;

#[cfg(feature = "unittests")]
pub type internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedHolder<ConcurrentlyTraceable>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
        0,
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedHolder<GCedWithCallback>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedHolder<Mixin>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedHolder<NotConcurrentlyTraceable>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithInlinedArray<SimpleGCed<131072>>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithInlinedArray<SimpleGCed<64>>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMultipleMember<CompressedPointer>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMultipleMember<RawPointer>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<InConstructionWithYoungRef<1>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<InConstructionWithYoungRef<0>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NonFinalizable<131072>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NonFinalizable<32>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SimpleGCed<131072>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SimpleGCed<16>, 0>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0 =
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SimpleGCed<64>, 0>;

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedBuffer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_861b8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCedBuffer>::internal_Index_38b03())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CppGCManagedWrapper, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e0ad9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<CppGCManagedWrapper>::internal_Index_1cb0a(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EmbedderDataSlotWrapper, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_004be(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EmbedderDataSlotWrapper>::internal_Index_9ee0b(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ExternalStringResourceWrapper, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_9199a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ExternalStringResourceWrapper>::internal_Index_f7b63(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<MicrotaskQueue, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ffe67(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<MicrotaskQueue>::internal_Index_eedf0())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WasmMemoryMapDescriptor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_93bee(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<WasmMemoryMapDescriptor>::internal_Index_bfc24(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ChannelWrapper, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a322e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<ChannelWrapper>::internal_Index_3b9ab())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TaskInfo, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_5e596(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<TaskInfo>::internal_Index_1dc1f())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<V8Console, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_faee2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<V8Console>::internal_Index_e17b4(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<V8Console_CommandLineAPIData, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7eec4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<V8Console_CommandLineAPIData>::internal_Index_b7cde(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<V8Console_CommandLineAPIScope_Data, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a7a77(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<V8Console_CommandLineAPIScope_Data>::internal_Index_54018(),
        )
    }
}

/// Default space with >`kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29<GCInfoType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<GCInfoType>,
}

/// Custom space with `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<GCInfoType, CustomSpace> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(GCInfoType, CustomSpace)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_MixinTag {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal {
    pub const kMixinTag: MakeGarbageCollectedTraitInternal_MixinTag =
        MakeGarbageCollectedTraitInternal_MixinTag { _empty: 0 };
}

/// *
/// Base trait that provides utilities for advancers users that have custom
/// allocation needs (e.g., overriding size). It's expected that users override
/// MakeGarbageCollectedTrait (see below) and inherit from
/// MakeGarbageCollectedTraitBase and make use of the low-level primitives
/// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase_CompactableHolder_10 = MakeGarbageCollectedTraitBase<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase_CompactableHolder_1 = MakeGarbageCollectedTraitBase<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase_CompactableHolder_3 = MakeGarbageCollectedTraitBase<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large =
    MakeGarbageCollectedTraitBase<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small =
    MakeGarbageCollectedTraitBase<GCedWithInlinedArray<SimpleGCed<64>>>;

impl MakeGarbageCollectedTraitBase<GCedBuffer> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_76b34(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedBuffer, 0>::internal_Invoke_AllocationHandle_ref_usize_861b8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CppGCManagedWrapper> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_4c8a3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<CppGCManagedWrapper, 0>::internal_Invoke_AllocationHandle_ref_usize_e0ad9(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EmbedderDataSlotWrapper> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e9379(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EmbedderDataSlotWrapper, 0>::internal_Invoke_AllocationHandle_ref_usize_004be(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ExternalStringResourceWrapper> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_de6e8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ExternalStringResourceWrapper, 0>::internal_Invoke_AllocationHandle_ref_usize_9199a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<MicrotaskQueue> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_dbbe9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<MicrotaskQueue, 0>::internal_Invoke_AllocationHandle_ref_usize_ffe67(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WasmMemoryMapDescriptor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_7be42(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WasmMemoryMapDescriptor, 0>::internal_Invoke_AllocationHandle_ref_usize_93bee(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ChannelWrapper> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e08a1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ChannelWrapper, 0>::internal_Invoke_AllocationHandle_ref_usize_a322e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TaskInfo> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_05f5e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TaskInfo, 0>::internal_Invoke_AllocationHandle_ref_usize_5e596(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<V8Console_CommandLineAPIData> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_30a9c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<V8Console_CommandLineAPIData, 0>::internal_Invoke_AllocationHandle_ref_usize_7eec4(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<V8Console_CommandLineAPIScope_Data> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_014fc(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<V8Console_CommandLineAPIScope_Data, 0>::internal_Invoke_AllocationHandle_ref_usize_a7a77(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<V8Console> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_9fa40(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<V8Console, 1>::internal_Invoke_AllocationHandle_ref_usize_faee2(handle, size)
    }
}

impl<T: Copy> MakeGarbageCollectedTraitBase<T> {
    /// *
    /// Marks an object as fully constructed, resulting in precise handling by the
    /// garbage collector.
    ///
    /// \param payload The base pointer the object is allocated at.
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

/// *
/// Passed to MakeGarbageCollected to specify how many bytes should be appended
/// to the allocated object.
///
/// Example:
/// \code
/// class InlinedArray final : public GarbageCollected<InlinedArray> {
/// public:
///  explicit InlinedArray(size_t bytes) : size(bytes), byte_array(this + 1) {}
///  void Trace(Visitor*) const {}
///
///  size_t size;
///  char* byte_array;
/// };
///
/// auto* inlined_array = MakeGarbageCollected<InlinedArray(
///   GetAllocationHandle(), AdditionalBytes(4), 4);
/// for (size_t i = 0; i < 4; i++) {
///  Process(inlined_array->byte_array[i]);
/// }
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdditionalBytes {
    pub value: u32,
}

impl AdditionalBytes {
    #[inline]
    pub unsafe fn new(bytes: u32) -> Self { Self { value: bytes } }
}

/// *
/// Default trait class that specifies how to construct an object of type T.
/// Advanced users may override how an object is constructed using the utilities
/// that are provided through MakeGarbageCollectedTraitBase.
///
/// Any trait overriding construction must
/// - allocate through `MakeGarbageCollectedTraitBase<T>::Allocate`;
/// - mark the object as fully constructed using
///  `MakeGarbageCollectedTraitBase<T>::MarkObjectAsFullyConstructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait_CompactableHolder_10 = MakeGarbageCollectedTrait<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait_CompactableHolder_1 = MakeGarbageCollectedTrait<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait_CompactableHolder_3 = MakeGarbageCollectedTrait<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait_GCedWithInlinedArray_Large =
    MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait_GCedWithInlinedArray_Small =
    MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
impl MakeGarbageCollectedTrait<InConstructionWithYoungRef<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_T_288_0dbef<T: Copy>(
        handle: *mut AllocationHandle,
        args: *mut T,
    ) -> *mut InConstructionWithYoungRef<1> {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<1>>::cppgc_Allocate_AllocationHandle_ref_usize_80f80(handle, size_of::<InConstructionWithYoungRef<1>>());
        let object = memory as *mut InConstructionWithYoungRef<1>;
        InConstructionWithYoungRef::<1>::local_ctor_MinorGCTest_ref_7f91c(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<1>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollectedTrait<InConstructionWithYoungRef<0>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_T_288_16e95<T: Copy>(
        handle: *mut AllocationHandle,
        args: *mut T,
    ) -> *mut InConstructionWithYoungRef<0> {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<0>>::cppgc_Allocate_AllocationHandle_ref_usize_59fda(handle, size_of::<InConstructionWithYoungRef<0>>());
        let object = memory as *mut InConstructionWithYoungRef<0>;
        InConstructionWithYoungRef::<0>::local_ctor_MinorGCTest_ref_933bb(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<0>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn Call_ManagedTypeId_ref<T: Copy>(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr<T, *mut T>,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr<bool, *mut bool>,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::cppgc_Allocate_AllocationHandle_ref_usize_4c8a3(
                handle,
                size_of::<CppGCManagedWrapper>(),
            );
        let object = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr::<bool, *mut bool>::__Cr_new_T_8c1f9(args_7),
        );
        MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn Call_void_ptr_ref_3b92(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut ExternalPointerTag,
    ) -> *mut EmbedderDataSlotWrapper {
        let memory =
            MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::cppgc_Allocate_AllocationHandle_ref_usize_e9379(
                handle,
                size_of::<EmbedderDataSlotWrapper>(),
            );
        let object = rt::new_at(memory as *mut EmbedderDataSlotWrapper, EmbedderDataSlotWrapper::new(*args, *args_3));
        MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6c0b9(
        handle: *mut AllocationHandle,
    ) -> *mut ExternalStringResourceWrapper {
        let memory = MakeGarbageCollectedTraitBase::<ExternalStringResourceWrapper>::cppgc_Allocate_AllocationHandle_ref_usize_de6e8(handle, size_of::<ExternalStringResourceWrapper>());
        let object = rt::new_at(memory as *mut ExternalStringResourceWrapper, ExternalStringResourceWrapper::new());
        MakeGarbageCollectedTraitBase::<ExternalStringResourceWrapper>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8a0c6(handle: *mut AllocationHandle) -> *mut MicrotaskQueue {
        let memory = MakeGarbageCollectedTraitBase::<MicrotaskQueue>::cppgc_Allocate_AllocationHandle_ref_usize_dbbe9(
            handle,
            size_of::<MicrotaskQueue>(),
        );
        let object = memory as *mut MicrotaskQueue;
        MicrotaskQueue::ctor(object);
        MakeGarbageCollectedTraitBase::<MicrotaskQueue>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn Call_i32_ref_e68e(
        handle: *mut AllocationHandle,
        args: *mut i32,
        args_3: *mut usize,
        args_4: *mut WasmMemoryMapDescriptor_FdOwnership,
    ) -> *mut WasmMemoryMapDescriptor {
        let memory =
            MakeGarbageCollectedTraitBase::<WasmMemoryMapDescriptor>::cppgc_Allocate_AllocationHandle_ref_usize_7be42(
                handle,
                size_of::<WasmMemoryMapDescriptor>(),
            );
        let object = memory as *mut WasmMemoryMapDescriptor;
        WasmMemoryMapDescriptor::ctor(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<WasmMemoryMapDescriptor>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn Call_Channel_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut V8Inspector_Channel,
    ) -> *mut ChannelWrapper {
        let memory = MakeGarbageCollectedTraitBase::<ChannelWrapper>::cppgc_Allocate_AllocationHandle_ref_usize_e08a1(
            handle,
            size_of::<ChannelWrapper>(),
        );
        let object = rt::new_at(memory as *mut ChannelWrapper, ChannelWrapper::new(*args));
        MakeGarbageCollectedTraitBase::<ChannelWrapper>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<TaskInfo> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_V8Console_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut *mut V8Console,
    ) -> *mut TaskInfo {
        let memory = MakeGarbageCollectedTraitBase::<TaskInfo>::cppgc_Allocate_AllocationHandle_ref_usize_05f5e(
            handle,
            size_of::<TaskInfo>(),
        );
        let object = memory as *mut TaskInfo;
        TaskInfo::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<TaskInfo>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<V8Console_CommandLineAPIData> {
    #[inline]
    pub unsafe fn Call_V8Console_ptr_i32_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut V8Console,
        args_3: *mut i32,
    ) -> *mut V8Console_CommandLineAPIData {
        let memory = MakeGarbageCollectedTraitBase::<V8Console_CommandLineAPIData>::cppgc_Allocate_AllocationHandle_ref_usize_30a9c(handle, size_of::<V8Console_CommandLineAPIData>());
        let object = memory as *mut V8Console_CommandLineAPIData;
        V8Console_CommandLineAPIData::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<V8Console_CommandLineAPIData>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<V8Console_CommandLineAPIScope_Data> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Object>,
    ) -> *mut V8Console_CommandLineAPIScope_Data {
        let memory = MakeGarbageCollectedTraitBase::<V8Console_CommandLineAPIScope_Data>::cppgc_Allocate_AllocationHandle_ref_usize_014fc(handle, size_of::<V8Console_CommandLineAPIScope_Data>());
        let object = memory as *mut V8Console_CommandLineAPIScope_Data;
        V8Console_CommandLineAPIScope_Data::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<V8Console_CommandLineAPIScope_Data>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<V8Console> {
    #[inline]
    pub unsafe fn Call_V8InspectorImpl_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut V8InspectorImpl,
    ) -> *mut V8Console {
        let memory = MakeGarbageCollectedTraitBase::<V8Console>::cppgc_Allocate_AllocationHandle_ref_usize_9fa40(
            handle,
            size_of::<V8Console>(),
        );
        let object = memory as *mut V8Console;
        V8Console::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<V8Console>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedBuffer> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_d86e6(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut GCedBuffer {
        let size_to_allocate: usize = size_of::<GCedBuffer>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<GCedBuffer>::cppgc_Allocate_AllocationHandle_ref_usize_76b34(
            handle,
            size_to_allocate,
        );
        let object = memory as *mut GCedBuffer;
        MakeGarbageCollectedTraitBase::<GCedBuffer>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_89a17<T: Copy>(
    handle: *mut AllocationHandle,
    args: *mut T,
) -> *mut InConstructionWithYoungRef<1> {
    let object =
        MakeGarbageCollectedTrait::<InConstructionWithYoungRef<1>>::cppgc_Call_AllocationHandle_ref_T_288_0dbef::<T>(
            handle, args,
        );
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_AllocationHandle_ref_T_336_bb0c7<T: Copy>(
    handle: *mut AllocationHandle,
    args: *mut T,
) -> *mut InConstructionWithYoungRef<0> {
    let object =
        MakeGarbageCollectedTrait::<InConstructionWithYoungRef<0>>::cppgc_Call_AllocationHandle_ref_T_288_16e95::<T>(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ManagedTypeId_ref<T: Copy>(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr<T, *mut T>,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr<bool, *mut bool>,
) -> *mut CppGCManagedWrapper {
    let object = MakeGarbageCollectedTrait::<CppGCManagedWrapper>::Call_ManagedTypeId_ref::<T>(
        handle, args, args_3, args_4, args_5, args_6, args_7,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_3b84(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut ExternalPointerTag,
) -> *mut EmbedderDataSlotWrapper {
    let object = MakeGarbageCollectedTrait::<EmbedderDataSlotWrapper>::Call_void_ptr_ref_3b92(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalStringResourceWrapper(
    handle: *mut AllocationHandle,
) -> *mut ExternalStringResourceWrapper {
    let object =
        MakeGarbageCollectedTrait::<ExternalStringResourceWrapper>::cppgc_Call_AllocationHandle_ref_288_6c0b9(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MicrotaskQueue(handle: *mut AllocationHandle) -> *mut MicrotaskQueue {
    let object = MakeGarbageCollectedTrait::<MicrotaskQueue>::cppgc_Call_AllocationHandle_ref_288_8a0c6(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_a4fe(
    handle: *mut AllocationHandle,
    args: *mut i32,
    args_3: *mut usize,
    args_4: *mut WasmMemoryMapDescriptor_FdOwnership,
) -> *mut WasmMemoryMapDescriptor {
    let object = MakeGarbageCollectedTrait::<WasmMemoryMapDescriptor>::Call_i32_ref_e68e(handle, args, args_3, args_4);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ChannelWrapper_Channel_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut V8Inspector_Channel,
) -> *mut ChannelWrapper {
    let object = MakeGarbageCollectedTrait::<ChannelWrapper>::Call_Channel_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TaskInfo_52ad(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut *mut V8Console,
) -> *mut TaskInfo {
    let object = MakeGarbageCollectedTrait::<TaskInfo>::Call_Isolate_ptr_ref_V8Console_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_V8Console_V8InspectorImpl_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut V8InspectorImpl,
) -> *mut V8Console {
    let object = MakeGarbageCollectedTrait::<V8Console>::Call_V8InspectorImpl_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_026d(
    handle: *mut AllocationHandle,
    args: *mut *mut V8Console,
    args_3: *mut i32,
) -> *mut V8Console_CommandLineAPIData {
    let object =
        MakeGarbageCollectedTrait::<V8Console_CommandLineAPIData>::Call_V8Console_ptr_i32_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Data_02d5(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Object>,
) -> *mut V8Console_CommandLineAPIScope_Data {
    let object = MakeGarbageCollectedTrait::<V8Console_CommandLineAPIScope_Data>::Call_Isolate_ptr_ref_Local_Object_ref(
        handle, args, args_3,
    );
    object
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected. Created objects will have additional bytes appended to
/// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
///
/// \param additional_bytes Denotes how many bytes to append to T.
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedBuffer(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut GCedBuffer {
    let object = MakeGarbageCollectedTrait::<GCedBuffer>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_d86e6(
        handle,
        additional_bytes,
    );
    object
}
