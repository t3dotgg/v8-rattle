// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::api_constants::{
    FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD, FULLY_CONSTRUCTED_BIT_MASK,
};
use crate::include::cppgc::internal::gc_info::{GCInfoTrait, GcInfo};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_inspector::V8InspectorChannel;
use crate::include::v8_internal::{ExternalPointerTag, ManagedTypeId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Private;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, atomic_ref};
use crate::lib::memory::shared_ptr;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::d8::d8_console;
use crate::src::execution::microtask_queue;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::inspector::v8_inspector_impl;
use crate::src::inspector::v8_console::Construct;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::{ExternalStringResourceWrapper, New};
use crate::src::wasm::wasm_memory_map_descriptor;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::allocation::MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest, ephemeron_pair_unittest,
    garbage_collected_unittest, heap_statistics_collector_unittest, heap_unittest, marker_unittest,
    marking_verifier_unittest, member_unittest, minor_gc_unittest, object_size_trait_unittest,
    persistent_family_unittest, prefinalizer_unittest, sweeper_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    HeapAllocatedArray, LargeDoubleWordAligned, LargeObjectCheckingPayloadForZeroMemory,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableCustomSpace, CompactableGCed, CompactableHolder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{EphemeronHolderForKeyWithCallback, KeyWithCallback};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::Holder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCOnConstruction, GCType, GCedWithInlinedArray, InConstructionWithYoungRef, MinorGCTest,
    MinorGCTestRevisitNestedInConstructionObjectsTest, NestedInConstructionWithYoungRef, SimpleGCedVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, TraceCounter};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedInherited, GCedWithMixins};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithMultipleComposite,
    GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::ParentWithMixinPointer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, young_unified_heap_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainerBacking, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef,
    GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, Wrappable,
    WrappedWithConservativeGCInCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CanContainMixins {
    No,
    Yes,
}

/// Fast path for regular allocations for the default space with
/// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternalAllocationDispatcher<GCInfoType, const CONTAIN_MIXINS: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<GCInfoType>,
}

impl<GCInfoType: Copy>
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
{
    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<GCInfoType>::index())
    }
}

impl<GCInfoType: Copy>
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
{
    #[inline]
    pub unsafe fn invoke_2(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_mixin_tag(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index(),
            MakeGarbageCollectedTraitInternal::MIXIN_TAG,
        )
    }
}

/// Default space with >`kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<GCInfoType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<GCInfoType>,
}

impl<GCInfoType: Copy> MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<GCInfoType> {
    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t(handle, size, 16, GCInfoTrait::<GCInfoType>::index())
    }
}

/// Custom space with `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternalAllocationDispatcher_2<GCInfoType, CustomSpace> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(GCInfoType, CustomSpace)>,
}

impl<GCInfoType: Copy, CustomSpace: Copy>
    MakeGarbageCollectedTraitInternalAllocationDispatcher_2<GCInfoType, CustomSpace>
{
    #[inline]
    pub unsafe fn invoke<const N: usize>(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index(),
            CustomSpaceIndex::new(N),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinTag {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal {
    #[inline]
    pub unsafe fn mark_object_as_fully_constructed(payload: *const rt::c_void) {
        // See api_constants for an explanation of the constants.
        let atomic_mutable_bitfield = atomic_ref::<u16>::new::<2>(
            (payload as *const u8).offset((FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD as isize).wrapping_neg())
                as *mut u16,
        );
        // It's safe to split use load+store here (instead of a read-modify-write
        // operation), since it's guaranteed that this 16-bit bitfield is only
        // modified by a single thread. This is cheaper in terms of code bloat (on
        // ARM) and performance.
        let mut value = atomic_mutable_bitfield.base.load(MEMORY_ORDER_RELAXED);
        value |= FULLY_CONSTRUCTED_BIT_MASK;
        atomic_mutable_bitfield.base.store(value, MEMORY_ORDER_RELEASE);
    }

    pub const MIXIN_TAG: MixinTag = MixinTag { _empty: 0 };
}

pub trait Invoke<const N: usize>: Sized {
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void;
}

#[cfg(feature = "unittests")]
impl Invoke<0> for MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1 {
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1::invoke(handle, size)
    }
}

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher10 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<CompactableHolder<10, 10>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher1CompactableHolder =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<CompactableHolder<1, 1>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<CompactableHolder<3, 3>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeFinalizable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<Finalizable<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<Finalizable<32>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher128 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<128>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher128_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<128>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher128_3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<heap_unittest::GCed<128>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<heap_unittest::GCed<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<1>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<heap_unittest::GCed<1>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<1>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        heap_statistics_collector_unittest::GCed<1>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher240 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<240>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher256 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<256>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<heap_unittest::GCed<32>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<32>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<32>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<heap_unittest::GCed<64>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<64>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_3 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<64>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher65536 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        heap_statistics_collector_unittest::GCed<65536>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher8 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedVtable<8>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher8_2 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed<8>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherConcurrentlyTraceable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedHolder<ConcurrentlyTraceable>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherGCed =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedHolder<concurrent_marking_unittest::GCed>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherGCedWithCallback =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedHolder<GCedWithCallback>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherMixin =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedHolder<Mixin>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherNotConcurrentlyTraceable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedHolder<NotConcurrentlyTraceable>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherLarge =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedWithInlinedArray<SimpleGCedVtable<131072>>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherSmall =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedWithInlinedArray<SimpleGCedVtable<64>>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherMember =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedWithMultipleMember<CompressedPointer>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherUncompressedMember =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        GCedWithMultipleMember<RawPointer>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherMajor =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        InConstructionWithYoungRef<{ GCType::Major as i32 }>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcherMinor =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<
        InConstructionWithYoungRef<{ GCType::Minor as i32 }>,
        { CanContainMixins::No as i32 },
    >;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<NonFinalizable<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<NonFinalizable<32>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<SimpleGCedVtable<131072>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher16 =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<SimpleGCedVtable<16>, { CanContainMixins::No as i32 }>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitInternalAllocationDispatcher64Small =
    MakeGarbageCollectedTraitInternalAllocationDispatcher<SimpleGCedVtable<64>, { CanContainMixins::No as i32 }>;

impl<GCInfoType: Copy> Invoke<0>
    for MakeGarbageCollectedTraitInternalAllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher::<GCInfoType, { CanContainMixins::No as i32 }>::invoke(
            handle, size,
        )
    }
}

impl<GCInfoType: Copy> Invoke<0>
    for MakeGarbageCollectedTraitInternalAllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher::<GCInfoType, { CanContainMixins::Yes as i32 }>::invoke_2(
            handle, size,
        )
    }
}

impl<GCInfoType: Copy> Invoke<0> for MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<GCInfoType>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcherVoid::<GCInfoType>::invoke(handle, size)
    }
}

impl<GCInfoType: Copy, CustomSpace: Copy, const N: usize> Invoke<N>
    for MakeGarbageCollectedTraitInternalAllocationDispatcher_2<GCInfoType, CustomSpace>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher_2::<GCInfoType, CustomSpace>::invoke::<N>(handle, size)
    }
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
pub type MakeGarbageCollectedTraitBase10 = MakeGarbageCollectedTraitBase<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase1 = MakeGarbageCollectedTraitBase<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBase3 = MakeGarbageCollectedTraitBase<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBaseLarge =
    MakeGarbageCollectedTraitBase<GCedWithInlinedArray<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitBaseSmall = MakeGarbageCollectedTraitBase<GCedWithInlinedArray<SimpleGCedVtable<64>>>;

impl<T: Copy> MakeGarbageCollectedTraitBase<T> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn allocate<U: Copy, const N: usize>(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        U: Invoke<N>,
    {
        <U as Invoke<N>>::invoke(handle, size)
    }

    /// *
    /// Marks an object as fully constructed, resulting in precise handling by the
    /// garbage collector.
    ///
    /// \param payload The base pointer the object is allocated at.
    #[inline(always)]
    pub unsafe fn mark_object_as_fully_constructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::mark_object_as_fully_constructed(payload);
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
///   get_allocation_handle(), AdditionalBytes(4), 4);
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
///  `MakeGarbageCollectedTraitBase<T>::mark_object_as_fully_constructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait10 = MakeGarbageCollectedTrait<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait1 = MakeGarbageCollectedTrait<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTrait3 = MakeGarbageCollectedTrait<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitLarge = MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type MakeGarbageCollectedTraitSmall = MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCedVtable<64>>>;

impl<T: Copy> MakeGarbageCollectedTrait<T> {
    #[inline]
    pub unsafe fn call<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<N>,
        T: New,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy>(handle: *mut AllocationHandle, args: *mut *mut U, args_3: *mut V) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: Construct<U, V>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as Construct<U, V>>::construct(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, rt::zeroed::<T>());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_allocation_handle_6<U: Copy>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: unified_heap_snapshot_unittest::Construct<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as unified_heap_snapshot_unittest::Construct<U>>::construct(object, args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_2<const N: i32>(handle: *mut AllocationHandle) -> *mut T
    where
        MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>: Invoke<0>,
        T: microtask_queue::Construct,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as microtask_queue::Construct>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_3<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_ptr_ref<U: Copy>(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut *mut U,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: Construct<U, *mut U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as Construct<U, *mut U>>::construct(object, std::ptr::null_mut::<U>(), *args_3);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_allocation_handle_4(handle: *mut AllocationHandle) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: heap_unittest::New,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        _ = <T as heap_unittest::New>::new();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_ref<U: Copy>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: v8_inspector_impl::New<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as v8_inspector_impl::New<U>>::new(*args));
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_allocation_handle_5<U: Copy>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<0>,
        T: allocation_unittest::Construct,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        *object = rt::zeroed::<T>();
        <T as allocation_unittest::Construct>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_7<U: Copy, const N: i32>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>: Invoke<0>,
        T: d8_console::Construct<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as d8_console::Construct<U>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_allocation_handle_test_body_closure<Args0: Copy, const N: i32>(
        handle: *mut AllocationHandle,
        args: *mut Args0,
    ) -> *mut T
    where
        MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>: Invoke<0>,
        T: concurrent_marking_unittest::Construct<Args0>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as concurrent_marking_unittest::Construct<Args0>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_move<Args0: Copy, Args1: Copy, U: Copy>(
        handle: *mut AllocationHandle,
        args: *mut Args0,
        args_3: *mut Args1,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: marker_unittest::Construct<Args0, Args1, U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as marker_unittest::Construct<Args0, Args1, U>>::construct(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_ref<U: Copy, V: Copy, W: Copy>(
        handle: *mut AllocationHandle,
        args: *mut U,
        args_3: *mut V,
        args_4: *mut W,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: wasm_memory_map_descriptor::Construct<U, V, W>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as wasm_memory_map_descriptor::Construct<U, V, W>>::construct(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
    {
        let size_to_allocate: usize = size_of::<T>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes_allocation_handle(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: New,
    {
        let size_to_allocate: usize = size_of::<T>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = rt::new_at(memory as *mut T, <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCedVtable<N>>> {
    #[inline]
    pub unsafe fn call_allocation_handle_heap_handle(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_3: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray<SimpleGCedVtable<N>>
    where
        GCInfoTrait<GCedWithInlinedArray<SimpleGCedVtable<N>>>: GcInfo,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCedVtable<N>>>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithInlinedArray<SimpleGCedVtable<N>>,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<GCedWithInlinedArray<SimpleGCedVtable<N>>>());
        let object = memory as *mut GCedWithInlinedArray<SimpleGCedVtable<N>>;
        GCedWithInlinedArray::<SimpleGCedVtable<N>>::construct(object, args, args_3);
        MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCedVtable<N>>>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32> MakeGarbageCollectedTrait<InConstructionWithYoungRef<N>> {
    #[inline]
    pub unsafe fn call_allocation_handle_ref_2<T: Copy>(
        handle: *mut AllocationHandle,
        args: *mut T,
    ) -> *mut InConstructionWithYoungRef<N>
    where
        GCInfoTrait<InConstructionWithYoungRef<N>>: GcInfo,
        GCOnConstruction<N>: minor_gc_unittest::New,
    {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<N>>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                InConstructionWithYoungRef<N>,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<InConstructionWithYoungRef<N>>());
        let object = memory as *mut InConstructionWithYoungRef<N>;
        InConstructionWithYoungRef::<N>::construct(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<N>>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call_usize_ref<T: Copy>(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr<T>,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr<bool>,
    ) -> *mut CppGCManagedWrapper {
        let memory = MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<CppGCManagedWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CppGCManagedWrapper>());
        let object = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::construct(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            <shared_ptr<bool>>::new_move(args_7),
        );
        MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn call_external_pointer_tag(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut ExternalPointerTag,
    ) -> *mut EmbedderDataSlotWrapper {
        let memory = MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                EmbedderDataSlotWrapper,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<EmbedderDataSlotWrapper>());
        let object = rt::new_at(memory as *mut EmbedderDataSlotWrapper, EmbedderDataSlotWrapper::new(*args, *args_3));
        MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

pub trait Call<T, U, T_2, Args0, Args1>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: T, args_3: U) -> *mut T_2;
}

pub trait Call_2<T, T_2, Args0, const N: i32>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: T) -> *mut T_2;
}

pub trait Call_3<T, U, V, T_2, Args0, Args1, Args2>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: Args0, args_3: *mut U, args_4: *mut V) -> *mut T_2;
}

impl<U: Copy, V: Copy, T: Copy, W: Copy, X: Copy> Call<*mut *mut U, *mut V, T, *mut W, X>
    for MakeGarbageCollectedTrait<T>
where
    GCInfoTrait<T>: GcInfo,
    T: Construct<U, V>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut *mut U, args_3: *mut V) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_2::<U, V>(handle, args, args_3)
    }
}

#[cfg(feature = "samples")]
impl Call<*const [i8; 7], *mut *mut Rope, Rope, *const [i8; 7], *mut Rope> for MakeGarbageCollectedTrait<Rope> {
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *const [i8; 7], args_3: *mut *mut Rope) -> *mut Rope {
        MakeGarbageCollectedTrait::<Rope>::call_rope_ptr(handle, args, args_3)
    }
}

#[cfg(feature = "samples")]
impl Call_2<*const [i8; 7], Rope, *const [i8; 7], 0> for MakeGarbageCollectedTrait<Rope> {
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
        MakeGarbageCollectedTrait::<Rope>::call_rope(handle, args)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<*const [i8; 11], ClassWithName, *const [i8; 11], 0> for MakeGarbageCollectedTrait<ClassWithName> {
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *const [i8; 11]) -> *mut ClassWithName {
        MakeGarbageCollectedTrait::<ClassWithName>::call_class_with_name(handle, args)
    }
}

#[cfg(feature = "unittests")]
impl Call<*mut AllocationHandle, *mut i32, Cloner, *mut AllocationHandle, i32> for MakeGarbageCollectedTrait<Cloner> {
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut AllocationHandle, args_3: *mut i32) -> *mut Cloner {
        MakeGarbageCollectedTrait::<Cloner>::call_i32_persistent(handle, args, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call<*mut AllocationHandle, *mut usize, Cloner, *mut AllocationHandle, usize>
    for MakeGarbageCollectedTrait<Cloner>
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut AllocationHandle, args_3: *mut usize) -> *mut Cloner {
        MakeGarbageCollectedTrait::<Cloner>::call_usize_persistent(handle, args, args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Call<
        *mut *mut KeyWithCallback,
        *const *mut ephemeron_pair_unittest::GCed,
        EphemeronHolderForKeyWithCallback,
        *mut *mut KeyWithCallback,
        *const *mut ephemeron_pair_unittest::GCed,
    > for MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut *mut KeyWithCallback,
        args_3: *const *mut ephemeron_pair_unittest::GCed,
    ) -> *mut EphemeronHolderForKeyWithCallback {
        MakeGarbageCollectedTrait::<EphemeronHolderForKeyWithCallback>::call_g_ced(handle, args, args_3)
    }
}

#[cfg(feature = "unittests")]
impl<Args0: Copy, T: Copy, const N: i32> Call_2<*mut Args0, T, Args0, N> for MakeGarbageCollectedTrait<T>
where
    MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>: Invoke<0>,
    T: concurrent_marking_unittest::Construct<Args0>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut Args0) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_allocation_handle_test_body_closure::<Args0, N>(handle, args)
    }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
        GCedWithConstWeakMember,
        *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
        0,
    > for MakeGarbageCollectedTrait<GCedWithConstWeakMember>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) -> *mut GCedWithConstWeakMember {
        MakeGarbageCollectedTrait::<GCedWithConstWeakMember>::call_g_ced_with_const_weak_member(handle, args)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize>
    Call<
        *mut HeapHandle,
        *mut AllocationHandle,
        GCedWithInlinedArray<SimpleGCedVtable<N>>,
        *mut HeapHandle,
        *mut AllocationHandle,
    > for MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCedVtable<N>>>
where
    GCInfoTrait<GCedWithInlinedArray<SimpleGCedVtable<N>>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_3: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray<SimpleGCedVtable<N>> {
        MakeGarbageCollectedTrait::<GCedWithInlinedArray<SimpleGCedVtable<N>>>::call_allocation_handle_heap_handle(
            handle, args, args_3,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_3<MinorGCTest, usize, usize, NestedInConstructionWithYoungRef, *mut MinorGCTest, usize, *mut usize>
    for MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> *mut NestedInConstructionWithYoungRef {
        MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef>::call_usize(handle, args, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl
    Call<
        *mut MinorGCTestRevisitNestedInConstructionObjectsTest,
        *mut i32,
        NestedInConstructionWithYoungRef,
        *mut MinorGCTestRevisitNestedInConstructionObjectsTest,
        i32,
    > for MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTestRevisitNestedInConstructionObjectsTest,
        args_3: *mut i32,
    ) -> *mut NestedInConstructionWithYoungRef {
        MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef>::call_i32_minor(handle, args, args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Call<
        *mut AllocationHandle,
        *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
        SubClass,
        *mut AllocationHandle,
        *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    > for MakeGarbageCollectedTrait<SubClass>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    ) -> *mut SubClass {
        MakeGarbageCollectedTrait::<SubClass>::call_points_back(handle, args, args_3)
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy> Call_3<U, V, W, T, *mut U, *mut V, *mut W> for MakeGarbageCollectedTrait<T>
where
    GCInfoTrait<T>: GcInfo,
    T: wasm_memory_map_descriptor::Construct<U, V, W>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut U, args_3: *mut V, args_4: *mut W) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_ref::<U, V, W>(handle, args, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl
    Call_3<
        *mut Isolate,
        Local<Private>,
        UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
        WrappedWithConservativeGCInCtor,
        *mut *mut Isolate,
        Local<Private>,
        UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
    > for MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Private>,
        args_4: *mut UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
    ) -> *mut WrappedWithConservativeGCInCtor {
        MakeGarbageCollectedTrait::<WrappedWithConservativeGCInCtor>::call_private(handle, args, args_3, args_4)
    }
}

#[cfg(feature = "testing")]
impl
    Call_3<
        i32,
        i32,
        shared_ptr<V8InspectorChannel>,
        DevToolsSession,
        *mut i32,
        *mut i32,
        shared_ptr<V8InspectorChannel>,
    > for MakeGarbageCollectedTrait<DevToolsSession>
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut i32,
        args_3: *mut i32,
        args_4: *mut shared_ptr<V8InspectorChannel>,
    ) -> *mut DevToolsSession {
        MakeGarbageCollectedTrait::<DevToolsSession>::call_i32_ref(handle, args, args_3, args_4)
    }
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected<T: Copy, U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
where
    U: Invoke<N>,
    T: New,
{
    let object = MakeGarbageCollectedTrait::<T>::call::<U, N>(handle);
    object
}

pub trait MakeGarbageCollected<T>: Sized {
    unsafe fn make_garbage_collected(handle: *mut AllocationHandle) -> *mut T;
}

#[inline(always)]
pub unsafe fn make_garbage_collected_5<T: Copy, U: Copy, T_2: Copy, Args0: Copy, Args1: Copy>(
    handle: *mut AllocationHandle,
    args: T,
    args_3: U,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: Call<T, U, T_2, Args0, Args1>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as Call<T, U, T_2, Args0, Args1>>::call(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle<T: Copy, U: Copy, const N: usize>(
    handle: *mut AllocationHandle,
) -> *mut T
where
    U: Invoke<N>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle::<U, N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_2<T: Copy, T_2: Copy, Args0: Copy, const N: i32>(
    handle: *mut AllocationHandle,
    args: T,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: Call_2<T, T_2, Args0, N>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as Call_2<T, T_2, Args0, N>>::call(handle, args);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_3<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut T) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: unified_heap_snapshot_unittest::Construct<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_6::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_2<T: Copy, const N: i32>(handle: *mut AllocationHandle) -> *mut T
where
    MakeGarbageCollectedTraitInternalAllocationDispatcher<T, N>: Invoke<0>,
    T: microtask_queue::Construct,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle_2::<N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_3<T: Copy, U: Copy, const N: usize>(
    handle: *mut AllocationHandle,
) -> *mut T
where
    U: Invoke<N>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle_3::<U, N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_mutrtcvoid<T: Copy, T_2: Copy>(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut *mut T,
) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: Construct<T, *mut T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_ptr_ref::<T>(handle, args, args_3);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_4<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: heap_unittest::New,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle_4(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ref<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut T) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: v8_inspector_impl::New<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_ref::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_4<T: Copy, T_2: Copy, const N: i32>(
    handle: *mut AllocationHandle,
    args: *mut T,
) -> *mut T_2
where
    MakeGarbageCollectedTraitInternalAllocationDispatcher<T_2, N>: Invoke<0>,
    T_2: d8_console::Construct<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_7::<T, N>(handle, args);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_5<T: Copy, U: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    U: Invoke<0>,
    T: allocation_unittest::Construct,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle_5::<U>(handle);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_move<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
    handle: *mut AllocationHandle,
    args: *mut Args0,
    args_3: *mut Args1,
) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: marker_unittest::Construct<Args0, Args1, U>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_move::<Args0, Args1, U>(handle, args, args_3);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_6<T: Copy, U: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: New,
    U: garbage_collected_unittest::Call<T>,
{
    let object = MakeGarbageCollectedTrait::<T>::call::<
        MakeGarbageCollectedTraitInternalAllocationDispatcher<T, { CanContainMixins::No as i32 }>,
        0,
    >(handle);
    <U as garbage_collected_unittest::Call<T>>::call(object);
    object
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn make_garbage_collected_ref_in_construction_with_young_ref<T: Copy, const N: i32>(
    handle: *mut AllocationHandle,
    args: *mut T,
) -> *mut InConstructionWithYoungRef<N>
where
    GCInfoTrait<InConstructionWithYoungRef<N>>: GcInfo,
    GCOnConstruction<N>: minor_gc_unittest::New,
{
    let object =
        MakeGarbageCollectedTrait::<InConstructionWithYoungRef<N>>::call_allocation_handle_ref_2::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_7<
    T: Copy,
    U: Copy,
    V: Copy,
    T_2: Copy,
    Args1: Copy,
    Args2: Copy,
>(
    handle: *mut AllocationHandle,
    args: *mut T,
    args_3: *mut U,
    args_4: *mut V,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: Call_3<T, U, V, T_2, *mut T, Args1, Args2>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as Call_3<T, U, V, T_2, *mut T, Args1, Args2>>::call(
        handle, args, args_3, args_4,
    );
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_fn<T: Copy>(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr<T>,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr<bool>,
) -> *mut CppGCManagedWrapper {
    let object = MakeGarbageCollectedTrait::<CppGCManagedWrapper>::call_usize_ref::<T>(
        handle, args, args_3, args_4, args_5, args_6, args_7,
    );
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_void(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut ExternalPointerTag,
) -> *mut EmbedderDataSlotWrapper {
    let object = MakeGarbageCollectedTrait::<EmbedderDataSlotWrapper>::call_external_pointer_tag(handle, args, args_3);
    object
}

#[cfg(feature = "benchmarks")]
impl MakeGarbageCollected<ManagedGlobalWrappable> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ManagedGlobalWrappable {
        make_garbage_collected::<
            ManagedGlobalWrappable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ManagedGlobalWrappable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "benchmarks")]
impl MakeGarbageCollected<ManagedWrappableValue> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ManagedWrappableValue {
        make_garbage_collected::<
            ManagedWrappableValue,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ManagedWrappableValue,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "cppgc_benchmarks")]
impl MakeGarbageCollected<TreeNode> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut TreeNode {
        make_garbage_collected::<
            TreeNode,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<TreeNode, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "cctest")]
impl MakeGarbageCollected<TestGarbagedCollectedData> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut TestGarbagedCollectedData {
        make_garbage_collected::<
            TestGarbagedCollectedData,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                TestGarbagedCollectedData,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "cctest")]
impl MakeGarbageCollected<TestArrayBufferDetachCallbackWrappedWrapper> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut TestArrayBufferDetachCallbackWrappedWrapper {
        make_garbage_collected::<
            TestArrayBufferDetachCallbackWrappedWrapper,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                TestArrayBufferDetachCallbackWrappedWrapper,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<Child> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut Child {
        make_garbage_collected::<
            Child,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Child, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<write_barrier_unittest::Child> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut write_barrier_unittest::Child {
        make_garbage_collected::<
            write_barrier_unittest::Child,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                write_barrier_unittest::Child,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<CompactableGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut CompactableGCed {
        make_garbage_collected::<
            CompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
            { CompactableCustomSpace::SPACE_INDEX },
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<DerivedGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut DerivedGCed {
        make_garbage_collected::<
            DerivedGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<persistent_family_unittest::DerivedGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut persistent_family_unittest::DerivedGCed {
        make_garbage_collected::<
            persistent_family_unittest::DerivedGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                persistent_family_unittest::DerivedGCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<Finalizable<32>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut Finalizable<32> {
        make_garbage_collected::<
            Finalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<1>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<1> {
        make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<1>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<1> {
        make_garbage_collected::<GCedVtable<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_3, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<32>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<32> {
        make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<32>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<32> {
        make_garbage_collected::<GCedVtable<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_3, 0>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<64>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<64> {
        make_garbage_collected::<GCedVtable<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_2, 0>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<64>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<64> {
        make_garbage_collected::<GCed<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_3, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<8>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<8> {
        make_garbage_collected::<GCedVtable<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<8>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<8> {
        make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<visitor_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut visitor_unittest::GCed {
        make_garbage_collected::<
            visitor_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                visitor_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<persistent_family_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut persistent_family_unittest::GCed {
        make_garbage_collected::<
            persistent_family_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                persistent_family_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<write_barrier_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut write_barrier_unittest::GCed {
        make_garbage_collected::<
            write_barrier_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                write_barrier_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<marker_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut marker_unittest::GCed {
        make_garbage_collected::<
            marker_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                marker_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<marking_verifier_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut marking_verifier_unittest::GCed {
        make_garbage_collected::<
            marking_verifier_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                marking_verifier_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<garbage_collected_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut garbage_collected_unittest::GCed {
        make_garbage_collected::<
            garbage_collected_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                garbage_collected_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<member_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut member_unittest::GCed {
        make_garbage_collected::<
            member_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                member_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<cross_thread_persistent_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut cross_thread_persistent_unittest::GCed {
        make_garbage_collected::<
            cross_thread_persistent_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                cross_thread_persistent_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<concurrent_marking_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut concurrent_marking_unittest::GCed {
        make_garbage_collected::<
            concurrent_marking_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                concurrent_marking_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MakeGarbageCollected<GCedHolder<T>> for *mut AllocationHandle
where
    GCInfoTrait<GCedHolder<T>>: GcInfo,
{
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedHolder<T> {
        make_garbage_collected::<
            GCedHolder<T>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedHolder<T>, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedMixinApplication> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedMixinApplication {
        make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithComposite> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithComposite {
        make_garbage_collected::<
            GCedWithComposite,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithComposite, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithCompositeWithVtable> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithCompositeWithVtable {
        make_garbage_collected::<
            GCedWithCompositeWithVtable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithCompositeWithVtable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMixin {
        make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<concurrent_marking_unittest::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut concurrent_marking_unittest::GCedWithMixin {
        make_garbage_collected::<
            concurrent_marking_unittest::GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                concurrent_marking_unittest::GCedWithMixin,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<garbage_collected_unittest::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut garbage_collected_unittest::GCedWithMixin {
        make_garbage_collected::<
            garbage_collected_unittest::GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                garbage_collected_unittest::GCedWithMixin,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<object_size_trait_unittest::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut object_size_trait_unittest::GCedWithMixin {
        make_garbage_collected::<
            object_size_trait_unittest::GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                object_size_trait_unittest::GCedWithMixin,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "cppgc_benchmarks")]
impl MakeGarbageCollected<trace_perf::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut trace_perf::GCedWithMixin {
        make_garbage_collected::<
            trace_perf::GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                trace_perf::GCedWithMixin,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<ephemeron_pair_unittest::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ephemeron_pair_unittest::GCedWithMixin {
        make_garbage_collected::<
            ephemeron_pair_unittest::GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ephemeron_pair_unittest::GCedWithMixin,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMultipleComposite> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMultipleComposite {
        make_garbage_collected::<
            GCedWithMultipleComposite,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithMultipleComposite,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMultipleMember<CompressedPointer>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMultipleMember<CompressedPointer> {
        make_garbage_collected::<
            GCedWithMultipleMember<CompressedPointer>,
            MakeGarbageCollectedTraitInternalAllocationDispatcherMember,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<Holder> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut Holder {
        make_garbage_collected::<
            Holder,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Holder, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<marker_unittest::Holder> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut marker_unittest::Holder {
        make_garbage_collected::<
            marker_unittest::Holder,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                marker_unittest::Holder,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<sweeper_unittest::Holder> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut sweeper_unittest::Holder {
        make_garbage_collected::<
            sweeper_unittest::Holder,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                sweeper_unittest::Holder,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<MixinInstanceWithoutTrace> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut MixinInstanceWithoutTrace {
        make_garbage_collected::<
            MixinInstanceWithoutTrace,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                MixinInstanceWithoutTrace,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<NoName> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut NoName {
        make_garbage_collected::<
            NoName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<NoName, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<NonFinalizable<32>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut NonFinalizable<32> {
        make_garbage_collected::<
            NonFinalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<NonTraceableGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut NonTraceableGCed {
        make_garbage_collected::<
            NonTraceableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<OtherNoName> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut OtherNoName {
        make_garbage_collected::<
            OtherNoName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<OtherNoName, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<ParentWithMixinPointer> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ParentWithMixinPointer {
        make_garbage_collected::<
            ParentWithMixinPointer,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ParentWithMixinPointer,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<PointsBack> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut PointsBack {
        make_garbage_collected::<
            PointsBack,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<PointsBack, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<SimpleGCedVtable<16>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut SimpleGCedVtable<16> {
        make_garbage_collected::<SimpleGCedVtable<16>, MakeGarbageCollectedTraitInternalAllocationDispatcher16, 0>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<SimpleGCedVtable<64>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut SimpleGCedVtable<64> {
        make_garbage_collected::<SimpleGCedVtable<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64Small, 0>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<TraceCounter> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut TraceCounter {
        make_garbage_collected::<
            TraceCounter,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<TraceCounter, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<TraceableGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut TraceableGCed {
        make_garbage_collected::<
            TraceableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<ConsoleImpl> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ConsoleImpl {
        make_garbage_collected::<
            ConsoleImpl,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<ConsoleImpl, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<BaseWithoutName> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut BaseWithoutName {
        make_garbage_collected::<
            BaseWithoutName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<ExternalDataWithJSRef> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ExternalDataWithJSRef {
        make_garbage_collected::<
            ExternalDataWithJSRef,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ExternalDataWithJSRef,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<unified_heap_snapshot_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut unified_heap_snapshot_unittest::GCed {
        make_garbage_collected::<
            unified_heap_snapshot_unittest::GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                unified_heap_snapshot_unittest::GCed,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithCppHeapExternalJSRef> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithCppHeapExternalJSRef {
        make_garbage_collected::<
            GCedWithCppHeapExternalJSRef,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithCppHeapExternalJSRef,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithDynamicName> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithDynamicName {
        make_garbage_collected::<
            GCedWithDynamicName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithDynamicName, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithHeapRef> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithHeapRef {
        make_garbage_collected::<
            GCedWithHeapRef,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithHeapRef, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithJSRef> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithJSRef {
        make_garbage_collected::<
            GCedWithJSRef,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithJSRef, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithTracedReference> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithTracedReference {
        make_garbage_collected::<
            GCedWithTracedReference,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithTracedReference,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<Wrappable> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut Wrappable {
        make_garbage_collected::<
            Wrappable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<young_unified_heap_unittest::Wrappable> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut young_unified_heap_unittest::Wrappable {
        make_garbage_collected::<
            young_unified_heap_unittest::Wrappable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                young_unified_heap_unittest::Wrappable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<unified_heap_snapshot_unittest::CompactableGCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut unified_heap_snapshot_unittest::CompactableGCed {
        make_garbage_collected::<
            unified_heap_snapshot_unittest::CompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<
                unified_heap_snapshot_unittest::CompactableGCed,
                unified_heap_snapshot_unittest::CompactableCustomSpace,
            >,
            { unified_heap_snapshot_unittest::CompactableCustomSpace::SPACE_INDEX },
        >(handle)
    }
}

impl MakeGarbageCollected<ExternalStringResourceWrapper> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut ExternalStringResourceWrapper {
        make_garbage_collected::<
            ExternalStringResourceWrapper,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ExternalStringResourceWrapper,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<DummyWrappable> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut DummyWrappable {
        make_garbage_collected::<
            DummyWrappable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DummyWrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<CheckGCedWithMixinInConstructionBeforeInitializerList> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList {
        make_garbage_collected_allocation_handle_2::<
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            { CanContainMixins::Yes as i32 },
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<CheckObjectInConstructionBeforeInitializerList> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut CheckObjectInConstructionBeforeInitializerList {
        make_garbage_collected_allocation_handle_2::<
            CheckObjectInConstructionBeforeInitializerList,
            { CanContainMixins::No as i32 },
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<Finalizable<131072>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut Finalizable<131072> {
        make_garbage_collected_allocation_handle_2::<Finalizable<131072>, { CanContainMixins::No as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<prefinalizer_unittest::GCed> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut prefinalizer_unittest::GCed {
        make_garbage_collected_allocation_handle_2::<prefinalizer_unittest::GCed, { CanContainMixins::No as i32 }>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMembers> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMembers {
        make_garbage_collected_allocation_handle_2::<GCedWithMembers, { CanContainMixins::No as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<prefinalizer_unittest::GCedWithMixin> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut prefinalizer_unittest::GCedWithMixin {
        make_garbage_collected_allocation_handle_2::<
            prefinalizer_unittest::GCedWithMixin,
            { CanContainMixins::Yes as i32 },
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMixins> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMixins {
        make_garbage_collected_allocation_handle_2::<GCedWithMixins, { CanContainMixins::Yes as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedWithMultipleMember<RawPointer>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedWithMultipleMember<RawPointer> {
        make_garbage_collected_allocation_handle_2::<GCedWithMultipleMember<RawPointer>, { CanContainMixins::No as i32 }>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<HeapAllocatedArray> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut HeapAllocatedArray {
        make_garbage_collected_allocation_handle_2::<HeapAllocatedArray, { CanContainMixins::No as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<LargeObjectCheckingPayloadForZeroMemory> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut LargeObjectCheckingPayloadForZeroMemory {
        make_garbage_collected_allocation_handle_2::<
            LargeObjectCheckingPayloadForZeroMemory,
            { CanContainMixins::No as i32 },
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedInherited> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedInherited {
        make_garbage_collected_allocation_handle_2::<GCedInherited, { CanContainMixins::No as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<EphemeronContainerBacking> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut EphemeronContainerBacking {
        make_garbage_collected_allocation_handle_2::<EphemeronContainerBacking, { CanContainMixins::No as i32 }>(handle)
    }
}

impl MakeGarbageCollected<MicrotaskQueue> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut MicrotaskQueue {
        make_garbage_collected_allocation_handle_2::<MicrotaskQueue, { CanContainMixins::No as i32 }>(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<128>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<128> {
        make_garbage_collected_allocation_handle_5::<
            GCedVtable<128>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher128,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<128>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<128> {
        make_garbage_collected_allocation_handle_5::<
            GCed<128>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher128_2,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCedVtable<131072>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedVtable<131072> {
        make_garbage_collected_allocation_handle_5::<
            GCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<131072>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<131072> {
        make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<240>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<240> {
        make_garbage_collected_allocation_handle_5::<GCed<240>, MakeGarbageCollectedTraitInternalAllocationDispatcher240>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<GCed<256>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCed<256> {
        make_garbage_collected_allocation_handle_5::<GCed<256>, MakeGarbageCollectedTraitInternalAllocationDispatcher256>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<LargeDoubleWordAligned> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut LargeDoubleWordAligned {
        make_garbage_collected_allocation_handle_5::<
            LargeDoubleWordAligned,
            MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<LargeDoubleWordAligned>,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<NonFinalizable<131072>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut NonFinalizable<131072> {
        make_garbage_collected_allocation_handle_5::<
            NonFinalizable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollected<SimpleGCedVtable<131072>> for *mut AllocationHandle {
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut SimpleGCedVtable<131072> {
        make_garbage_collected_allocation_handle_5::<
            SimpleGCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072Large,
        >(handle)
    }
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
pub unsafe fn make_garbage_collected_with_additional_bytes<T: Copy>(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_with_additional_bytes_2<T: Copy>(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: New,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes_allocation_handle(handle, additional_bytes);
    object
}
