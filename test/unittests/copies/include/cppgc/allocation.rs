// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AdditionalBytes, AllocationDispatcher, AllocationDispatcherVoid, AllocationDispatcher_2, CanContainMixins,
    MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase, MakeGarbageCollectedTraitInternal,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::member_storage::RawPointer;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{Object, Private};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, marker_unittest, marking_verifier_unittest, prefinalizer_unittest,
    write_barrier_unittest,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    CallbackInCtor, CompactableCustomSpaceForSampler,
    CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure, HeapAllocatedArray,
    LargeDoubleWordAligned, LargeObjectCheckingPayloadForZeroMemory, MovableSampledGCed, MovableSampledHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure, GCedWithCallback, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{LargeFinalizable, LargeNonFinalizable};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{CustomGCedWithDoubleWordAlignment, CustomSpace1};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
    EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure, GCed, GCedWithMixin, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, RegisterInConstructionObjectClosure};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure,
    MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure, GCedWithDestructor,
    GCedWithInConstructionCallbackWithMember,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    Large, MinorGCTest, MinorGCTestRevisitNestedInConstructionObjectsTest, NestedInConstructionWithYoungRef,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::ClassWithName;
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::AllocatingFinalizer;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SuperClass};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray;
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    CompactableHolder, EphemeronContainer, EphemeronContainerBacking, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject,
    UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use rt::{Place as _, Ptr, Text as _};

/// Dispatch based on compile-time information.
///
/// Default implementation is for a custom space with >`kDefaultAlignment` byte
/// alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationDispatcherCustomSpace1 {
    pub _empty: u8,
}

impl AllocationDispatcherCustomSpace1 {
    #[inline]
    pub unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t_with_space_index(
            handle,
            size,
            16,
            GCInfoTrait::<CustomGCedWithDoubleWordAlignment>::index(),
            CustomSpaceIndex::new(CustomSpace1::SPACE_INDEX),
        )
    }
}

impl AllocationDispatcher<Cloner, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke_weak_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<Cloner>::index_weak_persistent())
    }

    #[inline]
    pub unsafe fn invoke_cross_thread_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        MakeGarbageCollectedTraitInternal::allocate(
            handle,
            size,
            GCInfoTrait::<Cloner>::index_cross_thread_persistent(),
        )
    }

    #[inline]
    pub unsafe fn invoke_weak_cross_thread_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        MakeGarbageCollectedTraitInternal::allocate(
            handle,
            size,
            GCInfoTrait::<Cloner>::index_weak_cross_thread_persistent(),
        )
    }
}

impl AllocationDispatcher_2<MovableSampledGCed, CompactableCustomSpaceForSampler> {
    #[inline]
    pub unsafe fn invoke_movable_sampled_g_ced(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            GCInfoTrait::<MovableSampledGCed>::index(),
            CompactableCustomSpaceForSampler::SPACE_INDEX,
        )
    }
}

impl MakeGarbageCollectedTraitBase<MovableSampledGCed> {
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn allocate_allocation_handle(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher_2::<MovableSampledGCed, CompactableCustomSpaceForSampler>::invoke_movable_sampled_g_ced(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<Cloner> {
    #[inline(always)]
    pub unsafe fn allocate_weak_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_weak_persistent(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_cross_thread_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_cross_thread_persistent(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_weak_cross_thread_persistent(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_weak_cross_thread_persistent(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTrait<MovableSampledGCed> {
    #[inline]
    pub unsafe fn call_movable_sampled_g_ced(handle: Ptr<AllocationHandle>) -> Ptr<MovableSampledGCed> {
        let memory = MakeGarbageCollectedTraitBase::<MovableSampledGCed>::allocate_allocation_handle(
            handle,
            size_of::<MovableSampledGCed>(),
        );
        let object = rt::new_at(memory.cast::<MovableSampledGCed>(), MovableSampledGCed::new());
        MakeGarbageCollectedTraitBase::<MovableSampledGCed>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<MovableSampledHolder> {
    #[inline]
    pub unsafe fn call_allocation_handle_movable_sampled_holder(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<MovableSampledHolder> {
        let memory = MakeGarbageCollectedTraitBase::<MovableSampledHolder>::allocate::<
            AllocationDispatcher<MovableSampledHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<MovableSampledHolder>());
        let object = memory.cast::<MovableSampledHolder>();
        object.construct(args);
        MakeGarbageCollectedTraitBase::<MovableSampledHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn call_allocation_handle_allocating_finalizer(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<AllocatingFinalizer> {
        let memory = MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::allocate::<
            AllocationDispatcher<AllocatingFinalizer, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<AllocatingFinalizer>());
        let object = rt::new_at(memory.cast::<AllocatingFinalizer>(), AllocatingFinalizer::new(args));
        MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CallbackInCtor> {
    #[inline]
    pub unsafe fn call_test_body_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure>,
    ) -> Ptr<CallbackInCtor> {
        let memory = MakeGarbageCollectedTraitBase::<CallbackInCtor>::allocate::<
            AllocationDispatcher<CallbackInCtor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CallbackInCtor>());
        let object = memory.cast::<CallbackInCtor>();
        _ = CallbackInCtor::new(*args);
        MakeGarbageCollectedTraitBase::<CallbackInCtor>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn call_check_g_ced_with_mixin_in_construction_before_initializer_list(
        handle: Ptr<AllocationHandle>,
    ) -> Ptr<CheckGCedWithMixinInConstructionBeforeInitializerList> {
        let memory = MakeGarbageCollectedTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::allocate::<
            AllocationDispatcher<
                CheckGCedWithMixinInConstructionBeforeInitializerList,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(handle, size_of::<CheckGCedWithMixinInConstructionBeforeInitializerList>());
        let object = memory.cast::<CheckGCedWithMixinInConstructionBeforeInitializerList>();
        object.construct();
        MakeGarbageCollectedTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn call_check_object_in_construction_before_initializer_list(
        handle: Ptr<AllocationHandle>,
    ) -> Ptr<CheckObjectInConstructionBeforeInitializerList> {
        let memory = MakeGarbageCollectedTraitBase::<CheckObjectInConstructionBeforeInitializerList>::allocate::<
            AllocationDispatcher<CheckObjectInConstructionBeforeInitializerList, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CheckObjectInConstructionBeforeInitializerList>());
        let object = memory.cast::<CheckObjectInConstructionBeforeInitializerList>();
        object.construct();
        MakeGarbageCollectedTraitBase::<CheckObjectInConstructionBeforeInitializerList>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<ClassWithName> {
    #[inline]
    pub unsafe fn call_i8_class_with_name(handle: Ptr<AllocationHandle>, args: Ptr<[i8; 11]>) -> Ptr<ClassWithName> {
        let memory = MakeGarbageCollectedTraitBase::<ClassWithName>::allocate::<
            AllocationDispatcher<ClassWithName, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ClassWithName>());
        let object = rt::new_at(memory.cast::<ClassWithName>(), ClassWithName::new(args.cast()));
        MakeGarbageCollectedTraitBase::<ClassWithName>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<Cloner> {
    #[inline]
    pub unsafe fn call_allocation_handle_i32_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<i32>,
    ) -> Ptr<Cloner> {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate::<
            AllocationDispatcher<Cloner, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_usize_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<usize>,
    ) -> Ptr<Cloner> {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate::<
            AllocationDispatcher<Cloner, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_i32_weak_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<i32>,
    ) -> Ptr<Cloner> {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_usize_weak_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<usize>,
    ) -> Ptr<Cloner> {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_i32_cross_thread_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<i32>,
    ) -> Ptr<Cloner> {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_usize_cross_thread_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<usize>,
    ) -> Ptr<Cloner> {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_i32_weak_cross_thread_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<i32>,
    ) -> Ptr<Cloner> {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_usize_weak_cross_thread_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<usize>,
    ) -> Ptr<Cloner> {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory.cast::<Cloner>(), Cloner::new(args, *args_2));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolder> {
    #[inline]
    pub unsafe fn call_g_ced_ref_g_ced_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCed>>,
        args_2: Ptr<Ptr<GCed>>,
    ) -> Ptr<EphemeronHolder> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::allocate::<
            AllocationDispatcher<EphemeronHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolder>());
        let object = memory.cast::<EphemeronHolder>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_g_ced_ref_ptrrtcvoid(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCed>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) -> Ptr<EphemeronHolder> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::allocate::<
            AllocationDispatcher<EphemeronHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolder>());
        let object = memory.cast::<EphemeronHolder>();
        object.construct(*args, Ptr::null());
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_ptrrtcvoid(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<rt::c_void>>,
        args_2: Ptr<Ptr<GCed>>,
    ) -> Ptr<EphemeronHolder> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::allocate::<
            AllocationDispatcher<EphemeronHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolder>());
        let object = memory.cast::<EphemeronHolder>();
        object.construct(Ptr::null(), *args_2);
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn call_key_with_callback(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<KeyWithCallback>>,
        args_2: Ptr<Ptr<GCed>>,
    ) -> Ptr<EphemeronHolderForKeyWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::allocate::<
            AllocationDispatcher<EphemeronHolderForKeyWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolderForKeyWithCallback>());
        let object = memory.cast::<EphemeronHolderForKeyWithCallback>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn call_g_ced_with_mixin_ref_g_ced_with_mixin(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCedWithMixin>>,
        args_2: Ptr<Ptr<GCedWithMixin>>,
    ) -> Ptr<EphemeronHolderWithMixins> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::allocate::<
            AllocationDispatcher<EphemeronHolderWithMixins, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolderWithMixins>());
        let object = memory.cast::<EphemeronHolderWithMixins>();
        object.construct(
            if (*args).is_null() { Ptr::null() } else { (*args).base_mixin.p() },
            if (*args_2).is_null() { Ptr::null() } else { (*args_2).base_mixin.p() },
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_g_ced_with_mixin_ref_ptrrtcvoid(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCedWithMixin>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) -> Ptr<EphemeronHolderWithMixins> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::allocate::<
            AllocationDispatcher<EphemeronHolderWithMixins, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolderWithMixins>());
        let object = memory.cast::<EphemeronHolderWithMixins>();
        object.construct(if (*args).is_null() { Ptr::null() } else { (*args).base_mixin.p() }, Ptr::null());
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn call_heap_ref(handle: Ptr<AllocationHandle>, args: Ptr<Heap>) -> Ptr<ExpectAtomicPause> {
        let memory = MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::allocate::<
            AllocationDispatcher<ExpectAtomicPause, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ExpectAtomicPause>());
        let object = memory.cast::<ExpectAtomicPause>();
        object.construct(args.base_heap_handle.p());
        MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<LargeFinalizable> {
    #[inline]
    pub unsafe fn call_large_finalizable(handle: Ptr<AllocationHandle>) -> Ptr<LargeFinalizable> {
        let memory = MakeGarbageCollectedTraitBase::<LargeFinalizable>::allocate::<
            AllocationDispatcher<LargeFinalizable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LargeFinalizable>());
        let object = memory.cast::<LargeFinalizable>();
        object.construct();
        MakeGarbageCollectedTraitBase::<LargeFinalizable>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn call_g_ced(handle: Ptr<AllocationHandle>) -> Ptr<prefinalizer_unittest::GCed> {
        let memory = MakeGarbageCollectedTraitBase::<prefinalizer_unittest::GCed>::allocate::<
            AllocationDispatcher<prefinalizer_unittest::GCed, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<prefinalizer_unittest::GCed>());
        let object = memory.cast::<prefinalizer_unittest::GCed>();
        object.construct();
        MakeGarbageCollectedTraitBase::<prefinalizer_unittest::GCed>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn call_g_ced_ref_g_ced(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<write_barrier_unittest::GCed>>,
    ) -> Ptr<write_barrier_unittest::GCed> {
        let memory = MakeGarbageCollectedTraitBase::<write_barrier_unittest::GCed>::allocate::<
            AllocationDispatcher<write_barrier_unittest::GCed, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<write_barrier_unittest::GCed>());
        let object = memory.cast::<write_barrier_unittest::GCed>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<write_barrier_unittest::GCed>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn call_heap_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Heap>,
    ) -> Ptr<GCedExpectSweepingOnOwningThread> {
        let memory = MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::allocate::<
            AllocationDispatcher<GCedExpectSweepingOnOwningThread, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedExpectSweepingOnOwningThread>());
        let object = rt::new_at(
            memory.cast::<GCedExpectSweepingOnOwningThread>(),
            GCedExpectSweepingOnOwningThread::new(args.base_heap_handle.p()),
        );
        MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure>,
    ) -> Ptr<GCedWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCallback>::allocate::<
            AllocationDispatcher<GCedWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithCallback>());
        let object = memory.cast::<GCedWithCallback>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<GCedWithCallback>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn call_register_in_construction_object_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<RegisterInConstructionObjectClosure>,
        args_2: Ptr<Ptr<marker_unittest::GCed>>,
    ) -> Ptr<marker_unittest::GCedWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<marker_unittest::GCedWithCallback>::allocate::<
            AllocationDispatcher<marker_unittest::GCedWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<marker_unittest::GCedWithCallback>());
        let object = memory.cast::<marker_unittest::GCedWithCallback>();
        object.construct_register_in_construction_object_closure(*args, *args_2);
        MakeGarbageCollectedTraitBase::<marker_unittest::GCedWithCallback>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<marking_verifier_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure>,
    ) -> Ptr<marking_verifier_unittest::GCedWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<marking_verifier_unittest::GCedWithCallback>::allocate::<
            AllocationDispatcher<marking_verifier_unittest::GCedWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<marking_verifier_unittest::GCedWithCallback>());
        let object = memory.cast::<marking_verifier_unittest::GCedWithCallback>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<marking_verifier_unittest::GCedWithCallback>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn call_g_ced_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<marking_verifier_unittest::GCed>>,
        args_2: Ptr<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure>,
    ) -> Ptr<GCedWithCallbackAndChild> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCallbackAndChild>::allocate::<
            AllocationDispatcher<GCedWithCallbackAndChild, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithCallbackAndChild>());
        let object = memory.cast::<GCedWithCallbackAndChild>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<GCedWithCallbackAndChild>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn call_g_ced_with_members_basic_persistent(
        handle: Ptr<AllocationHandle>,
        args: Ptr<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>,
    ) -> Ptr<GCedWithConstWeakMember> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::allocate::<
            AllocationDispatcher<GCedWithConstWeakMember, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithConstWeakMember>());
        let object = memory.cast::<GCedWithConstWeakMember>();
        object.construct(args.to_ptr());
        MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn call_g_ced_with_destructor(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithDestructor> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithDestructor>::allocate::<
            AllocationDispatcher<GCedWithDestructor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithDestructor>());
        let object = rt::new_at(memory.cast::<GCedWithDestructor>(), GCedWithDestructor::new(false));
        MakeGarbageCollectedTraitBase::<GCedWithDestructor>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn call_test_body_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure>,
    ) -> Ptr<GCedWithInConstructionCallbackWithMember> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallbackWithMember>::allocate::<
            AllocationDispatcher<GCedWithInConstructionCallbackWithMember, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithInConstructionCallbackWithMember>());
        let object = memory.cast::<GCedWithInConstructionCallbackWithMember>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallbackWithMember>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn call_g_ced_ref_g_ced_with_inlined_array(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<write_barrier_unittest::GCed>>,
    ) -> Ptr<GCedWithInlinedArray> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInlinedArray>::allocate::<
            AllocationDispatcher<GCedWithInlinedArray, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithInlinedArray>());
        let object = memory.cast::<GCedWithInlinedArray>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<GCedWithInlinedArray>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMembers> {
    #[inline]
    pub unsafe fn call_g_ced_with_members(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMembers> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::allocate::<
            AllocationDispatcher<GCedWithMembers, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithMembers>());
        let object = memory.cast::<GCedWithMembers>();
        object.construct();
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_g_ced_with_members_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCedWithMembers>>,
        args_2: Ptr<Ptr<GCedWithMembers>>,
    ) -> Ptr<GCedWithMembers> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::allocate::<
            AllocationDispatcher<GCedWithMembers, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithMembers>());
        let object = memory.cast::<GCedWithMembers>();
        object.construct_with_strong(*args, *args_2);
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_ptrrtcvoid(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<rt::c_void>>,
        args_2: Ptr<Ptr<GCedWithMembers>>,
    ) -> Ptr<GCedWithMembers> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::allocate::<
            AllocationDispatcher<GCedWithMembers, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithMembers>());
        let object = memory.cast::<GCedWithMembers>();
        object.construct_with_strong(Ptr::null(), *args_2);
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn call_g_ced_with_mixin(handle: Ptr<AllocationHandle>) -> Ptr<prefinalizer_unittest::GCedWithMixin> {
        let memory = MakeGarbageCollectedTraitBase::<prefinalizer_unittest::GCedWithMixin>::allocate::<
            AllocationDispatcher<prefinalizer_unittest::GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle, size_of::<prefinalizer_unittest::GCedWithMixin>());
        let object = memory.cast::<prefinalizer_unittest::GCedWithMixin>();
        object.construct();
        MakeGarbageCollectedTraitBase::<prefinalizer_unittest::GCedWithMixin>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixins> {
    #[inline]
    pub unsafe fn call_g_ced_with_mixins(handle: Ptr<AllocationHandle>) -> Ptr<GCedWithMixins> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixins>::allocate::<
            AllocationDispatcher<GCedWithMixins, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle, size_of::<GCedWithMixins>());
        let object = memory.cast::<GCedWithMixins>();
        object.construct();
        MakeGarbageCollectedTraitBase::<GCedWithMixins>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn call_usize(
        handle: Ptr<AllocationHandle>,
        args: Ptr<usize>,
    ) -> Ptr<GCedWithMultipleCompositeUninitializedVtable> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::allocate::<
            AllocationDispatcher<GCedWithMultipleCompositeUninitializedVtable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithMultipleCompositeUninitializedVtable>());
        let object = memory.cast::<GCedWithMultipleCompositeUninitializedVtable>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn call_g_ced_with_multiple_member(
        handle: Ptr<AllocationHandle>,
    ) -> Ptr<GCedWithMultipleMember<RawPointer>> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<RawPointer>>::allocate::<
            AllocationDispatcher<GCedWithMultipleMember<RawPointer>, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithMultipleMember<RawPointer>>());
        let object = memory.cast::<GCedWithMultipleMember<RawPointer>>();
        object.construct();
        MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<RawPointer>>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<HeapAllocatedArray> {
    #[inline]
    pub unsafe fn call_heap_allocated_array(handle: Ptr<AllocationHandle>) -> Ptr<HeapAllocatedArray> {
        let memory = MakeGarbageCollectedTraitBase::<HeapAllocatedArray>::allocate::<
            AllocationDispatcher<HeapAllocatedArray, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<HeapAllocatedArray>());
        let object = memory.cast::<HeapAllocatedArray>();
        object.construct();
        MakeGarbageCollectedTraitBase::<HeapAllocatedArray>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<KeyWithCallback> {
    #[inline]
    pub unsafe fn call_test_body_closure(
        handle: Ptr<AllocationHandle>,
        args: Ptr<EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure>,
    ) -> Ptr<KeyWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<KeyWithCallback>::allocate::<
            AllocationDispatcher<KeyWithCallback, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<KeyWithCallback>());
        let object = memory.cast::<KeyWithCallback>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<KeyWithCallback>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn call_large_double_word_aligned(handle: Ptr<AllocationHandle>) -> Ptr<LargeDoubleWordAligned> {
        let memory = MakeGarbageCollectedTraitBase::<LargeDoubleWordAligned>::allocate::<
            AllocationDispatcherVoid<LargeDoubleWordAligned>,
            0,
        >(handle, size_of::<LargeDoubleWordAligned>());
        let object = memory.cast::<LargeDoubleWordAligned>();
        *object.m() = rt::zeroed!(LargeDoubleWordAligned);
        object.construct();
        MakeGarbageCollectedTraitBase::<LargeDoubleWordAligned>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn call_large_object_checking_payload_for_zero_memory(
        handle: Ptr<AllocationHandle>,
    ) -> Ptr<LargeObjectCheckingPayloadForZeroMemory> {
        let memory = MakeGarbageCollectedTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::allocate::<
            AllocationDispatcher<LargeObjectCheckingPayloadForZeroMemory, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LargeObjectCheckingPayloadForZeroMemory>());
        let object = memory.cast::<LargeObjectCheckingPayloadForZeroMemory>();
        object.construct();
        MakeGarbageCollectedTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn call_heap_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<heap::Heap>>,
    ) -> Ptr<LargeObjectGCDuringCtor> {
        let memory = MakeGarbageCollectedTraitBase::<LargeObjectGCDuringCtor>::allocate::<
            AllocationDispatcher<LargeObjectGCDuringCtor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LargeObjectGCDuringCtor>());
        let object = memory.cast::<LargeObjectGCDuringCtor>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<LargeObjectGCDuringCtor>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<LinkedNode> {
    #[inline]
    pub unsafe fn call_linked_node(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<LinkedNode>>) -> Ptr<LinkedNode> {
        let memory = MakeGarbageCollectedTraitBase::<LinkedNode>::allocate::<
            AllocationDispatcher<LinkedNode, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LinkedNode>());
        let object = memory.cast::<LinkedNode>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<LinkedNode>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_ptrrtcvoid(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<rt::c_void>>) -> Ptr<LinkedNode> {
        let memory = MakeGarbageCollectedTraitBase::<LinkedNode>::allocate::<
            AllocationDispatcher<LinkedNode, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LinkedNode>());
        let object = memory.cast::<LinkedNode>();
        object.construct(Ptr::null());
        MakeGarbageCollectedTraitBase::<LinkedNode>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn call_linked_node(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<LinkedNode>>,
    ) -> Ptr<MutatingPrefinalizer> {
        let memory = MakeGarbageCollectedTraitBase::<MutatingPrefinalizer>::allocate::<
            AllocationDispatcher<MutatingPrefinalizer, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<MutatingPrefinalizer>());
        let object = memory.cast::<MutatingPrefinalizer>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<MutatingPrefinalizer>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn call_minor_gc_test(
        handle: Ptr<AllocationHandle>,
        args: Ptr<MinorGCTest>,
        args_2: Ptr<usize>,
        args_3: Ptr<usize>,
    ) -> Ptr<NestedInConstructionWithYoungRef> {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::allocate::<
            AllocationDispatcher<NestedInConstructionWithYoungRef, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<NestedInConstructionWithYoungRef>());
        let object = memory.cast::<NestedInConstructionWithYoungRef>();
        object.construct_with_max_depth(args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }

    #[inline]
    pub unsafe fn call_minor_gc_test_revisit_nested_in_construction_objects_test(
        handle: Ptr<AllocationHandle>,
        args: Ptr<MinorGCTestRevisitNestedInConstructionObjectsTest>,
        args_2: Ptr<i32>,
    ) -> Ptr<NestedInConstructionWithYoungRef> {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::allocate::<
            AllocationDispatcher<NestedInConstructionWithYoungRef, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<NestedInConstructionWithYoungRef>());
        let object = memory.cast::<NestedInConstructionWithYoungRef>();
        object.construct(args.cast(), *args_2 as usize);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LargeNonFinalizable> {
    #[inline]
    pub unsafe fn call_large_non_finalizable(handle: Ptr<AllocationHandle>) -> Ptr<LargeNonFinalizable> {
        let memory = MakeGarbageCollectedTraitBase::<LargeNonFinalizable>::allocate::<
            AllocationDispatcher<LargeNonFinalizable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LargeNonFinalizable>());
        let object = memory.cast::<LargeNonFinalizable>();
        *object.m() = rt::zeroed!(LargeNonFinalizable);
        object.construct();
        MakeGarbageCollectedTraitBase::<LargeNonFinalizable>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn call_allocation_handle_object_with_ephemeron_pair(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<ObjectWithEphemeronPair> {
        let memory = MakeGarbageCollectedTraitBase::<ObjectWithEphemeronPair>::allocate::<
            AllocationDispatcher<ObjectWithEphemeronPair, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ObjectWithEphemeronPair>());
        let object = memory.cast::<ObjectWithEphemeronPair>();
        object.construct(args);
        MakeGarbageCollectedTraitBase::<ObjectWithEphemeronPair>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<Large> {
    #[inline]
    pub unsafe fn call_large(handle: Ptr<AllocationHandle>) -> Ptr<Large> {
        let memory = MakeGarbageCollectedTraitBase::<Large>::allocate::<
            AllocationDispatcher<Large, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Large>());
        let object = memory.cast::<Large>();
        *object.m() = rt::zeroed!(Large);
        object.construct();
        MakeGarbageCollectedTraitBase::<Large>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<SubClass> {
    #[inline]
    pub unsafe fn call_allocation_handle_points_back(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
        args_2: Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>,
    ) -> Ptr<SubClass> {
        let memory = MakeGarbageCollectedTraitBase::<SubClass>::allocate::<
            AllocationDispatcher<SubClass, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<SubClass>());
        let object = memory.cast::<SubClass>();
        object.construct(args, args_2.to_ptr());
        MakeGarbageCollectedTraitBase::<SubClass>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<SuperClass> {
    #[inline]
    pub unsafe fn call_points_back(
        handle: Ptr<AllocationHandle>,
        args: Ptr<BasicPersistent<PointsBack, StrongPersistentPolicy>>,
    ) -> Ptr<SuperClass> {
        let memory = MakeGarbageCollectedTraitBase::<SuperClass>::allocate::<
            AllocationDispatcher<SuperClass, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<SuperClass>());
        let object = memory.cast::<SuperClass>();
        object.construct(args.to_ptr());
        MakeGarbageCollectedTraitBase::<SuperClass>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WeakTableBacking> {
    #[inline]
    pub unsafe fn call_g_ced_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<concurrent_marking_unittest::GCed>>,
    ) -> Ptr<WeakTableBacking> {
        let memory = MakeGarbageCollectedTraitBase::<WeakTableBacking>::allocate::<
            AllocationDispatcher<WeakTableBacking, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WeakTableBacking>());
        let object = memory.cast::<WeakTableBacking>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<WeakTableBacking>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WeakTableHolder> {
    #[inline]
    pub unsafe fn call_allocation_handle_weak_table_holder(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<WeakTableHolder> {
        let memory = MakeGarbageCollectedTraitBase::<WeakTableHolder>::allocate::<
            AllocationDispatcher<WeakTableHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WeakTableHolder>());
        let object = memory.cast::<WeakTableHolder>();
        object.construct(args);
        MakeGarbageCollectedTraitBase::<WeakTableHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<GCedInherited> {
    #[inline]
    pub unsafe fn call_g_ced_inherited(handle: Ptr<AllocationHandle>) -> Ptr<GCedInherited> {
        let memory = MakeGarbageCollectedTraitBase::<GCedInherited>::allocate::<
            AllocationDispatcher<GCedInherited, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedInherited>());
        let object = memory.cast::<GCedInherited>();
        object.construct();
        MakeGarbageCollectedTraitBase::<GCedInherited>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn call_heap_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<crate::src::heap::heap::Heap>>,
        args_2: Ptr<Local<Object>>,
    ) -> Ptr<InConstructionObjectReferringToGlobalHandle> {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionObjectReferringToGlobalHandle>::allocate::<
            AllocationDispatcher<InConstructionObjectReferringToGlobalHandle, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<InConstructionObjectReferringToGlobalHandle>());
        let object = memory.cast::<InConstructionObjectReferringToGlobalHandle>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<InConstructionObjectReferringToGlobalHandle>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn call_heap_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<crate::src::heap::heap::Heap>>,
        args_2: Ptr<Local<Object>>,
    ) -> Ptr<ResetReferenceInDestructorObject> {
        let memory = MakeGarbageCollectedTraitBase::<ResetReferenceInDestructorObject>::allocate::<
            AllocationDispatcher<ResetReferenceInDestructorObject, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ResetReferenceInDestructorObject>());
        let object = memory.cast::<ResetReferenceInDestructorObject>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<ResetReferenceInDestructorObject>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn call_isolate(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Object>>,
    ) -> Ptr<ResettingPreFinalizer> {
        let memory = MakeGarbageCollectedTraitBase::<ResettingPreFinalizer>::allocate::<
            AllocationDispatcher<ResettingPreFinalizer, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ResettingPreFinalizer>());
        let object = memory.cast::<ResettingPreFinalizer>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<ResettingPreFinalizer>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<Wrappable> {
    #[inline]
    pub unsafe fn call_isolate(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Object>>,
    ) -> Ptr<Wrappable> {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::allocate::<
            AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Wrappable>());
        let object = memory.cast::<Wrappable>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<Wrappable>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_wrappable_ref(handle: Ptr<AllocationHandle>, args: Ptr<Wrappable>) -> Ptr<Wrappable> {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::allocate::<
            AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Wrappable>());
        let object = memory.cast::<Wrappable>();
        object.construct_copy(args);
        MakeGarbageCollectedTraitBase::<Wrappable>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_wrappable(handle: Ptr<AllocationHandle>, args: Ptr<Wrappable>) -> Ptr<Wrappable> {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::allocate::<
            AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Wrappable>());
        let object = memory.cast::<Wrappable>();
        object.construct_move(args);
        MakeGarbageCollectedTraitBase::<Wrappable>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedContext> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Object>>,
        args_3: Ptr<Local<Context>>,
    ) -> Ptr<WrappedContext> {
        let memory = MakeGarbageCollectedTraitBase::<WrappedContext>::allocate::<
            AllocationDispatcher<WrappedContext, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WrappedContext>());
        let object = memory.cast::<WrappedContext>();
        object.construct(*args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<WrappedContext>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedData> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Private>>,
    ) -> Ptr<WrappedData> {
        let memory = MakeGarbageCollectedTraitBase::<WrappedData>::allocate::<
            AllocationDispatcher<WrappedData, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WrappedData>());
        let object = memory.cast::<WrappedData>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<WrappedData>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Local<Private>>,
        args_3: Ptr<UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure>,
    ) -> Ptr<WrappedWithConservativeGCInCtor> {
        let memory = MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::allocate::<
            AllocationDispatcher<WrappedWithConservativeGCInCtor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<WrappedWithConservativeGCInCtor>());
        let object = memory.cast::<WrappedWithConservativeGCInCtor>();
        object.construct(*args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::mark_object_as_fully_constructed(
            object.cast(),
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CompactableHolder> {
    #[inline]
    pub unsafe fn call_allocation_handle_compactable_holder(
        handle: Ptr<AllocationHandle>,
        args: Ptr<AllocationHandle>,
    ) -> Ptr<CompactableHolder> {
        let memory = MakeGarbageCollectedTraitBase::<CompactableHolder>::allocate::<
            AllocationDispatcher<CompactableHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CompactableHolder>());
        let object = memory.cast::<CompactableHolder>();
        object.construct(args);
        MakeGarbageCollectedTraitBase::<CompactableHolder>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronContainer> {
    #[inline]
    pub unsafe fn call_ephemeron_container_backing_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<EphemeronContainerBacking>>,
    ) -> Ptr<EphemeronContainer> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronContainer>::allocate::<
            AllocationDispatcher<EphemeronContainer, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronContainer>());
        let object = memory.cast::<EphemeronContainer>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<EphemeronContainer>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn call_ephemeron_container_backing(handle: Ptr<AllocationHandle>) -> Ptr<EphemeronContainerBacking> {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronContainerBacking>::allocate::<
            AllocationDispatcher<EphemeronContainerBacking, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronContainerBacking>());
        let object = memory.cast::<EphemeronContainerBacking>();
        object.construct();
        MakeGarbageCollectedTraitBase::<EphemeronContainerBacking>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<Foo> {
    #[inline]
    pub unsafe fn call_with_additional_bytes_foo(
        handle: Ptr<AllocationHandle>,
        additional_bytes: AdditionalBytes,
    ) -> Ptr<Foo> {
        let size_to_allocate: usize = size_of::<Foo>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<Foo>::allocate::<
            AllocationDispatcher<Foo, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory.cast::<Foo>();
        _ = Foo::new();
        MakeGarbageCollectedTraitBase::<Foo>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_i32(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<i32>,
) -> Ptr<Cloner> {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_i32_weak_persistent(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_usize(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<usize>,
) -> Ptr<Cloner> {
    let object =
        MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_usize_weak_persistent(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_i32_2(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<i32>,
) -> Ptr<Cloner> {
    let object =
        MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_i32_cross_thread_persistent(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_usize_2(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<usize>,
) -> Ptr<Cloner> {
    let object =
        MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_usize_cross_thread_persistent(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_i32_3(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<i32>,
) -> Ptr<Cloner> {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_i32_weak_cross_thread_persistent(
        handle, args, args_2,
    );
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_usize_3(
    handle: Ptr<AllocationHandle>,
    args: Ptr<AllocationHandle>,
    args_2: Ptr<usize>,
) -> Ptr<Cloner> {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_allocation_handle_usize_weak_cross_thread_persistent(
        handle, args, args_2,
    );
    object
}

/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected. Created objects will have additional bytes appended to
/// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
///
/// \param additional_bytes Denotes how many bytes to append to T.
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected(handle: Ptr<AllocationHandle>, additional_bytes: AdditionalBytes) -> Ptr<Foo> {
    let object = MakeGarbageCollectedTrait::<Foo>::call_with_additional_bytes_foo(handle, additional_bytes);
    object
}
