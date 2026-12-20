// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AdditionalBytes, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
    MakeGarbageCollectedTraitInternal, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcher_2,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Private;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    CallbackInCtor, CompactableCustomSpaceForSampler,
    CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure, MovableSampledGCed,
};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{CustomGCedWithDoubleWordAlignment, CustomSpace1};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, GCed, GCedWithMixin,
    KeyWithCallback, Mixin,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithDestructor;
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    MinorGCTest, MinorGCTestRevisitNestedInConstructionObjectsTest, NestedInConstructionWithYoungRef,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::ClassWithName;
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
use crate::test_::unittests::heap::cppgc::sweeper_unittest::AllocatingFinalizer;
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SuperClass};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;

/// Dispatch based on compile-time information.
///
/// Default implementation is for a custom space with >`kDefaultAlignment` byte
/// alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1 {
    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t_with_space_index(
            handle,
            size,
            16,
            GCInfoTrait::<CustomGCedWithDoubleWordAlignment>::index(),
            CustomSpaceIndex::new(CustomSpace1::SPACE_INDEX),
        )
    }
}

impl MakeGarbageCollectedTraitInternalAllocationDispatcher<Cloner, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke_weak_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<Cloner>::index_weak_persistent())
    }

    #[inline]
    pub unsafe fn invoke_cross_thread_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::allocate(
            handle,
            size,
            GCInfoTrait::<Cloner>::index_cross_thread_persistent(),
        )
    }

    #[inline]
    pub unsafe fn invoke_weak_cross_thread_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::allocate(
            handle,
            size,
            GCInfoTrait::<Cloner>::index_weak_cross_thread_persistent(),
        )
    }
}

impl MakeGarbageCollectedTraitInternalAllocationDispatcher_2<MovableSampledGCed, CompactableCustomSpaceForSampler> {
    #[inline]
    pub unsafe fn invoke_movable_sampled_g_ced(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            GCInfoTrait::<MovableSampledGCed>::index(),
            CompactableCustomSpaceForSampler::SPACE_INDEX,
        )
    }
}

impl MakeGarbageCollectedTraitBase<MovableSampledGCed> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn allocate_allocation_handle(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher_2::<MovableSampledGCed, CompactableCustomSpaceForSampler>::invoke_movable_sampled_g_ced(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Cloner> {
    #[inline(always)]
    pub unsafe fn allocate_weak_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_weak_persistent(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_cross_thread_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_cross_thread_persistent(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_weak_cross_thread_persistent(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternalAllocationDispatcher::<Cloner, { CanContainMixins::No as i32 }>::invoke_weak_cross_thread_persistent(handle, size)
    }
}

impl MakeGarbageCollectedTrait<MovableSampledGCed> {
    #[inline]
    pub unsafe fn call_movable_sampled_g_ced(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
        let memory = MakeGarbageCollectedTraitBase::<MovableSampledGCed>::allocate_allocation_handle(
            handle,
            size_of::<MovableSampledGCed>(),
        );
        let object = rt::new_at(memory as *mut MovableSampledGCed, MovableSampledGCed::new());
        MakeGarbageCollectedTraitBase::<MovableSampledGCed>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn call_allocating_finalizer(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut AllocatingFinalizer {
        let memory = MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<AllocatingFinalizer, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<AllocatingFinalizer>());
        let object = rt::new_at(memory as *mut AllocatingFinalizer, AllocatingFinalizer::new(args));
        MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CallbackInCtor> {
    #[inline]
    pub unsafe fn call_callback_in_ctor(
        handle: *mut AllocationHandle,
        args: *mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure,
    ) -> *mut CallbackInCtor {
        let memory = MakeGarbageCollectedTraitBase::<CallbackInCtor>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<CallbackInCtor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CallbackInCtor>());
        let object = memory as *mut CallbackInCtor;
        _ = CallbackInCtor::new(*args);
        MakeGarbageCollectedTraitBase::<CallbackInCtor>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ClassWithName> {
    #[inline]
    pub unsafe fn call_class_with_name(handle: *mut AllocationHandle, args: *const [i8; 11]) -> *mut ClassWithName {
        let memory = MakeGarbageCollectedTraitBase::<ClassWithName>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<ClassWithName, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ClassWithName>());
        let object = rt::new_at(memory as *mut ClassWithName, ClassWithName::new(args as *const i8));
        MakeGarbageCollectedTraitBase::<ClassWithName>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Cloner> {
    #[inline]
    pub unsafe fn call_i32_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Cloner, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_usize_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Cloner, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_i32_weak_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_usize_weak_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_i32_cross_thread_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_usize_cross_thread_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_i32_weak_cross_thread_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_usize_weak_cross_thread_persistent(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory =
            MakeGarbageCollectedTraitBase::<Cloner>::allocate_weak_cross_thread_persistent(handle, size_of::<Cloner>());
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolder> {
    #[inline]
    pub unsafe fn call_mutrtcvoid(
        handle: *mut AllocationHandle,
        args: *mut *mut GCed,
        args_3: *mut *mut rt::c_void,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<EphemeronHolder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<EphemeronHolder>());
        let object = memory as *mut EphemeronHolder;
        EphemeronHolder::construct(object, *args, std::ptr::null_mut::<GCed>());
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn call_g_ced(
        handle: *mut AllocationHandle,
        args: *mut *mut KeyWithCallback,
        args_3: *const *mut GCed,
    ) -> *mut EphemeronHolderForKeyWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                EphemeronHolderForKeyWithCallback,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<EphemeronHolderForKeyWithCallback>());
        let object = memory as *mut EphemeronHolderForKeyWithCallback;
        EphemeronHolderForKeyWithCallback::construct(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn call_g_ced_with_mixin(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMixin,
        args_3: *mut *mut GCedWithMixin,
    ) -> *mut EphemeronHolderWithMixins {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                EphemeronHolderWithMixins,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<EphemeronHolderWithMixins>());
        let object = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::construct(
            object,
            if (*args).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args).base_mixin },
            if (*args_3).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args_3).base_mixin },
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn call_mutrtcvoid(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMixin,
        args_3: *mut *mut rt::c_void,
    ) -> *mut EphemeronHolderWithMixins {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                EphemeronHolderWithMixins,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<EphemeronHolderWithMixins>());
        let object = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::construct(
            object,
            if (*args).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args).base_mixin },
            std::ptr::null_mut::<Mixin>(),
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn call_expect_atomic_pause(handle: *mut AllocationHandle, args: *mut Heap) -> *mut ExpectAtomicPause {
        let memory = MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<ExpectAtomicPause, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<ExpectAtomicPause>());
        let object = memory as *mut ExpectAtomicPause;
        ExpectAtomicPause::construct(object, &raw mut (*args).base_heap_base.base_heap_handle);
        MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn call_g_ced_expect_sweeping_on_owning_thread(
        handle: *mut AllocationHandle,
        args: *mut Heap,
    ) -> *mut GCedExpectSweepingOnOwningThread {
        let memory = MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedExpectSweepingOnOwningThread,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<GCedExpectSweepingOnOwningThread>());
        let object = rt::new_at(
            memory as *mut GCedExpectSweepingOnOwningThread,
            GCedExpectSweepingOnOwningThread::new(&raw const (*args).base_heap_base.base_heap_handle),
        );
        MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn call_g_ced_with_const_weak_member(
        handle: *mut AllocationHandle,
        args: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) -> *mut GCedWithConstWeakMember {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithConstWeakMember,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<GCedWithConstWeakMember>());
        let object = memory as *mut GCedWithConstWeakMember;
        GCedWithConstWeakMember::construct(
            object,
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::to_g_ced_with_members_ptr(args),
        );
        MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn call_g_ced_with_destructor(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithDestructor>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithDestructor, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithDestructor>());
        let object = rt::new_at(memory as *mut GCedWithDestructor, GCedWithDestructor::new(false));
        MakeGarbageCollectedTraitBase::<GCedWithDestructor>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LinkedNode> {
    #[inline]
    pub unsafe fn call_linked_node(handle: *mut AllocationHandle, args: *mut *mut rt::c_void) -> *mut LinkedNode {
        let memory = MakeGarbageCollectedTraitBase::<LinkedNode>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<LinkedNode, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<LinkedNode>());
        let object = memory as *mut LinkedNode;
        LinkedNode::construct(object, std::ptr::null_mut::<LinkedNode>());
        MakeGarbageCollectedTraitBase::<LinkedNode>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn call_usize(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> *mut NestedInConstructionWithYoungRef {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                NestedInConstructionWithYoungRef,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<NestedInConstructionWithYoungRef>());
        let object = memory as *mut NestedInConstructionWithYoungRef;
        NestedInConstructionWithYoungRef::construct_with_max_depth(object, args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn call_i32_minor(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTestRevisitNestedInConstructionObjectsTest,
        args_3: *mut i32,
    ) -> *mut NestedInConstructionWithYoungRef {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                NestedInConstructionWithYoungRef,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<NestedInConstructionWithYoungRef>());
        let object = memory as *mut NestedInConstructionWithYoungRef;
        NestedInConstructionWithYoungRef::construct(object, args as *mut MinorGCTest, *args_3 as usize);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<SubClass> {
    #[inline]
    pub unsafe fn call_points_back(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    ) -> *mut SubClass {
        let memory = MakeGarbageCollectedTraitBase::<SubClass>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<SubClass, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<SubClass>());
        let object = memory as *mut SubClass;
        SubClass::construct(
            object,
            args,
            BasicPersistent::<PointsBack, StrongPersistentPolicy>::to_points_back_ptr(args_3),
        );
        MakeGarbageCollectedTraitBase::<SubClass>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SuperClass> {
    #[inline]
    pub unsafe fn call_super_class(
        handle: *mut AllocationHandle,
        args: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    ) -> *mut SuperClass {
        let memory = MakeGarbageCollectedTraitBase::<SuperClass>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<SuperClass, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<SuperClass>());
        let object = memory as *mut SuperClass;
        SuperClass::construct(object, BasicPersistent::<PointsBack, StrongPersistentPolicy>::to_points_back_ptr(args));
        MakeGarbageCollectedTraitBase::<SuperClass>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Wrappable> {
    #[inline]
    pub unsafe fn call_wrappable(handle: *mut AllocationHandle, args: *mut Wrappable) -> *mut Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Wrappable>());
        let object = memory as *mut Wrappable;
        Wrappable::construct_copy(object, args);
        MakeGarbageCollectedTraitBase::<Wrappable>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn call_private(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Private>,
        args_4: *mut UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
    ) -> *mut WrappedWithConservativeGCInCtor {
        let memory = MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                WrappedWithConservativeGCInCtor,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(handle, size_of::<WrappedWithConservativeGCInCtor>());
        let object = memory as *mut WrappedWithConservativeGCInCtor;
        WrappedWithConservativeGCInCtor::construct(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<Foo> {
    #[inline]
    pub unsafe fn call_with_additional_bytes_foo(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut Foo {
        let size_to_allocate: usize = size_of::<Foo>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<Foo>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Foo, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory as *mut Foo;
        _ = Foo::new();
        MakeGarbageCollectedTraitBase::<Foo>::mark_object_as_fully_constructed(object as *const rt::c_void);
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
#[inline(always)]
pub unsafe fn make_garbage_collected_movable_sampled_g_ced(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
    let object = MakeGarbageCollectedTrait::<MovableSampledGCed>::call_movable_sampled_g_ced(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocating_finalizer(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut AllocatingFinalizer {
    let object = MakeGarbageCollectedTrait::<AllocatingFinalizer>::call_allocating_finalizer(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_callback_in_ctor(
    handle: *mut AllocationHandle,
    args: *mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure,
) -> *mut CallbackInCtor {
    let object = MakeGarbageCollectedTrait::<CallbackInCtor>::call_callback_in_ctor(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_i32(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_i32_weak_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_usize(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_usize_weak_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_i32_2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_i32_cross_thread_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_usize_2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_usize_cross_thread_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_i32_3(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_i32_weak_cross_thread_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_cloner_usize_3(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::call_usize_weak_cross_thread_persistent(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ephemeron_holder(
    handle: *mut AllocationHandle,
    args: *mut *mut GCed,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait::<EphemeronHolder>::call_mutrtcvoid(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ephemeron_holder_with_mixins_g_ced_with_mixin(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut GCedWithMixin,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait::<EphemeronHolderWithMixins>::call_g_ced_with_mixin(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ephemeron_holder_with_mixins_mutrtcvoid(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait::<EphemeronHolderWithMixins>::call_mutrtcvoid(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_expect_atomic_pause(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut ExpectAtomicPause {
    let object = MakeGarbageCollectedTrait::<ExpectAtomicPause>::call_expect_atomic_pause(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_g_ced_expect_sweeping_on_owning_thread(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut GCedExpectSweepingOnOwningThread {
    let object =
        MakeGarbageCollectedTrait::<GCedExpectSweepingOnOwningThread>::call_g_ced_expect_sweeping_on_owning_thread(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_g_ced_with_destructor(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
    let object = MakeGarbageCollectedTrait::<GCedWithDestructor>::call_g_ced_with_destructor(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_linked_node(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
) -> *mut LinkedNode {
    let object = MakeGarbageCollectedTrait::<LinkedNode>::call_linked_node(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_super_class(
    handle: *mut AllocationHandle,
    args: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
) -> *mut SuperClass {
    let object = MakeGarbageCollectedTrait::<SuperClass>::call_super_class(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_wrappable(handle: *mut AllocationHandle, args: *mut Wrappable) -> *mut Wrappable {
    let object = MakeGarbageCollectedTrait::<Wrappable>::call_wrappable(handle, args);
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
pub unsafe fn make_garbage_collected_with_additional_bytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut Foo {
    let object = MakeGarbageCollectedTrait::<Foo>::call_with_additional_bytes_foo(handle, additional_bytes);
    object
}
