// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::garbage_collected::{GarbageCollectedMixin, GarbageCollectedMixinVtable};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::trace_trait::{
    TraceDescriptor, TraceTraitBase, TraceTraitBaseCompactableHolder1, TraceTraitBaseCompactableHolder10,
    TraceTraitBaseCompactableHolder3, TraceTraitBaseLargeGCedWithInlinedArray, TraceTraitBaseSmallGCedWithInlinedArray,
    TraceTraitImpl, TraceTraitImpl1, TraceTraitImpl10, TraceTraitImpl3, TraceTraitImplLarge, TraceTraitImplSmall,
};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest, custom_spaces_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_page_unittest, heap_registry_unittest,
    heap_statistics_collector_unittest, heap_unittest, liveness_broker_unittest, marker_unittest,
    marking_verifier_unittest, marking_visitor_unittest, member_unittest, minor_gc_unittest,
    object_size_trait_unittest, persistent_family_unittest, prefinalizer_unittest, sweeper_unittest, testing_unittest,
    visitor_unittest, write_barrier_unittest,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor, CustomPadding, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeNormalObject, LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed,
    MovableSampledHolder, SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2, CustomGCedWithDoubleWordAlignment,
    DefaultCompactableGCed, NotCompactableGCed, RegularGCed,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, GCedWithMixin, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckMixinInConstructionBeforeInitializerList,
    CheckObjectInConstructionBeforeInitializerList, GCedWithMixinWithPostConstructionCallback,
    GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{GCedWithCallbackAndChild, Holder};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithInlinedArray, InConstructionWithYoungRef, NestedInConstructionWithYoungRef, SimpleGCedBase,
    SimpleGCedVtable,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DestructionCounter, GCed, GCedVtable, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedBase, GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, GCedMixin, GCedMixinApplication, GCedMixinVtable, GCedWithComposite, GCedWithCompositeWithVtable,
    GCedWithCustomWeakCallback, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass, SuperClassVtable,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{InlinedObject, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, unified_heap_unittest};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, BaseWithoutNameVtable, EphemeronContainer, EphemeronContainerBacking, EphemeronKey,
    EphemeronValue, ExternalData, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName,
    GCedWithJSRef, GCedWithTracedReference, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, WrappedData,
    WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

impl TraceTraitBase<Cloner> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_persistent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_weak_persistent(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_cross_thread_persistent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_cross_thread_persistent(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_cloner_persistent(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn trace_cloner_weak_persistent(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn trace_cloner_cross_thread_persistent(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn trace_cloner_weak_cross_thread_persistent(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCed>::get_trace_descriptor_g_ced(self_)
    }

    #[inline]
    pub unsafe fn trace_g_ced_const(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCedVtable)).trace)(self_ as *const GCed, visitor);
    }

    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCedVtable)).trace)(self_ as *const GCed, visitor);
    }
}

impl TraceTraitBase<GCedWithComposite> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_composite(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite(self_)
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_composite(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithComposite::trace(self_ as *const GCedWithComposite, visitor);
    }
}

impl TraceTraitBase<GCedWithMembers> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_members(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(self_)
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_const(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::trace(self_ as *const GCedWithMembers, visitor);
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::trace(self_ as *const GCedWithMembers, visitor);
    }
}

impl TraceTraitBase<LargeNormalObject> {
    #[inline]
    pub unsafe fn trace_large_normal_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<MovableSampledGCed> {
    #[inline]
    pub unsafe fn trace_movable_sampled_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<MovableSampledHolder> {
    #[inline]
    pub unsafe fn trace_movable_sampled_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        MovableSampledHolder::trace(self_ as *const MovableSampledHolder, visitor);
    }
}

impl TraceTraitBase<AlignedCustomPadding> {
    #[inline]
    pub unsafe fn trace_aligned_custom_padding(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn trace_allocating_finalizer(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn trace_base_with_virtual_destructor(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<BasicType> {
    #[inline]
    pub unsafe fn trace_basic_type(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CallbackInCtor> {
    #[inline]
    pub unsafe fn trace_callback_in_ctor(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn trace_check_g_ced_with_mixin_in_construction_before_initializer_list(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        CheckMixinInConstructionBeforeInitializerList::trace(
            &raw const (*(self_ as *const CheckGCedWithMixinInConstructionBeforeInitializerList))
                .base_check_mixin_in_construction_before_initializer_list,
            visitor,
        );
    }
}

impl TraceTraitBase<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn trace_check_object_in_construction_before_initializer_list(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
    }
}

impl TraceTraitBase<Child> {
    #[inline]
    pub unsafe fn trace_child(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::trace(self_ as *const Parent, visitor);
    }
}

impl TraceTraitBase<write_barrier_unittest::Child> {
    #[inline]
    pub unsafe fn trace_child(visitor: *mut Visitor, self_: *const rt::c_void) {
        write_barrier_unittest::Child::trace(self_ as *const write_barrier_unittest::Child, visitor);
    }
}

impl TraceTraitBase<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn trace_child_of_base_with_virtual_destructor(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ClassWithName> {
    #[inline]
    pub unsafe fn trace_class_with_name(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CompactableGCed> {
    #[inline]
    pub unsafe fn trace_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableGCed::trace(self_ as *const CompactableGCed, visitor);
    }
}

impl TraceTraitBase<custom_spaces_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn trace_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBaseCompactableHolder10 {
    #[inline]
    pub unsafe fn trace_compactable_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<10, 10>::trace(self_ as *const CompactableHolder<10, 10>, visitor);
    }
}

impl TraceTraitBaseCompactableHolder1 {
    #[inline]
    pub unsafe fn trace_compactable_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<1, 1>::trace(self_ as *const CompactableHolder<1, 1>, visitor);
    }
}

impl TraceTraitBaseCompactableHolder3 {
    #[inline]
    pub unsafe fn trace_compactable_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<3, 3>::trace(self_ as *const CompactableHolder<3, 3>, visitor);
    }
}

impl TraceTraitBase<Composite> {
    #[inline]
    pub unsafe fn trace_composite(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const Composite)).trace(visitor);
    }
}

impl TraceTraitBase<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn trace_concurrently_traceable(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const ConcurrentlyTraceable)).trace(visitor);
    }
}

impl TraceTraitBase<CustomGCed1> {
    #[inline]
    pub unsafe fn trace_custom_g_ced1(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCed2> {
    #[inline]
    pub unsafe fn trace_custom_g_ced2(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn trace_custom_g_ced_final1(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn trace_custom_g_ced_final2(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedWithDoubleWordAlignment> {
    #[inline]
    pub unsafe fn trace_custom_g_ced_with_double_word_alignment(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomPadding> {
    #[inline]
    pub unsafe fn trace_custom_padding(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DefaultCompactableGCed> {
    #[inline]
    pub unsafe fn trace_default_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DerivedGCed> {
    #[inline]
    pub unsafe fn trace_derived_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        DerivedGCed::trace(self_ as *const DerivedGCed, visitor);
    }
}

impl TraceTraitBase<persistent_family_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn trace_derived_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        persistent_family_unittest::DerivedGCed::trace(
            self_ as *const persistent_family_unittest::DerivedGCed,
            visitor,
        );
    }
}

impl TraceTraitBase<DestructionCounter> {
    #[inline]
    pub unsafe fn trace_destruction_counter(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DoubleWordAligned> {
    #[inline]
    pub unsafe fn trace_double_word_aligned(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DynamicallySized> {
    #[inline]
    pub unsafe fn trace_dynamically_sized(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn trace_dynamically_sized_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EphemeronHolder> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolder::trace(self_ as *const EphemeronHolder, visitor);
    }
}

impl TraceTraitBase<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder_for_key_with_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderForKeyWithCallback::trace(self_ as *const EphemeronHolderForKeyWithCallback, visitor);
    }
}

impl TraceTraitBase<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder_with_mixins(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderWithMixins::trace(self_ as *const EphemeronHolderWithMixins, visitor);
    }
}

impl TraceTraitBase<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn trace_expect_atomic_pause(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Finalizable<131072>> {
    #[inline]
    pub unsafe fn trace_large_finalizable(visitor: *mut Visitor, self_: *const rt::c_void) {
        Finalizable::<131072>::trace(self_ as *const Finalizable<131072>, visitor);
    }
}

impl TraceTraitBase<Finalizable<32>> {
    #[inline]
    pub unsafe fn trace_normal_finalizable(visitor: *mut Visitor, self_: *const rt::c_void) {
        Finalizable::<32>::trace(self_ as *const Finalizable<32>, visitor);
    }
}

impl TraceTraitBase<Foo> {
    #[inline]
    pub unsafe fn trace_foo(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCInDestructor> {
    #[inline]
    pub unsafe fn trace_gc_in_destructor(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<sweeper_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<128>::trace(self_ as *const sweeper_unittest::GCed<128>, visitor);
    }
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<128>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<128>::trace(self_ as *const heap_page_unittest::GCedVtable<128>, visitor);
    }
}

impl TraceTraitBase<heap_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<sweeper_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<131072>::trace(self_ as *const sweeper_unittest::GCed<131072>, visitor);
    }
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<131072>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<131072>::trace(
            self_ as *const heap_page_unittest::GCedVtable<131072>,
            visitor,
        );
    }
}

impl TraceTraitBase<heap_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<1>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<1>::trace(self_ as *const heap_page_unittest::GCedVtable<1>, visitor);
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<1>::trace(self_ as *const sweeper_unittest::GCed<1>, visitor);
    }
}

impl TraceTraitBase<heap_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<240>::trace(self_ as *const sweeper_unittest::GCed<240>, visitor);
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<256>::trace(self_ as *const sweeper_unittest::GCed<256>, visitor);
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<32>::trace(self_ as *const sweeper_unittest::GCed<32>, visitor);
    }
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<32>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<32>::trace(self_ as *const heap_page_unittest::GCedVtable<32>, visitor);
    }
}

impl TraceTraitBase<heap_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<sweeper_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<64>::trace(self_ as *const sweeper_unittest::GCed<64>, visitor);
    }
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<64>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<64>::trace(self_ as *const heap_page_unittest::GCedVtable<64>, visitor);
    }
}

impl TraceTraitBase<heap_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<heap_statistics_collector_unittest::GCed<65536>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<sweeper_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        sweeper_unittest::GCed::<8>::trace(self_ as *const sweeper_unittest::GCed<8>, visitor);
    }
}

impl TraceTraitBase<heap_page_unittest::GCedVtable<8>> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        heap_page_unittest::GCedVtable::<8>::trace(self_ as *const heap_page_unittest::GCedVtable<8>, visitor);
    }
}

impl TraceTraitBase<garbage_collected_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        garbage_collected_unittest::GCed::trace(self_ as *const garbage_collected_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        marking_verifier_unittest::GCed::trace(self_ as *const marking_verifier_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<marker_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        marker_unittest::GCed::trace(self_ as *const marker_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        concurrent_marking_unittest::GCed::trace(self_ as *const concurrent_marking_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        write_barrier_unittest::GCed::trace(self_ as *const write_barrier_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<member_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const member_unittest::GCedVtable)).trace)(
            self_ as *const member_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const visitor_unittest::GCedVtable)).trace)(
            self_ as *const visitor_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<heap_registry_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<object_size_trait_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<allocation_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<testing_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn trace_g_ced_expect_sweeping_on_owning_thread(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn trace_concurrently_traceable_g_ced_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<ConcurrentlyTraceable>::trace(self_ as *const GCedHolder<ConcurrentlyTraceable>, visitor);
    }
}

impl TraceTraitBase<GCedHolder<concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn trace_g_ced_g_ced_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<concurrent_marking_unittest::GCed>::trace(
            self_ as *const GCedHolder<concurrent_marking_unittest::GCed>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback_g_ced_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<GCedWithCallback>::trace(self_ as *const GCedHolder<GCedWithCallback>, visitor);
    }
}

impl TraceTraitBase<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn trace_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<Mixin>::trace_mixin(self_ as *const GCedHolder<Mixin>, visitor);
    }
}

impl TraceTraitBase<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn trace_not_concurrently_traceable_g_ced_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<NotConcurrentlyTraceable>::trace(self_ as *const GCedHolder<NotConcurrentlyTraceable>, visitor);
    }
}

impl TraceTraitBase<GCedMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCedMixinVtable)).trace)(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase<GCedMixinApplication> {
    #[inline]
    pub unsafe fn trace_g_ced_mixin_application(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixinApplication::trace(self_ as *const GCedMixinApplication, visitor);
    }
}

impl TraceTraitBase<marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        marker_unittest::GCedWithCallback::trace(self_ as *const marker_unittest::GCedWithCallback, visitor);
    }
}

impl TraceTraitBase<GCedWithCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallback::trace(self_ as *const GCedWithCallback, visitor);
    }
}

impl TraceTraitBase<marking_verifier_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback_and_child(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallbackAndChild::trace(self_ as *const GCedWithCallbackAndChild, visitor);
    }
}

impl TraceTraitBase<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn trace_g_ced_with_composite_with_vtable(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCompositeWithVtable::trace(self_ as *const GCedWithCompositeWithVtable, visitor);
    }
}

impl TraceTraitBase<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn trace_g_ced_with_const_weak_member(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithConstWeakMember::trace(self_ as *const GCedWithConstWeakMember, visitor);
    }
}

impl TraceTraitBase<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_custom_weak_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCustomWeakCallback::trace(self_ as *const GCedWithCustomWeakCallback, visitor);
    }
}

impl TraceTraitBase<minor_gc_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_custom_weak_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        minor_gc_unittest::GCedWithCustomWeakCallback::trace(
            self_ as *const minor_gc_unittest::GCedWithCustomWeakCallback,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithDestructor> {
    #[inline]
    pub unsafe fn trace_g_ced_with_destructor(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDestructor::trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBase<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn trace_g_ced_with_finalizer(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_in_construction_callback(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn trace_g_ced_with_in_construction_callback_with_member(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        GCedWithDestructor::trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBaseLargeGCedWithInlinedArray {
    #[inline]
    pub unsafe fn trace_large_g_ced_with_inlined_array(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray::<SimpleGCedVtable<131072>>::trace(
            self_ as *const GCedWithInlinedArray<SimpleGCedVtable<131072>>,
            visitor,
        );
    }
}

impl TraceTraitBaseSmallGCedWithInlinedArray {
    #[inline]
    pub unsafe fn trace_small_g_ced_with_inlined_array(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray::<SimpleGCedVtable<64>>::trace(
            self_ as *const GCedWithInlinedArray<SimpleGCedVtable<64>>,
            visitor,
        );
    }
}

impl TraceTraitBase<write_barrier_unittest::GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn trace_g_ced_with_inlined_array(visitor: *mut Visitor, self_: *const rt::c_void) {
        write_barrier_unittest::GCedWithInlinedArray::trace(
            self_ as *const write_barrier_unittest::GCedWithInlinedArray,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMixin::trace(self_ as *const GCedWithMixin, visitor);
    }
}

impl TraceTraitBase<prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<garbage_collected_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<concurrent_marking_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        concurrent_marking_unittest::GCedWithMixin::trace(
            self_ as *const concurrent_marking_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<marking_visitor_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        marking_visitor_unittest::GCedWithMixin::trace(
            self_ as *const marking_visitor_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<object_size_trait_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(&raw const (*(self_ as *const object_size_trait_unittest::GCedWithMixin)).base_mixin
            as *const *const GarbageCollectedMixinVtable))
            .trace)(
            &raw const (*(self_ as *const object_size_trait_unittest::GCedWithMixin)).base_mixin
                as *const GarbageCollectedMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixinWithInConstructionCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin_with_in_construction_callback(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        GCedWithMixinWithInConstructionCallback::trace(
            self_ as *const GCedWithMixinWithInConstructionCallback,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixinWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin_with_post_construction_callback(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        garbage_collected_unittest::GCed::trace(self_ as *const garbage_collected_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<GCedWithMixins> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixins(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_composite(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleComposite::trace(self_ as *const GCedWithMultipleComposite, visitor);
    }
}

impl TraceTraitBase<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_composite_uninitialized_vtable(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        GCedWithMultipleCompositeUninitializedVtable::trace(
            self_ as *const GCedWithMultipleCompositeUninitializedVtable,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_member(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember::<CompressedPointer>::trace(
            self_ as *const GCedWithMultipleMember<CompressedPointer>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_member(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember::<RawPointer>::trace(self_ as *const GCedWithMultipleMember<RawPointer>, visitor);
    }
}

impl TraceTraitBase<GCedWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_post_construction_callback(visitor: *mut Visitor, self_: *const rt::c_void) {
        garbage_collected_unittest::GCed::trace(self_ as *const garbage_collected_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<HeapAllocatedArray> {
    #[inline]
    pub unsafe fn trace_heap_allocated_array(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Holder> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback_and_child_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::trace(self_ as *const Holder, visitor);
    }
}

impl TraceTraitBase<marker_unittest::Holder> {
    #[inline]
    pub unsafe fn trace_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        marker_unittest::Holder::trace(self_ as *const marker_unittest::Holder, visitor);
    }
}

impl TraceTraitBase<sweeper_unittest::Holder> {
    #[inline]
    pub unsafe fn trace_holder(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    #[inline]
    pub unsafe fn trace_in_construction_with_young_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef::<{ GCType::Major as i32 }>::trace(
            self_ as *const InConstructionWithYoungRef<{ GCType::Major as i32 }>,
            visitor,
        );
    }
}

impl TraceTraitBase<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    #[inline]
    pub unsafe fn trace_in_construction_with_young_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef::<{ GCType::Minor as i32 }>::trace(
            self_ as *const InConstructionWithYoungRef<{ GCType::Minor as i32 }>,
            visitor,
        );
    }
}

impl TraceTraitBase<InlinedObject> {
    #[inline]
    pub unsafe fn trace_inlined_object(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject::trace(self_ as *const InlinedObject, visitor);
    }
}

impl TraceTraitBase<KeyWithCallback> {
    #[inline]
    pub unsafe fn trace_key_with_callback(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn trace_large_double_word_aligned(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeDoubleWordAligned::trace(self_ as *const LargeDoubleWordAligned, visitor);
    }
}

impl TraceTraitBase<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn trace_large_object_checking_payload_for_zero_memory(visitor: *mut Visitor, self_: *const rt::c_void) {
    }
}

impl TraceTraitBase<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn trace_large_object_gc_during_ctor(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeObjectGCDuringCtor::trace(self_ as *const LargeObjectGCDuringCtor, visitor);
    }
}

impl TraceTraitBase<LargeSampledObject> {
    #[inline]
    pub unsafe fn trace_large_sampled_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<LinkedNode> {
    #[inline]
    pub unsafe fn trace_linked_node(visitor: *mut Visitor, self_: *const rt::c_void) {
        LinkedNode::trace(self_ as *const LinkedNode, visitor);
    }
}

impl TraceTraitBase<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn trace_mixin_instance_without_trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixin::trace(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn trace_mutating_prefinalizer(visitor: *mut Visitor, self_: *const rt::c_void) {
        MutatingPrefinalizer::trace(self_ as *const MutatingPrefinalizer, visitor);
    }
}

impl TraceTraitBase<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn trace_nested_in_construction_with_young_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        NestedInConstructionWithYoungRef::trace(self_ as *const NestedInConstructionWithYoungRef, visitor);
    }
}

impl TraceTraitBase<NoName> {
    #[inline]
    pub unsafe fn trace_no_name(visitor: *mut Visitor, self_: *const rt::c_void) {
        NoName::trace(self_ as *const NoName, visitor);
    }
}

impl TraceTraitBase<NonFinalizable<131072>> {
    #[inline]
    pub unsafe fn trace_large_non_finalizable(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonFinalizable::<131072>::trace(self_ as *const NonFinalizable<131072>, visitor);
    }
}

impl TraceTraitBase<NonFinalizable<32>> {
    #[inline]
    pub unsafe fn trace_normal_non_finalizable(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonFinalizable::<32>::trace(self_ as *const NonFinalizable<32>, visitor);
    }
}

impl TraceTraitBase<NonTraceableGCed> {
    #[inline]
    pub unsafe fn trace_non_traceable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonTraceableGCed::trace(self_ as *const NonTraceableGCed, visitor);
    }
}

impl TraceTraitBase<NotCompactableGCed> {
    #[inline]
    pub unsafe fn trace_not_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn trace_not_concurrently_traceable(visitor: *mut Visitor, self_: *const rt::c_void) {
        NotConcurrentlyTraceable::trace(self_ as *const NotConcurrentlyTraceable, visitor);
    }
}

impl TraceTraitBase<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn trace_object_with_ephemeron_pair(visitor: *mut Visitor, self_: *const rt::c_void) {
        ObjectWithEphemeronPair::trace(self_ as *const ObjectWithEphemeronPair, visitor);
    }
}

impl TraceTraitBase<OtherBasicType> {
    #[inline]
    pub unsafe fn trace_other_basic_type(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<OtherNoName> {
    #[inline]
    pub unsafe fn trace_other_no_name(visitor: *mut Visitor, self_: *const rt::c_void) {
        OtherNoName::trace(self_ as *const OtherNoName, visitor);
    }
}

impl TraceTraitBase<Parent> {
    #[inline]
    pub unsafe fn trace_parent(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::trace(self_ as *const Parent, visitor);
    }
}

impl TraceTraitBase<ParentWithMixinPointer> {
    #[inline]
    pub unsafe fn trace_parent_with_mixin_pointer(visitor: *mut Visitor, self_: *const rt::c_void) {
        ParentWithMixinPointer::trace(self_ as *const ParentWithMixinPointer, visitor);
    }
}

impl TraceTraitBase<PointsBack> {
    #[inline]
    pub unsafe fn trace_points_back(visitor: *mut Visitor, self_: *const rt::c_void) {
        PointsBack::trace(self_ as *const PointsBack, visitor);
    }
}

impl TraceTraitBase<RegularGCed> {
    #[inline]
    pub unsafe fn trace_regular_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SampledObject> {
    #[inline]
    pub unsafe fn trace_sampled_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn trace_large_simple_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCedVtable<16>> {
    #[inline]
    pub unsafe fn trace_simple_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn trace_small_simple_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCedBase> {
    #[inline]
    pub unsafe fn trace_simple_g_ced_base(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleObject> {
    #[inline]
    pub unsafe fn trace_simple_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SubClass> {
    #[inline]
    pub unsafe fn trace_sub_class(visitor: *mut Visitor, self_: *const rt::c_void) {
        SubClass::trace(self_ as *const SubClass, visitor);
    }
}

impl TraceTraitBase<SubData> {
    #[inline]
    pub unsafe fn trace_sub_data(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SuperClass> {
    #[inline]
    pub unsafe fn trace_super_class(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const SuperClassVtable)).trace)(self_ as *const SuperClass, visitor);
    }
}

impl TraceTraitBase<TraceCounter> {
    #[inline]
    pub unsafe fn trace_trace_counter(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceCounter::trace(self_ as *const TraceCounter, visitor);
    }
}

impl TraceTraitBase<TraceableGCed> {
    #[inline]
    pub unsafe fn trace_traceable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceableGCed::trace(self_ as *const TraceableGCed, visitor);
    }
}

impl TraceTraitBase<WeakTableBacking> {
    #[inline]
    pub unsafe fn trace_weak_table_backing(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableBacking::trace(self_ as *const WeakTableBacking, visitor);
    }
}

impl TraceTraitBase<WeakTableHolder> {
    #[inline]
    pub unsafe fn trace_weak_table_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableHolder::trace(self_ as *const WeakTableHolder, visitor);
    }
}

impl TraceTraitBase<GCedBase> {
    #[inline]
    pub unsafe fn trace_g_ced_base(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedInherited> {
    #[inline]
    pub unsafe fn trace_g_ced_inherited(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ConsoleImpl> {
    #[inline]
    pub unsafe fn trace_console_impl(visitor: *mut Visitor, self_: *const rt::c_void) {
        ConsoleImpl::trace(self_ as *const ConsoleImpl, visitor);
    }
}

impl TraceTraitBase<BaseWithoutName> {
    #[inline]
    pub unsafe fn trace_base_without_name(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const BaseWithoutNameVtable)).trace)(self_ as *const BaseWithoutName, visitor);
    }
}

impl TraceTraitBase<ExternalData> {
    #[inline]
    pub unsafe fn trace_external_data(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn trace_external_data_with_js_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        ExternalDataWithJSRef::trace(self_ as *const ExternalDataWithJSRef, visitor);
    }
}

impl TraceTraitBase<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {
        unified_heap_snapshot_unittest::GCed::trace(self_ as *const unified_heap_snapshot_unittest::GCed, visitor);
    }
}

impl TraceTraitBase<unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn trace_g_ced_with_cpp_heap_external_js_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn trace_g_ced_with_dynamic_name(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDynamicName::trace(self_ as *const GCedWithDynamicName, visitor);
    }
}

impl TraceTraitBase<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn trace_g_ced_with_heap_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithHeapRef::trace(self_ as *const GCedWithHeapRef, visitor);
    }
}

impl TraceTraitBase<GCedWithJSRef> {
    #[inline]
    pub unsafe fn trace_g_ced_with_js_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithJSRef::trace(self_ as *const GCedWithJSRef, visitor);
    }
}

impl TraceTraitBase<GCedWithTracedReference> {
    #[inline]
    pub unsafe fn trace_g_ced_with_traced_reference(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithTracedReference::trace(self_ as *const GCedWithTracedReference, visitor);
    }
}

impl TraceTraitBase<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn trace_in_construction_object_referring_to_global_handle(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        InConstructionObjectReferringToGlobalHandle::trace(
            self_ as *const InConstructionObjectReferringToGlobalHandle,
            visitor,
        );
    }
}

impl TraceTraitBase<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn trace_reset_reference_in_destructor_object(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResetReferenceInDestructorObject::trace(self_ as *const ResetReferenceInDestructorObject, visitor);
    }
}

impl TraceTraitBase<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn trace_resetting_pre_finalizer(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResettingPreFinalizer::trace(self_ as *const ResettingPreFinalizer, visitor);
    }
}

impl TraceTraitBase<Wrappable> {
    #[inline]
    pub unsafe fn trace_wrappable(visitor: *mut Visitor, self_: *const rt::c_void) {
        Wrappable::trace(self_ as *const Wrappable, visitor);
    }
}

impl TraceTraitBase<unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn trace_wrappable(visitor: *mut Visitor, self_: *const rt::c_void) {
        unified_heap_unittest::Wrappable::trace(self_ as *const unified_heap_unittest::Wrappable, visitor);
    }
}

impl TraceTraitBase<WrappedContext> {
    #[inline]
    pub unsafe fn trace_wrapped_context(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedContext::trace(self_ as *const WrappedContext, visitor);
    }
}

impl TraceTraitBase<WrappedData> {
    #[inline]
    pub unsafe fn trace_wrapped_data(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedData::trace(self_ as *const WrappedData, visitor);
    }
}

impl TraceTraitBase<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn trace_wrapped_with_conservative_gc_in_ctor(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedWithConservativeGCInCtor::trace(self_ as *const WrappedWithConservativeGCInCtor, visitor);
    }
}

impl TraceTraitBase<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn trace_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn trace_compactable_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        unified_heap_snapshot_unittest::CompactableHolder::trace(
            self_ as *const unified_heap_snapshot_unittest::CompactableHolder,
            visitor,
        );
    }
}

impl TraceTraitBase<EphemeronContainer> {
    #[inline]
    pub unsafe fn trace_ephemeron_container(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainer::trace(self_ as *const EphemeronContainer, visitor);
    }
}

impl TraceTraitBase<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn trace_ephemeron_container_backing(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainerBacking::trace(self_ as *const EphemeronContainerBacking, visitor);
    }
}

impl TraceTraitBase<EphemeronKey> {
    #[inline]
    pub unsafe fn trace_ephemeron_key(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EphemeronValue> {
    #[inline]
    pub unsafe fn trace_ephemeron_value(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn trace_g_ced_with_weak_member(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithWeakMember::trace(self_ as *const GCedWithWeakMember, visitor);
    }
}

impl TraceTraitBase<DummyWrappable> {
    #[inline]
    pub unsafe fn trace_dummy_wrappable(visitor: *mut Visitor, self_: *const rt::c_void) {
        DummyWrappable::trace(self_ as *const DummyWrappable, visitor);
    }
}

impl TraceTraitImpl<GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_const(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCed>::trace_g_ced_const) }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCed>::trace_g_ced) }
    }
}

impl TraceTraitImpl<GCedWithMembers> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_members_const(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::trace_g_ced_with_members_const),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_members(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::trace_g_ced_with_members),
        }
    }
}

impl TraceTraitImpl<MovableSampledGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_movable_sampled_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledGCed>::trace_movable_sampled_g_ced),
        }
    }
}

impl TraceTraitImpl<MovableSampledHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_movable_sampled_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledHolder>::trace_movable_sampled_holder),
        }
    }
}

impl TraceTraitImpl<Child> {
    #[inline]
    pub unsafe fn get_trace_descriptor_child(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Child>::trace_child) }
    }
}

impl TraceTraitImpl<Cloner> {
    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_persistent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_cloner_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_persistent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_cloner_weak_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_cross_thread_persistent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_cloner_cross_thread_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_cross_thread_persistent(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_cloner_weak_cross_thread_persistent),
        }
    }
}

impl TraceTraitImpl<CompactableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableGCed>::trace_compactable_g_ced),
        }
    }
}

impl TraceTraitImpl10 {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBaseCompactableHolder10::trace_compactable_holder),
        }
    }
}

impl TraceTraitImpl1 {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBaseCompactableHolder1::trace_compactable_holder),
        }
    }
}

impl TraceTraitImpl3 {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBaseCompactableHolder3::trace_compactable_holder),
        }
    }
}

impl TraceTraitImpl<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_concurrently_traceable(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ConcurrentlyTraceable>::trace_concurrently_traceable),
        }
    }
}

impl TraceTraitImpl<persistent_family_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_derived_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<persistent_family_unittest::DerivedGCed>::trace_derived_g_ced),
        }
    }
}

impl TraceTraitImpl<DerivedGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_derived_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DerivedGCed>::trace_derived_g_ced),
        }
    }
}

impl TraceTraitImpl<DestructionCounter> {
    #[inline]
    pub unsafe fn get_trace_descriptor_destruction_counter(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DestructionCounter>::trace_destruction_counter),
        }
    }
}

impl TraceTraitImpl<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_dynamically_sized_object(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DynamicallySizedObject>::trace_dynamically_sized_object),
        }
    }
}

impl TraceTraitImpl<EphemeronHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolder>::trace_ephemeron_holder),
        }
    }
}

impl TraceTraitImpl<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder_for_key_with_callback(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<EphemeronHolderForKeyWithCallback>::trace_ephemeron_holder_for_key_with_callback,
            ),
        }
    }
}

impl TraceTraitImpl<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder_with_mixins(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolderWithMixins>::trace_ephemeron_holder_with_mixins),
        }
    }
}

impl TraceTraitImpl<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn get_trace_descriptor_expect_atomic_pause(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExpectAtomicPause>::trace_expect_atomic_pause),
        }
    }
}

impl TraceTraitImpl<Foo> {
    #[inline]
    pub unsafe fn get_trace_descriptor_foo(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Foo>::trace_foo) }
    }
}

impl TraceTraitImpl<liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<liveness_broker_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ephemeron_pair_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<marker_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<member_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<member_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<concurrent_marking_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<prefinalizer_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marking_visitor_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marking_verifier_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<testing_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<testing_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<visitor_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<cross_thread_persistent_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<write_barrier_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_page_unittest::GCedVtable<131072>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_page_unittest::GCedVtable<131072>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_statistics_collector_unittest::GCed<1>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<1>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<240>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<256>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_page_unittest::GCedVtable<8>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_page_unittest::GCedVtable<8>>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_concurrently_traceable_g_ced_holder(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::trace_concurrently_traceable_g_ced_holder,
            ),
        }
    }
}

impl TraceTraitImpl<GCedHolder<concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_g_ced_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedHolder<concurrent_marking_unittest::GCed>>::trace_g_ced_g_ced_holder),
        }
    }
}

impl TraceTraitImpl<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_g_ced_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedHolder<GCedWithCallback>>::trace_g_ced_with_callback_g_ced_holder),
        }
    }
}

impl TraceTraitImpl<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mixin(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedHolder<Mixin>>::trace_mixin) }
    }
}

impl TraceTraitImpl<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_not_concurrently_traceable_g_ced_holder(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::trace_not_concurrently_traceable_g_ced_holder,
            ),
        }
    }
}

impl TraceTraitImpl<marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::GCedWithCallback>::trace_g_ced_with_callback),
        }
    }
}

impl TraceTraitImpl<GCedWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallback>::trace_g_ced_with_callback),
        }
    }
}

impl TraceTraitImpl<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_and_child(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallbackAndChild>::trace_g_ced_with_callback_and_child),
        }
    }
}

impl TraceTraitImpl<GCedWithComposite> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_composite(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithComposite>::trace_g_ced_with_composite),
        }
    }
}

impl TraceTraitImpl<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_composite_with_vtable(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCompositeWithVtable>::trace_g_ced_with_composite_with_vtable),
        }
    }
}

impl TraceTraitImpl<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_const_weak_member(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithConstWeakMember>::trace_g_ced_with_const_weak_member),
        }
    }
}

impl TraceTraitImpl<minor_gc_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_custom_weak_callback(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<minor_gc_unittest::GCedWithCustomWeakCallback>::trace_g_ced_with_custom_weak_callback,
            ),
        }
    }
}

impl TraceTraitImpl<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_finalizer(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithFinalizer>::trace_g_ced_with_finalizer),
        }
    }
}

impl TraceTraitImpl<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_in_construction_callback(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithInConstructionCallback>::trace_g_ced_with_in_construction_callback),
        }
    }
}

impl TraceTraitImplLarge {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_g_ced_with_inlined_array(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBaseLargeGCedWithInlinedArray::trace_large_g_ced_with_inlined_array),
        }
    }
}

impl TraceTraitImplSmall {
    #[inline]
    pub unsafe fn get_trace_descriptor_small_g_ced_with_inlined_array(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBaseSmallGCedWithInlinedArray::trace_small_g_ced_with_inlined_array),
        }
    }
}

impl TraceTraitImpl<prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixin(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<prefinalizer_unittest::GCedWithMixin>::trace_g_ced_with_mixin),
        }
    }
}

impl TraceTraitImpl<GCedWithMixins> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixins(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixins>::trace_g_ced_with_mixins),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_composite(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMultipleComposite>::trace_g_ced_with_multiple_composite),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_composite_uninitialized_vtable(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::trace_g_ced_with_multiple_composite_uninitialized_vtable) }
    }
}

impl TraceTraitImpl<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_member(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::trace_g_ced_with_multiple_member,
            ),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_member(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::trace_g_ced_with_multiple_member),
        }
    }
}

impl TraceTraitImpl<marker_unittest::Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::Holder>::trace_holder),
        }
    }
}

impl TraceTraitImpl<Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_and_child_holder(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Holder>::trace_g_ced_with_callback_and_child_holder),
        }
    }
}

impl TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_in_construction_with_young_ref(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::trace_in_construction_with_young_ref) }
    }
}

impl TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_in_construction_with_young_ref(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::trace_in_construction_with_young_ref) }
    }
}

impl TraceTraitImpl<KeyWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_key_with_callback(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<KeyWithCallback>::trace_key_with_callback),
        }
    }
}

impl TraceTraitImpl<LargeSampledObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_sampled_object(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<LargeSampledObject>::trace_large_sampled_object),
        }
    }
}

impl TraceTraitImpl<LinkedNode> {
    #[inline]
    pub unsafe fn get_trace_descriptor_linked_node(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<LinkedNode>::trace_linked_node) }
    }
}

impl TraceTraitImpl<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mixin_instance_without_trace(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MixinInstanceWithoutTrace>::trace_mixin_instance_without_trace),
        }
    }
}

impl TraceTraitImpl<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mutating_prefinalizer(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MutatingPrefinalizer>::trace_mutating_prefinalizer),
        }
    }
}

impl TraceTraitImpl<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_nested_in_construction_with_young_ref(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<NestedInConstructionWithYoungRef>::trace_nested_in_construction_with_young_ref,
            ),
        }
    }
}

impl TraceTraitImpl<NonTraceableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_non_traceable_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NonTraceableGCed>::trace_non_traceable_g_ced),
        }
    }
}

impl TraceTraitImpl<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_not_concurrently_traceable(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NotConcurrentlyTraceable>::trace_not_concurrently_traceable),
        }
    }
}

impl TraceTraitImpl<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn get_trace_descriptor_object_with_ephemeron_pair(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ObjectWithEphemeronPair>::trace_object_with_ephemeron_pair),
        }
    }
}

impl TraceTraitImpl<Parent> {
    #[inline]
    pub unsafe fn get_trace_descriptor_parent(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Parent>::trace_parent) }
    }
}

impl TraceTraitImpl<PointsBack> {
    #[inline]
    pub unsafe fn get_trace_descriptor_points_back(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<PointsBack>::trace_points_back) }
    }
}

impl TraceTraitImpl<SimpleGCedVtable<131072>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_simple_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedVtable<131072>>::trace_large_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<SimpleGCedVtable<16>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedVtable<16>>::trace_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<SimpleGCedVtable<64>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_small_simple_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedVtable<64>>::trace_small_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<SimpleGCedBase> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_g_ced_base(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedBase>::trace_simple_g_ced_base),
        }
    }
}

impl TraceTraitImpl<SimpleObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_object(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleObject>::trace_simple_object),
        }
    }
}

impl TraceTraitImpl<SubClass> {
    #[inline]
    pub unsafe fn get_trace_descriptor_sub_class(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<SubClass>::trace_sub_class) }
    }
}

impl TraceTraitImpl<SubData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_sub_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<SubData>::trace_sub_data) }
    }
}

impl TraceTraitImpl<SuperClass> {
    #[inline]
    pub unsafe fn get_trace_descriptor_super_class(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<SuperClass>::trace_super_class) }
    }
}

impl TraceTraitImpl<TraceCounter> {
    #[inline]
    pub unsafe fn get_trace_descriptor_trace_counter(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceCounter>::trace_trace_counter),
        }
    }
}

impl TraceTraitImpl<TraceableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_traceable_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::trace_traceable_g_ced),
        }
    }
}

impl TraceTraitImpl<WeakTableBacking> {
    #[inline]
    pub unsafe fn get_trace_descriptor_weak_table_backing(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableBacking>::trace_weak_table_backing),
        }
    }
}

impl TraceTraitImpl<WeakTableHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_weak_table_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableHolder>::trace_weak_table_holder),
        }
    }
}

impl TraceTraitImpl<GCedBase> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_base(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedBase>::trace_g_ced_base) }
    }
}

impl TraceTraitImpl<BaseWithoutName> {
    #[inline]
    pub unsafe fn get_trace_descriptor_base_without_name(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<BaseWithoutName>::trace_base_without_name),
        }
    }
}

impl TraceTraitImpl<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_external_data_with_js_ref(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExternalDataWithJSRef>::trace_external_data_with_js_ref),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_unittest::GCed>::trace_g_ced),
        }
    }
}

impl TraceTraitImpl<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::trace_g_ced_with_cpp_heap_external_js_ref),
        }
    }
}

impl TraceTraitImpl<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_dynamic_name(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithDynamicName>::trace_g_ced_with_dynamic_name),
        }
    }
}

impl TraceTraitImpl<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_heap_ref(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithHeapRef>::trace_g_ced_with_heap_ref),
        }
    }
}

impl TraceTraitImpl<GCedWithJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_js_ref(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithJSRef>::trace_g_ced_with_js_ref),
        }
    }
}

impl TraceTraitImpl<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_resetting_pre_finalizer(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ResettingPreFinalizer>::trace_resetting_pre_finalizer),
        }
    }
}

impl TraceTraitImpl<unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrappable(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_unittest::Wrappable>::trace_wrappable),
        }
    }
}

impl TraceTraitImpl<Wrappable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrappable(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Wrappable>::trace_wrappable) }
    }
}

impl TraceTraitImpl<WrappedContext> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrapped_context(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedContext>::trace_wrapped_context),
        }
    }
}

impl TraceTraitImpl<WrappedData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrapped_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedData>::trace_wrapped_data),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_g_ced(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_snapshot_unittest::CompactableGCed>::trace_compactable_g_ced),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<unified_heap_snapshot_unittest::CompactableHolder>::trace_compactable_holder,
            ),
        }
    }
}

impl TraceTraitImpl<EphemeronContainer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_container(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronContainer>::trace_ephemeron_container),
        }
    }
}

impl TraceTraitImpl<EphemeronKey> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_key(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronKey>::trace_ephemeron_key),
        }
    }
}

impl TraceTraitImpl<EphemeronValue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_value(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronValue>::trace_ephemeron_value),
        }
    }
}

impl TraceTraitImpl<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_weak_member(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithWeakMember>::trace_g_ced_with_weak_member),
        }
    }
}
