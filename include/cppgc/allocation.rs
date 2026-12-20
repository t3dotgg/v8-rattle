// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::internal::api_constants::{
    FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD, FULLY_CONSTRUCTED_BIT_MASK,
};
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::v8_internal::{ExternalPointerTag, ManagedTypeId};
use crate::include::v8_isolate::Isolate;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, atomic_ref};
use crate::lib::memory::shared_ptr;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::MakeGarbageCollected;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::heap::cppgc::minor_gc_unittest::NestedInConstructionWithYoungRef;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::allocation::AllocationDispatcherCustomSpace1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, ephemeron_pair_unittest, garbage_collected_unittest,
    heap_page_unittest, marker_unittest, marking_verifier_unittest, member_unittest, object_size_trait_unittest,
    persistent_family_unittest, prefinalizer_unittest, sweeper_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    HeapAllocatedArray, LargeDoubleWordAligned, LargeObjectCheckingPayloadForZeroMemory,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableCustomSpace, CompactableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolderForKeyWithCallback, GCed, KeyWithCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
};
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
    GCedWithInlinedArray, InConstructionWithYoungRef, Large, MinorGCTest,
    MinorGCTestRevisitNestedInConstructionObjectsTest, SimpleGCed, Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, TraceCounter};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedInherited, GCedWithMixins};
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
use crate::include::v8_inspector::V8InspectorChannel;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Private;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCOnConstruction;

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
    pub _of: std::marker::PhantomData<GCInfoType>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoTrait<GCInfoType>: GcInfo,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<GCInfoType>::index())
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }> {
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
pub struct AllocationDispatcherVoid<GCInfoType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<GCInfoType>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> AllocationDispatcherVoid<GCInfoType> {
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
pub struct AllocationDispatcher_2<GCInfoType, CustomSpace> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(GCInfoType, CustomSpace)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy, CustomSpace: Copy> AllocationDispatcher_2<GCInfoType, CustomSpace> {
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

#[cfg(feature = "unittests")]
rt::forward!(AllocationDispatcherCustomSpace1 as Invoke<0>: invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void = Self::invoke);

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::No as i32 }>::invoke(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::Yes as i32 }>::invoke_2(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcherVoid<GCInfoType>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcherVoid::<GCInfoType>::invoke(handle, size)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<GCInfoType: Copy, CustomSpace: Copy, const N: usize> Invoke<N> for AllocationDispatcher_2<GCInfoType, CustomSpace>
where
    GCInfoTrait<GCInfoType>: GcInfo,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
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
    pub _of: std::marker::PhantomData<T>,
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
    pub unsafe fn allocate<U: Copy, const N: usize>(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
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
    pub unsafe fn mark_object_as_fully_constructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::mark_object_as_fully_constructed(payload);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait Invoke<const N: usize>: Sized {
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void;
}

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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_7<U: Copy, V: Copy>(handle: *mut AllocationHandle, args: *mut *mut U, args_2: *mut V) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: ConstructWithIsolate<U, V>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithIsolate<U, V>>::construct(object, *args, *args_2);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_3<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, rt::zeroed::<T>());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_allocation_handle_2<U: Copy>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: ConstructWithAllocationHandle<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithAllocationHandle<U>>::construct(object, args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_4<const N: i32>(handle: *mut AllocationHandle) -> *mut T
    where
        AllocationDispatcher<T, N>: Invoke<0>,
        T: Construct,
    {
        let memory =
            MakeGarbageCollectedTraitBase::<T>::allocate::<AllocationDispatcher<T, N>, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as Construct>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<N>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, N>(handle, size_of::<T>());
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_ptr<U: Copy>(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_2: *mut *mut U,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: ConstructWithIsolate<U, *mut U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithIsolate<U, *mut U>>::construct(object, std::ptr::null_mut::<U>(), *args_2);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_6(handle: *mut AllocationHandle) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: New_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        _ = <T as New_2>::new();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_allocation_handle_ref_2<U: Copy>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: NewWithAllocationHandle<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as NewWithAllocationHandle<U>>::new(*args));
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_5<U: Copy>(handle: *mut AllocationHandle) -> *mut T
    where
        U: Invoke<0>,
        T: Construct_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<U, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        *object = rt::zeroed::<T>();
        <T as Construct_2>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_allocation_handle<U: Copy, const N: i32>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        AllocationDispatcher<T, N>: Invoke<0>,
        T: ConstructWithObject<U>,
    {
        let memory =
            MakeGarbageCollectedTraitBase::<T>::allocate::<AllocationDispatcher<T, N>, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithObject<U>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_test_body_closure<Args0: Copy, const N: i32>(
        handle: *mut AllocationHandle,
        args: *mut Args0,
    ) -> *mut T
    where
        AllocationDispatcher<T, N>: Invoke<0>,
        T: ConstructWithCallback<Args0>,
    {
        let memory =
            MakeGarbageCollectedTraitBase::<T>::allocate::<AllocationDispatcher<T, N>, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithCallback<Args0>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_move<Args0: Copy, Args1: Copy, U: Copy>(
        handle: *mut AllocationHandle,
        args: *mut Args0,
        args_2: *mut Args1,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>>::construct(
            object, *args, *args_2,
        );
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_ref<U: Copy, V: Copy, W: Copy>(
        handle: *mut AllocationHandle,
        args: *mut U,
        args_2: *mut V,
        args_3: *mut W,
    ) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
        T: ConstructWithFd<U, V, W>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithFd<U, V, W>>::construct(object, *args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_with_additional_bytes(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut T
    where
        GCInfoTrait<T>: GcInfo,
    {
        let size_to_allocate: usize = size_of::<T>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[cfg(not(feature = "libv8.so"))]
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
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = rt::new_at(memory as *mut T, <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<N>>> {
    #[inline]
    pub unsafe fn call_allocation_handle_heap_handle(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_2: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray<SimpleGCed<N>>
    where
        GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
    {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCed<N>>>::allocate::<
            AllocationDispatcher<GCedWithInlinedArray<SimpleGCed<N>>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithInlinedArray<SimpleGCed<N>>>());
        let object = memory as *mut GCedWithInlinedArray<SimpleGCed<N>>;
        GCedWithInlinedArray::<SimpleGCed<N>>::construct(object, args, args_2);
        MakeGarbageCollectedTraitBase::<GCedWithInlinedArray<SimpleGCed<N>>>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32> MakeGarbageCollectedTrait<InConstructionWithYoungRef<N>> {
    #[inline]
    pub unsafe fn call_allocation_handle_ref<T: Copy>(
        handle: *mut AllocationHandle,
        args: *mut T,
    ) -> *mut InConstructionWithYoungRef<N>
    where
        GCInfoTrait<InConstructionWithYoungRef<N>>: GcInfo,
        GCOnConstruction<N>: minor_gc_unittest::New,
    {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionWithYoungRef<N>>::allocate::<
            AllocationDispatcher<InConstructionWithYoungRef<N>, { CanContainMixins::No as i32 }>,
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

#[cfg(not(feature = "libv8.so"))]
impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call_usize_ref<T: Copy>(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_2: *mut usize,
        args_3: *mut *mut shared_ptr<T>,
        args_4: Option<unsafe fn(*mut rt::c_void)>,
        args_5: *mut *mut Isolate,
        args_6: *mut shared_ptr<bool>,
    ) -> *mut CppGCManagedWrapper {
        let memory = MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::allocate::<
            AllocationDispatcher<CppGCManagedWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CppGCManagedWrapper>());
        let object = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::construct(
            object,
            *args,
            *args_2,
            *args_3 as *mut rt::c_void,
            args_4,
            *args_5,
            <shared_ptr<bool>>::new_move(args_6),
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
        args_2: *mut ExternalPointerTag,
    ) -> *mut EmbedderDataSlotWrapper {
        let memory = MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::allocate::<
            AllocationDispatcher<EmbedderDataSlotWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EmbedderDataSlotWrapper>());
        let object = rt::new_at(memory as *mut EmbedderDataSlotWrapper, EmbedderDataSlotWrapper::new(*args, *args_2));
        MakeGarbageCollectedTraitBase::<EmbedderDataSlotWrapper>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructWithObject<T>: Sized {
    unsafe fn construct(this: *mut Self, object: T);
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait ConstructWithIsolate<T, U>: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut T, console: U);
}

pub trait NewWithAllocationHandle<T>: Sized {
    unsafe fn new(allocation_handle: T) -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait ConstructWithFd<T, U, V>: Sized {
    unsafe fn construct(this: *mut Self, fd: T, size: U, fd_ownership: V);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructWithAllocationHandle<T>: Sized {
    unsafe fn construct(this: *mut Self, allocation_handle: *mut T);
}

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait ConstructWithCallback<Callback>: Sized {
    unsafe fn construct(this: *mut Self, callback: Callback);
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait ConstructWithCallbackRegisterInConstructionObjectClosure<T, U, Callback>: Sized {
    unsafe fn construct(this: *mut Self, callback: T, gced: U);
}

#[cfg(not(feature = "libv8.so"))]
impl<U: Copy, V: Copy, T: Copy, W: Copy, X: Copy> CallWithHandleIsolate<*mut *mut U, *mut V, T, *mut W, X>
    for MakeGarbageCollectedTrait<T>
where
    GCInfoTrait<T>: GcInfo,
    T: ConstructWithIsolate<U, V>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut *mut U, args_2: *mut V) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_7::<U, V>(handle, args, args_2)
    }
}

#[cfg(feature = "samples")]
rt::forward!(MakeGarbageCollectedTrait<Rope> as CallWithHandleIsolate<*const [i8; 7], *mut *mut Rope, Rope, *const [i8; 7], *mut Rope>: call(handle: *mut AllocationHandle, args: *const [i8; 7], args_2: *mut *mut Rope) -> *mut Rope = MakeGarbageCollectedTrait::<Rope>::call_rope_ptr);
#[cfg(feature = "samples")]
rt::forward!(MakeGarbageCollectedTrait<Rope> as CallWithHandle<*const [i8; 7], Rope, *const [i8; 7], 0>: call(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope = MakeGarbageCollectedTrait::<Rope>::call_rope);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<ClassWithName> as CallWithHandle<*const [i8; 11], ClassWithName, *const [i8; 11], 0>: call(handle: *mut AllocationHandle, args: *const [i8; 11]) -> *mut ClassWithName = MakeGarbageCollectedTrait::<ClassWithName>::call_class_with_name);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Cloner> as CallWithHandleIsolate<*mut AllocationHandle, *mut i32, Cloner, *mut AllocationHandle, i32>: call(handle: *mut AllocationHandle, args: *mut AllocationHandle, args_2: *mut i32) -> *mut Cloner = MakeGarbageCollectedTrait::<Cloner>::call_i32_persistent);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<Cloner> as CallWithHandleIsolate<*mut AllocationHandle, *mut usize, Cloner, *mut AllocationHandle, usize>: call(handle: *mut AllocationHandle, args: *mut AllocationHandle, args_2: *mut usize) -> *mut Cloner = MakeGarbageCollectedTrait::<Cloner>::call_usize_persistent);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback> as CallWithHandleIsolate<*mut *mut KeyWithCallback, *const *mut GCed, EphemeronHolderForKeyWithCallback, *mut *mut KeyWithCallback, *const *mut GCed>: call(handle: *mut AllocationHandle, args: *mut *mut KeyWithCallback, args_2: *const *mut GCed) -> *mut EphemeronHolderForKeyWithCallback = MakeGarbageCollectedTrait::<EphemeronHolderForKeyWithCallback>::call_g_ced);

impl<Args0: Copy, T: Copy, const N: i32> CallWithHandle<*mut Args0, T, Args0, N> for MakeGarbageCollectedTrait<T>
where
    AllocationDispatcher<T, N>: Invoke<0>,
    T: ConstructWithCallback<Args0>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut Args0) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_allocation_handle_test_body_closure::<Args0, N>(handle, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<GCedWithConstWeakMember> as CallWithHandle<*const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, GCedWithConstWeakMember, *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, 0>: call(handle: *mut AllocationHandle, args: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>) -> *mut GCedWithConstWeakMember = MakeGarbageCollectedTrait::<GCedWithConstWeakMember>::call_g_ced_with_const_weak_member);

#[cfg(feature = "unittests")]
impl<const N: usize>
    CallWithHandleIsolate<
        *mut HeapHandle,
        *mut AllocationHandle,
        GCedWithInlinedArray<SimpleGCed<N>>,
        *mut HeapHandle,
        *mut AllocationHandle,
    > for MakeGarbageCollectedTrait<GCedWithInlinedArray<SimpleGCed<N>>>
where
    GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
{
    #[inline(always)]
    unsafe fn call(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_2: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray<SimpleGCed<N>> {
        MakeGarbageCollectedTrait::<GCedWithInlinedArray<SimpleGCed<N>>>::call_allocation_handle_heap_handle(
            handle, args, args_2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> as CallWithHandleIsolateObject<MinorGCTest, usize, usize, NestedInConstructionWithYoungRef, *mut MinorGCTest, usize, *mut usize>: call(handle: *mut AllocationHandle, args: *mut MinorGCTest, args_2: *mut usize, args_3: *mut usize) -> *mut NestedInConstructionWithYoungRef = MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef>::call_usize_nested_in_construction_with_young_ref);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> as CallWithHandleIsolate<*mut MinorGCTestRevisitNestedInConstructionObjectsTest, *mut i32, NestedInConstructionWithYoungRef, *mut MinorGCTestRevisitNestedInConstructionObjectsTest, i32>: call(handle: *mut AllocationHandle, args: *mut MinorGCTestRevisitNestedInConstructionObjectsTest, args_2: *mut i32) -> *mut NestedInConstructionWithYoungRef = MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef>::call_i32_minor);
#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<SubClass> as CallWithHandleIsolate<*mut AllocationHandle, *mut BasicPersistent<PointsBack, StrongPersistentPolicy>, SubClass, *mut AllocationHandle, *mut BasicPersistent<PointsBack, StrongPersistentPolicy>>: call(handle: *mut AllocationHandle, args: *mut AllocationHandle, args_2: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>) -> *mut SubClass = MakeGarbageCollectedTrait::<SubClass>::call_points_back);

#[cfg(not(feature = "libv8.so"))]
impl<U: Copy, V: Copy, W: Copy, T: Copy> CallWithHandleIsolateObject<U, V, W, T, *mut U, *mut V, *mut W>
    for MakeGarbageCollectedTrait<T>
where
    GCInfoTrait<T>: GcInfo,
    T: ConstructWithFd<U, V, W>,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut U, args_2: *mut V, args_3: *mut W) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_ref::<U, V, W>(handle, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor> as CallWithHandleIsolateObject<*mut Isolate, Local<Private>, UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, WrappedWithConservativeGCInCtor, *mut *mut Isolate, Local<Private>, UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure>: call(handle: *mut AllocationHandle, args: *mut *mut Isolate, args_2: *mut Local<Private>, args_3: *mut UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure) -> *mut WrappedWithConservativeGCInCtor = MakeGarbageCollectedTrait::<WrappedWithConservativeGCInCtor>::call_private);
#[cfg(feature = "testing")]
rt::forward!(MakeGarbageCollectedTrait<DevToolsSession> as CallWithHandleIsolateObject<i32, i32, shared_ptr<V8InspectorChannel>, DevToolsSession, *mut i32, *mut i32, shared_ptr<V8InspectorChannel>>: call(handle: *mut AllocationHandle, args: *mut i32, args_2: *mut i32, args_3: *mut shared_ptr<V8InspectorChannel>) -> *mut DevToolsSession = MakeGarbageCollectedTrait::<DevToolsSession>::call_i32_ref);

pub trait CallWithHandleIsolate<T, U, T_2, Args0, Args1>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: T, args_2: U) -> *mut T_2;
}

pub trait CallWithHandle<T, T_2, Args0, const N: i32>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: T) -> *mut T_2;
}

pub trait CallWithHandleIsolateObject<T, U, V, T_2, Args0, Args1, Args2>: Sized {
    unsafe fn call(handle: *mut AllocationHandle, args: Args0, args_2: *mut U, args_3: *mut V) -> *mut T_2;
}

#[cfg(not(feature = "libv8.so"))]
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

#[inline(always)]
pub unsafe fn make_garbage_collected_5<T: Copy, U: Copy, T_2: Copy, Args0: Copy, Args1: Copy>(
    handle: *mut AllocationHandle,
    args: T,
    args_2: U,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: CallWithHandleIsolate<T, U, T_2, Args0, Args1>,
{
    let object =
        <MakeGarbageCollectedTrait<T_2> as CallWithHandleIsolate<T, U, T_2, Args0, Args1>>::call(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_4<T: Copy, U: Copy, const N: usize>(
    handle: *mut AllocationHandle,
) -> *mut T
where
    U: Invoke<N>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_3::<U, N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_3<T: Copy, T_2: Copy, Args0: Copy, const N: i32>(
    handle: *mut AllocationHandle,
    args: T,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: CallWithHandle<T, T_2, Args0, N>,
{
    let object = <MakeGarbageCollectedTrait<T_2> as CallWithHandle<T, T_2, Args0, N>>::call(handle, args);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_4<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut T) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: ConstructWithAllocationHandle<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_2::<T>(handle, args);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_3<T: Copy, const N: i32>(handle: *mut AllocationHandle) -> *mut T
where
    AllocationDispatcher<T, N>: Invoke<0>,
    T: Construct,
{
    let object = MakeGarbageCollectedTrait::<T>::call_4::<N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle<T: Copy, U: Copy, const N: usize>(
    handle: *mut AllocationHandle,
) -> *mut T
where
    U: Invoke<N>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_2::<U, N>(handle);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_mutrtcvoid<T: Copy, T_2: Copy>(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_2: *mut *mut T,
) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: ConstructWithIsolate<T, *mut T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_ptr::<T>(handle, args, args_2);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_5<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: New_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_6(handle);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_ref<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut T) -> *mut T_2
where
    GCInfoTrait<T_2>: GcInfo,
    T_2: NewWithAllocationHandle<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_ref_2::<T>(handle, args);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_2<T: Copy, T_2: Copy, const N: i32>(
    handle: *mut AllocationHandle,
    args: *mut T,
) -> *mut T_2
where
    AllocationDispatcher<T_2, N>: Invoke<0>,
    T_2: ConstructWithObject<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle::<T, N>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_2<T: Copy, U: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    U: Invoke<0>,
    T: Construct_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_5::<U>(handle);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_move<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
    handle: *mut AllocationHandle,
    args: *mut Args0,
    args_2: *mut Args1,
) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>,
{
    let object = MakeGarbageCollectedTrait::<T>::call_move::<Args0, Args1, U>(handle, args, args_2);
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_6<T: Copy, U: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
    T: New,
    U: Call<T>,
{
    let object =
        MakeGarbageCollectedTrait::<T>::call::<AllocationDispatcher<T, { CanContainMixins::No as i32 }>, 0>(handle);
    <U as Call<T>>::call(object);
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
        MakeGarbageCollectedTrait::<InConstructionWithYoungRef<N>>::call_allocation_handle_ref::<T>(handle, args);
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
    args_2: *mut U,
    args_3: *mut V,
) -> *mut T_2
where
    MakeGarbageCollectedTrait<T_2>: CallWithHandleIsolateObject<T, U, V, T_2, *mut T, Args1, Args2>,
{
    let object =
        <MakeGarbageCollectedTrait<T_2> as CallWithHandleIsolateObject<T, U, V, T_2, *mut T, Args1, Args2>>::call(
            handle, args, args_2, args_3,
        );
    object
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn make_garbage_collected_fn<T: Copy>(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_2: *mut usize,
    args_3: *mut *mut shared_ptr<T>,
    args_4: Option<unsafe fn(*mut rt::c_void)>,
    args_5: *mut *mut Isolate,
    args_6: *mut shared_ptr<bool>,
) -> *mut CppGCManagedWrapper {
    let object = MakeGarbageCollectedTrait::<CppGCManagedWrapper>::call_usize_ref::<T>(
        handle, args, args_2, args_3, args_4, args_5, args_6,
    );
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_void(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_2: *mut ExternalPointerTag,
) -> *mut EmbedderDataSlotWrapper {
    let object = MakeGarbageCollectedTrait::<EmbedderDataSlotWrapper>::call_external_pointer_tag(handle, args, args_2);
    object
}

pub trait Call<T>: Sized {
    unsafe fn call(object: *mut T);
}

#[cfg(feature = "benchmarks")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ManagedGlobalWrappable>: make_garbage_collected(handle: Self) -> *mut ManagedGlobalWrappable = make_garbage_collected::<ManagedGlobalWrappable, AllocationDispatcher<ManagedGlobalWrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "benchmarks")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ManagedWrappableValue>: make_garbage_collected(handle: Self) -> *mut ManagedWrappableValue = make_garbage_collected::<ManagedWrappableValue, AllocationDispatcher<ManagedWrappableValue, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<TreeNode>: make_garbage_collected(handle: Self) -> *mut TreeNode = make_garbage_collected::<TreeNode, AllocationDispatcher<TreeNode, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cctest")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<TestGarbagedCollectedData>: make_garbage_collected(handle: Self) -> *mut TestGarbagedCollectedData = make_garbage_collected::<TestGarbagedCollectedData, AllocationDispatcher<TestGarbagedCollectedData, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "cctest")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<TestArrayBufferDetachCallbackWrappedWrapper>: make_garbage_collected(handle: Self) -> *mut TestArrayBufferDetachCallbackWrappedWrapper = make_garbage_collected::<TestArrayBufferDetachCallbackWrappedWrapper, AllocationDispatcher<TestArrayBufferDetachCallbackWrappedWrapper, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<Child>: make_garbage_collected(handle: Self) -> *mut Child = make_garbage_collected::<Child, AllocationDispatcher<Child, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<write_barrier_unittest::Child>: make_garbage_collected(handle: Self) -> *mut write_barrier_unittest::Child = make_garbage_collected::<write_barrier_unittest::Child, AllocationDispatcher<write_barrier_unittest::Child, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<CompactableGCed>: make_garbage_collected(handle: Self) -> *mut CompactableGCed = make_garbage_collected::<CompactableGCed, AllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>, { CompactableCustomSpace::SPACE_INDEX }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<DerivedGCed>: make_garbage_collected(handle: Self) -> *mut DerivedGCed = make_garbage_collected::<DerivedGCed, AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<persistent_family_unittest::DerivedGCed>: make_garbage_collected(handle: Self) -> *mut persistent_family_unittest::DerivedGCed = make_garbage_collected::<persistent_family_unittest::DerivedGCed, AllocationDispatcher<persistent_family_unittest::DerivedGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<NormalFinalizable>: make_garbage_collected(handle: Self) -> *mut NormalFinalizable = make_garbage_collected::<NormalFinalizable, AllocationDispatcher<NormalFinalizable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<1>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<1> = make_garbage_collected::<sweeper_unittest::GCed<1>, AllocationDispatcher<sweeper_unittest::GCed<1>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<1>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<1> = make_garbage_collected::<heap_page_unittest::GCed<1>, AllocationDispatcher<heap_page_unittest::GCed<1>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<32>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<32> = make_garbage_collected::<sweeper_unittest::GCed<32>, AllocationDispatcher<sweeper_unittest::GCed<32>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<32>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<32> = make_garbage_collected::<heap_page_unittest::GCed<32>, AllocationDispatcher<heap_page_unittest::GCed<32>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<64>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<64> = make_garbage_collected::<heap_page_unittest::GCed<64>, AllocationDispatcher<heap_page_unittest::GCed<64>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<64>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<64> = make_garbage_collected::<sweeper_unittest::GCed<64>, AllocationDispatcher<sweeper_unittest::GCed<64>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<8>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<8> = make_garbage_collected::<heap_page_unittest::GCed<8>, AllocationDispatcher<heap_page_unittest::GCed<8>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<8>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<8> = make_garbage_collected::<sweeper_unittest::GCed<8>, AllocationDispatcher<sweeper_unittest::GCed<8>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<visitor_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut visitor_unittest::GCed = make_garbage_collected::<visitor_unittest::GCed, AllocationDispatcher<visitor_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<persistent_family_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut persistent_family_unittest::GCed = make_garbage_collected::<persistent_family_unittest::GCed, AllocationDispatcher<persistent_family_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<write_barrier_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut write_barrier_unittest::GCed = make_garbage_collected::<write_barrier_unittest::GCed, AllocationDispatcher<write_barrier_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<marker_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut marker_unittest::GCed = make_garbage_collected::<marker_unittest::GCed, AllocationDispatcher<marker_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<marking_verifier_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut marking_verifier_unittest::GCed = make_garbage_collected::<marking_verifier_unittest::GCed, AllocationDispatcher<marking_verifier_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<garbage_collected_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut garbage_collected_unittest::GCed = make_garbage_collected::<garbage_collected_unittest::GCed, AllocationDispatcher<garbage_collected_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<member_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut member_unittest::GCed = make_garbage_collected::<member_unittest::GCed, AllocationDispatcher<member_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<cross_thread_persistent_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut cross_thread_persistent_unittest::GCed = make_garbage_collected::<cross_thread_persistent_unittest::GCed, AllocationDispatcher<cross_thread_persistent_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<concurrent_marking_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut concurrent_marking_unittest::GCed = make_garbage_collected::<concurrent_marking_unittest::GCed, AllocationDispatcher<concurrent_marking_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);

#[cfg(feature = "unittests")]
impl<T: Copy> MakeGarbageCollected<GCedHolder<T>> for *mut AllocationHandle
where
    GCInfoTrait<GCedHolder<T>>: GcInfo,
{
    #[inline(always)]
    unsafe fn make_garbage_collected(handle: Self) -> *mut GCedHolder<T> {
        make_garbage_collected::<GCedHolder<T>, AllocationDispatcher<GCedHolder<T>, { CanContainMixins::No as i32 }>, 0>(
            handle,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedMixinApplication>: make_garbage_collected(handle: Self) -> *mut GCedMixinApplication = make_garbage_collected::<GCedMixinApplication, AllocationDispatcher<GCedMixinApplication, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithComposite>: make_garbage_collected(handle: Self) -> *mut GCedWithComposite = make_garbage_collected::<GCedWithComposite, AllocationDispatcher<GCedWithComposite, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithCompositeWithVtable>: make_garbage_collected(handle: Self) -> *mut GCedWithCompositeWithVtable = make_garbage_collected::<GCedWithCompositeWithVtable, AllocationDispatcher<GCedWithCompositeWithVtable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut GCedWithMixin = make_garbage_collected::<GCedWithMixin, AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<concurrent_marking_unittest::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut concurrent_marking_unittest::GCedWithMixin = make_garbage_collected::<concurrent_marking_unittest::GCedWithMixin, AllocationDispatcher<concurrent_marking_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<garbage_collected_unittest::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut garbage_collected_unittest::GCedWithMixin = make_garbage_collected::<garbage_collected_unittest::GCedWithMixin, AllocationDispatcher<garbage_collected_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<object_size_trait_unittest::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut object_size_trait_unittest::GCedWithMixin = make_garbage_collected::<object_size_trait_unittest::GCedWithMixin, AllocationDispatcher<object_size_trait_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<trace_perf::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut trace_perf::GCedWithMixin = make_garbage_collected::<trace_perf::GCedWithMixin, AllocationDispatcher<trace_perf::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ephemeron_pair_unittest::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut ephemeron_pair_unittest::GCedWithMixin = make_garbage_collected::<ephemeron_pair_unittest::GCedWithMixin, AllocationDispatcher<ephemeron_pair_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMultipleComposite>: make_garbage_collected(handle: Self) -> *mut GCedWithMultipleComposite = make_garbage_collected::<GCedWithMultipleComposite, AllocationDispatcher<GCedWithMultipleComposite, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMultipleMember<CompressedPointer>>: make_garbage_collected(handle: Self) -> *mut GCedWithMultipleMember<CompressedPointer> = make_garbage_collected::<GCedWithMultipleMember<CompressedPointer>, AllocationDispatcher<GCedWithMultipleMember<CompressedPointer>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<Holder>: make_garbage_collected(handle: Self) -> *mut Holder = make_garbage_collected::<Holder, AllocationDispatcher<Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<marker_unittest::Holder>: make_garbage_collected(handle: Self) -> *mut marker_unittest::Holder = make_garbage_collected::<marker_unittest::Holder, AllocationDispatcher<marker_unittest::Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::Holder>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::Holder = make_garbage_collected::<sweeper_unittest::Holder, AllocationDispatcher<sweeper_unittest::Holder, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<MixinInstanceWithoutTrace>: make_garbage_collected(handle: Self) -> *mut MixinInstanceWithoutTrace = make_garbage_collected::<MixinInstanceWithoutTrace, AllocationDispatcher<MixinInstanceWithoutTrace, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<NoName>: make_garbage_collected(handle: Self) -> *mut NoName = make_garbage_collected::<NoName, AllocationDispatcher<NoName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<NormalNonFinalizable>: make_garbage_collected(handle: Self) -> *mut NormalNonFinalizable = make_garbage_collected::<NormalNonFinalizable, AllocationDispatcher<NormalNonFinalizable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<NonTraceableGCed>: make_garbage_collected(handle: Self) -> *mut NonTraceableGCed = make_garbage_collected::<NonTraceableGCed, AllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<OtherNoName>: make_garbage_collected(handle: Self) -> *mut OtherNoName = make_garbage_collected::<OtherNoName, AllocationDispatcher<OtherNoName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ParentWithMixinPointer>: make_garbage_collected(handle: Self) -> *mut ParentWithMixinPointer = make_garbage_collected::<ParentWithMixinPointer, AllocationDispatcher<ParentWithMixinPointer, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<PointsBack>: make_garbage_collected(handle: Self) -> *mut PointsBack = make_garbage_collected::<PointsBack, AllocationDispatcher<PointsBack, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<SimpleGCed<16>>: make_garbage_collected(handle: Self) -> *mut SimpleGCed<16> = make_garbage_collected::<SimpleGCed<16>, AllocationDispatcher<SimpleGCed<16>, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<Small>: make_garbage_collected(handle: Self) -> *mut Small = make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<TraceCounter>: make_garbage_collected(handle: Self) -> *mut TraceCounter = make_garbage_collected::<TraceCounter, AllocationDispatcher<TraceCounter, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<TraceableGCed>: make_garbage_collected(handle: Self) -> *mut TraceableGCed = make_garbage_collected::<TraceableGCed, AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ConsoleImpl>: make_garbage_collected(handle: Self) -> *mut ConsoleImpl = make_garbage_collected::<ConsoleImpl, AllocationDispatcher<ConsoleImpl, { CanContainMixins::Yes as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<BaseWithoutName>: make_garbage_collected(handle: Self) -> *mut BaseWithoutName = make_garbage_collected::<BaseWithoutName, AllocationDispatcher<BaseWithoutName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ExternalDataWithJSRef>: make_garbage_collected(handle: Self) -> *mut ExternalDataWithJSRef = make_garbage_collected::<ExternalDataWithJSRef, AllocationDispatcher<ExternalDataWithJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<unified_heap_snapshot_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut unified_heap_snapshot_unittest::GCed = make_garbage_collected::<unified_heap_snapshot_unittest::GCed, AllocationDispatcher<unified_heap_snapshot_unittest::GCed, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithCppHeapExternalJSRef>: make_garbage_collected(handle: Self) -> *mut GCedWithCppHeapExternalJSRef = make_garbage_collected::<GCedWithCppHeapExternalJSRef, AllocationDispatcher<GCedWithCppHeapExternalJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithDynamicName>: make_garbage_collected(handle: Self) -> *mut GCedWithDynamicName = make_garbage_collected::<GCedWithDynamicName, AllocationDispatcher<GCedWithDynamicName, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithHeapRef>: make_garbage_collected(handle: Self) -> *mut GCedWithHeapRef = make_garbage_collected::<GCedWithHeapRef, AllocationDispatcher<GCedWithHeapRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithJSRef>: make_garbage_collected(handle: Self) -> *mut GCedWithJSRef = make_garbage_collected::<GCedWithJSRef, AllocationDispatcher<GCedWithJSRef, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithTracedReference>: make_garbage_collected(handle: Self) -> *mut GCedWithTracedReference = make_garbage_collected::<GCedWithTracedReference, AllocationDispatcher<GCedWithTracedReference, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<Wrappable>: make_garbage_collected(handle: Self) -> *mut Wrappable = make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<young_unified_heap_unittest::Wrappable>: make_garbage_collected(handle: Self) -> *mut young_unified_heap_unittest::Wrappable = make_garbage_collected::<young_unified_heap_unittest::Wrappable, AllocationDispatcher<young_unified_heap_unittest::Wrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<unified_heap_snapshot_unittest::CompactableGCed>: make_garbage_collected(handle: Self) -> *mut unified_heap_snapshot_unittest::CompactableGCed = make_garbage_collected::<unified_heap_snapshot_unittest::CompactableGCed, AllocationDispatcher_2<unified_heap_snapshot_unittest::CompactableGCed, unified_heap_snapshot_unittest::CompactableCustomSpace>, { unified_heap_snapshot_unittest::CompactableCustomSpace::SPACE_INDEX }>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ExternalStringResourceWrapper>: make_garbage_collected(handle: Self) -> *mut ExternalStringResourceWrapper = make_garbage_collected::<ExternalStringResourceWrapper, AllocationDispatcher<ExternalStringResourceWrapper, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<DummyWrappable>: make_garbage_collected(handle: Self) -> *mut DummyWrappable = make_garbage_collected::<DummyWrappable, AllocationDispatcher<DummyWrappable, { CanContainMixins::No as i32 }>, 0>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<CheckGCedWithMixinInConstructionBeforeInitializerList>: make_garbage_collected(handle: Self) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList = make_garbage_collected_allocation_handle_3::<CheckGCedWithMixinInConstructionBeforeInitializerList, { CanContainMixins::Yes as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<CheckObjectInConstructionBeforeInitializerList>: make_garbage_collected(handle: Self) -> *mut CheckObjectInConstructionBeforeInitializerList = make_garbage_collected_allocation_handle_3::<CheckObjectInConstructionBeforeInitializerList, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<LargeFinalizable>: make_garbage_collected(handle: Self) -> *mut LargeFinalizable = make_garbage_collected_allocation_handle_3::<LargeFinalizable, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<prefinalizer_unittest::GCed>: make_garbage_collected(handle: Self) -> *mut prefinalizer_unittest::GCed = make_garbage_collected_allocation_handle_3::<prefinalizer_unittest::GCed, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMembers>: make_garbage_collected(handle: Self) -> *mut GCedWithMembers = make_garbage_collected_allocation_handle_3::<GCedWithMembers, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<prefinalizer_unittest::GCedWithMixin>: make_garbage_collected(handle: Self) -> *mut prefinalizer_unittest::GCedWithMixin = make_garbage_collected_allocation_handle_3::<prefinalizer_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMixins>: make_garbage_collected(handle: Self) -> *mut GCedWithMixins = make_garbage_collected_allocation_handle_3::<GCedWithMixins, { CanContainMixins::Yes as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedWithMultipleMember<RawPointer>>: make_garbage_collected(handle: Self) -> *mut GCedWithMultipleMember<RawPointer> = make_garbage_collected_allocation_handle_3::<GCedWithMultipleMember<RawPointer>, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<HeapAllocatedArray>: make_garbage_collected(handle: Self) -> *mut HeapAllocatedArray = make_garbage_collected_allocation_handle_3::<HeapAllocatedArray, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<LargeObjectCheckingPayloadForZeroMemory>: make_garbage_collected(handle: Self) -> *mut LargeObjectCheckingPayloadForZeroMemory = make_garbage_collected_allocation_handle_3::<LargeObjectCheckingPayloadForZeroMemory, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<GCedInherited>: make_garbage_collected(handle: Self) -> *mut GCedInherited = make_garbage_collected_allocation_handle_3::<GCedInherited, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<EphemeronContainerBacking>: make_garbage_collected(handle: Self) -> *mut EphemeronContainerBacking = make_garbage_collected_allocation_handle_3::<EphemeronContainerBacking, { CanContainMixins::No as i32 }>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<MicrotaskQueue>: make_garbage_collected(handle: Self) -> *mut MicrotaskQueue = make_garbage_collected_allocation_handle_3::<MicrotaskQueue, { CanContainMixins::No as i32 }>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<128>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<128> = make_garbage_collected_allocation_handle_2::<heap_page_unittest::GCed<128>, AllocationDispatcher<heap_page_unittest::GCed<128>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<128>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<128> = make_garbage_collected_allocation_handle_2::<sweeper_unittest::GCed<128>, AllocationDispatcher<sweeper_unittest::GCed<128>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<heap_page_unittest::GCed<131072>>: make_garbage_collected(handle: Self) -> *mut heap_page_unittest::GCed<131072> = make_garbage_collected_allocation_handle_2::<heap_page_unittest::GCed<131072>, AllocationDispatcher<heap_page_unittest::GCed<131072>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<131072>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<131072> = make_garbage_collected_allocation_handle_2::<sweeper_unittest::GCed<131072>, AllocationDispatcher<sweeper_unittest::GCed<131072>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<240>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<240> = make_garbage_collected_allocation_handle_2::<sweeper_unittest::GCed<240>, AllocationDispatcher<sweeper_unittest::GCed<240>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<sweeper_unittest::GCed<256>>: make_garbage_collected(handle: Self) -> *mut sweeper_unittest::GCed<256> = make_garbage_collected_allocation_handle_2::<sweeper_unittest::GCed<256>, AllocationDispatcher<sweeper_unittest::GCed<256>, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<LargeDoubleWordAligned>: make_garbage_collected(handle: Self) -> *mut LargeDoubleWordAligned = make_garbage_collected_allocation_handle_2::<LargeDoubleWordAligned, AllocationDispatcherVoid<LargeDoubleWordAligned>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<LargeNonFinalizable>: make_garbage_collected(handle: Self) -> *mut LargeNonFinalizable = make_garbage_collected_allocation_handle_2::<LargeNonFinalizable, AllocationDispatcher<LargeNonFinalizable, { CanContainMixins::No as i32 }>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut AllocationHandle as MakeGarbageCollected<Large>: make_garbage_collected(handle: Self) -> *mut Large = make_garbage_collected_allocation_handle_2::<Large, AllocationDispatcher<Large, { CanContainMixins::No as i32 }>>);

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
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut T
where
    GCInfoTrait<T>: GcInfo,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes(handle, additional_bytes);
    object
}

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/allocation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
