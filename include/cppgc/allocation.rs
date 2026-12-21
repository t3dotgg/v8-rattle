// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::heap;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::internal::api_constants::{
    FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD, FULLY_CONSTRUCTED_BIT_MASK,
};
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::v8_internal::{ExternalPointerTag, ManagedTypeId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_ref_base, atomic_ref};
use crate::lib::memory::shared_ptr;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::inspector::v8_console::{CommandLineAPIData, CommandLineAPIScopeData, TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::{FdOwnership, WasmMemoryMapDescriptor};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::allocation::AllocationDispatcherCustomSpace1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest, custom_spaces_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_registry_unittest, heap_statistics_collector_unittest,
    heap_unittest, liveness_broker_unittest, marker_unittest, marking_verifier_unittest, marking_visitor_unittest,
    member_unittest, minor_gc_unittest, object_size_trait_unittest, persistent_family_unittest, prefinalizer_unittest,
    sweeper_unittest, testing_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor,
    CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure, CustomPadding,
    DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned, LargeNormalObject,
    LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
    SampledObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableCustomSpace, CompactableGCed, CompactableHolder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure, ConcurrentlyTraceable, GCedHolder,
    NotConcurrentlyTraceable, WeakTableBacking, WeakTableHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2, CustomGCedWithDoubleWordAlignment, CustomSpace1,
    CustomSpace2, DefaultCompactableCustomSpace, DefaultCompactableGCed, NotCompactableCustomSpace, NotCompactableGCed,
    RegularGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
    EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure, KeyWithCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{
    GCedWithCallback, ObjectWithEphemeronPair, RegisterInConstructionObjectClosure, SimpleObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder, MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure,
    MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure, GCedWithDestructor,
    GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember, GCedWithMixin,
    GCedWithMixinWithInConstructionCallback, MixinWithInConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCOnConstruction, GCedWithInlinedArray, InConstructionWithYoungRef, Large, MinorGCTest,
    MinorGCTestRevisitNestedInConstructionObjectsTest, NestedInConstructionWithYoungRef, SimpleGCed, Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DestructionCounter, TraceCounter};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::AllocatingFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithCustomWeakCallback,
    GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
    MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SubData, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::ParentWithMixinPointer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue, ExternalData,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
    WrappedContext,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    CustomSpaceForTest, GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject,
    UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, Wrappable, WrappedData,
    WrappedWithConservativeGCInCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_handle::HeapHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::gc_info::GcInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::V8InspectorChannel;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Private;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap::Heap;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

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
pub struct AllocationDispatcher<GCInfoType, const CONTAIN_MIXINS: i32> {
    pub _empty: u8,
    pub _of: PhantomData<GCInfoType>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<GCInfoType>::index())
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }> {
    #[inline]
    pub unsafe fn invoke_2(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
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
pub struct AllocationDispatcherVoid<GCInfoType> {
    pub _empty: u8,
    pub _of: PhantomData<GCInfoType>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcherVoid<GCInfoType> {
    #[inline]
    pub unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t(handle, size, 16, GCInfoTrait::<GCInfoType>::index())
    }
}

/// Custom space with `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationDispatcher_2<GCInfoType, CustomSpace> {
    pub _empty: u8,
    pub _of: PhantomData<(GCInfoType, CustomSpace)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy, CustomSpace: Copy> AllocationDispatcher_2<GCInfoType, CustomSpace> {
    #[inline]
    pub unsafe fn invoke<const N: usize>(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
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
    pub unsafe fn mark_object_as_fully_constructed(payload: Ptr<rt::c_void>) {
        // See api_constants for an explanation of the constants.
        let atomic_mutable_bitfield = atomic_ref::<u16>::new::<2>(
            payload
                .cast::<u8>()
                .offset((FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD as isize).wrapping_neg())
                .cast(),
        );
        // It's safe to split use load+store here (instead of a read-modify-write
        // operation), since it's guaranteed that this 16-bit bitfield is only
        // modified by a single thread. This is cheaper in terms of code bloat (on
        // ARM) and performance.
        let mut value = __atomic_ref_base::<u16>::load(atomic_mutable_bitfield.base, MEMORY_ORDER_RELAXED);
        value |= FULLY_CONSTRUCTED_BIT_MASK;
        __atomic_ref_base::<u16>::store(atomic_mutable_bitfield.base, value, MEMORY_ORDER_RELEASE);
    }

    pub const MIXIN_TAG: MixinTag = MixinTag { _empty: 0 };
}

#[cfg(feature = "unittests")]
rt::forward!(AllocationDispatcherCustomSpace1 as Invoke<0>: invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> = Self::invoke);

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::No as i32 }>::invoke(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::Yes as i32 }>::invoke_2(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcherVoid<GCInfoType>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcherVoid::<GCInfoType>::invoke(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy, CustomSpace: Copy, const N: usize> Invoke<N> for AllocationDispatcher_2<GCInfoType, CustomSpace>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher_2::<GCInfoType, CustomSpace>::invoke::<N>(handle, size)
    }
}

/// Base trait that provides utilities for advancers users that have custom
/// allocation needs (e.g., overriding size). It's expected that users override
/// MakeGarbageCollectedTrait (see below) and inherit from
/// MakeGarbageCollectedTraitBase and make use of the low-level primitives
/// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> MakeGarbageCollectedTraitBase<T> {
    #[cfg(not(feature = "libv8.so"))]
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn allocate<U: Copy, const N: usize>(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        U: Invoke<N>,
    {
        <U as Invoke<N>>::invoke(handle, size)
    }

    /// Marks an object as fully constructed, resulting in precise handling by the
    /// garbage collector.
    ///
    /// \param payload The base pointer the object is allocated at.
    #[inline(always)]
    pub unsafe fn mark_object_as_fully_constructed(payload: Ptr<rt::c_void>) {
        MakeGarbageCollectedTraitInternal::mark_object_as_fully_constructed(payload);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait Invoke<const N: usize>: Sized {
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>;
}

/// Passed to make_garbage_collected to specify how many bytes should be appended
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
/// auto* inlined_array = make_garbage_collected<InlinedArray(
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
    pub _of: PhantomData<T>,
}

impl<T: Copy> MakeGarbageCollectedTrait<T> {
    #[inline]
    pub unsafe fn call<U: Copy, const N: usize>(handle: Ptr<AllocationHandle>) -> Ptr<T>
    where
        U: Invoke<N>,
        T: New,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_2<U: Copy, const N: usize>(handle: Ptr<AllocationHandle>) -> Ptr<T>
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), rt::zeroed::<T>());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle<U: Copy, const N: usize>(handle: Ptr<AllocationHandle>) -> Ptr<T>
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = memory.cast::<T>();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_allocation_handle_4(handle: Ptr<AllocationHandle>) -> Ptr<T>
    where
        GCInfoTrait<T>: GcInfo,
        T: New_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory.cast::<T>();
        _ = <T as New_2>::new();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_ref_2<U: Copy>(handle: Ptr<AllocationHandle>, args: Ptr<U>) -> Ptr<T>
    where
        GCInfoTrait<T>: GcInfo,
        T: NewWithAllocationHandle<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), <T as NewWithAllocationHandle<U>>::new(*args));
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_with_additional_bytes(handle: Ptr<AllocationHandle>, additional_bytes: AdditionalBytes) -> Ptr<T>
    where
        GCInfoTrait<T>: GcInfo,
    {
        let size_to_allocate: usize = size_of::<T>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory.cast::<T>();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_with_additional_bytes_allocation_handle(
        handle: Ptr<AllocationHandle>,
        additional_bytes: AdditionalBytes,
    ) -> Ptr<T>
    where
        GCInfoTrait<T>: GcInfo,
        T: New,
    {
        let size_to_allocate: usize = size_of::<T>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = rt::new_at(memory.cast::<T>(), <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32, const M: usize> MakeGarbageCollectedTrait<CompactableHolder<N, M>> {
    #[inline]
    pub unsafe fn call_allocation_handle_allocation_handle(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<CompactableHolder<N, M>>
    where
        GCInfoTrait<CompactableHolder<N, M>>: GcInfo,
        CompactableHolder<N, M>: ConstructWithAllocationHandle,
    {
        let memory = MakeGarbageCollectedTraitBase::<CompactableHolder<N, M>>::allocate::<
            AllocationDispatcher<CompactableHolder<N, M>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CompactableHolder<N, M>>());
        let object = memory.cast::<CompactableHolder<N, M>>();
        <CompactableHolder<N, M> as ConstructWithAllocationHandle>::construct(&object, args);
        MakeGarbageCollectedTraitBase::<CompactableHolder<N, M>>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> MakeGarbageCollectedTrait<GCed<N>> {
    #[inline]
    pub unsafe fn call_allocation_handle_3(handle: Ptr<AllocationHandle>) -> Ptr<GCed<N>>
    where
        GCInfoTrait<GCed<N>>: GcInfo,
        GCed<N>: Construct_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCed<N>>::allocate::<
            AllocationDispatcher<GCed<N>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCed<N>>());
        let object = memory.cast::<GCed<N>>();
        object.write_bytes(0, 1);
        <GCed<N> as Construct_2>::construct(&object);
        MakeGarbageCollectedTraitBase::<GCed<N>>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> MakeGarbageCollectedTrait<sweeper_unittest::GCed<N>> {
    #[inline]
    pub unsafe fn call_allocation_handle_3(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<N>>
    where
        GCInfoTrait<sweeper_unittest::GCed<N>>: GcInfo,
        sweeper_unittest::GCed<N>: Construct,
    {
        let memory = MakeGarbageCollectedTraitBase::<sweeper_unittest::GCed<N>>::allocate::<
            AllocationDispatcher<sweeper_unittest::GCed<N>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<sweeper_unittest::GCed<N>>());
        let object = memory.cast::<sweeper_unittest::GCed<N>>();
        object.write_bytes(0, 1);
        <sweeper_unittest::GCed<N> as Construct>::construct(&object);
        MakeGarbageCollectedTraitBase::<sweeper_unittest::GCed<N>>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollectedTrait<GCedWithCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure<Args0: Copy>(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Args0>,
    ) -> Ptr<GCedWithCallback>
    where
        GCedWithCallback: ConstructWithCallback<Args0>,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCallback>::allocate::<
            AllocationDispatcher<GCedWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithCallback>());
        let object = memory.cast::<GCedWithCallback>();
        <GCedWithCallback as ConstructWithCallback<Args0>>::construct(&object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithCallback>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollectedTrait<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure<Args0: Copy>(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Args0>,
    ) -> Ptr<GCedWithInConstructionCallback>
    where
        GCedWithInConstructionCallback: ConstructWithCallback_2<Args0>,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::allocate::<
            AllocationDispatcher<GCedWithInConstructionCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithInConstructionCallback>());
        let object = memory.cast::<GCedWithInConstructionCallback>();
        <GCedWithInConstructionCallback as ConstructWithCallback_2<Args0>>::construct(&object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<N>>> {
    #[inline]
    pub unsafe fn call_heap_handle(
        handle: Ptr<AllocationHandle>,
        args: Ptr<HeapHandle>,
        args_2: Ptr<AllocationHandle>,
    ) -> Ptr<GCedWithInlinedArray<SimpleGCed<N>>>
    where
        GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCed<N>>>::allocate::<
            AllocationDispatcher<GCedWithInlinedArray<SimpleGCed<N>>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithInlinedArray<SimpleGCed<N>>>());
        let object = memory.cast::<GCedWithInlinedArray<SimpleGCed<N>>>();
        object.construct(args, args_2);
        MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCed<N>>>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl MakeGarbageCollectedTrait<GCedWithMixinWithInConstructionCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure<Args0: Copy>(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Args0>,
    ) -> Ptr<GCedWithMixinWithInConstructionCallback>
    where
        MixinWithInConstructionCallback: marking_visitor_unittest::Construct<Args0>,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::allocate::<
            AllocationDispatcher<GCedWithMixinWithInConstructionCallback, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object = memory.cast::<GCedWithMixinWithInConstructionCallback>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32> MakeGarbageCollectedTrait<InConstructionWithYoungRef<N>> {
    #[inline]
    pub unsafe fn call_ref<T: Copy>(handle: Ptr<AllocationHandle>, args: Ptr<T>) -> Ptr<InConstructionWithYoungRef<N>>
    where
        GCInfoTrait<InConstructionWithYoungRef<N>>: GcInfo,
        GCOnConstruction<N>: minor_gc_unittest::New,
    {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<N>>::allocate::<
            AllocationDispatcher<InConstructionWithYoungRef<N>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<InConstructionWithYoungRef<N>>());
        let object = memory.cast::<InConstructionWithYoungRef<N>>();
        object.construct(args.cast());
        MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<N>>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[cfg(not(feature = "libv8.so"))]
impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call_managed_type_id<T: Copy>(
        handle: Ptr<AllocationHandle>,
        args: Ptr<ManagedTypeId>,
        args_2: Ptr<usize>,
        args_3: Ptr<Ptr<shared_ptr<T>>>,
        args_4: Option<unsafe fn(*mut rt::c_void)>,
        args_5: Ptr<Ptr<Isolate>>,
        args_6: Ptr<shared_ptr<bool>>,
    ) -> Ptr<CppGCManagedWrapper> {
        let memory = MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::allocate::<
            AllocationDispatcher<CppGCManagedWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CppGCManagedWrapper>());
        let object = memory.cast::<CppGCManagedWrapper>();
        object.construct(*args, *args_2, (*args_3).cast(), args_4, *args_5, shared_ptr::new_move(args_6));
        MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn call_void(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<rt::c_void>>,
        args_2: Ptr<ExternalPointerTag>,
    ) -> Ptr<EmbedderDataSlotWrapper> {
        let memory = MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::allocate::<
            AllocationDispatcher<EmbedderDataSlotWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EmbedderDataSlotWrapper>());
        let object = rt::new_at(memory.cast::<EmbedderDataSlotWrapper>(), EmbedderDataSlotWrapper::new(*args, *args_2));
        MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn call_microtask_queue(handle: Ptr<AllocationHandle>) -> Ptr<MicrotaskQueue> {
        let memory = MakeGarbageCollectedTraitBase::<MicrotaskQueue>::allocate::<
            AllocationDispatcher<MicrotaskQueue, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<MicrotaskQueue>());
        let object = memory.cast::<MicrotaskQueue>();
        object.construct();
        MakeGarbageCollectedTraitBase::<MicrotaskQueue>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn call_i32(
        handle: Ptr<AllocationHandle>,
        args: Ptr<i32>,
        args_2: Ptr<usize>,
        args_3: Ptr<FdOwnership>,
    ) -> Ptr<WasmMemoryMapDescriptor> {
        let memory = MakeGarbageCollectedTraitBase::<WasmMemoryMapDescriptor>::allocate::<
            AllocationDispatcher<WasmMemoryMapDescriptor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WasmMemoryMapDescriptor>());
        let object = memory.cast::<WasmMemoryMapDescriptor>();
        object.construct(*args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<WasmMemoryMapDescriptor>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<TaskInfo> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Ptr<V8Console>>,
    ) -> Ptr<TaskInfo> {
        let memory = MakeGarbageCollectedTraitBase::<TaskInfo>::allocate::<
            AllocationDispatcher<TaskInfo, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<TaskInfo>());
        let object = memory.cast::<TaskInfo>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<TaskInfo>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CommandLineAPIData> {
    #[inline]
    pub unsafe fn call_v8_console(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<V8Console>>,
        args_2: Ptr<i32>,
    ) -> Ptr<CommandLineAPIData> {
        let memory = MakeGarbageCollectedTraitBase::<CommandLineAPIData>::allocate::<
            AllocationDispatcher<CommandLineAPIData, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CommandLineAPIData>());
        let object = memory.cast::<CommandLineAPIData>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<CommandLineAPIData>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Object>>,
    ) -> Ptr<CommandLineAPIScopeData> {
        let memory = MakeGarbageCollectedTraitBase::<CommandLineAPIScopeData>::allocate::<
            AllocationDispatcher<CommandLineAPIScopeData, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CommandLineAPIScopeData>());
        let object = memory.cast::<CommandLineAPIScopeData>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<CommandLineAPIScopeData>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<V8Console> {
    #[inline]
    pub unsafe fn call_v8_inspector_impl(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<V8InspectorImpl>>,
    ) -> Ptr<V8Console> {
        let memory = MakeGarbageCollectedTraitBase::<V8Console>::allocate::<
            AllocationDispatcher<V8Console, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle, size_of::<V8Console>());
        let object = memory.cast::<V8Console>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<V8Console>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

pub trait NewWithAllocationHandle<T>: Sized {
    unsafe fn new(allocation_handle: T) -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait ConstructWithAllocationHandle: Sized {
    unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>);
}

pub trait Construct_2: Sized {
    unsafe fn construct(&self);
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait ConstructWithCallback<Callback>: Sized {
    unsafe fn construct(&self, callback: Callback);
}

pub trait ConstructWithCallback_2<Callback>: Sized {
    unsafe fn construct(&self, callback: Callback);
}

pub trait Construct: Sized {
    unsafe fn construct(&self);
}

#[cfg(feature = "benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<ManagedGlobalWrappable> as Call<ManagedGlobalWrappable>: call(handle: Ptr<AllocationHandle>) -> Ptr<ManagedGlobalWrappable> = Self::call::<AllocationDispatcher<ManagedGlobalWrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<ManagedWrappableValue> as Call<ManagedWrappableValue>: call(handle: Ptr<AllocationHandle>) -> Ptr<ManagedWrappableValue> = Self::call::<AllocationDispatcher<ManagedWrappableValue, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<TreeNode> as Call<TreeNode>: call(handle: Ptr<AllocationHandle>) -> Ptr<TreeNode> = Self::call::<AllocationDispatcher<TreeNode, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cctest")]
rt::forward!(MakeGarbageCollectedTrait<TestGarbagedCollectedData> as Call<TestGarbagedCollectedData>: call(handle: Ptr<AllocationHandle>) -> Ptr<TestGarbagedCollectedData> = Self::call::<AllocationDispatcher<TestGarbagedCollectedData, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cctest")]
rt::forward!(MakeGarbageCollectedTrait<TestArrayBufferDetachCallbackWrappedWrapper> as Call<TestArrayBufferDetachCallbackWrappedWrapper>: call(handle: Ptr<AllocationHandle>) -> Ptr<TestArrayBufferDetachCallbackWrappedWrapper> = Self::call::<AllocationDispatcher<TestArrayBufferDetachCallbackWrappedWrapper, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Child> as Call<Child>: call(handle: Ptr<AllocationHandle>) -> Ptr<Child> = Self::call::<AllocationDispatcher<Child, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<write_barrier_unittest::Child> as Call<write_barrier_unittest::Child>: call(handle: Ptr<AllocationHandle>) -> Ptr<write_barrier_unittest::Child> = Self::call::<AllocationDispatcher<write_barrier_unittest::Child, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CompactableGCed> as Call<CompactableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<CompactableGCed> = Self::call::<AllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>, { CompactableCustomSpace::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DerivedGCed> as Call<DerivedGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<DerivedGCed> = Self::call::<AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<persistent_family_unittest::DerivedGCed> as Call<persistent_family_unittest::DerivedGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<persistent_family_unittest::DerivedGCed> = Self::call::<AllocationDispatcher<persistent_family_unittest::DerivedGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NormalFinalizable> as Call<NormalFinalizable>: call(handle: Ptr<AllocationHandle>) -> Ptr<NormalFinalizable> = Self::call::<AllocationDispatcher<NormalFinalizable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<1>> as Call<sweeper_unittest::GCed<1>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<1>> = Self::call::<AllocationDispatcher<sweeper_unittest::GCed<1>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<1>> as Call<GCed<1>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<1>> = Self::call::<AllocationDispatcher<GCed<1>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<32>> as Call<sweeper_unittest::GCed<32>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<32>> = Self::call::<AllocationDispatcher<sweeper_unittest::GCed<32>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<32>> as Call<GCed<32>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<32>> = Self::call::<AllocationDispatcher<GCed<32>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<64>> as Call<GCed<64>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<64>> = Self::call::<AllocationDispatcher<GCed<64>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<64>> as Call<sweeper_unittest::GCed<64>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<64>> = Self::call::<AllocationDispatcher<sweeper_unittest::GCed<64>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<8>> as Call<GCed<8>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<8>> = Self::call::<AllocationDispatcher<GCed<8>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<8>> as Call<sweeper_unittest::GCed<8>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<8>> = Self::call::<AllocationDispatcher<sweeper_unittest::GCed<8>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<visitor_unittest::GCed> as Call<visitor_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<visitor_unittest::GCed> = Self::call::<AllocationDispatcher<visitor_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<persistent_family_unittest::GCed> as Call<persistent_family_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<persistent_family_unittest::GCed> = Self::call::<AllocationDispatcher<persistent_family_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<write_barrier_unittest::GCed> as Call<write_barrier_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<write_barrier_unittest::GCed> = Self::call::<AllocationDispatcher<write_barrier_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<marker_unittest::GCed> as Call<marker_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<marker_unittest::GCed> = Self::call::<AllocationDispatcher<marker_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<marking_verifier_unittest::GCed> as Call<marking_verifier_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<marking_verifier_unittest::GCed> = Self::call::<AllocationDispatcher<marking_verifier_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<garbage_collected_unittest::GCed> as Call<garbage_collected_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<garbage_collected_unittest::GCed> = Self::call::<AllocationDispatcher<garbage_collected_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<member_unittest::GCed> as Call<member_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<member_unittest::GCed> = Self::call::<AllocationDispatcher<member_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<cross_thread_persistent_unittest::GCed> as Call<cross_thread_persistent_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<cross_thread_persistent_unittest::GCed> = Self::call::<AllocationDispatcher<cross_thread_persistent_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<concurrent_marking_unittest::GCed> as Call<concurrent_marking_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<concurrent_marking_unittest::GCed> = Self::call::<AllocationDispatcher<concurrent_marking_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);

#[cfg(feature = "unittests")]
impl<T: Copy> Call<GCedHolder<T>> for MakeGarbageCollectedTrait<GCedHolder<T>>
where
    GCInfoTrait<GCedHolder<T>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>) -> Ptr<GCedHolder<T>> {
        MakeGarbageCollectedTrait::<GCedHolder<T>>::call::<
            AllocationDispatcher<GCedHolder<T>, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedMixinApplication> as Call<GCedMixinApplication>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedMixinApplication> = Self::call::<AllocationDispatcher<GCedMixinApplication, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithComposite> as Call<GCedWithComposite>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithComposite> = Self::call::<AllocationDispatcher<GCedWithComposite, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithCompositeWithVtable> as Call<GCedWithCompositeWithVtable>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithCompositeWithVtable> = Self::call::<AllocationDispatcher<GCedWithCompositeWithVtable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMixin> as Call<GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMixin> = Self::call::<AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<concurrent_marking_unittest::GCedWithMixin> as Call<concurrent_marking_unittest::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<concurrent_marking_unittest::GCedWithMixin> = Self::call::<AllocationDispatcher<concurrent_marking_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<garbage_collected_unittest::GCedWithMixin> as Call<garbage_collected_unittest::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<garbage_collected_unittest::GCedWithMixin> = Self::call::<AllocationDispatcher<garbage_collected_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<object_size_trait_unittest::GCedWithMixin> as Call<object_size_trait_unittest::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<object_size_trait_unittest::GCedWithMixin> = Self::call::<AllocationDispatcher<object_size_trait_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<trace_perf::GCedWithMixin> as Call<trace_perf::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<trace_perf::GCedWithMixin> = Self::call::<AllocationDispatcher<trace_perf::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ephemeron_pair_unittest::GCedWithMixin> as Call<ephemeron_pair_unittest::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<ephemeron_pair_unittest::GCedWithMixin> = Self::call::<AllocationDispatcher<ephemeron_pair_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMixinWithPostConstructionCallback> as Call<GCedWithMixinWithPostConstructionCallback>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMixinWithPostConstructionCallback> = Self::call::<AllocationDispatcher<GCedWithMixinWithPostConstructionCallback, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMultipleComposite> as Call<GCedWithMultipleComposite>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMultipleComposite> = Self::call::<AllocationDispatcher<GCedWithMultipleComposite, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMultipleMember<CompressedPointer>> as Call<GCedWithMultipleMember<CompressedPointer>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMultipleMember<CompressedPointer>> = Self::call::<AllocationDispatcher<GCedWithMultipleMember<CompressedPointer>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithPostConstructionCallback> as Call<GCedWithPostConstructionCallback>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithPostConstructionCallback> = Self::call::<AllocationDispatcher<GCedWithPostConstructionCallback, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Holder> as Call<Holder>: call(handle: Ptr<AllocationHandle>) -> Ptr<Holder> = Self::call::<AllocationDispatcher<Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<marker_unittest::Holder> as Call<marker_unittest::Holder>: call(handle: Ptr<AllocationHandle>) -> Ptr<marker_unittest::Holder> = Self::call::<AllocationDispatcher<marker_unittest::Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::Holder> as Call<sweeper_unittest::Holder>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::Holder> = Self::call::<AllocationDispatcher<sweeper_unittest::Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<MixinInstanceWithoutTrace> as Call<MixinInstanceWithoutTrace>: call(handle: Ptr<AllocationHandle>) -> Ptr<MixinInstanceWithoutTrace> = Self::call::<AllocationDispatcher<MixinInstanceWithoutTrace, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NoName> as Call<NoName>: call(handle: Ptr<AllocationHandle>) -> Ptr<NoName> = Self::call::<AllocationDispatcher<NoName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NormalNonFinalizable> as Call<NormalNonFinalizable>: call(handle: Ptr<AllocationHandle>) -> Ptr<NormalNonFinalizable> = Self::call::<AllocationDispatcher<NormalNonFinalizable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NonTraceableGCed> as Call<NonTraceableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<NonTraceableGCed> = Self::call::<AllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<OtherNoName> as Call<OtherNoName>: call(handle: Ptr<AllocationHandle>) -> Ptr<OtherNoName> = Self::call::<AllocationDispatcher<OtherNoName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ParentWithMixinPointer> as Call<ParentWithMixinPointer>: call(handle: Ptr<AllocationHandle>) -> Ptr<ParentWithMixinPointer> = Self::call::<AllocationDispatcher<ParentWithMixinPointer, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<PointsBack> as Call<PointsBack>: call(handle: Ptr<AllocationHandle>) -> Ptr<PointsBack> = Self::call::<AllocationDispatcher<PointsBack, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SimpleGCed<16>> as Call<SimpleGCed<16>>: call(handle: Ptr<AllocationHandle>) -> Ptr<SimpleGCed<16>> = Self::call::<AllocationDispatcher<SimpleGCed<16>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Small> as Call<Small>: call(handle: Ptr<AllocationHandle>) -> Ptr<Small> = Self::call::<AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<TraceCounter> as Call<TraceCounter>: call(handle: Ptr<AllocationHandle>) -> Ptr<TraceCounter> = Self::call::<AllocationDispatcher<TraceCounter, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<TraceableGCed> as Call<TraceableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<TraceableGCed> = Self::call::<AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ConsoleImpl> as Call<ConsoleImpl>: call(handle: Ptr<AllocationHandle>) -> Ptr<ConsoleImpl> = Self::call::<AllocationDispatcher<ConsoleImpl, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<BaseWithoutName> as Call<BaseWithoutName>: call(handle: Ptr<AllocationHandle>) -> Ptr<BaseWithoutName> = Self::call::<AllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ExternalDataWithJSRef> as Call<ExternalDataWithJSRef>: call(handle: Ptr<AllocationHandle>) -> Ptr<ExternalDataWithJSRef> = Self::call::<AllocationDispatcher<ExternalDataWithJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<unified_heap_snapshot_unittest::GCed> as Call<unified_heap_snapshot_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<unified_heap_snapshot_unittest::GCed> = Self::call::<AllocationDispatcher<unified_heap_snapshot_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithCppHeapExternalJSRef> as Call<GCedWithCppHeapExternalJSRef>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithCppHeapExternalJSRef> = Self::call::<AllocationDispatcher<GCedWithCppHeapExternalJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithDynamicName> as Call<GCedWithDynamicName>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithDynamicName> = Self::call::<AllocationDispatcher<GCedWithDynamicName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithHeapRef> as Call<GCedWithHeapRef>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithHeapRef> = Self::call::<AllocationDispatcher<GCedWithHeapRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithJSRef> as Call<GCedWithJSRef>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithJSRef> = Self::call::<AllocationDispatcher<GCedWithJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithTracedReference> as Call<GCedWithTracedReference>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithTracedReference> = Self::call::<AllocationDispatcher<GCedWithTracedReference, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Wrappable> as Call<Wrappable>: call(handle: Ptr<AllocationHandle>) -> Ptr<Wrappable> = Self::call::<AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<young_unified_heap_unittest::Wrappable> as Call<young_unified_heap_unittest::Wrappable>: call(handle: Ptr<AllocationHandle>) -> Ptr<young_unified_heap_unittest::Wrappable> = Self::call::<AllocationDispatcher<young_unified_heap_unittest::Wrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<unified_heap_snapshot_unittest::CompactableGCed> as Call<unified_heap_snapshot_unittest::CompactableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<unified_heap_snapshot_unittest::CompactableGCed> = Self::call::<AllocationDispatcher_2<unified_heap_snapshot_unittest::CompactableGCed, unified_heap_snapshot_unittest::CompactableCustomSpace>, { unified_heap_snapshot_unittest::CompactableCustomSpace::SPACE_INDEX }>);
rt::forward!(MakeGarbageCollectedTrait<ExternalStringResourceWrapper> as Call<ExternalStringResourceWrapper>: call(handle: Ptr<AllocationHandle>) -> Ptr<ExternalStringResourceWrapper> = Self::call::<AllocationDispatcher<ExternalStringResourceWrapper, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DummyWrappable> as Call<DummyWrappable>: call(handle: Ptr<AllocationHandle>) -> Ptr<DummyWrappable> = Self::call::<AllocationDispatcher<DummyWrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cctest")]
rt::forward!(MakeGarbageCollectedTrait<test_api::GCedWithCppHeapExternalJSRef> as CallWith2Args<Ptr<Isolate>, Ptr<TestGarbagedCollectedData>, test_api::GCedWithCppHeapExternalJSRef, Ptr<Ptr<Isolate>>, Ptr<TestGarbagedCollectedData>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Ptr<TestGarbagedCollectedData>>) -> Ptr<test_api::GCedWithCppHeapExternalJSRef> = Self::call_isolate_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeNormalObject> as Call<LargeNormalObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeNormalObject> = Self::call_allocation_handle_2::<AllocationDispatcher<LargeNormalObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<AlignedCustomPadding> as Call<AlignedCustomPadding>: call(handle: Ptr<AllocationHandle>) -> Ptr<AlignedCustomPadding> = Self::call_allocation_handle_2::<AllocationDispatcherVoid<AlignedCustomPadding>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomPadding> as Call<CustomPadding>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomPadding> = Self::call_allocation_handle_2::<AllocationDispatcher<CustomPadding, { CanContainMixins::No as i32 }>, 0>);

#[cfg(feature = "unittests")]
impl<const N: usize> Call<heap_unittest::GCed<N>> for MakeGarbageCollectedTrait<heap_unittest::GCed<N>>
where
    GCInfoTrait<heap_unittest::GCed<N>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>) -> Ptr<heap_unittest::GCed<N>> {
        MakeGarbageCollectedTrait::<heap_unittest::GCed<N>>::call_allocation_handle_2::<
            AllocationDispatcher<heap_unittest::GCed<N>, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call<heap_statistics_collector_unittest::GCed<N>>
    for MakeGarbageCollectedTrait<heap_statistics_collector_unittest::GCed<N>>
where
    GCInfoTrait<heap_statistics_collector_unittest::GCed<N>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>) -> Ptr<heap_statistics_collector_unittest::GCed<N>> {
        MakeGarbageCollectedTrait::<heap_statistics_collector_unittest::GCed<N>>::call_allocation_handle_2::<
            AllocationDispatcher<heap_statistics_collector_unittest::GCed<N>, { CanContainMixins::No as i32 }>,
            0,
        >(handle)
    }
}

#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<LargeObject> as Call<LargeObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeObject> = Self::call_allocation_handle_2::<AllocationDispatcher<LargeObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeSampledObject> as Call<LargeSampledObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeSampledObject> = Self::call_allocation_handle_2::<AllocationDispatcher<LargeSampledObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SampledObject> as Call<SampledObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<SampledObject> = Self::call_allocation_handle_2::<AllocationDispatcher<SampledObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<unified_heap_unittest::GCed> as Call<unified_heap_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<unified_heap_unittest::GCed> = Self::call_allocation_handle_2::<AllocationDispatcher_2<unified_heap_unittest::GCed, CustomSpaceForTest>, { CustomSpaceForTest::SPACE_INDEX }>);
#[cfg(feature = "samples")]
rt::forward!(MakeGarbageCollectedTrait<Rope> as CallWith2Args<[i8; 7], Ptr<Rope>, Rope, Ptr<[i8; 7]>, Ptr<Rope>>: call(handle: Ptr<AllocationHandle>, args: Ptr<[i8; 7]>, args_2: Ptr<Ptr<Rope>>) -> Ptr<Rope> = Self::call_i8_rope_ptr);
#[cfg(feature = "samples")]
rt::forward!(MakeGarbageCollectedTrait<Rope> as CallWithArgs<[i8; 7], Rope, Ptr<[i8; 7]>>: call(handle: Ptr<AllocationHandle>, args: Ptr<[i8; 7]>) -> Ptr<Rope> = Self::call_i8_rope);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<MovableSampledGCed> as Call<MovableSampledGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<MovableSampledGCed> = Self::call_movable_sampled_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<MovableSampledHolder> as CallWithArgs<AllocationHandle, MovableSampledHolder, Ptr<AllocationHandle>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<MovableSampledHolder> = Self::call_allocation_handle_movable_sampled_holder);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<AllocatingFinalizer> as CallWithArgs<AllocationHandle, AllocatingFinalizer, Ptr<AllocationHandle>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<AllocatingFinalizer> = Self::call_allocation_handle_allocating_finalizer);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CallbackInCtor> as CallWithArgs<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure, CallbackInCtor, CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure>) -> Ptr<CallbackInCtor> = Self::call_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> as Call<CheckGCedWithMixinInConstructionBeforeInitializerList>: call(handle: Ptr<AllocationHandle>) -> Ptr<CheckGCedWithMixinInConstructionBeforeInitializerList> = Self::call_check_g_ced_with_mixin_in_construction_before_initializer_list);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CheckObjectInConstructionBeforeInitializerList> as Call<CheckObjectInConstructionBeforeInitializerList>: call(handle: Ptr<AllocationHandle>) -> Ptr<CheckObjectInConstructionBeforeInitializerList> = Self::call_check_object_in_construction_before_initializer_list);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ClassWithName> as CallWithArgs<[i8; 11], ClassWithName, Ptr<[i8; 11]>>: call(handle: Ptr<AllocationHandle>, args: Ptr<[i8; 11]>) -> Ptr<ClassWithName> = Self::call_i8_class_with_name);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Cloner> as CallWith2Args<AllocationHandle, i32, Cloner, Ptr<AllocationHandle>, i32>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>, args_2: Ptr<i32>) -> Ptr<Cloner> = Self::call_allocation_handle_i32_persistent);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Cloner> as CallWith2Args<AllocationHandle, usize, Cloner, Ptr<AllocationHandle>, usize>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>, args_2: Ptr<usize>) -> Ptr<Cloner> = Self::call_allocation_handle_usize_persistent);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<custom_spaces_unittest::CompactableGCed> as Call<custom_spaces_unittest::CompactableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<custom_spaces_unittest::CompactableGCed> = Self::call_allocation_handle::<AllocationDispatcher_2<custom_spaces_unittest::CompactableGCed, custom_spaces_unittest::CompactableCustomSpace>, { custom_spaces_unittest::CompactableCustomSpace::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ConcurrentlyTraceable> as Call<ConcurrentlyTraceable>: call(handle: Ptr<AllocationHandle>) -> Ptr<ConcurrentlyTraceable> = Self::call_allocation_handle::<AllocationDispatcher<ConcurrentlyTraceable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomGCed1> as Call<CustomGCed1>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomGCed1> = Self::call_allocation_handle::<AllocationDispatcher_2<CustomGCed1, CustomSpace1>, { CustomSpace1::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomGCed2> as Call<CustomGCed2>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomGCed2> = Self::call_allocation_handle::<AllocationDispatcher_2<CustomGCed2, CustomSpace2>, { CustomSpace2::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomGCedFinal1> as Call<CustomGCedFinal1>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomGCedFinal1> = Self::call_allocation_handle::<AllocationDispatcher_2<CustomGCedFinal1, CustomSpace1>, { CustomSpace1::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomGCedFinal2> as Call<CustomGCedFinal2>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomGCedFinal2> = Self::call_allocation_handle::<AllocationDispatcher_2<CustomGCedFinal2, CustomSpace1>, { CustomSpace1::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<CustomGCedWithDoubleWordAlignment> as Call<CustomGCedWithDoubleWordAlignment>: call(handle: Ptr<AllocationHandle>) -> Ptr<CustomGCedWithDoubleWordAlignment> = Self::call_allocation_handle::<AllocationDispatcherCustomSpace1, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DefaultCompactableGCed> as Call<DefaultCompactableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<DefaultCompactableGCed> = Self::call_allocation_handle::<AllocationDispatcher_2<DefaultCompactableGCed, DefaultCompactableCustomSpace>, { DefaultCompactableCustomSpace::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DestructionCounter> as Call<DestructionCounter>: call(handle: Ptr<AllocationHandle>) -> Ptr<DestructionCounter> = Self::call_allocation_handle::<AllocationDispatcher<DestructionCounter, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DoubleWordAligned> as Call<DoubleWordAligned>: call(handle: Ptr<AllocationHandle>) -> Ptr<DoubleWordAligned> = Self::call_allocation_handle::<AllocationDispatcherVoid<DoubleWordAligned>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<DynamicallySized> as Call<DynamicallySized>: call(handle: Ptr<AllocationHandle>) -> Ptr<DynamicallySized> = Self::call_allocation_handle::<AllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<heap_registry_unittest::GCed> as Call<heap_registry_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<heap_registry_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<heap_registry_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ephemeron_pair_unittest::GCed> as Call<ephemeron_pair_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<ephemeron_pair_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<ephemeron_pair_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<object_size_trait_unittest::GCed> as Call<object_size_trait_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<object_size_trait_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<object_size_trait_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<liveness_broker_unittest::GCed> as Call<liveness_broker_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<liveness_broker_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<liveness_broker_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<allocation_unittest::GCed> as Call<allocation_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<allocation_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<allocation_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<marking_visitor_unittest::GCed> as Call<marking_visitor_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<marking_visitor_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<marking_visitor_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<testing_unittest::GCed> as Call<testing_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<testing_unittest::GCed> = Self::call_allocation_handle::<AllocationDispatcher<testing_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithCustomWeakCallback> as Call<GCedWithCustomWeakCallback>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithCustomWeakCallback> = Self::call_allocation_handle::<AllocationDispatcher<GCedWithCustomWeakCallback, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<minor_gc_unittest::GCedWithCustomWeakCallback> as Call<minor_gc_unittest::GCedWithCustomWeakCallback>: call(handle: Ptr<AllocationHandle>) -> Ptr<minor_gc_unittest::GCedWithCustomWeakCallback> = Self::call_allocation_handle::<AllocationDispatcher<minor_gc_unittest::GCedWithCustomWeakCallback, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NotCompactableGCed> as Call<NotCompactableGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<NotCompactableGCed> = Self::call_allocation_handle::<AllocationDispatcher_2<NotCompactableGCed, NotCompactableCustomSpace>, { NotCompactableCustomSpace::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NotConcurrentlyTraceable> as Call<NotConcurrentlyTraceable>: call(handle: Ptr<AllocationHandle>) -> Ptr<NotConcurrentlyTraceable> = Self::call_allocation_handle::<AllocationDispatcher<NotConcurrentlyTraceable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<RegularGCed> as Call<RegularGCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<RegularGCed> = Self::call_allocation_handle::<AllocationDispatcher<RegularGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SimpleObject> as Call<SimpleObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<SimpleObject> = Self::call_allocation_handle::<AllocationDispatcher<SimpleObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<TinyObject> as Call<TinyObject>: call(handle: Ptr<AllocationHandle>) -> Ptr<TinyObject> = Self::call_allocation_handle::<AllocationDispatcher<TinyObject, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ExternalData> as Call<ExternalData>: call(handle: Ptr<AllocationHandle>) -> Ptr<ExternalData> = Self::call_allocation_handle::<AllocationDispatcher<ExternalData, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronKey> as Call<EphemeronKey>: call(handle: Ptr<AllocationHandle>) -> Ptr<EphemeronKey> = Self::call_allocation_handle::<AllocationDispatcher<EphemeronKey, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronValue> as Call<EphemeronValue>: call(handle: Ptr<AllocationHandle>) -> Ptr<EphemeronValue> = Self::call_allocation_handle::<AllocationDispatcher<EphemeronValue, { CanContainMixins::No as i32 }>, 0>);

#[cfg(feature = "unittests")]
impl<const N: i32, const M: usize> CallWithArgs<AllocationHandle, CompactableHolder<N, M>, Ptr<AllocationHandle>>
    for MakeGarbageCollectedTrait<CompactableHolder<N, M>>
where
    GCInfoTrait<CompactableHolder<N, M>>: GcInfo,
    CompactableHolder<N, M>: ConstructWithAllocationHandle,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<CompactableHolder<N, M>> {
        MakeGarbageCollectedTrait::<CompactableHolder<N, M>>::call_allocation_handle_allocation_handle(handle, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolder> as CallWith2Args<Ptr<ephemeron_pair_unittest::GCed>, Ptr<ephemeron_pair_unittest::GCed>, EphemeronHolder, Ptr<Ptr<ephemeron_pair_unittest::GCed>>, Ptr<Ptr<ephemeron_pair_unittest::GCed>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<ephemeron_pair_unittest::GCed>>, args_2: Ptr<Ptr<ephemeron_pair_unittest::GCed>>) -> Ptr<EphemeronHolder> = Self::call_g_ced_ref_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolder> as CallWith2Args<Ptr<ephemeron_pair_unittest::GCed>, Ptr<rt::c_void>, EphemeronHolder, Ptr<Ptr<ephemeron_pair_unittest::GCed>>, Ptr<rt::c_void>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<ephemeron_pair_unittest::GCed>>, args_2: Ptr<Ptr<rt::c_void>>) -> Ptr<EphemeronHolder> = Self::call_g_ced_ref_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolder> as CallWith2Args<Ptr<rt::c_void>, Ptr<ephemeron_pair_unittest::GCed>, EphemeronHolder, Ptr<rt::c_void>, Ptr<Ptr<ephemeron_pair_unittest::GCed>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<rt::c_void>>, args_2: Ptr<Ptr<ephemeron_pair_unittest::GCed>>) -> Ptr<EphemeronHolder> = Self::call_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback> as CallWith2Args<Ptr<KeyWithCallback>, Ptr<ephemeron_pair_unittest::GCed>, EphemeronHolderForKeyWithCallback, Ptr<Ptr<KeyWithCallback>>, Ptr<Ptr<ephemeron_pair_unittest::GCed>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<KeyWithCallback>>, args_2: Ptr<Ptr<ephemeron_pair_unittest::GCed>>) -> Ptr<EphemeronHolderForKeyWithCallback> = Self::call_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolderWithMixins> as CallWith2Args<Ptr<ephemeron_pair_unittest::GCedWithMixin>, Ptr<ephemeron_pair_unittest::GCedWithMixin>, EphemeronHolderWithMixins, Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>, Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>, args_2: Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>) -> Ptr<EphemeronHolderWithMixins> = Self::call_g_ced_with_mixin_ref_g_ced_with_mixin);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolderWithMixins> as CallWith2Args<Ptr<ephemeron_pair_unittest::GCedWithMixin>, Ptr<rt::c_void>, EphemeronHolderWithMixins, Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>, Ptr<rt::c_void>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<ephemeron_pair_unittest::GCedWithMixin>>, args_2: Ptr<Ptr<rt::c_void>>) -> Ptr<EphemeronHolderWithMixins> = Self::call_g_ced_with_mixin_ref_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ExpectAtomicPause> as CallWithArgs<Heap, ExpectAtomicPause, Ptr<Heap>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Heap>) -> Ptr<ExpectAtomicPause> = Self::call_heap_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeFinalizable> as Call<LargeFinalizable>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeFinalizable> = Self::call_large_finalizable);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Foo> as Call<Foo>: call(handle: Ptr<AllocationHandle>) -> Ptr<Foo> = Self::call_allocation_handle_4);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithFinalizer> as Call<GCedWithFinalizer>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithFinalizer> = Self::call_allocation_handle_4);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SubData> as Call<SubData>: call(handle: Ptr<AllocationHandle>) -> Ptr<SubData> = Self::call_allocation_handle_4);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<128>> as Call<GCed<128>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<128>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCed<131072>> as Call<GCed<131072>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCed<131072>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<128>> as Call<sweeper_unittest::GCed<128>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<128>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<131072>> as Call<sweeper_unittest::GCed<131072>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<131072>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<240>> as Call<sweeper_unittest::GCed<240>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<240>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<sweeper_unittest::GCed<256>> as Call<sweeper_unittest::GCed<256>>: call(handle: Ptr<AllocationHandle>) -> Ptr<sweeper_unittest::GCed<256>> = Self::call_allocation_handle_3);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<prefinalizer_unittest::GCed> as Call<prefinalizer_unittest::GCed>: call(handle: Ptr<AllocationHandle>) -> Ptr<prefinalizer_unittest::GCed> = Self::call_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<write_barrier_unittest::GCed> as CallWithArgs<Ptr<write_barrier_unittest::GCed>, write_barrier_unittest::GCed, Ptr<Ptr<write_barrier_unittest::GCed>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<write_barrier_unittest::GCed>>) -> Ptr<write_barrier_unittest::GCed> = Self::call_g_ced_ref_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedExpectSweepingOnOwningThread> as CallWithArgs<Heap, GCedExpectSweepingOnOwningThread, Ptr<Heap>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Heap>) -> Ptr<GCedExpectSweepingOnOwningThread> = Self::call_heap_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<concurrent_marking_unittest::GCedWithCallback> as CallWithArgs<ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure, concurrent_marking_unittest::GCedWithCallback, ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure>) -> Ptr<concurrent_marking_unittest::GCedWithCallback> = Self::call_test_body_closure);

#[cfg(feature = "unittests")]
impl<Args0: Copy> CallWithArgs<Args0, GCedWithCallback, Args0> for MakeGarbageCollectedTrait<GCedWithCallback>
where
    GCedWithCallback: ConstructWithCallback<Args0>,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<Args0>) -> Ptr<GCedWithCallback> {
        MakeGarbageCollectedTrait::<GCedWithCallback>::call_test_body_closure::<Args0>(handle, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithCallback> as CallWith2Args<RegisterInConstructionObjectClosure, Ptr<marker_unittest::GCed>, GCedWithCallback, RegisterInConstructionObjectClosure, Ptr<marker_unittest::GCed>>: call(handle: Ptr<AllocationHandle>, args: Ptr<RegisterInConstructionObjectClosure>, args_2: Ptr<Ptr<marker_unittest::GCed>>) -> Ptr<GCedWithCallback> = Self::call_register_in_construction_object_closure);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<marking_verifier_unittest::GCedWithCallback> as CallWithArgs<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure, marking_verifier_unittest::GCedWithCallback, MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure>) -> Ptr<marking_verifier_unittest::GCedWithCallback> = Self::call_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithCallbackAndChild> as CallWith2Args<Ptr<marking_verifier_unittest::GCed>, MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure, GCedWithCallbackAndChild, Ptr<marking_verifier_unittest::GCed>, MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<marking_verifier_unittest::GCed>>, args_2: Ptr<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure>) -> Ptr<GCedWithCallbackAndChild> = Self::call_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithConstWeakMember> as CallWithArgs<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, GCedWithConstWeakMember, Ptr<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>) -> Ptr<GCedWithConstWeakMember> = Self::call_g_ced_with_members_basic_persistent);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithDestructor> as Call<GCedWithDestructor>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithDestructor> = Self::call_g_ced_with_destructor);

#[cfg(feature = "unittests")]
impl<Args0: Copy> CallWithArgs<Args0, GCedWithInConstructionCallback, Args0>
    for MakeGarbageCollectedTrait<GCedWithInConstructionCallback>
where
    GCedWithInConstructionCallback: ConstructWithCallback_2<Args0>,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<Args0>) -> Ptr<GCedWithInConstructionCallback> {
        MakeGarbageCollectedTrait::<GCedWithInConstructionCallback>::call_test_body_closure::<Args0>(handle, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithInConstructionCallbackWithMember> as CallWithArgs<ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure, GCedWithInConstructionCallbackWithMember, ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure>) -> Ptr<GCedWithInConstructionCallbackWithMember> = Self::call_test_body_closure);

#[cfg(feature = "unittests")]
impl<const N: usize>
    CallWith2Args<
        HeapHandle,
        AllocationHandle,
        GCedWithInlinedArray<SimpleGCed<N>>,
        Ptr<HeapHandle>,
        Ptr<AllocationHandle>,
    > for MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<N>>>
where
    GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(
        handle: Ptr<AllocationHandle>,
        args: Ptr<HeapHandle>,
        args_2: Ptr<AllocationHandle>,
    ) -> Ptr<GCedWithInlinedArray<SimpleGCed<N>>> {
        MakeGarbageCollectedTrait::<GCedWithInlinedArray<SimpleGCed<N>>>::call_heap_handle(handle, args, args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<write_barrier_unittest::GCedWithInlinedArray> as CallWithArgs<Ptr<write_barrier_unittest::GCed>, write_barrier_unittest::GCedWithInlinedArray, Ptr<Ptr<write_barrier_unittest::GCed>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<write_barrier_unittest::GCed>>) -> Ptr<write_barrier_unittest::GCedWithInlinedArray> = Self::call_g_ced_ref_g_ced_with_inlined_array);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMembers> as Call<GCedWithMembers>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMembers> = Self::call_g_ced_with_members);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMembers> as CallWith2Args<Ptr<GCedWithMembers>, Ptr<GCedWithMembers>, GCedWithMembers, Ptr<Ptr<GCedWithMembers>>, Ptr<Ptr<GCedWithMembers>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<GCedWithMembers>>, args_2: Ptr<Ptr<GCedWithMembers>>) -> Ptr<GCedWithMembers> = Self::call_g_ced_with_members_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMembers> as CallWith2Args<Ptr<rt::c_void>, Ptr<GCedWithMembers>, GCedWithMembers, Ptr<rt::c_void>, Ptr<Ptr<GCedWithMembers>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<rt::c_void>>, args_2: Ptr<Ptr<GCedWithMembers>>) -> Ptr<GCedWithMembers> = Self::call_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<prefinalizer_unittest::GCedWithMixin> as Call<prefinalizer_unittest::GCedWithMixin>: call(handle: Ptr<AllocationHandle>) -> Ptr<prefinalizer_unittest::GCedWithMixin> = Self::call_g_ced_with_mixin);

#[cfg(feature = "unittests")]
impl<Args0: Copy> CallWithArgs<Args0, GCedWithMixinWithInConstructionCallback, Args0>
    for MakeGarbageCollectedTrait<GCedWithMixinWithInConstructionCallback>
where
    MixinWithInConstructionCallback: marking_visitor_unittest::Construct<Args0>,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<Args0>) -> Ptr<GCedWithMixinWithInConstructionCallback> {
        MakeGarbageCollectedTrait::<GCedWithMixinWithInConstructionCallback>::call_test_body_closure::<Args0>(
            handle, args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMixins> as Call<GCedWithMixins>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMixins> = Self::call_g_ced_with_mixins);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMultipleCompositeUninitializedVtable> as CallWithArgs<usize, GCedWithMultipleCompositeUninitializedVtable, usize>: call(handle: Ptr<AllocationHandle>, args: Ptr<usize>) -> Ptr<GCedWithMultipleCompositeUninitializedVtable> = Self::call_usize);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithMultipleMember<RawPointer>> as Call<GCedWithMultipleMember<RawPointer>>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMultipleMember<RawPointer>> = Self::call_g_ced_with_multiple_member);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<HeapAllocatedArray> as Call<HeapAllocatedArray>: call(handle: Ptr<AllocationHandle>) -> Ptr<HeapAllocatedArray> = Self::call_heap_allocated_array);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(MakeGarbageCollectedTrait<trace_perf::Holder> as CallWithArgs<Ptr<trace_perf::GCedWithMixin>, trace_perf::Holder, Ptr<trace_perf::GCedWithMixin>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<trace_perf::GCedWithMixin>>) -> Ptr<trace_perf::Holder> = Self::call_g_ced_with_mixin_ptr);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32> CallWithArgs<T, InConstructionWithYoungRef<N>, Ptr<T>>
    for MakeGarbageCollectedTrait<InConstructionWithYoungRef<N>>
where
    GCInfoTrait<InConstructionWithYoungRef<N>>: GcInfo,
    GCOnConstruction<N>: minor_gc_unittest::New,
{
    #[inline(always)]
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<T>) -> Ptr<InConstructionWithYoungRef<N>> {
        MakeGarbageCollectedTrait::<InConstructionWithYoungRef<N>>::call_ref::<T>(handle, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<KeyWithCallback> as CallWithArgs<EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure, KeyWithCallback, EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure>) -> Ptr<KeyWithCallback> = Self::call_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeDoubleWordAligned> as Call<LargeDoubleWordAligned>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeDoubleWordAligned> = Self::call_large_double_word_aligned);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeObjectCheckingPayloadForZeroMemory> as Call<LargeObjectCheckingPayloadForZeroMemory>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeObjectCheckingPayloadForZeroMemory> = Self::call_large_object_checking_payload_for_zero_memory);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeObjectGCDuringCtor> as CallWithArgs<Ptr<heap::Heap>, LargeObjectGCDuringCtor, Ptr<heap::Heap>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<heap::Heap>>) -> Ptr<LargeObjectGCDuringCtor> = Self::call_heap_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LinkedNode> as CallWithArgs<Ptr<LinkedNode>, LinkedNode, Ptr<LinkedNode>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<LinkedNode>>) -> Ptr<LinkedNode> = Self::call_linked_node);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LinkedNode> as CallWithArgs<Ptr<rt::c_void>, LinkedNode, Ptr<rt::c_void>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<rt::c_void>>) -> Ptr<LinkedNode> = Self::call_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<MutatingPrefinalizer> as CallWithArgs<Ptr<LinkedNode>, MutatingPrefinalizer, Ptr<LinkedNode>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<LinkedNode>>) -> Ptr<MutatingPrefinalizer> = Self::call_linked_node);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> as CallWith3Args<MinorGCTest, usize, usize, NestedInConstructionWithYoungRef, Ptr<MinorGCTest>, usize, Ptr<usize>>: call(handle: Ptr<AllocationHandle>, args: Ptr<MinorGCTest>, args_2: Ptr<usize>, args_3: Ptr<usize>) -> Ptr<NestedInConstructionWithYoungRef> = Self::call_minor_gc_test);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> as CallWith2Args<MinorGCTestRevisitNestedInConstructionObjectsTest, i32, NestedInConstructionWithYoungRef, Ptr<MinorGCTestRevisitNestedInConstructionObjectsTest>, i32>: call(handle: Ptr<AllocationHandle>, args: Ptr<MinorGCTestRevisitNestedInConstructionObjectsTest>, args_2: Ptr<i32>) -> Ptr<NestedInConstructionWithYoungRef> = Self::call_minor_gc_test_revisit_nested_in_construction_objects_test);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<LargeNonFinalizable> as Call<LargeNonFinalizable>: call(handle: Ptr<AllocationHandle>) -> Ptr<LargeNonFinalizable> = Self::call_large_non_finalizable);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ObjectWithEphemeronPair> as CallWithArgs<AllocationHandle, ObjectWithEphemeronPair, Ptr<AllocationHandle>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<ObjectWithEphemeronPair> = Self::call_allocation_handle_object_with_ephemeron_pair);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Large> as Call<Large>: call(handle: Ptr<AllocationHandle>) -> Ptr<Large> = Self::call_large);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SubClass> as CallWith2Args<AllocationHandle, BasicPersistent<PointsBack, StrongPersistentPolicy>, SubClass, Ptr<AllocationHandle>, Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>, args_2: Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>) -> Ptr<SubClass> = Self::call_allocation_handle_points_back);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SuperClass> as CallWithArgs<BasicPersistent<PointsBack, StrongPersistentPolicy>, SuperClass, Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>) -> Ptr<SuperClass> = Self::call_points_back);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WeakTableBacking> as CallWithArgs<Ptr<concurrent_marking_unittest::GCed>, WeakTableBacking, Ptr<concurrent_marking_unittest::GCed>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<concurrent_marking_unittest::GCed>>) -> Ptr<WeakTableBacking> = Self::call_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WeakTableHolder> as CallWithArgs<AllocationHandle, WeakTableHolder, Ptr<AllocationHandle>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<WeakTableHolder> = Self::call_allocation_handle_weak_table_holder);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedInherited> as Call<GCedInherited>: call(handle: Ptr<AllocationHandle>) -> Ptr<GCedInherited> = Self::call_g_ced_inherited);
#[cfg(feature = "shell")]
rt::forward!(MakeGarbageCollectedTrait<D8Console> as CallWithArgs<Ptr<Isolate>, D8Console, Ptr<Ptr<Isolate>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>) -> Ptr<D8Console> = Self::call_isolate_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<InConstructionObjectReferringToGlobalHandle> as CallWith2Args<Ptr<crate::src::heap::heap::Heap>, Local<Object>, InConstructionObjectReferringToGlobalHandle, Ptr<crate::src::heap::heap::Heap>, Ptr<Local<Object>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<crate::src::heap::heap::Heap>>, args_2: Ptr<Local<Object>>) -> Ptr<InConstructionObjectReferringToGlobalHandle> = Self::call_heap_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ResetReferenceInDestructorObject> as CallWith2Args<Ptr<crate::src::heap::heap::Heap>, Local<Object>, ResetReferenceInDestructorObject, Ptr<crate::src::heap::heap::Heap>, Ptr<Local<Object>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<crate::src::heap::heap::Heap>>, args_2: Ptr<Local<Object>>) -> Ptr<ResetReferenceInDestructorObject> = Self::call_heap_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ResettingPreFinalizer> as CallWith2Args<Ptr<Isolate>, Local<Object>, ResettingPreFinalizer, Ptr<Isolate>, Local<Object>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Object>>) -> Ptr<ResettingPreFinalizer> = Self::call_isolate);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<young_unified_heap_unittest::Wrappable> as CallWith2Args<Ptr<Isolate>, Local<Object>, young_unified_heap_unittest::Wrappable, Ptr<Isolate>, Ptr<Local<Object>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Object>>) -> Ptr<young_unified_heap_unittest::Wrappable> = Self::call_isolate);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<young_unified_heap_unittest::Wrappable> as CallWithArgs<young_unified_heap_unittest::Wrappable, young_unified_heap_unittest::Wrappable, Ptr<young_unified_heap_unittest::Wrappable>>: call(handle: Ptr<AllocationHandle>, args: Ptr<young_unified_heap_unittest::Wrappable>) -> Ptr<young_unified_heap_unittest::Wrappable> = Self::call_wrappable_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<young_unified_heap_unittest::Wrappable> as CallWithArgs<young_unified_heap_unittest::Wrappable, young_unified_heap_unittest::Wrappable, young_unified_heap_unittest::Wrappable>: call(handle: Ptr<AllocationHandle>, args: Ptr<young_unified_heap_unittest::Wrappable>) -> Ptr<young_unified_heap_unittest::Wrappable> = Self::call_wrappable);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WrappedContext> as CallWith3Args<Ptr<Isolate>, Local<Object>, Local<Context>, WrappedContext, Ptr<Ptr<Isolate>>, Ptr<Local<Object>>, Ptr<Local<Context>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Object>>, args_3: Ptr<Local<Context>>) -> Ptr<WrappedContext> = Self::call_isolate_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WrappedData> as CallWith2Args<Ptr<Isolate>, Local<Private>, WrappedData, Ptr<Ptr<Isolate>>, Local<Private>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Private>>) -> Ptr<WrappedData> = Self::call_isolate_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor> as CallWith3Args<Ptr<Isolate>, Local<Private>, UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, WrappedWithConservativeGCInCtor, Ptr<Ptr<Isolate>>, Local<Private>, UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Private>>, args_3: Ptr<UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure>) -> Ptr<WrappedWithConservativeGCInCtor> = Self::call_isolate_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<unified_heap_snapshot_unittest::CompactableHolder> as CallWithArgs<AllocationHandle, unified_heap_snapshot_unittest::CompactableHolder, Ptr<AllocationHandle>>: call(handle: Ptr<AllocationHandle>, args: Ptr<AllocationHandle>) -> Ptr<unified_heap_snapshot_unittest::CompactableHolder> = Self::call_allocation_handle_compactable_holder);
#[cfg(feature = "testing")]
rt::forward!(MakeGarbageCollectedTrait<DevToolsSession> as CallWith3Args<i32, i32, shared_ptr<V8InspectorChannel>, DevToolsSession, Ptr<i32>, Ptr<i32>, shared_ptr<V8InspectorChannel>>: call(handle: Ptr<AllocationHandle>, args: Ptr<i32>, args_2: Ptr<i32>, args_3: Ptr<shared_ptr<V8InspectorChannel>>) -> Ptr<DevToolsSession> = Self::call_i32);
rt::forward!(MakeGarbageCollectedTrait<EmbedderDataSlotWrapper> as CallWith2Args<Ptr<rt::c_void>, ExternalPointerTag, EmbedderDataSlotWrapper, Ptr<Ptr<rt::c_void>>, Ptr<ExternalPointerTag>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<rt::c_void>>, args_2: Ptr<ExternalPointerTag>) -> Ptr<EmbedderDataSlotWrapper> = Self::call_void);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronContainer> as CallWithArgs<Ptr<EphemeronContainerBacking>, EphemeronContainer, Ptr<Ptr<EphemeronContainerBacking>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<EphemeronContainerBacking>>) -> Ptr<EphemeronContainer> = Self::call_ephemeron_container_backing_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronContainerBacking> as Call<EphemeronContainerBacking>: call(handle: Ptr<AllocationHandle>) -> Ptr<EphemeronContainerBacking> = Self::call_ephemeron_container_backing);
rt::forward!(MakeGarbageCollectedTrait<MicrotaskQueue> as Call<MicrotaskQueue>: call(handle: Ptr<AllocationHandle>) -> Ptr<MicrotaskQueue> = Self::call_microtask_queue);
rt::forward!(MakeGarbageCollectedTrait<WasmMemoryMapDescriptor> as CallWith3Args<i32, usize, FdOwnership, WasmMemoryMapDescriptor, Ptr<i32>, Ptr<usize>, Ptr<FdOwnership>>: call(handle: Ptr<AllocationHandle>, args: Ptr<i32>, args_2: Ptr<usize>, args_3: Ptr<FdOwnership>) -> Ptr<WasmMemoryMapDescriptor> = Self::call_i32);
rt::forward!(MakeGarbageCollectedTrait<TaskInfo> as CallWith2Args<Ptr<Isolate>, Ptr<V8Console>, TaskInfo, Ptr<Ptr<Isolate>>, Ptr<V8Console>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Ptr<V8Console>>) -> Ptr<TaskInfo> = Self::call_isolate_ref);
rt::forward!(MakeGarbageCollectedTrait<CommandLineAPIData> as CallWith2Args<Ptr<V8Console>, i32, CommandLineAPIData, Ptr<V8Console>, Ptr<i32>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<V8Console>>, args_2: Ptr<i32>) -> Ptr<CommandLineAPIData> = Self::call_v8_console);
rt::forward!(MakeGarbageCollectedTrait<CommandLineAPIScopeData> as CallWith2Args<Ptr<Isolate>, Local<Object>, CommandLineAPIScopeData, Ptr<Ptr<Isolate>>, Ptr<Local<Object>>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<Object>>) -> Ptr<CommandLineAPIScopeData> = Self::call_isolate_ref);
rt::forward!(MakeGarbageCollectedTrait<V8Console> as CallWithArgs<Ptr<V8InspectorImpl>, V8Console, Ptr<V8InspectorImpl>>: call(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<V8InspectorImpl>>) -> Ptr<V8Console> = Self::call_v8_inspector_impl);

pub trait Call<T>: Sized {
    unsafe fn call(handle: Ptr<AllocationHandle>) -> Ptr<T>;
}

pub trait CallWith2Args<T, U, T_2, Args0, Args1>: Sized {
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<T>, args_2: Ptr<U>) -> Ptr<T_2>;
}

pub trait CallWithArgs<T, T_2, Args0>: Sized {
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Ptr<T>) -> Ptr<T_2>;
}

pub trait CallWith3Args<T, U, V, T_2, Args0, Args1, Args2>: Sized {
    unsafe fn call(handle: Ptr<AllocationHandle>, args: Args0, args_2: Ptr<U>, args_3: Ptr<V>) -> Ptr<T_2>;
}

/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected<T: Copy>(handle: Ptr<AllocationHandle>) -> Ptr<T>
where
    MakeGarbageCollectedTrait<T>: Call<T>,
{
    let object = <MakeGarbageCollectedTrait<T> as Call<T>>::call(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle<T_2: Copy, Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
    handle: Ptr<AllocationHandle>,
    args: Ptr<T>,
    args_2: Ptr<U>,
) -> Ptr<T_2>
where
    MakeGarbageCollectedTrait<T_2>: CallWith2Args<T, U, T_2, Args0, Args1>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as CallWith2Args<T, U, T_2, Args0, Args1>>::call(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_4<T_2: Copy, Args0: Copy, T: Copy>(
    handle: Ptr<AllocationHandle>,
    args: Ptr<T>,
) -> Ptr<T_2>
where
    MakeGarbageCollectedTrait<T_2>: CallWithArgs<T, T_2, Args0>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as CallWithArgs<T, T_2, Args0>>::call(handle, args);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_ref<T_2: Copy, T: Copy>(handle: Ptr<AllocationHandle>, args: Ptr<T>) -> Ptr<T_2>
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: NewWithAllocationHandle<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_ref_2::<T>(handle, args);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_2<T: Copy, U: Copy>(handle: Ptr<AllocationHandle>) -> Ptr<T>
where
    GCInfoTrait<T>: GcInfo,
    T: New,
    U: CallWithObject<T>,
{
    let object =
        MakeGarbageCollectedTrait::<T>::call::<AllocationDispatcher<T, { CanContainMixins::No as i32 }>, 0>(handle);
    <U as CallWithObject<T>>::call(object);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_3<T_2: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy>(
    handle: Ptr<AllocationHandle>,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
) -> Ptr<T_2>
where
    MakeGarbageCollectedTrait<T_2>: CallWith3Args<T, U, V, T_2, Ptr<T>, Args1, Args2>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as CallWith3Args<T, U, V, T_2, Ptr<T>, Args1, Args2>>::call(
        handle, args, args_2, args_3,
    );
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_shared_ptr<T: Copy>(
    handle: Ptr<AllocationHandle>,
    args: Ptr<ManagedTypeId>,
    args_2: Ptr<usize>,
    args_3: Ptr<Ptr<shared_ptr<T>>>,
    args_4: Option<unsafe fn(*mut rt::c_void)>,
    args_5: Ptr<Ptr<Isolate>>,
    args_6: Ptr<shared_ptr<bool>>,
) -> Ptr<CppGCManagedWrapper> {
    let object = MakeGarbageCollectedTrait::call_managed_type_id(handle, args, args_2, args_3, args_4, args_5, args_6);
    object
}

pub trait CallWithObject<T>: Sized {
    unsafe fn call(object: Ptr<T>);
}

#[cfg(not(feature = "libv8.so"))]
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
    handle: Ptr<AllocationHandle>,
    additional_bytes: AdditionalBytes,
) -> Ptr<T>
where
    GCInfoTrait<T>: GcInfo,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes(handle, additional_bytes);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_with_additional_bytes_2<T: Copy>(
    handle: Ptr<AllocationHandle>,
    additional_bytes: AdditionalBytes,
) -> Ptr<T>
where
    GCInfoTrait<T>: GcInfo,
    T: New,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes_allocation_handle(handle, additional_bytes);
    object
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/allocation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
